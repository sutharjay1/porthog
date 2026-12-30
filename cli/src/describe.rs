//! Turns a program path, a command line and a folder into words people know.

use std::path::Path;

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Group {
    /// Something you started to work on, such as a dev server or a database.
    Dev,
    /// Part of the system or an installed app.
    App,
}

/// A word in the command line, and the tool it gives away. The first match
/// wins, so tools that run on top of another one come first.
const TOOLS: &[(&str, &str)] = &[
    ("next", "Next.js"),
    ("next-server", "Next.js"),
    ("nuxt", "Nuxt"),
    ("nuxi", "Nuxt"),
    ("astro", "Astro"),
    ("remix", "Remix"),
    ("react-router", "React Router"),
    ("svelte-kit", "SvelteKit"),
    ("storybook", "Storybook"),
    ("expo", "Expo"),
    ("metro", "Metro"),
    ("ng", "Angular"),
    ("wrangler", "Wrangler"),
    ("workerd", "workerd"),
    ("vite", "Vite"),
    ("webpack", "webpack"),
    ("webpack-dev-server", "webpack"),
    ("parcel", "Parcel"),
    ("http.server", "Python http.server"),
    ("uvicorn", "Uvicorn"),
    ("gunicorn", "Gunicorn"),
    ("flask", "Flask"),
    ("manage.py", "Django"),
    ("jupyter-lab", "Jupyter"),
    ("jupyter-notebook", "Jupyter"),
    ("rails", "Rails"),
    ("puma", "Puma"),
    ("postgres", "PostgreSQL"),
    ("mysqld", "MySQL"),
    ("mongod", "MongoDB"),
    ("redis-server", "Redis"),
    ("mariadbd", "MariaDB"),
    ("nginx", "nginx"),
    ("ollama", "Ollama"),
    ("porthog", "Porthog"),
];

pub fn name(program: &str, arguments: &[String]) -> String {
    if cfg!(target_os = "macos")
        && group(program) == Group::App
        && let Some(app) = app_name(program)
    {
        return app;
    }
    // Later arguments are values such as paths, and a folder called `next`
    // says nothing about the tool.
    for argument in arguments.iter().take(5) {
        for part in words(argument) {
            if let Some((_, tool)) = TOOLS.iter().find(|(word, _)| *word == part) {
                return (*tool).to_string();
            }
        }
    }
    match file_name(program) {
        "" => "Unknown".into(),
        "node" => "Node.js".into(),
        "bun" => "Bun".into(),
        "deno" => "Deno".into(),
        file if file.to_lowercase().starts_with("python") => "Python".into(),
        file => file.into(),
    }
}

/// The parts of an argument that can name a tool: its file name, and the
/// package it was started from.
fn words(argument: &str) -> impl Iterator<Item = &str> {
    // `next-server (v16.5.3)` is a title, so only its first word counts.
    let first = argument.split(' ').next().unwrap_or_default();
    let package = first.rsplit_once("node_modules/").map(|(_, rest)| {
        let rest = rest.trim_start_matches(".bin/");
        rest.split('/').next().unwrap_or_default()
    });
    let file = file_name(first);
    let stem = file
        .strip_suffix(".js")
        .or_else(|| file.strip_suffix(".mjs"))
        .unwrap_or(file);
    package.into_iter().chain([stem])
}

#[cfg(target_os = "linux")]
pub fn group(program: &str) -> Group {
    // Distributions put databases and web servers among the system's own
    // programs, and runtimes sometimes sit in /opt.
    let file = file_name(program);
    if name(program, &[]) != file || TOOLS.iter().any(|(word, _)| *word == file) {
        return Group::Dev;
    }
    let system = [
        "/usr/sbin/",
        "/sbin/",
        "/usr/lib/systemd/",
        "/lib/systemd/",
        "/usr/libexec/",
    ];
    let installed = [
        "/opt/",
        "/snap/",
        "/usr/share/",
        "/app/",
        "/var/lib/flatpak/",
    ];
    if system
        .iter()
        .chain(&installed)
        .any(|start| program.starts_with(start))
    {
        Group::App
    } else {
        Group::Dev
    }
}

#[cfg(target_os = "macos")]
pub fn group(program: &str) -> Group {
    // Python from Homebrew and python.org is packed as an app.
    if program.contains("/Python.framework/") {
        return Group::Dev;
    }
    let system = ["/System/", "/usr/libexec/", "/usr/sbin/", "/Library/"];
    let installed = [".app/Contents/", "/Library/Application Support/"];
    if system.iter().any(|start| program.starts_with(start))
        || installed.iter().any(|part| program.contains(part))
    {
        Group::App
    } else {
        Group::Dev
    }
}

