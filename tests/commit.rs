use std::{fs, path::Path, process::Command};

fn command(repo: &Path, executable: &str) -> Command {
    let mut cmd = Command::new(executable);
    cmd.current_dir(repo)
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap())
        .env("HOME", repo)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "Test")
        .env("GIT_AUTHOR_EMAIL", "test@example.com")
        .env("GIT_COMMITTER_NAME", "Test")
        .env("GIT_COMMITTER_EMAIL", "test@example.com");
    cmd
}

#[test]
fn commit_validates_the_message_and_only_commits_staged_changes() {
    let directory = tempfile::tempdir().unwrap();
    let repo = directory.path();
    let git = |args: &[&str]| {
        let output = command(repo, "git").args(args).output().unwrap();
        assert!(output.status.success(), "{output:?}");
        String::from_utf8(output.stdout).unwrap()
    };
    let commit = |message: &str| {
        command(repo, env!("CARGO_BIN_EXE_bomp"))
            .args(["commit", "-m", message])
            .output()
            .unwrap()
    };

    git(&["init"]);
    let path = repo.join("example");
    fs::write(&path, "staged").unwrap();
    git(&["add", "example"]);
    fs::write(&path, "unstaged").unwrap();

    for invalid in ["", "fix: ", "missing type"] {
        assert!(!commit(invalid).status.success());
        assert_eq!(git(&["diff", "--cached", "--name-only"]).trim(), "example");
        assert!(git(&["rev-list", "--all"]).is_empty());
    }

    let message = "feat(cli): add an example";
    let output = commit(message);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(git(&["log", "-1", "--format=%s"]).trim(), message);
    assert_eq!(git(&["show", "HEAD:example"]), "staged");
    assert_eq!(fs::read_to_string(path).unwrap(), "unstaged");
    assert!(!commit("fix: nothing staged").status.success());
}
