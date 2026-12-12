//! Where the user's files live: each from its environment variable, else
//! the default.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::policy::ensure_outside_repo;

#[derive(Debug, Default, Clone)]
pub struct Config {
    /// The user's dump of the title (`GODFATHER_GAME_DIR`).
    pub game_dir: Option<PathBuf>,
    /// Root for all derived data (`GODFATHER_CACHE_DIR`). Always outside the
    /// repository.
    pub cache_dir: PathBuf,
    /// What titles write and must keep, persistent local storage
    /// (`GODFATHER_DATA_DIR`). Never inside the cache, which may be deleted at
    /// any time.
    pub data_dir: PathBuf,
}

impl Config {
    /// Loads configuration from the environment.
    pub fn load() -> Result<Self> {
        let env_path = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
        let cache_dir = env_path("GODFATHER_CACHE_DIR").map_or_else(|| default_dir("cache"), Ok)?;
        let data_dir = env_path("GODFATHER_DATA_DIR").map_or_else(|| default_dir("data"), Ok)?;
        Ok(Config { game_dir: env_path("GODFATHER_GAME_DIR"), cache_dir, data_dir })
    }

    /// Returns `<cache>/<sub>`, creating it, after checking that it is outside the source tree.
    pub fn cache_subdir(&self, sub: &str) -> Result<PathBuf> {
        subdir(&self.cache_dir, sub)
    }

    /// Returns `<data>/<sub>`, creating it, after checking that it is outside the source tree.
    pub fn data_subdir(&self, sub: &str) -> Result<PathBuf> {
        subdir(&self.data_dir, sub)
    }
}

fn subdir(root: &Path, sub: &str) -> Result<PathBuf> {
    let dir = root.join(sub);
    ensure_outside_repo(&dir)?;
    std::fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
    Ok(dir)
}

/// `%LOCALAPPDATA%/godfather/<name>` (elsewhere the XDG or home cache).
fn default_dir(name: &str) -> Result<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("XDG_CACHE_HOME"))
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
        .context("cannot determine a user directory; set GODFATHER_CACHE_DIR and GODFATHER_DATA_DIR")?;
    Ok(home(&base).join(name))
}

/// The folder older builds used under the user directory.
const LEGACY_HOME: &str = "larp";

/// `<base>/godfather`, or the older builds' folder while only that one
/// exists, so their saves and caches are used in place. It is not moved:
/// other builds may still use it.
fn home(base: &Path) -> PathBuf {
    let home = base.join("godfather");
    let legacy = base.join(LEGACY_HOME);
    if !home.exists() && legacy.is_dir() { legacy } else { home }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_prefers_its_own_folder_and_falls_back_to_the_old_one() {
        let base = std::env::temp_dir().join(format!("godfather-home-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        assert_eq!(home(&base), base.join("godfather"));
        std::fs::create_dir_all(base.join(LEGACY_HOME)).unwrap();
        assert_eq!(home(&base), base.join(LEGACY_HOME));
        std::fs::create_dir_all(base.join("godfather")).unwrap();
        assert_eq!(home(&base), base.join("godfather"));
        std::fs::remove_dir_all(&base).unwrap();
    }
}
