//! Where a process comes from: what started it, when, and on which branch.
//!
//! All of it is read from what is already there. Porthog never runs a program
//! to ask for its version, and never looks at an environment, which can hold
//! secrets. What the system or the files do not say is left out.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use serde::Serialize;

use crate::describe::{self, Group};
use crate::git::{self, Checkout};
use crate::system;

#[derive(Debug, Clone, Default, Serialize)]
pub struct Origin {
    /// Seconds since 1970.
    pub started: Option<u64>,
    /// The app or tool that started it, such as `VS Code`.
    pub by: Option<String>,
    /// How someone would run it again, such as `pnpm dev`.
    pub script: Option<String>,
    pub runtime: Option<Runtime>,
    pub git: Option<Checkout>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Runtime {
    pub name: &'static str,
    pub version: Option<String>,
}

/// What a snapshot already knows about a process.
pub struct Subject<'a> {
    pub pid: i32,
    pub started: Option<u64>,
    pub program: &'a str,
    pub arguments: &'a [String],
    pub folder: Option<&'a str>,
}

/// Keeps what cannot change while a process runs, so that a new snapshot
/// only looks at new processes. It also still knows what started a server
/// after that has closed.
#[derive(Default)]
pub struct Origins {
    known: HashMap<i32, Origin>,
}

impl Origins {
    pub fn read(&mut self, subject: &Subject, parents: &HashMap<i32, i32>, home: &str) -> Origin {
        // Another process can get the same number later.
        let mut origin = match self.known.get(&subject.pid) {
            Some(known) if known.started == subject.started => known.clone(),
            _ => {
                let origin = look(subject, parents, home);
                self.known.insert(subject.pid, origin.clone());
                origin
            }
        };
        // Someone can switch to another branch at any time.
        origin.git = subject
            .folder
            .filter(|_| describe::group(subject.program) == Group::Dev)
            .filter(|folder| describe::project(folder, home).is_some())
            .and_then(|folder| git::checkout(Path::new(folder), Path::new(home)));
        origin
    }

    /// Forgets the processes that have ended.
    pub fn keep(&mut self, is_running: impl Fn(i32) -> bool) {
        self.known.retain(|pid, _| is_running(*pid));
    }
}

fn look(subject: &Subject, parents: &HashMap<i32, i32>, home: &str) -> Origin {
    let mut origin = Origin {
        started: subject.started,
        ..Origin::default()
    };
    // An app starts itself, and its helpers say nothing about a project.
    if describe::group(subject.program) == Group::App {
        return origin;
    }
    origin.runtime = runtime(subject.program, subject.started);
    let home = Path::new(home);
    let own = subject.folder.map(|folder| scripts(folder, home));
    let own = own.unwrap_or_default();
    origin.script = script(subject.arguments, |name| own.iter().any(|own| own == name));

    for pid in ancestors(subject, parents) {
        let program = system::program(pid).unwrap_or_default();
        let arguments = system::arguments(pid);
        if origin.script.is_none() {
            origin.script = script(&arguments, |name| {
                own.iter().any(|own| own == name)
                    || system::working_folder(pid)
                        .is_some_and(|folder| scripts(&folder, home).iter().any(|own| own == name))
            });
        }
        origin.by = starter(&program, &arguments);
        if origin.by.is_some() {
            break;
        }
    }
    origin
}

/// The parent of the process, the parent of that one, and so on.
fn ancestors(subject: &Subject, parents: &HashMap<i32, i32>) -> Vec<i32> {
    let mut chain = Vec::new();
    let mut pid = subject.pid;
    while let Some(parent) = parents.get(&pid).copied()
        && parent > 1
        && parent != subject.pid
        && !chain.contains(&parent)
    {
        chain.push(parent);
        pid = parent;
    }
    let starts = system::starts(&chain);
    // Windows can give the number of a closed parent to a new process.
    let mut child = subject.started;
    let real = chain.iter().take_while(|pid| {
        let start = starts.get(pid).copied();
        let possible = !matches!((start, child), (Some(start), Some(child)) if start > child);
        child = start.or(child);
        possible
    });
    let real = real.count();
    chain.truncate(real);
    chain
}

