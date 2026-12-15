use anyhow::{ensure, Context, Result};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

const PATH_LINE: &str = r#"case ":${PATH}:" in *":$HOME/.local/bin:"*) ;; *) export PATH="$HOME/.local/bin:$PATH" ;; esac"#;
const FISH_LINE: &str = r#"fish_add_path "$HOME/.local/bin""#;

pub(crate) struct Installation {
    command: PathBuf,
    executable: PathBuf,
    profile: PathBuf,
    line: &'static str,
}

impl Installation {
    #[cfg(target_os = "macos")]
    pub(crate) fn detect() -> Result<Self> {
        let home = dirs::home_dir().context("Could not locate the home directory.")?;
        let executable = std::env::current_exe()?.canonicalize()?;
        ensure!(
            !executable.starts_with("/Volumes")
                && !executable
                    .components()
                    .any(|c| c.as_os_str() == "AppTranslocation"),
            "Move Zest to Applications and reopen it before installing the command."
        );
        let shell = std::env::var_os("SHELL").unwrap_or_else(|| "/bin/zsh".into());
        let mut plan = Self::new(&home, &executable, Path::new(&shell))?;
        if Path::new(&shell).ends_with("zsh") {
            if let Some(dir) = std::env::var_os("ZDOTDIR").filter(|d| Path::new(d).is_absolute()) {
                plan.profile = PathBuf::from(dir).join(".zshrc");
            }
        } else if Path::new(&shell).ends_with("fish") {
            if let Some(dir) =
                std::env::var_os("XDG_CONFIG_HOME").filter(|d| Path::new(d).is_absolute())
            {
                plan.profile = PathBuf::from(dir).join("fish/config.fish");
            }
        }
        Ok(plan)
    }

    fn new(home: &Path, executable: &Path, shell: &Path) -> Result<Self> {
        let (profile, line) = match shell.file_name().and_then(|s| s.to_str()) {
            Some("zsh") => (home.join(".zshrc"), PATH_LINE),
            Some("bash") => {
                // Bash reads only the first available login file.
                let mut profile = home.join(".bash_profile");
                for name in [".bash_profile", ".bash_login", ".profile"] {
                    let file = home.join(name);
                    if file.try_exists()? {
                        profile = file;
                        break;
                    }
                }
                (profile, PATH_LINE)
            }
            Some("fish") => (home.join(".config/fish/config.fish"), FISH_LINE),
            _ => anyhow::bail!("Unsupported shell. See the README for manual installation."),
        };
        Ok(Self {
            command: home.join(".local/bin/zest"),
            executable: executable.into(),
            profile,
            line,
        })
    }

    #[cfg(target_os = "macos")]
    pub(crate) fn description(&self) -> String {
        format!(
            "Link {} to this copy of Zest and add a PATH rule to {}. Existing files at the link location will be preserved.",
            self.command.display(), self.profile.display()
        )
    }

    #[cfg(target_os = "macos")]
    pub(crate) fn install(self) -> Result<()> {
        self.apply(|target, link| std::os::unix::fs::symlink(target, link))
    }

    fn apply(&self, link: impl FnOnce(&Path, &Path) -> std::io::Result<()>) -> Result<()> {
        let existing = match fs::symlink_metadata(&self.command) {
            Ok(meta) => {
                ensure!(
                    meta.is_symlink() && fs::read_link(&self.command)? == self.executable,
                    "{} already exists. Move it before installing Zest.",
                    self.command.display()
                );
                true
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
            Err(e) => return Err(e.into()),
        };
        let content = match fs::read_to_string(&self.profile) {
            Ok(content) => content,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => {
                return Err(e).with_context(|| format!("Cannot read {}", self.profile.display()))
            }
        };
        if !existing {
            fs::create_dir_all(self.command.parent().context("Missing command directory")?)?;
            link(&self.executable, &self.command).context("Could not link ~/.local/bin/zest")?;
        }
        if !content.lines().any(|line| line.trim() == self.line) {
            self.append_path()
                .with_context(|| format!("Cannot update {}", self.profile.display()))?;
        }
        Ok(())
    }

    fn append_path(&self) -> Result<()> {
        fs::create_dir_all(
            self.profile
                .parent()
                .context("Missing shell profile directory")?,
        )?;
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.profile)?;
        file.write_all(format!("\n# Zest command line\n{}\n", self.line).as_bytes())?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_login_profile_and_existing_commands() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let home = temp.path();
        fs::write(home.join(".profile"), "export KEEP=1")?;
        let plan = Installation::new(home, Path::new("Zest App"), Path::new("/bin/bash"))?;
        plan.apply(|_, link| fs::write(link, "other command"))?;
        let profile = fs::read_to_string(home.join(".profile"))?;
        assert!(profile.starts_with("export KEEP=1\n"));
        assert!(profile.contains(PATH_LINE));
        assert!(plan.apply(|_, _| panic!("must not overwrite")).is_err());
        assert_eq!(fs::read_to_string(&plan.command)?, "other command");
        Ok(())
    }

    #[test]
    fn path_setup_is_idempotent() -> Result<()> {
        let temp = tempfile::tempdir()?;
        for shell in ["zsh", "bash", "fish"] {
            let plan = Installation::new(temp.path(), Path::new("zest"), Path::new(shell))?;
            for _ in 0..2 {
                plan.apply(|_, _| Ok(()))?;
            }
            assert_eq!(
                fs::read_to_string(&plan.profile)?
                    .matches(plan.line)
                    .count(),
                1
            );
        }
        Ok(())
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn installs_real_symlink_twice() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let exe = std::env::current_exe()?;
        for _ in 0..2 {
            Installation::new(temp.path(), &exe, Path::new("zsh"))?.install()?;
        }
        assert_eq!(fs::read_link(temp.path().join(".local/bin/zest"))?, exe);
        Ok(())
    }
}
