#!/usr/bin/env python3
"""Tries porthog upgrade against a local copy of the website, with a newer
version and with everything that can go wrong: check-upgrade.py <program>

The newer version is the same program with another number in it."""

import hashlib
import http.server
import io
import os
import pathlib
import platform
import re
import subprocess
import sys
import tarfile
import tempfile
import threading
import zipfile

SOURCE = pathlib.Path(sys.argv[1]).resolve()
WINDOWS = platform.system() == "Windows"
NAME = "porthog.exe" if WINDOWS else "porthog"

# What the website answers, by path. A function decides from the whole address.
files = {}
requests = []


class Website(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        requests.append((self.path, dict(self.headers)))
        body = files.get(self.path.split("?")[0])
        if callable(body):
            body = body(self.path)
        self.send_response(200 if body is not None else 404)
        self.send_header("Content-Length", str(len(body or b"")))
        self.end_headers()
        self.wfile.write(body or b"")

    def log_message(self, *_):
        pass


def version_of(program):
    return subprocess.check_output([program, "--version"], text=True, timeout=30).split()[1]


def renumbered(program, old, new, folder):
    """The same program with another version of the same length."""
    data = program.read_bytes()
    text = f"porthog {old}\n".encode()
    assert text in data, "the version is not in the program as one text"
    path = folder / NAME
    path.write_bytes(data.replace(text, f"porthog {new}\n".encode()))
    path.chmod(0o755)
    if platform.system() == "Darwin":
        # A Mac does not start a program that changed after it was signed.
        subprocess.run(["codesign", "--force", "--sign", "-", path], check=True, capture_output=True)
    assert version_of(path) == new
    return path.read_bytes()


def packed(data):
    out = io.BytesIO()
    if WINDOWS:
        with zipfile.ZipFile(out, "w") as archive:
            archive.writestr(NAME, data)
    else:
        with tarfile.open(fileobj=out, mode="w:gz") as archive:
            entry = tarfile.TarInfo(NAME)
            entry.size, entry.mode = len(data), 0o755
            archive.addfile(entry, io.BytesIO(data))
    return out.getvalue()


def main(folder):
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Website)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    site = f"http://127.0.0.1:{server.server_port}"

    old = version_of(SOURCE)
    new = "9" + old[1:]
    original = SOURCE.read_bytes()
    (folder / "new").mkdir()
    newer = renumbered(SOURCE, old, new, folder / "new")
    good, stale = packed(newer), packed(original)

    system = {"Darwin": "macos"}.get(platform.system(), platform.system().lower())
    processor = {"aarch64": "arm64", "amd64": "x86_64"}.get(platform.machine().lower(), platform.machine().lower())
    archive = f"/download/porthog-{system}-{processor}{'.zip' if WINDOWS else '.tar.gz'}"

    def serve(version, body, checksum_of=None):
        files.clear()
        requests.clear()
        files["/download/version.txt"] = version.encode() + b"\n"
        files[archive] = body
        digest = hashlib.sha256(checksum_of or body).hexdigest()
        files[archive + ".sha256"] = f"{digest}  {archive.split('/')[-1]}\n".encode()

    # A space, because folders on Windows often have one.
    place = folder / "my programs"
    place.mkdir()
    program = place / NAME

    def install():
        program.unlink(missing_ok=True)
        program.write_bytes(original)
        program.chmod(0o755)

    def upgrade(command=program, site=site):
        environment = {**os.environ, "PORTHOG_SITE": site}
        result = subprocess.run([command, "upgrade"], env=environment, capture_output=True, encoding="utf-8", timeout=120)
        print("  " + (result.stdout + result.stderr).strip().replace("\n", "\n  "))
        return result

    def fails(reason, **options):
        result = upgrade(**options)
        assert result.returncode == 1, result
        assert re.search(reason, result.stderr), result.stderr
        assert f"You still have Porthog {old}." in result.stderr, result.stderr
        assert program.read_bytes() == original
        assert os.listdir(place) == [NAME], os.listdir(place)

    def works(result):
        assert result.returncode == 0, result
        assert result.stderr == "", result.stderr
        assert version_of(program) == new
        # Starting the new one removes the old one that Windows keeps.
        assert os.listdir(place) == [NAME], os.listdir(place)
        if not WINDOWS:
            assert program.stat().st_mode & 0o777 == 0o755

    print("Already the newest:")
    install()
    serve(old, stale)
    # Another porthog ui can have this port already, and that is fine too.
    page = subprocess.Popen([program, "ui", "--no-open"], stdout=subprocess.PIPE)
    page.stdout.readline()
    try:
        result = upgrade()
    finally:
        page.kill()
        page.wait()
    # Nothing changed, so there is no reason to start porthog ui again.
    assert result.returncode == 0, result
    assert result.stdout == f"Porthog {old} is the newest version.\n", result
    assert [path for path, _ in requests] == ["/download/version.txt"]

    print("Newer than the website:")
    serve("0.0.1", stale)
    result = upgrade()
    assert result.returncode == 0 and "0.0.1" in result.stdout, result

    print("A new version, while the old one runs:")
    serve(new, good)
    running = subprocess.Popen([program, "ui", "--no-open", "--port", "7697"], stdout=subprocess.PIPE)
    running.stdout.readline()
    try:
        result = upgrade()
        assert running.poll() is None, "the upgrade stopped the program"
    finally:
        running.kill()
        running.wait()
    works(result)
    # The site learns which download it is, and nothing about who asks.
    for path, headers in requests:
        print("  asked for", path, headers)
        assert headers.pop("User-Agent") == "porthog"
        assert set(headers) == {"Host", "Accept"}, headers

    print("Only this command asks the website:")
    requests.clear()
    for words in (["--json"], ["1"], ["--help"]):
        subprocess.run([program, *words], env={**os.environ, "PORTHOG_SITE": site}, capture_output=True)
    assert not requests, requests

    print("An old copy of the download at first:")
    install()
    serve(new, lambda path: good if "again" in path else stale, checksum_of=good)
    works(upgrade())

    install()
    print("An old copy that stays:")
    serve(new, stale, checksum_of=good)
    fails("does not match its checksum")
    print("An old copy with its own checksum:")
    serve(new, stale)
    fails("is not version")
    print("No program in the download:")
    serve(new, b"nothing useful")
    fails("could not be unpacked")
    print("A page instead of the version:")
    serve("<!doctype html>", good)
    fails("did not say")
    print("No download for this system:")
    serve(new, good)
    del files[archive + ".sha256"]
    fails("404")
    print("No network:")
    fails("Could not reach", site="http://127.0.0.1:1")

    if not WINDOWS:
        print("A link to the program:")
        link = folder / "porthog-link"
        link.symlink_to(program)
        serve(new, good)
        works(upgrade(link))
        assert link.is_symlink()

        if os.geteuid() != 0:
            print("A folder of someone else:")
            install()
            place.chmod(0o555)
            try:
                fails("sudo ")
            finally:
                place.chmod(0o755)
            assert archive not in [path for path, _ in requests]

    server.shutdown()
    print("The upgrade works")


with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as folder:
    main(pathlib.Path(folder).resolve())
