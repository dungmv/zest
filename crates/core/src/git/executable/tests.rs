use super::*;
use std::os::unix::fs::PermissionsExt;

fn executable(path: &Path, script: &str) -> PathBuf {
    std::fs::write(path, format!("#!/bin/sh\n{script}\n")).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path.to_path_buf()
}

#[test]
fn discovery_skips_a_broken_git_and_a_program_that_is_not_git() {
    let dir = tempfile::tempdir().unwrap();
    let broken = executable(&dir.path().join("broken"), "exit 1");
    let other = executable(&dir.path().join("other"), "echo 'other tool 1.0'");
    let homebrew = executable(
        &dir.path().join("Homebrew Git"),
        "echo 'git version 2.51.0'",
    );

    assert!(matches!(
        find_git(vec![dir.path().join("missing")]),
        Err(GitExecutableError::NotFound)
    ));
    assert!(matches!(
        find_git(vec![broken.clone(), other.clone()]),
        Err(GitExecutableError::Unusable { path, .. }) if path == broken
    ));
    assert_eq!(
        find_git(vec![broken, other, homebrew.clone()]).unwrap(),
        homebrew
    );
}

#[test]
fn configured_path_is_used_and_invalid_configuration_is_reported() {
    let dir = tempfile::tempdir().unwrap();
    let git = executable(&dir.path().join("custom-git"), "echo 'git version 2.51.0'");
    let selection = Selection {
        configured: Some(git.clone()),
        ..Selection::default()
    };
    assert_eq!(selection.resolve().unwrap(), git);

    let invalid = Selection {
        configured: Some(PathBuf::from("relative-git")),
        ..Selection::default()
    };
    assert!(matches!(
        invalid.resolve(),
        Err(GitExecutableError::RelativePath)
    ));
}

#[test]
fn discovery_lists_distinct_working_gits_with_versions_and_keeps_stable_paths() {
    let dir = tempfile::tempdir().unwrap();
    let cellar = executable(&dir.path().join("cellar-git"), "echo 'git version 2.51.0'");
    let homebrew = dir.path().join("homebrew-git");
    let opt_alias = dir.path().join("opt-git");
    std::os::unix::fs::symlink(&cellar, &homebrew).unwrap();
    std::os::unix::fs::symlink(&cellar, &opt_alias).unwrap();
    let apple = executable(
        &dir.path().join("apple-git"),
        "echo 'git version 2.50.1 (Apple Git-155)'",
    );
    let broken = executable(&dir.path().join("broken"), "exit 1");

    let installations: Vec<_> =
        probe_candidates(vec![homebrew.clone(), opt_alias, broken, apple.clone()])
            .filter_map(Result::ok)
            .collect();
    assert_eq!(
        installations,
        [
            GitInstallation {
                path: homebrew,
                version: "2.51.0".into()
            },
            GitInstallation {
                path: apple,
                version: "2.50.1 (Apple Git-155)".into()
            },
        ]
    );
}

#[cfg(target_os = "macos")]
#[test]
fn homebrew_is_discovered_outside_path_before_the_system_launcher() {
    let path = std::ffi::OsStr::new("/example/bin:/usr/bin:/bin");
    let candidates = git_candidates(Some(path));
    let (native, alternate) = if cfg!(target_arch = "aarch64") {
        ("/opt/homebrew", "/usr/local")
    } else {
        ("/usr/local", "/opt/homebrew")
    };
    assert_eq!(
        &candidates[..2],
        [PathBuf::from("/example/bin/git"), PathBuf::from("/bin/git")]
    );
    assert_eq!(
        &candidates[candidates.len() - 5..],
        [
            Path::new(native).join("bin/git"),
            Path::new(native).join("opt/git/bin/git"),
            Path::new(alternate).join("bin/git"),
            Path::new(alternate).join("opt/git/bin/git"),
            PathBuf::from("/usr/bin/git"),
        ]
    );
}