/// `Wispr Flow` for `/Applications/Wispr Flow.app/Contents/MacOS/helper`.
fn app_name(program: &str) -> Option<String> {
    let (bundle, _) = program.split_once(".app/")?;
    Some(file_name(bundle).to_string())
}

fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// Files that mark the top folder of a project.
const PROJECT_FILES: &[&str] = &[
    "package.json",
    ".git",
    "Cargo.toml",
    "go.mod",
    "pyproject.toml",
    "Gemfile",
    "composer.json",
    "deno.json",
];

/// The name of the closest project folder at or above `folder`. A folder
/// outside any project gives its own name.
pub fn project(folder: &str, home: &str) -> Option<String> {
    // Installed apps run in folders of their own under Library.
    if folder == "/" || folder == home || folder.starts_with(&format!("{home}/Library/")) {
        return None;
    }
    Path::new(folder)
        .ancestors()
        .take_while(|path| *path != Path::new(home) && *path != Path::new("/"))
        .find(|path| PROJECT_FILES.iter().any(|file| path.join(file).exists()))
        .unwrap_or(Path::new(folder))
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(program: &str, arguments: &[&str]) -> String {
        let arguments: Vec<_> = arguments.iter().map(|word| word.to_string()).collect();
        name(program, &arguments)
    }

    #[test]
    fn names_tools_that_run_on_a_runtime() {
        let node = "/opt/homebrew/bin/node";
        assert_eq!(named(node, &["next-server (v16.5.3)"]), "Next.js");
        assert_eq!(named(node, &["node", "/a/node_modules/.bin/vite"]), "Vite");
        assert_eq!(
            named(
                node,
                &[
                    "node",
                    "--no-warnings",
                    "/a/node_modules/wrangler/wrangler-dist/cli.js",
                    "pages"
                ]
            ),
            "Wrangler"
        );
        assert_eq!(
            named("/usr/bin/python3", &["python3", "-m", "http.server"]),
            "Python http.server"
        );
    }

    #[test]
    fn falls_back_to_the_runtime_or_the_file() {
        assert_eq!(named("/bin/node", &["node", "server.js"]), "Node.js");
        assert_eq!(named("/a/target/debug/api", &["api"]), "api");
        assert_eq!(named("", &[]), "Unknown");
    }

    #[test]
    fn a_project_path_does_not_name_the_tool() {
        assert_eq!(
            named("/bin/node", &["node", "/code/next/index.js"]),
            "Node.js"
        );
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn tells_apps_from_dev_servers() {
        for app in [
            "/usr/sbin/cupsd",
            "/usr/lib/systemd/systemd-resolved",
            "/opt/google/chrome/chrome",
            "/usr/share/code/code",
            "/snap/spotify/80/usr/share/spotify/spotify",
        ] {
            assert_eq!(group(app), Group::App, "{app}");
        }
        for dev in [
            "/usr/bin/node",
            "/opt/node/bin/node",
            "/opt/venv/bin/python3.14",
            "/usr/lib/postgresql/18/bin/postgres",
            "/usr/sbin/mysqld",
            "/usr/sbin/nginx",
            "/home/a/api/target/debug/api",
        ] {
            assert_eq!(group(dev), Group::Dev, "{dev}");
        }
        assert_eq!(named("/usr/sbin/cupsd", &["cupsd"]), "cupsd");
        assert_eq!(named("/usr/sbin/mysqld", &["mysqld"]), "MySQL");
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn tells_apps_from_dev_servers() {
        let flow = "/Applications/Wispr Flow.app/Contents/MacOS/Wispr Flow";
        assert_eq!(group(flow), Group::App);
        assert_eq!(named(flow, &[flow]), "Wispr Flow");
        assert_eq!(group("/usr/libexec/rapportd"), Group::App);
        assert_eq!(
            group("/Users/a/.nvm/versions/node/v22/bin/node"),
            Group::Dev
        );
        assert_eq!(
            group(
                "/opt/homebrew/Cellar/python@3.14/3.14.5/Frameworks/Python.framework/Versions/3.14/Resources/Python.app/Contents/MacOS/Python"
            ),
            Group::Dev
        );
    }

    #[test]
    fn finds_the_project_above_a_folder() {
        let here = env!("CARGO_MANIFEST_DIR");
        let inside = format!("{here}/src");
        assert_eq!(project(&inside, "/Users/a").as_deref(), Some("cli"));
        assert_eq!(project("/", "/Users/a"), None);
        assert_eq!(project("/Users/a", "/Users/a"), None);
        assert_eq!(
            project("/Users/a/Library/Containers/b/Data", "/Users/a"),
            None
        );
        assert_eq!(
            project("/Users/a/no-such-folder", "/Users/a").as_deref(),
            Some("no-such-folder")
        );
    }
}
