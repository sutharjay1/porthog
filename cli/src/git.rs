//! Reads which branch a folder is on. This only opens a few small files of
//! Git and never runs it, because Git can run programs that a project names.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Checkout {
    /// None on a detached commit.
    pub branch: Option<String>,
    /// The start of its number, when no branch is checked out.
    pub commit: Option<String>,
    /// An extra folder that `git worktree` made.
    pub worktree: bool,
    /// The top folder.
    #[serde(skip)]
    pub folder: PathBuf,
    /// Git's own folder, which all worktrees of a repository share.
    #[serde(skip)]
    pub repository: PathBuf,
}

/// The checkout that `folder` is part of. The search stops below `home`, since
/// a repository there holds someone's settings and not the project.
pub fn checkout(folder: &Path, home: &Path) -> Option<Checkout> {
    let (top, git) = folder
        .ancestors()
        .take_while(|path| *path != home && path.parent().is_some())
        .find_map(|path| Some((path, git_folder(path)?)))?;
    let head = fs::read_to_string(git.join("HEAD")).ok()?;
    let (branch, commit) = parse_head(&head);
    let shared = fs::read_to_string(git.join("commondir")).ok();
    let repository = match &shared {
        Some(path) => git.join(path.trim()),
        None => git,
    };
    Some(Checkout {
        branch,
        commit,
        worktree: shared.is_some(),
        folder: top.to_path_buf(),
        repository: repository.canonicalize().unwrap_or(repository),
    })
}

/// A worktree and a submodule have a file that says where Git's folder is.
fn git_folder(top: &Path) -> Option<PathBuf> {
    let git = top.join(".git");
    if git.is_dir() {
        return git.join("HEAD").is_file().then_some(git);
    }
    let text = fs::read_to_string(git).ok()?;
    let path = text.lines().next()?.strip_prefix("gitdir: ")?;
    // The path can be relative. `join` leaves a full one as it is.
    Some(top.join(path.trim_end()))
}

fn parse_head(head: &str) -> (Option<String>, Option<String>) {
    let head = head.trim();
    if let Some(name) = head.strip_prefix("ref: ") {
        let branch = name.strip_prefix("refs/heads/");
        // Git's newer way to store branches puts this here and the real name
        // in a database.
        let branch = branch.filter(|name| *name != ".invalid");
        return (branch.map(str::to_string), None);
    }
    let is_commit = head.len() >= 40 && head.bytes().all(|byte| byte.is_ascii_hexdigit());
    (None, is_commit.then(|| head[..7].to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const COMMIT: &str = "1f2c04a9d0c1b2a3948576aabbccddeeff001122";

    /// A folder that goes away at the end of the test.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let name = format!("porthog-{name}-{}", std::process::id());
            let path = std::env::temp_dir().join(name);
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn write(&self, file: &str, text: &str) {
            let path = self.0.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }

        fn checkout(&self, folder: &str) -> Option<Checkout> {
            checkout(&self.0.join(folder), &self.0)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn finds_the_branch_above_a_folder() {
        let home = Folder::new("branch");
        home.write("shop/.git/HEAD", "ref: refs/heads/feat/cart\n");
        home.write("shop/apps/web/package.json", "{}");
        let found = home.checkout("shop/apps/web").unwrap();
        assert_eq!(found.branch.as_deref(), Some("feat/cart"));
        assert_eq!((found.commit, found.worktree), (None, false));
        assert_eq!(found.folder, home.0.join("shop"));
    }

    #[test]
    fn worktrees_share_a_repository() {
        let home = Folder::new("worktree");
        home.write("shop/.git/HEAD", "ref: refs/heads/main\n");
        home.write("shop/.git/worktrees/fix/HEAD", "ref: refs/heads/fix\n");
        home.write("shop/.git/worktrees/fix/commondir", "../..\n");
        home.write("shop-fix/.git", "gitdir: ../shop/.git/worktrees/fix\n");
        let main = home.checkout("shop").unwrap();
        let fix = home.checkout("shop-fix").unwrap();
        assert_eq!(fix.branch.as_deref(), Some("fix"));
        assert!(fix.worktree && !main.worktree);
        assert_eq!(fix.repository, main.repository);
        assert_ne!(fix.folder, main.folder);
    }

    #[test]
    fn a_detached_checkout_has_a_commit() {
        assert_eq!(parse_head(COMMIT), (None, Some("1f2c04a".into())));
        assert_eq!(parse_head("ref: refs/heads/.invalid\n"), (None, None));
        assert_eq!(parse_head("something else"), (None, None));
    }

    #[test]
    fn a_folder_outside_git_has_no_branch() {
        let home = Folder::new("outside");
        home.write(".git/HEAD", "ref: refs/heads/settings\n");
        home.write("notes/a.txt", "");
        home.write("broken/.git", "gitdir: /no/such/folder\n");
        home.write("empty/.git/config", "");
        for folder in ["", "notes", "broken", "empty", "missing"] {
            assert_eq!(home.checkout(folder), None, "{folder}");
        }
    }
}
