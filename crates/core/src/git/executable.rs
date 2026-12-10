use std::io::{Read, Seek};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, LazyLock, Mutex, OnceLock};
use std::time::{Duration, Instant};

use super::command::command_for_git;

mod environment;
pub use environment::GitEnvironment;
use environment::{homebrew_candidates, path_candidates};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitInstallation {
    pub path: PathBuf,
    pub version: String,
}

static SELECTION: LazyLock<Mutex<Arc<Selection>>> =
    LazyLock::new(|| Mutex::new(Arc::new(Selection::default())));

#[derive(Default)]
struct Selection {
    configured: Option<PathBuf>,
    environment: GitEnvironment,
    candidates: OnceLock<Result<Vec<PathBuf>, String>>,
    detected: Mutex<Option<PathBuf>>,
}

#[derive(Debug, thiserror::Error)]
pub enum GitExecutableError {
    #[error("Git executable not found. Install Git or choose its path in Settings → Git.")]
    NotFound,
    #[error("{0}")]
    Environment(String),
    #[error("Choose an absolute path to the Git executable.")]
    RelativePath,
    #[error("Git at '{path}' could not run: {reason}")]
    Unusable { path: PathBuf, reason: String },
}

/// Set the app-wide Git executable, or reset discovery when the path is absent.
pub fn set_git_executable(path: Option<PathBuf>) {
    configure_git(GitEnvironment::default(), path);
}

/// Configure the source used to find Git and an optional explicitly selected binary.
pub fn configure_git(environment: GitEnvironment, path: Option<PathBuf>) {
    *SELECTION.lock().unwrap_or_else(|error| error.into_inner()) = Arc::new(Selection {
        configured: path,
        environment,
        ..Selection::default()
    });
}

fn selection() -> Arc<Selection> {
    Arc::clone(&SELECTION.lock().unwrap_or_else(|error| error.into_inner()))
}

pub(super) fn git_executable() -> Result<PathBuf, GitExecutableError> {
    selection().resolve()
}

impl Selection {
    fn candidates(&self) -> Result<&[PathBuf], GitExecutableError> {
        self.candidates
            .get_or_init(|| {
                self.environment
                    .candidates()
                    .map_err(|error| error.to_string())
            })
            .as_deref()
            .map_err(|error| GitExecutableError::Environment(error.clone()))
    }

    fn resolve(&self) -> Result<PathBuf, GitExecutableError> {
        let mut detected = self
            .detected
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        if let Some(path) = detected.as_ref().filter(|path| path.is_file()) {
            return Ok(path.clone());
        }
        *detected = None;
        let path = if let Some(path) = &self.configured {
            validate_git_executable(path)?;
            path.clone()
        } else {
            find_git(self.candidates()?.to_vec())?
        };
        *detected = Some(path.clone());
        Ok(path)
    }
}

fn git_candidates(path: Option<&std::ffi::OsStr>) -> Vec<PathBuf> {
    let mut candidates = Vec::new();

    #[cfg(windows)]
    if let Ok(app) = std::env::current_exe() {
        if let Some(directory) = app.parent() {
            candidates.push(directory.join("git.exe"));
        }
    }

    candidates.extend(path_candidates(path).filter(|candidate| {
        // The macOS system launcher may require Xcode tools.
        !cfg!(target_os = "macos") || candidate != Path::new("/usr/bin/git")
    }));

    if cfg!(target_os = "macos") {
        candidates.extend(homebrew_candidates());
        candidates.push(PathBuf::from("/usr/bin/git"));
    }

    candidates
}

fn find_git(candidates: Vec<PathBuf>) -> Result<PathBuf, GitExecutableError> {
    let mut first_error = None;
    for candidate in probe_candidates(candidates) {
        match candidate {
            Ok(installation) => return Ok(installation.path),
            Err(error) => {
                first_error.get_or_insert(error);
            }
        }
    }
    Err(first_error.unwrap_or(GitExecutableError::NotFound))
}

#[derive(Default)]
pub struct GitInstallations {
    pub active: Option<PathBuf>,
    pub installations: Vec<GitInstallation>,
    pub error: Option<String>,
}

/// List working Git installations and the executable used by workspace operations.
pub fn discover_git_installations() -> GitInstallations {
    let selection = selection();
    let candidates = selection.candidates();
    let active = selection.resolve();
    let mut installations: Vec<_> = probe_candidates(
        candidates
            .as_ref()
            .map_or_else(|_| Vec::new(), |paths| paths.to_vec()),
    )
    .filter_map(Result::ok)
    .collect();
    if let Ok(path) = &active {
        if !installations.iter().any(|git| &git.path == path) {
            if let Ok(installation) = inspect_git(path) {
                installations.push(installation);
            }
        }
    }
    let error = candidates
        .err()
        .as_ref()
        .or_else(|| active.as_ref().err())
        .map(ToString::to_string);
    GitInstallations {
        active: active.ok(),
        installations,
        error,
    }
}

fn probe_candidates(
    candidates: Vec<PathBuf>,
) -> impl Iterator<Item = Result<GitInstallation, GitExecutableError>> {
    let mut seen = std::collections::HashSet::new();
    candidates.into_iter().filter_map(move |candidate| {
        if !candidate.is_file() {
            return None;
        }
        let identity = candidate
            .canonicalize()
            .unwrap_or_else(|_| candidate.clone());
        if seen.contains(&identity) {
            return None;
        }
        let installation = inspect_git(&candidate);
        if installation.is_ok() {
            seen.insert(identity);
        }
        Some(installation)
    })
}

/// Check that an absolute path runs Git. Call from a background thread.
pub fn validate_git_executable(path: &Path) -> Result<(), GitExecutableError> {
    inspect_git(path).map(|_| ())
}

fn inspect_git(path: &Path) -> Result<GitInstallation, GitExecutableError> {
    if !path.is_absolute() {
        return Err(GitExecutableError::RelativePath);
    }
    let version = probe_version(path).map_err(|reason| GitExecutableError::Unusable {
        path: path.to_path_buf(),
        reason: reason.to_string(),
    })?;
    Ok(GitInstallation {
        path: path.to_path_buf(),
        version,
    })
}

fn probe_version(path: &Path) -> anyhow::Result<String> {
    let mut command = command_for_git(path);
    command.arg("--version").env("LC_ALL", "C");
    let bytes = capture_output(command, Duration::from_secs(2), 1024)?;
    let text = std::str::from_utf8(&bytes)?;
    let version = text
        .lines()
        .next()
        .and_then(|line| line.strip_prefix("git version "))
        .filter(|version| !version.trim().is_empty())
        .ok_or_else(|| anyhow::anyhow!("unexpected output from git --version"))?;
    Ok(version.trim().to_owned())
}

fn capture_output(mut command: Command, timeout: Duration, limit: u64) -> anyhow::Result<Vec<u8>> {
    let mut output = tempfile::tempfile()?;
    let mut child = command
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(output.try_clone()?)
        .spawn()?;
    let status = wait_for_child(&mut child, timeout).inspect_err(|_| {
        let _ = child.kill();
        let _ = child.wait();
    })?;
    anyhow::ensure!(status.success(), "exited with {status}");
    output.rewind()?;
    let mut bytes = Vec::new();
    output.take(limit).read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn wait_for_child(
    child: &mut Child,
    timeout: Duration,
) -> anyhow::Result<std::process::ExitStatus> {
    let deadline = Instant::now() + timeout;
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(status);
        }
        anyhow::ensure!(Instant::now() < deadline, "timed out after {timeout:?}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[cfg(all(test, unix))]
mod tests;
