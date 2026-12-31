#!/usr/bin/env python3
"""Runs a built porthog against real servers and compares what it says with
the system's own tools: check.py <program>"""

import json
import os
import pathlib
import platform
import re
import shutil
import signal
import socket
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request

PROGRAM = str(pathlib.Path(sys.argv[1]).resolve())
SYSTEM = platform.system()
SUDO = None
if SYSTEM != "Windows" and subprocess.run(["sudo", "-n", "true"], capture_output=True).returncode == 0:
    SUDO = ["sudo", "-n"]
# The runner on Windows is an administrator already.
SEES_ALL = SUDO or SYSTEM == "Windows"

# Listens, and keeps one core busy.
BUSY = "import socket\ns = socket.create_server(('127.0.0.1', 8902))\nwhile True: pass"

# Listens, and starts a process that holds 100 MB and starts one more.
CHILD = "import subprocess, sys, time\nheld = b'x' * 100_000_000\nsubprocess.Popen([sys.executable, '-c', 'import time; time.sleep(60)'])\ntime.sleep(60)"
FAMILY = f"import socket, subprocess, sys, time\ns = socket.create_server(('127.0.0.1', 8904))\nsubprocess.Popen([sys.executable, '-c', {CHILD!r}])\ntime.sleep(60)"


def run(*arguments, sudo=False):
    command = [*(SUDO if sudo and SUDO else []), PROGRAM, *arguments]
    return subprocess.run(command, capture_output=True, encoding="utf-8", timeout=30)


def snapshot(sudo=False):
    result = run("--json", sudo=sudo)
    assert result.returncode == 0, result
    return json.loads(result.stdout)


def on(port, processes):
    return next(p for p in processes if any(e["port"] == port for e in p["ports"]))


def wait_for(port):
    for _ in range(100):
        try:
            return socket.create_connection(("127.0.0.1", port), timeout=1).close()
        except OSError:
            time.sleep(0.2)
    raise AssertionError(f"nothing answers on port {port}")


def netstat():
    """Protocol, own address, other address, state and process of each socket."""
    rows = [line.split() for line in subprocess.check_output(["netstat", "-ano"], text=True).splitlines()]
    return [row for row in rows if row and row[0] in ("TCP", "UDP")]


def listening_ports():
    """Every TCP port in use, from the system's own tool."""
    if SYSTEM == "Windows":
        return {int(row[1].rsplit(":", 1)[1]) for row in netstat() if row[3] == "LISTENING"}
    if SYSTEM == "Linux":
        text = subprocess.check_output(["ss", "-ltnH"], text=True)
        return {int(line.split()[3].rsplit(":", 1)[1]) for line in text.splitlines()}
    command = [*SUDO, "lsof", "-nP", "-iTCP", "-sTCP:LISTEN"]
    text = subprocess.run(command, capture_output=True, text=True).stdout
    return {int(port) for port in re.findall(r":(\d+) \(LISTEN\)", text)}


def connections(pid):
    """The addresses a process talks to or listens on."""
    if SYSTEM == "Windows":
        return {end for row in netstat() if row[-1] == str(pid) for end in row[1:3]}
    if SYSTEM == "Linux":
        text = subprocess.check_output(["ss", "-tuanpH"], text=True)
        lines = [line.split() for line in text.splitlines() if f"pid={pid}," in line]
        return {address for line in lines for address in line[4:6]}
    text = subprocess.run(["lsof", "-nP", "-a", "-p", str(pid), "-i"], capture_output=True, text=True).stdout
    return {end for line in text.splitlines()[1:] for end in line.split()[8].split("->")}


