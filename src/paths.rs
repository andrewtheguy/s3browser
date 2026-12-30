use std::path::{Path, PathBuf};

use anyhow::Context;

/// Where the operator's files (config.toml and the secrets) and the server's
/// own (the databases and locks) live: both in `~/.s3browser`, except in the
/// container image, which keeps them apart (see [`AppPaths::installed_for_exe`]).
#[derive(Clone, Debug)]
pub struct AppPaths {
    config_dir: PathBuf,
    state_dir: PathBuf,
}

impl AppPaths {
    /// One directory for everything.
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        let dir = dir.into();
        Self {
            config_dir: dir.clone(),
            state_dir: dir,
        }
    }

    /// The paths for the executable that is actually running.
    pub fn locate() -> anyhow::Result<Self> {
        // Through any link to it: the container's `/opt/s3browser/current` is one.
        let exe = std::env::current_exe().and_then(|exe| exe.canonicalize());
        if let Some(paths) = exe.ok().and_then(|exe| Self::installed_for_exe(&exe)) {
            return Ok(paths);
        }
        let home = dirs::home_dir().context("could not determine the home directory")?;
        Ok(Self::new(home.join(".s3browser")))
    }

    /// The container image (packaging/Dockerfile) puts the binary at
    /// `<prefix>/versions/<version>/bin/s3browser`, while configuration and
    /// state live outside the version, in `<prefix>/etc` and `<prefix>/var`.
    fn installed_for_exe(exe: &Path) -> Option<Self> {
        let bin_dir = exe.parent()?;
        let versions_dir = bin_dir.parent()?.parent()?;
        if bin_dir.file_name()? != "bin" || versions_dir.file_name()? != "versions" {
            return None;
        }
        let prefix = versions_dir.parent()?;
        Some(Self {
            config_dir: prefix.join("etc"),
            state_dir: prefix.join("var"),
        })
    }

    pub fn db(&self) -> PathBuf {
        self.state_dir.join("s3browser.db")
    }

    pub fn index_db(&self) -> PathBuf {
        self.state_dir.join("s3browser-index.db")
    }

    pub fn encryption_key(&self) -> PathBuf {
        self.config_dir.join("encryption.key")
    }

    pub fn login_password(&self) -> PathBuf {
        self.config_dir.join("login.password")
    }

    pub fn config(&self) -> PathBuf {
        self.config_dir.join("config.toml")
    }

    pub fn server_lock(&self) -> PathBuf {
        self.state_dir.join("s3browser.lock")
    }

    pub fn index_lock(&self) -> PathBuf {
        self.state_dir.join("s3browser-index.lock")
    }

    /// Create the state directory owner-only (0700) if it is missing.
    pub fn ensure_state_dir(&self) -> anyhow::Result<()> {
        create_private_dir(&self.state_dir)
            .with_context(|| format!("failed to create {}", self.state_dir.display()))
    }
}

#[cfg(unix)]
fn create_private_dir(dir: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)
}

#[cfg(not(unix))]
fn create_private_dir(dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_container_layout_keeps_config_and_state_outside_the_version() {
        let paths =
            AppPaths::installed_for_exe(Path::new("/opt/s3browser/versions/0.1.14/bin/s3browser"))
                .unwrap();
        let etc = Path::new("/opt/s3browser/etc");
        assert_eq!(paths.config(), etc.join("config.toml"));
        assert_eq!(paths.encryption_key(), etc.join("encryption.key"));
        assert_eq!(paths.login_password(), etc.join("login.password"));
        let var = Path::new("/opt/s3browser/var");
        assert_eq!(paths.db(), var.join("s3browser.db"));
        assert_eq!(paths.index_db(), var.join("s3browser-index.db"));
        assert_eq!(paths.server_lock(), var.join("s3browser.lock"));
        assert_eq!(paths.index_lock(), var.join("s3browser-index.lock"));
    }

    #[test]
    fn other_binaries_have_no_installed_layout() {
        for exe in [
            "/home/me/.local/bin/s3browser",
            "/usr/local/bin/s3browser",
            "/checkout/target/debug/s3browser",
        ] {
            assert!(
                AppPaths::installed_for_exe(Path::new(exe)).is_none(),
                "{exe}"
            );
        }
    }
}