/// Programs that people start servers from. Shells and runtimes are left
/// out, because the search then goes on to the app around them.
const STARTERS: &[(&str, &str)] = &[
    ("claude", "Claude"),
    ("codex", "Codex"),
    ("opencode", "opencode"),
    ("cursor-agent", "Cursor"),
    ("cursor", "Cursor"),
    ("code", "VS Code"),
    ("code-insiders", "VS Code Insiders"),
    ("codium", "VSCodium"),
    ("windsurf", "Windsurf"),
    ("zed", "Zed"),
    ("zed-editor", "Zed"),
    ("idea", "IntelliJ IDEA"),
    ("idea64", "IntelliJ IDEA"),
    ("webstorm", "WebStorm"),
    ("webstorm64", "WebStorm"),
    ("pycharm", "PyCharm"),
    ("pycharm64", "PyCharm"),
    ("tmux", "tmux"),
    ("zellij", "Zellij"),
    ("sshd", "SSH"),
    ("sshd-session", "SSH"),
    ("windowsterminal", "Windows Terminal"),
    ("gnome-terminal-server", "GNOME Terminal"),
    ("ptyxis-agent", "Ptyxis"),
    ("konsole", "Konsole"),
    ("alacritty", "Alacritty"),
    ("kitty", "kitty"),
    ("wezterm-gui", "WezTerm"),
    ("ghostty", "Ghostty"),
    ("xterm", "xterm"),
];

fn starter(program: &str, arguments: &[String]) -> Option<String> {
    // The file of a tool can be called after its version, and the system does
    // not always show the file. A title such as `sshd: a@pts/0` has the name.
    let title = arguments.first().map_or("", |first| {
        let end = first.find([' ', ':']).filter(|_| !first.contains(":\\"));
        describe::file_name(&first[..end.unwrap_or(first.len())])
    });
    for name in [describe::file_name(program), title] {
        let name = name.to_lowercase();
        if let Some((_, label)) = STARTERS.iter().find(|(file, _)| *file == name) {
            return Some((*label).to_string());
        }
    }
    if cfg!(target_os = "macos") && !program.contains("/Python.framework/") {
        let app = describe::app_name(program)?;
        return Some(match app.as_str() {
            "Visual Studio Code" => "VS Code".into(),
            _ => app,
        });
    }
    None
}

/// Options of the package managers that take the next word as their value.
const WITH_VALUE: &[&str] = &[
    "--filter",
    "-F",
    "--dir",
    "-C",
    "--prefix",
    "--cwd",
    "--workspace",
    "--config",
    "--env-file",
];

/// `pnpm dev`, when the command line belongs to a package manager that runs
/// a script. Other arguments are left out, since they can hold a password.
fn script(arguments: &[String], is_script: impl Fn(&str) -> bool) -> Option<String> {
    let words: Vec<&str> = arguments
        .iter()
        .map(String::as_str)
        .filter(|word| !word.is_empty())
        .collect();
    // npm replaces its command line with a title, which is one text.
    let mut words = match words[..] {
        [title] => title.split(' ').collect(),
        _ => words,
    }
    .into_iter();

    let mut first = words.next()?;
    if describe::file_name(first).eq_ignore_ascii_case("node") {
        first = words.find(|word| !word.starts_with('-'))?;
    }
    let manager = manager(first)?;
    let mut name = None;
    while let Some(word) = words.next() {
        match word {
            "run" | "run-script" => {}
            "workspace" if manager == "yarn" => drop(words.next()),
            // Only npm takes a value here.
            "-w" if manager == "npm" => drop(words.next()),
            _ if WITH_VALUE.contains(&word) => drop(words.next()),
            _ if word.starts_with('-') => {}
            _ => {
                name = Some(word);
                break;
            }
        }
    }
    let name = name.filter(|name| is_script(name))?;
    Some(match (manager, name) {
        ("npm", "start" | "test") => format!("npm {name}"),
        ("npm" | "bun", _) => format!("{manager} run {name}"),
        _ => format!("{manager} {name}"),
    })
}