def check(folder, started):
    project = folder / "shop"
    (project / "src").mkdir(parents=True)
    (project / "package.json").write_text('{"scripts": {"dev": "node server.js"}}')
    (project / "server.js").write_text("require('http').createServer().listen(8911, '127.0.0.1')")
    (project / ".git").mkdir()
    (project / ".git/HEAD").write_text("ref: refs/heads/feat/cart\n")

    def start(*command, cwd=project / "src"):
        started.append(subprocess.Popen(command, cwd=cwd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL))
        return started[-1]

    before = time.time()
    server = start(sys.executable, "-m", "http.server", "8901")
    busy = start(sys.executable, "-c", BUSY)
    wait_for(8901)
    wait_for(8902)
    time.sleep(1.5)

    found = snapshot()
    uptime = time.time() - before
    assert found["system"] == {"Darwin": "macos"}.get(SYSTEM, SYSTEM.lower())
    assert found["totalMemory"] > 2**30
    web = on(8901, found["processes"])
    print("server:", {key: web[key] for key in ("pid", "name", "project", "memory", "uptime")})
    assert web["pid"] == server.pid
    assert web["name"] == "Python http.server"
    assert web["project"] == "shop"
    assert os.path.samefile(web["folder"], project / "src")
    assert web["command"].endswith("-m http.server 8901")
    assert web["group"] == "dev"
    assert web["ports"][0]["open"] is True
    # Some computers take a minute to start this server.
    assert abs(web["uptime"] - uptime) <= 2, (web["uptime"], uptime)
    origin = web["origin"]
    print("origin:", origin)
    assert abs(origin["started"] - before) <= 2
    assert origin["runtime"]["name"] == "Python"
    # Some systems do not say the version anywhere, but a wrong one is an error.
    assert platform.python_version().startswith(origin["runtime"]["version"] or "")
    assert origin["git"] == {"branch": "feat/cart", "commit": None, "worktree": False}
    assert origin["script"] is None

    if shutil.which("npm"):
        npm = start(shutil.which("npm"), "run", "dev", "--", "--token=secret")
        wait_for(8911)
        site = on(8911, snapshot()["processes"])
        origin = site["origin"]
        print("npm script:", origin)
        assert origin["script"] == "npm run dev"
        assert "secret" not in json.dumps(origin)
        version = subprocess.check_output(["node", "--version"], text=True).strip().lstrip("v")
        assert origin["runtime"]["name"] == "Node.js"
        assert version.startswith(origin["runtime"]["version"] or "")
        # npm can leave its script running when it ends.
        os.kill(site["pid"], signal.SIGTERM)
        npm.wait()

    if SYSTEM == "Linux":
        rss = int(subprocess.check_output(["ps", "-o", "rss=", "-p", str(server.pid)])) * 1024
        print("memory:", web["memory"], "and ps says", rss)
        assert abs(web["memory"] - rss) < rss * 0.1

    if SYSTEM == "Windows":
        query = f"(Get-CimInstance Win32_PerfRawData_PerfProc_Process -Filter 'IDProcess={server.pid}').WorkingSetPrivate"
        # Windows takes memory back from a process that waits, at any moment, so
        # the reading before or the one after has to match.
        ours = [web["memory"]]
        for _ in range(3):
            private = int(subprocess.check_output(["powershell", "-NoProfile", "-Command", query]))
            ours.append(on(8901, snapshot()["processes"])["memory"])
            print("memory:", ours[-2:], "and Windows says", private)
            if any(abs(memory - private) < private * 0.1 for memory in ours[-2:]):
                break
        else:
            raise AssertionError("the memory does not match")

    spinning = on(8902, found["processes"])
    print("busy process:", spinning["cpu"], "% CPU")
    assert spinning["pid"] == busy.pid
    assert 60 <= spinning["cpu"] <= 130
    assert spinning["ports"][0]["open"] is False

    # Who uses a port. The server's own system asks for the page here.
    assert web["network"]["related"] == [busy.pid], web["network"]
    assert spinning["network"]["ports"][0]["reachable"] == []
    hosts = [address["host"] for address in web["network"]["ports"][0]["reachable"]]
    print("network addresses:", len(hosts))
    assert hosts, "found no network address"
    with socket.create_connection((hosts[0], 8901), timeout=5), socket.create_connection(("127.0.0.1", 8901), timeout=5):
        use = on(8901, snapshot()["processes"])["network"]["ports"][0]
    print("connections:", use["connections"])
    assert (use["connections"], use["outside"]) == (2, 0), use

    start(sys.executable, "-c", FAMILY)
    wait_for(8904)
    time.sleep(2)
    family = on(8904, snapshot()["processes"])
    print("family:", family["memory"], family["children"])
    # Some versions of Python on Windows start through a small launcher.
    assert len(family["children"]["pids"]) == 2 or SYSTEM == "Windows" and len(family["children"]["pids"]) >= 2
    assert family["children"]["memory"] > 100_000_000 > family["memory"]
    assert web["children"]["pids"] == [], web

    text = run("8901")
    assert text.returncode == 0 and "Python http.server" in text.stdout, text
    assert "Open to your network" in text.stdout
    missing = run("1")
    assert missing.returncode == 1 and "Nothing is listening on port 1." in missing.stderr, missing
    assert "8901" in run().stdout

    if SUDO:
        start(*SUDO, sys.executable, "-m", "http.server", "8903", "--bind", "127.0.0.1")
        wait_for(8903)
        other = run("8903")
        assert other.returncode == 1, other
        if SYSTEM == "Linux":
            assert "Port 8903 belongs to another user" in other.stderr, other
            assert 8903 in snapshot()["hidden"]
        assert on(8903, snapshot(sudo=True)["processes"])["name"] == "Python http.server"

    if SEES_ALL:
        everything = snapshot(sudo=True)
        ours = {e["port"] for p in everything["processes"] for e in p["ports"]} | set(everything["hidden"])
        theirs = listening_ports()
        print("ports:", sorted(ours), "and the system says", sorted(theirs))
        assert ours == theirs

    page = start(PROGRAM, "ui", "--no-open", "--port", "7699")
    wait_for(7699)
    get = lambda path, **headers: urllib.request.urlopen(
        urllib.request.Request("http://127.0.0.1:7699" + path, headers=headers), timeout=10
    ).read()
    assert b"<title>Porthog</title>" in get("/")
    assert on(8901, json.loads(get("/api/ports"))["processes"])["pid"] == server.pid
    try:
        get("/api/ports", Host="evil.example")
        raise AssertionError("answered another host")
    except urllib.error.HTTPError as error:
        assert error.code == 403

    # Porthog collects nothing. See CONTRIBUTING.md.
    ends = set()
    for _ in range(5):
        get("/api/ports")
        ends |= connections(page.pid)
    print("porthog ui talks to:", sorted(ends))
    assert ends, "found no sockets at all"
    assert all(end.startswith("127.0.0.1:") or end in ("0.0.0.0:*", "0.0.0.0:0") for end in ends)
    if SYSTEM == "Linux" and shutil.which("strace"):
        trace = folder / "trace"
        subprocess.run(["strace", "-f", "-e", "trace=network", "-o", trace, PROGRAM], check=True, capture_output=True)
        calls = [line for line in trace.read_text().splitlines() if "(" in line and "+++" not in line]
        print("network calls of the list:", calls)
        assert not calls


started = []
# The usual place on Windows is where installed apps keep their files.
place = pathlib.Path.home() if SYSTEM == "Windows" else None
with tempfile.TemporaryDirectory(dir=place, ignore_cleanup_errors=True) as folder:
    try:
        check(pathlib.Path(folder), started)
        print("Everything matches")
    finally:
        for process in started:
            if process.args[0] == "sudo":
                subprocess.run([*SUDO, "pkill", "-P", str(process.pid)])
            process.kill()
            process.wait()
