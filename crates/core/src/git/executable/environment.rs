use std::ffi::OsStr;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GitEnvironment {
    #[default]
    SystemAndHomebrew,
    SystemPath,
    Homebrew,
    Zsh,
}

impl GitEnvironment {
    pub(super) fn candidates(self) -> anyhow::Result<Vec<PathBuf>> {
        let system = || std::env::var_os("PATH");
        Ok(match self {
            Self::SystemAndHomebrew => super::git_candidates(system().as_deref()),
            Self::SystemPath => path_candidates(system().as_deref()).collect(),
            Self::Homebrew => homebrew_candidates().collect(),
            Self::Zsh => path_candidates(Some(&zsh_path()?)).collect(),
        })
    }
}

pub(super) fn path_candidates(path: Option<&OsStr>) -> impl Iterator<Item = PathBuf> + '_ {
    let executable = if cfg!(windows) { "git.exe" } else { "git" };
    path.into_iter()
        .flat_map(std::env::split_paths)
        .filter(|directory| directory.is_absolute())
        .map(move |directory| directory.join(executable))
}

pub(super) fn homebrew_candidates() -> impl Iterator<Item = PathBuf> {
    let (native, alternate) = if cfg!(target_arch = "aarch64") {
        ("/opt/homebrew", "/usr/local")
    } else {
        ("/usr/local", "/opt/homebrew")
    };
    std::env::var_os("HOMEBREW_PREFIX")
        .into_iter()
        .map(PathBuf::from)
        .filter(|prefix| prefix.is_absolute())
        .chain([native, alternate].map(PathBuf::from))
        .flat_map(|prefix| [prefix.join("bin/git"), prefix.join("opt/git/bin/git")])
}

#[cfg(unix)]
fn zsh_path() -> anyhow::Result<std::ffi::OsString> {
    use std::time::Duration;

    let mut shell = std::process::Command::new("/bin/zsh");
    shell.args(["-ilc", "builtin printf '\\000%s\\000' \"$PATH\""]);
    let bytes = super::capture_output(shell, Duration::from_secs(5), 256 * 1024)
        .map_err(|error| anyhow::anyhow!("Could not read PATH from /bin/zsh: {error}"))?;
    parse_zsh_path(&bytes)
}

#[cfg(unix)]
fn parse_zsh_path(output: &[u8]) -> anyhow::Result<std::ffi::OsString> {
    use std::os::unix::ffi::OsStringExt;

    let mut fields = output.rsplit(|&byte| byte == 0);
    let path = fields
        .nth(1)
        .filter(|_| fields.next().is_some())
        .ok_or_else(|| anyhow::anyhow!("/bin/zsh did not return PATH"))?;
    Ok(std::ffi::OsString::from_vec(path.to_vec()))
}

#[cfg(all(test, unix))]
#[test]
fn zsh_path_ignores_startup_output_and_preserves_path_order() {
    let path = parse_zsh_path(b"startup message\n\0/custom bin:.:/usr/bin\0goodbye\n").unwrap();
    assert_eq!(
        path_candidates(Some(&path)).collect::<Vec<_>>(),
        [
            PathBuf::from("/custom bin/git"),
            PathBuf::from("/usr/bin/git"),
        ]
    );
    assert!(parse_zsh_path(b"startup error only").is_err());
}

#[cfg(not(unix))]
fn zsh_path() -> anyhow::Result<std::ffi::OsString> {
    anyhow::bail!("Zsh PATH is unavailable on this platform")
}
