use crate::services::workspace_io::{self, PreparedWorkspace, WorkspaceOpenMode};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

pub(crate) enum Launch {
    Restore,
    Open(PreparedWorkspace),
    Cancel,
}

pub(crate) fn startup() -> anyhow::Result<Launch> {
    resolve(std::env::args_os().skip(1), |path| {
        rfd::MessageDialog::new()
            .set_title("Create a Zest workspace here?")
            .set_description(format!(
                "Zest will create workspace.yaml, collections, environments and local settings in this folder:\n\n{}",
                path.display()
            ))
            .set_buttons(rfd::MessageButtons::OkCancel)
            .show() == rfd::MessageDialogResult::Ok
    })
}

fn resolve(
    mut args: impl Iterator<Item = OsString>,
    confirm: impl FnOnce(&Path) -> bool,
) -> anyhow::Result<Launch> {
    let Some(arg) = args.next() else {
        return Ok(Launch::Restore);
    };
    anyhow::ensure!(
        !arg.is_empty() && args.next().is_none(),
        "Usage: zest [folder]"
    );
    let (path, existing) = workspace_io::inspect_folder(&PathBuf::from(arg))?;
    let mode = if existing {
        WorkspaceOpenMode::Dropped
    } else if confirm(&path) {
        WorkspaceOpenMode::ConfirmedDrop
    } else {
        return Ok(Launch::Cancel);
    };
    workspace_io::prepare_workspace(path, mode).map(Launch::Open)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restores_only_without_arguments() {
        assert!(matches!(
            resolve(std::iter::empty(), |_| false),
            Ok(Launch::Restore)
        ));
        assert!(resolve(["a".into(), "b".into()].into_iter(), |_| false).is_err());
        assert!(resolve(["".into()].into_iter(), |_| false).is_err());
    }

    #[test]
    fn resolves_relative_paths_and_asks_only_for_new_workspaces() {
        let dir = tempfile::Builder::new()
            .prefix("Thư mục ")
            .tempdir_in(".")
            .unwrap();
        let path = dir.path().canonicalize().unwrap();
        let relative = Path::new(".")
            .join(dir.path().file_name().unwrap())
            .join(".");
        let args = || std::iter::once(relative.clone().into_os_string());
        assert!(matches!(
            resolve(args(), |folder| {
                assert_eq!(folder, path);
                false
            }),
            Ok(Launch::Cancel)
        ));
        assert_eq!(path.read_dir().unwrap().count(), 0);
        assert!(
            matches!(resolve(args(), |_| true), Ok(Launch::Open((opened, _))) if opened == path)
        );
        assert!(path.join("workspace.yaml").is_file());
        assert!(
            matches!(resolve(args(), |_| panic!("already initialized")), Ok(Launch::Open((opened, _))) if opened == path)
        );
    }

    #[test]
    fn rejects_missing_folders_files_and_invalid_metadata() {
        let dir = tempfile::tempdir().unwrap();
        let launch = |path: &Path| {
            resolve(std::iter::once(path.as_os_str().to_owned()), |_| {
                panic!("invalid path")
            })
        };
        let missing = dir.path().join("missing");
        assert!(launch(&missing).is_err());
        assert!(!missing.exists());
        let file = dir.path().join("workspace.yaml");
        std::fs::write(&file, "invalid: [").unwrap();
        assert!(launch(&file).is_err());
        assert!(launch(dir.path()).is_err());
    }
}
