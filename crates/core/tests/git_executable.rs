#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use zest_core::git::{
    clone_workspace, git_status, set_git_executable, CloneCancellation, CloneWorkspaceError,
    GitExecutableError,
};

#[test]
fn workspace_status_and_clone_share_the_configured_executable() {
    let dir = tempfile::tempdir().unwrap();
    let executable = dir.path().join("custom Git");
    fs::write(
        &executable,
        "#!/bin/sh\n\
         case \"$1\" in\n\
             --version) echo 'git version 2.51.0' ;;\n\
             status) echo '## custom-branch' ;;\n\
             clone) echo 'Authentication failed' >&2; exit 1 ;;\n\
             *) exit 1 ;;\n\
         esac\n",
    )
    .unwrap();
    fs::set_permissions(&executable, fs::Permissions::from_mode(0o755)).unwrap();
    set_git_executable(Some(executable.clone()));

    let workspace = dir.path().join("existing");
    fs::create_dir_all(workspace.join(".git")).unwrap();
    assert_eq!(git_status(&workspace).unwrap().branch, "custom-branch");

    let clone = || {
        clone_workspace(
            "https://example.invalid/team/workspace.git",
            dir.path(),
            &CloneCancellation::default(),
        )
    };
    assert!(matches!(clone(), Err(CloneWorkspaceError::Authentication)));

    fs::remove_file(&executable).unwrap();
    assert!(matches!(
        clone(),
        Err(CloneWorkspaceError::GitUnavailable(GitExecutableError::Unusable { path, .. }))
        if path == executable
    ));
    set_git_executable(None);
}