fn manager(word: &str) -> Option<&'static str> {
    let file = describe::file_name(word).to_lowercase();
    let stem = [".js", ".cjs", ".mjs"]
        .iter()
        .find_map(|end| file.strip_suffix(end))
        .unwrap_or(&file);
    match stem {
        "npm" | "npm-cli" => Some("npm"),
        "pnpm" => Some("pnpm"),
        "bun" => Some("bun"),
        "yarn" => Some("yarn"),
        // Projects can bring their own copy, such as `yarn-4.5.0.cjs`.
        _ if stem.starts_with("yarn-") => Some("yarn"),
        _ => None,
    }
}

/// The names of the scripts in the closest `package.json`.
fn scripts(folder: &str, home: &Path) -> Vec<String> {
    let read = |path: &Path| fs::read(path.join("package.json")).ok();
    let Some(text) = Path::new(folder)
        .ancestors()
        .take_while(|path| *path != home)
        .find_map(read)
    else {
        return Vec::new();
    };
    let package: serde_json::Value = serde_json::from_slice(&text).unwrap_or_default();
    package["scripts"]
        .as_object()
        .map_or(Vec::new(), |scripts| scripts.keys().cloned().collect())
}

/// The name of a runtime's file, what to call it, and the words that a folder
/// with one version of it has in its name.
const RUNTIMES: &[(&str, &str, &[&str])] = &[
    ("node", "Node.js", &["node"]),
    ("bun", "Bun", &["bun"]),
    ("deno", "Deno", &["deno"]),
    ("python", "Python", &["python", "pyenv"]),
    ("ruby", "Ruby", &["ruby", "rbenv"]),
    ("php", "PHP", &["php"]),
];

fn runtime(program: &str, started: Option<u64>) -> Option<Runtime> {
    let file = describe::file_name(program).to_lowercase();
    let (_, name, words) = RUNTIMES.iter().find(|(runtime, ..)| {
        file == *runtime || (*runtime == "python" && file.starts_with("python"))
    })?;
    let version = version_in_path(program, words)
        .or_else(|| file.strip_prefix("python").and_then(version))
        .or_else(|| installed_version(program, &file, started));
    Some(Runtime { name, version })
}

/// Version managers and Homebrew keep each version in a folder of its own,
/// such as `node/v22.24.0`. The folder before it has to name the runtime,
/// because apps that bring a runtime have versions too.
fn version_in_path(program: &str, words: &[&str]) -> Option<String> {
    let folders: Vec<String> = program.split(['/', '\\']).map(str::to_lowercase).collect();
    let names = |folder: &str| words.iter().any(|word| folder.contains(word));
    let mut best: Option<String> = None;
    for (index, folder) in folders.iter().enumerate().skip(1) {
        // `cpython-3.14.2-macos-aarch64-none` or `node-v22.24.0-linux-x64`.
        let packed = folder
            .strip_prefix("cpython-")
            .or_else(|| folder.strip_prefix("node-"))
            .filter(|_| names(folder))
            .and_then(|rest| version(rest.split('-').next()?));
        let mut before = &folders[index - 1];
        if before == "versions" && index > 1 {
            before = &folders[index - 2];
        }
        let own = names(before).then(|| version(folder)).flatten();
        if let Some(found) = packed.or(own) {
            // `3.14.5` says more than the `3.14` in the same path.
            let parts = |text: &str| text.split('.').count();
            if best
                .as_deref()
                .is_none_or(|best| parts(&found) > parts(best))
            {
                best = Some(found);
            }
        }
    }
    best
}

/// `22.24.0` for `v22.24.0`, and nothing for a text that is no version.
fn version(text: &str) -> Option<String> {
    let text = text.strip_prefix('v').unwrap_or(text);
    // Homebrew counts its own changes, as in `22.24.0_1`.
    let text = text.split('_').next()?;
    let is_number = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    (text.contains('.') && text.split('.').all(is_number)).then(|| text.to_string())
}

