//! Opens a folder in a program that is installed. No shell takes part, so
//! nothing in the name of a folder can run.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Serialize;

use super::{Refusal, detach};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Terminal,
    Editor,
}

#[derive(Debug, Serialize)]
pub struct Offered {
    id: &'static str,
    name: &'static str,
    kind: Kind,
}

struct App {
    id: &'static str,
    name: &'static str,
    kind: Kind,
    /// What to look for: an app on a Mac, a command on Linux and a file on
    /// Windows.
    files: &'static [&'static str],
    /// What a terminal on Linux wants before the folder.
    #[cfg(target_os = "linux")]
    before: &'static [&'static str],
}

const fn editor(id: &'static str, name: &'static str, files: &'static [&'static str]) -> App {
    App {
        id,
        name,
        kind: Kind::Editor,
        files,
        #[cfg(target_os = "linux")]
        before: &[],
    }
}

/// The apps that are installed.
pub fn apps() -> Vec<Offered> {
    APPS.iter()
        .filter(|app| installed(app).is_some())
        .map(|app| Offered {
            id: app.id,
            name: app.name,
            kind: app.kind,
        })
        .collect()
}

pub fn open(with: &str, folder: &Path) -> Result<(), Refusal> {
    let mut command = if with == "files" {
        files().ok_or("This system has no program for folders.")?;
        show(folder)
    } else {
        let app = APPS.iter().find(|app| app.id == with);
        let (app, program) = app
            .and_then(|app| Some((app, installed(app)?)))
            .ok_or("This app is not installed any more.")?;
        start(app, &program, folder)
    };
    let mut child = command.spawn().map_err(|_| "It did not start.")?;
    // Unix keeps a process that ended until someone asks how it went.
    std::thread::spawn(move || child.wait());
    Ok(())
}

#[cfg(target_os = "macos")]
mod here {
    use super::*;

    pub fn files() -> Option<&'static str> {
        Some("Finder")
    }

    const fn terminal(id: &'static str, name: &'static str, files: &'static [&'static str]) -> App {
        App {
            id,
            name,
            kind: Kind::Terminal,
            files,
        }
    }

    /// Only terminals that open a folder they are given.
    pub const APPS: &[App] = &[
        terminal("terminal", "Terminal", &["Terminal"]),
        terminal("iterm", "iTerm", &["iTerm"]),
        terminal("ghostty", "Ghostty", &["Ghostty"]),
        terminal("warp", "Warp", &["Warp"]),
        editor("vscode", "VS Code", &["Visual Studio Code"]),
        editor("vscodium", "VSCodium", &["VSCodium"]),
        editor("cursor", "Cursor", &["Cursor"]),
        editor("windsurf", "Windsurf", &["Windsurf"]),
        editor("zed", "Zed", &["Zed"]),
        editor("sublime", "Sublime Text", &["Sublime Text"]),
        editor("webstorm", "WebStorm", &["WebStorm"]),
        editor(
            "idea",
            "IntelliJ IDEA",
            &[
                "IntelliJ IDEA",
                "IntelliJ IDEA CE",
                "IntelliJ IDEA Ultimate",
            ],
        ),
        editor(
            "pycharm",
            "PyCharm",
            &["PyCharm", "PyCharm CE", "PyCharm Professional Edition"],
        ),
        editor("nova", "Nova", &["Nova"]),
    ];

    pub fn installed(app: &App) -> Option<PathBuf> {
        let own = std::env::home_dir().map(|home| home.join("Applications"));
        let places = [
            "/Applications",
            "/System/Applications/Utilities",
            "/Applications/Utilities",
        ];
        places
            .iter()
            .map(PathBuf::from)
            .chain(own)
            .flat_map(|place| {
                app.files
                    .iter()
                    .map(move |file| place.join(format!("{file}.app")))
            })
            .find(|path| path.is_dir())
    }

    pub fn show(folder: &Path) -> Command {
        let mut command = Command::new("/usr/bin/open");
        // An app is a folder too, and `open` would start it.
        if folder.extension().is_some() {
            command.arg("-R");
        }
        detach(command.arg(folder));
        command
    }

    pub fn start(_: &App, program: &Path, folder: &Path) -> Command {
        let mut command = Command::new("/usr/bin/open");
        detach(command.arg("-a").arg(program).arg(folder));
        command
    }
}