/// Node.js comes with a file for native modules that has its version.
#[cfg(unix)]
fn installed_version(program: &str, file: &str, started: Option<u64>) -> Option<String> {
    use std::os::unix::fs::MetadataExt;

    if file != "node" {
        return None;
    }
    let header = Path::new(program)
        .parent()?
        .parent()?
        .join("include/node/node_version.h");
    // After an update, the file is about a newer version than the one that
    // still runs.
    let changed = fs::metadata(&header).ok()?.ctime();
    if changed > started? as i64 {
        return None;
    }
    header_version(&fs::read_to_string(header).ok()?)
}

#[cfg(unix)]
fn header_version(header: &str) -> Option<String> {
    let number = |name: &str| {
        let line = header.lines().find_map(|line| {
            let (found, value) = line.strip_prefix("#define ")?.split_once(' ')?;
            (found == name).then_some(value)
        });
        line?.trim().parse::<u32>().ok()
    };
    Some(format!(
        "{}.{}.{}",
        number("NODE_MAJOR_VERSION")?,
        number("NODE_MINOR_VERSION")?,
        number("NODE_PATCH_VERSION")?
    ))
}

/// Windows cannot replace a program that runs, so its file is the right one.
#[cfg(windows)]
fn installed_version(program: &str, file: &str, _started: Option<u64>) -> Option<String> {
    let [major, minor, patch] = system::file_version(program)?;
    if file.starts_with("python") {
        // Python puts more than the patch version in the last number.
        Some(format!("{major}.{minor}"))
    } else {
        Some(format!("{major}.{minor}.{patch}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| word.to_string()).collect()
    }

    fn run(words: &[&str]) -> Option<String> {
        script(&line(words), |name| {
            ["dev", "start", "dev:web"].contains(&name)
        })
    }

    #[test]
    fn names_the_script() {
        for (words, expected) in [
            (&["node", "/opt/bin/pnpm", "dev"][..], "pnpm dev"),
            (&["pnpm", "run", "dev:web"], "pnpm dev:web"),
            (&["pnpm", "--filter", "web", "dev"], "pnpm dev"),
            (&["pnpm", "--filter=web", "-r", "dev"], "pnpm dev"),
            (&["npm run dev", "", ""], "npm run dev"),
            (&["npm start"], "npm start"),
            (
                &["/bin/node", "/lib/npm/bin/npm-cli.js", "run", "dev"],
                "npm run dev",
            ),
            (&["node", "/a/yarn.js", "dev"], "yarn dev"),
            (
                &["node", ".yarn/releases/yarn-4.5.0.cjs", "run", "dev"],
                "yarn dev",
            ),
            (&["yarn", "workspace", "web", "dev"], "yarn dev"),
            (&["bun", "run", "dev"], "bun run dev"),
            (&["bun", "dev"], "bun run dev"),
        ] {
            assert_eq!(run(words).as_deref(), Some(expected), "{words:?}");
        }
    }

    #[test]
    fn leaves_out_what_is_not_a_script() {
        for words in [
            &["pnpm", "exec", "dev"][..],
            &["pnpm", "install"],
            &["npm", "run", "other"],
            &["node", "dev"],
            &["bun", "server.ts"],
            &["vite", "dev"],
            &["pnpm"],
            &["node"],
            &[],
        ] {
            assert_eq!(run(words), None, "{words:?}");
        }
        let secret = run(&["pnpm", "dev", "--token", "secret"]);
        assert_eq!(secret.as_deref(), Some("pnpm dev"));
    }

    #[test]
    fn names_what_started_it() {
        let named = |program: &str, words: &[&str]| starter(program, &line(words));
        assert_eq!(named("", &["sshd: a@pts/0"]).as_deref(), Some("SSH"));
        assert_eq!(named("/usr/bin/tmux", &["tmux"]).as_deref(), Some("tmux"));
        assert_eq!(
            named("/home/a/.local/share/claude/versions/2.4.1", &["claude"]).as_deref(),
            Some("Claude")
        );
        assert_eq!(named("/bin/zsh", &["-zsh"]), None);
        assert_eq!(named("/usr/bin/node", &["node", "turbo"]), None);
        assert_eq!(named("", &[]), None);
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn names_the_app_around_a_helper() {
        let code = "/Applications/Visual Studio Code.app/Contents/Frameworks/Code Helper.app/Contents/MacOS/Code Helper";
        assert_eq!(starter(code, &[]).as_deref(), Some("VS Code"));
        let terminal = "/System/Applications/Utilities/Terminal.app/Contents/MacOS/Terminal";
        assert_eq!(starter(terminal, &[]).as_deref(), Some("Terminal"));
    }

    #[test]
    #[cfg(windows)]
    fn names_the_app_from_its_file() {
        let code = r"C:\Users\a\AppData\Local\Programs\Microsoft VS Code\Code.exe";
        assert_eq!(starter(code, &[]).as_deref(), Some("VS Code"));
    }

    #[test]
    fn finds_the_version_in_the_path() {
        let node = &["node"][..];
        let python = &["python", "pyenv"][..];
        for (path, words, expected) in [
            (
                "/Users/a/.nvm/versions/node/v22.24.0/bin/node",
                node,
                "22.24.0",
            ),
            (
                "/opt/homebrew/Cellar/node@22/22.24.0_1/bin/node",
                node,
                "22.24.0",
            ),
            ("/a/.volta/tools/image/node/24.2.0/bin/node", node, "24.2.0"),
            (
                "/a/fnm/node-versions/v24.2.0/installation/bin/node",
                node,
                "24.2.0",
            ),
            ("/opt/node-v24.2.0-linux-x64/bin/node", node, "24.2.0"),
            (
                "/opt/homebrew/Cellar/python@3.14/3.14.5/Frameworks/Python.framework/Versions/3.14/bin/python3.14",
                python,
                "3.14.5",
            ),
            ("/a/.pyenv/versions/3.13.1/bin/python3.13", python, "3.13.1"),
            (
                "/a/uv/python/cpython-3.13.1-linux-x86_64-gnu/bin/python3.13",
                python,
                "3.13.1",
            ),
        ] {
            assert_eq!(
                version_in_path(path, words).as_deref(),
                Some(expected),
                "{path}"
            );
        }
        // The version of an app that brings its own Node.js.
        assert_eq!(version_in_path("/opt/figma/125.4.1/node", node), None);
        assert_eq!(version_in_path("/usr/local/bin/node", node), None);
    }

    #[test]
    fn knows_a_runtime_without_its_version() {
        let found = runtime("/no/such/place/bun", None).unwrap();
        assert_eq!((found.name, found.version), ("Bun", None));
        let found = runtime("/usr/bin/python3.14", None).unwrap();
        assert_eq!(found.version.as_deref(), Some("3.14"));
        assert_eq!(runtime("/code/api/target/debug/api", None), None);
    }

    #[test]
    #[cfg(unix)]
    fn reads_the_version_from_the_header() {
        let header = "#ifndef A\n#define NODE_MAJOR_VERSION 22\n#define NODE_MINOR_VERSION 24\n#define NODE_PATCH_VERSION 0\n";
        assert_eq!(header_version(header).as_deref(), Some("22.24.0"));
        assert_eq!(header_version(""), None);
    }

    #[test]
    fn a_parent_cannot_start_after_its_child() {
        let own = std::process::id() as i32;
        let parents = system::parents();
        let mut subject = Subject {
            pid: own,
            started: system::starts(&[own]).get(&own).copied(),
            program: "",
            arguments: &[],
            folder: None,
        };
        assert_eq!(ancestors(&subject, &parents).first(), parents.get(&own));
        subject.started = Some(1);
        assert!(ancestors(&subject, &parents).is_empty());
    }
}