#[cfg(target_os = "linux")]
mod here {
    use super::*;
    use crate::actions::find;

    /// Without a screen there is nothing to open.
    fn has_screen() -> bool {
        ["DISPLAY", "WAYLAND_DISPLAY"]
            .iter()
            .any(|name| std::env::var_os(name).is_some_and(|value| !value.is_empty()))
    }

    /// Each desktop has its own, so the button says what it opens.
    pub fn files() -> Option<&'static str> {
        (has_screen() && find("xdg-open", &[]).is_some()).then_some("Files")
    }

    const fn terminal(
        id: &'static str,
        name: &'static str,
        files: &'static [&'static str],
        before: &'static [&'static str],
    ) -> App {
        App {
            id,
            name,
            kind: Kind::Terminal,
            files,
            before,
        }
    }

    pub const APPS: &[App] = &[
        terminal(
            "ptyxis",
            "Terminal",
            &["ptyxis"],
            &["--new-window", "--working-directory"],
        ),
        terminal(
            "gnome",
            "GNOME Terminal",
            &["gnome-terminal"],
            &["--working-directory"],
        ),
        terminal("konsole", "Konsole", &["konsole"], &["--workdir"]),
        terminal(
            "xfce",
            "Xfce Terminal",
            &["xfce4-terminal"],
            &["--working-directory"],
        ),
        terminal("kitty", "kitty", &["kitty"], &["--directory"]),
        terminal(
            "alacritty",
            "Alacritty",
            &["alacritty"],
            &["--working-directory"],
        ),
        terminal("wezterm", "WezTerm", &["wezterm"], &["start", "--cwd"]),
        editor("vscode", "VS Code", &["code"]),
        editor("vscodium", "VSCodium", &["codium"]),
        editor("cursor", "Cursor", &["cursor"]),
        editor("windsurf", "Windsurf", &["windsurf"]),
        editor("zed", "Zed", &["zed", "zeditor"]),
        editor("sublime", "Sublime Text", &["subl"]),
        editor("webstorm", "WebStorm", &["webstorm"]),
        editor("idea", "IntelliJ IDEA", &["idea"]),
        editor("pycharm", "PyCharm", &["pycharm"]),
    ];

    pub fn installed(app: &App) -> Option<PathBuf> {
        has_screen()
            .then(|| app.files.iter().find_map(|file| find(file, &[])))
            .flatten()
    }

    pub fn show(folder: &Path) -> Command {
        let mut command = Command::new("xdg-open");
        detach(command.arg(folder));
        command
    }

    pub fn start(app: &App, program: &Path, folder: &Path) -> Command {
        let mut command = Command::new(program);
        detach(command.args(app.before).arg(folder).current_dir(folder));
        command
    }
}

#[cfg(windows)]
mod here {
    use super::*;
    use std::os::windows::process::CommandExt;

    /// A console program gets a window of its own.
    const CREATE_NEW_CONSOLE: u32 = 0x10;

    pub fn files() -> Option<&'static str> {
        Some("File Explorer")
    }

    const fn terminal(id: &'static str, name: &'static str, files: &'static [&'static str]) -> App {
        App {
            id,
            name,
            kind: Kind::Terminal,
            files,
        }
    }

    /// Each path starts with the variable that holds its folder. Commands that
    /// end in `.cmd` are left out, because those run in a shell.
    pub const APPS: &[App] = &[
        terminal(
            WINDOWS_TERMINAL,
            "Windows Terminal",
            &[r"LOCALAPPDATA\Microsoft\WindowsApps\wt.exe"],
        ),
        terminal(
            "powershell",
            "PowerShell",
            &[r"SystemRoot\System32\WindowsPowerShell\v1.0\powershell.exe"],
        ),
        editor(
            "vscode",
            "VS Code",
            &[
                r"LOCALAPPDATA\Programs\Microsoft VS Code\Code.exe",
                r"ProgramFiles\Microsoft VS Code\Code.exe",
            ],
        ),
        editor(
            "vscodium",
            "VSCodium",
            &[
                r"LOCALAPPDATA\Programs\VSCodium\VSCodium.exe",
                r"ProgramFiles\VSCodium\VSCodium.exe",
            ],
        ),
        editor(
            "cursor",
            "Cursor",
            &[
                r"LOCALAPPDATA\Programs\cursor\Cursor.exe",
                r"ProgramFiles\cursor\Cursor.exe",
            ],
        ),
        editor(
            "windsurf",
            "Windsurf",
            &[
                r"LOCALAPPDATA\Programs\Windsurf\Windsurf.exe",
                r"ProgramFiles\Windsurf\Windsurf.exe",
            ],
        ),
        editor("zed", "Zed", &[r"LOCALAPPDATA\Programs\Zed\Zed.exe"]),
        editor(
            "sublime",
            "Sublime Text",
            &[r"ProgramFiles\Sublime Text\sublime_text.exe"],
        ),
    ];

    const WINDOWS_TERMINAL: &str = "wt";

    pub fn installed(app: &App) -> Option<PathBuf> {
        app.files.iter().find_map(|file| {
            let (place, rest) = file.split_once('\\')?;
            let path = PathBuf::from(std::env::var_os(place)?).join(rest);
            // Windows Terminal is a link that only the system can follow.
            path.symlink_metadata().is_ok().then_some(path)
        })
    }

    pub fn show(folder: &Path) -> Command {
        let system = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
        let mut command = Command::new(PathBuf::from(system).join("explorer.exe"));
        // Explorer splits what it gets at commas, unless quotes hold it
        // together. A path on Windows has no quotes in it.
        detach(command.raw_arg(format!("\"{}\"", folder.display())));
        command
    }

    pub fn start(app: &App, program: &Path, folder: &Path) -> Command {
        let mut command = Command::new(program);
        match app.kind {
            // Both start in the folder that they are started from. The path is
            // not an argument, because Windows Terminal reads commands in it.
            Kind::Terminal => {
                if app.id == WINDOWS_TERMINAL {
                    command.args(["-d", "."]);
                }
                command
                    .current_dir(folder)
                    .creation_flags(CREATE_NEW_CONSOLE);
            }
            Kind::Editor => {
                detach(command.arg(folder));
            }
        }
        command
    }
}

pub use here::files;
use here::{APPS, installed, show, start};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gives_each_app_its_own_id() {
        for (index, app) in APPS.iter().enumerate() {
            assert_ne!(app.id, "files");
            assert!(APPS[..index].iter().all(|other| other.id != app.id));
        }
    }

    #[test]
    fn refuses_a_program_it_does_not_know() {
        let here = std::env::current_dir().unwrap();
        for with in ["", "sh", "/bin/sh", "../vscode"] {
            assert!(open(with, &here).is_err(), "{with}");
        }
    }

    #[test]
    #[cfg(not(windows))]
    fn passes_a_folder_as_one_word() {
        let folder = Path::new("/tmp/a b; $(touch c) & d");
        for app in APPS {
            let command = start(app, Path::new("/bin/app"), folder);
            assert_eq!(command.get_args().last().unwrap(), folder);
        }
        assert_eq!(show(folder).get_args().last().unwrap(), folder);
    }

    #[test]
    #[cfg(windows)]
    fn keeps_a_folder_away_from_the_terminal_command() {
        let folder = Path::new(r"C:\a;calc.exe");
        for app in APPS.iter().filter(|app| app.kind == Kind::Terminal) {
            let command = start(app, Path::new(r"C:\app.exe"), folder);
            assert_eq!(command.get_current_dir(), Some(folder));
            assert!(
                command
                    .get_args()
                    .all(|word| !word.to_string_lossy().contains("calc"))
            );
        }
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn does_not_start_an_app_that_is_the_folder() {
        let command = show(Path::new("/Applications/Safari.app"));
        assert_eq!(command.get_args().next().unwrap(), "-R");
    }
}
