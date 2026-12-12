//! The launcher's folder from earlier builds, carried over on the first start.
//!
//! The folder is named after the app identifier, and that has changed: it
//! ended in `.vodka` (or `.larp`) in the builds GODFATHER started from, and in
//! `.godfather` in 1.0.0. 1.0.0 did not look for the earlier folder, so it
//! started without the saves, settings and shader and pipeline caches kept
//! there, and compiled every pipeline again.
//!
//! While its own folder holds no configuration, the launcher renames the
//! earlier folder to its own name and points the paths saved in it at the
//! new name. If the rename keeps failing (a file in it is still open, as
//! when an update restarts the launcher), the launcher uses the earlier
//! folder where it is for this run and tries again at the next start.

use std::fs;
use std::path::{Component, Path, PathBuf};
use std::thread::sleep;
use std::time::Duration;

use serde_json::Value;

use crate::settings;

const CONFIG: &str = "launcher-config.json";

/// How earlier folders' names end, in the order they are preferred. 1.0.0's
/// folder comes last: it started over without the earlier folder, so when
/// both are there, the earlier one holds the saves and the caches.
const EARLIER: [&str; 3] = ["vodka", "larp", "godfather"];

/// The folder to use: `own`, after moving an earlier build's folder to it
/// if `own` has no configuration yet, or the earlier folder if it could not
/// be moved.
pub fn base_dir(own: PathBuf) -> PathBuf {
    base_dir_with(own, 20)
}

fn base_dir_with(own: PathBuf, attempts: u32) -> PathBuf {
    if own.join(CONFIG).is_file() || !empty_or_missing(&own) {
        return own;
    }
    let Some(earlier) = earlier_dir(&own) else { return own };
    // A rename does not replace a folder, even an empty one.
    if own.exists() && fs::remove_dir(&own).is_err() {
        return own;
    }
    for attempt in 0..attempts {
        if attempt > 0 {
            sleep(Duration::from_millis(250));
        }
        if fs::rename(&earlier, &own).is_ok() {
            rebase_config(&own, &earlier);
            return own;
        }
    }
    earlier
}

fn empty_or_missing(dir: &Path) -> bool {
    fs::read_dir(dir).map_or(true, |mut entries| entries.next().is_none())
}

/// The most preferred folder beside `own` that an earlier build left: a
/// configuration in it, its name ending in `.<name>` or `<name>-launcher`
/// for a name in [`EARLIER`].
fn earlier_dir(own: &Path) -> Option<PathBuf> {
    let parent = own.parent()?;
    let own_name = own.file_name()?.to_str()?.to_ascii_lowercase();
    let mut found: Vec<(usize, PathBuf)> = fs::read_dir(parent)
        .ok()?
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_str()?.to_ascii_lowercase();
            if name == own_name {
                return None;
            }
            let stem = name.strip_suffix("-launcher").unwrap_or(&name);
            let rank = EARLIER.iter().position(|end| {
                stem == *end || stem.strip_suffix(end).is_some_and(|rest| rest.ends_with('.'))
            })?;
            let path = entry.path();
            path.join(CONFIG).is_file().then_some((rank, path))
        })
        .collect();
    found.sort();
    found.into_iter().next().map(|(_, path)| path)
}

/// Points every path saved in the configuration that lay inside `from` at the
/// same place inside `to`.
fn rebase_config(to: &Path, from: &Path) {
    let file = to.join(CONFIG);
    let Ok(bytes) = fs::read(&file) else { return };
    let Ok(mut value) = serde_json::from_slice::<Value>(&bytes) else { return };
    if rebase(&mut value, from, to)
        && let Ok(mut out) = serde_json::to_vec_pretty(&value)
    {
        out.push(b'\n');
        let _ = settings::atomic_write(&file, &out);
    }
}

fn rebase(value: &mut Value, from: &Path, to: &Path) -> bool {
    match value {
        Value::String(text) => match strip_prefix(Path::new(text.as_str()), from) {
            Some(rest) => {
                let moved = if rest.as_os_str().is_empty() { to.to_owned() } else { to.join(rest) };
                *text = moved.to_string_lossy().into_owned();
                true
            }
            None => false,
        },
        Value::Array(items) => items.iter_mut().fold(false, |changed, item| rebase(item, from, to) | changed),
        Value::Object(map) => map.values_mut().fold(false, |changed, item| rebase(item, from, to) | changed),
        _ => false,
    }
}

/// `path` without the leading `prefix`, comparing as Windows does: without
/// regard to case.
fn strip_prefix(path: &Path, prefix: &Path) -> Option<PathBuf> {
    let mut rest = path.components();
    for want in prefix.components().filter(|c| *c != Component::CurDir) {
        let got = rest.next()?;
        if !got.as_os_str().eq_ignore_ascii_case(want.as_os_str()) {
            return None;
        }
    }
    Some(rest.as_path().to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(dir: &Path, data: &str) {
        fs::create_dir_all(dir).unwrap();
        let text = serde_json::json!({
            "paths": {
                "gameDir": "E:/games/title",
                "dataDir": data,
                "cacheDir": dir.join("cache"),
            },
            "launch": { "mfgUnlocker": "" },
        });
        fs::write(dir.join(CONFIG), serde_json::to_vec(&text).unwrap()).unwrap();
    }

    fn saved(dir: &Path) -> Value {
        serde_json::from_slice(&fs::read(dir.join(CONFIG)).unwrap()).unwrap()
    }

    #[test]
    fn moves_the_earlier_folder_and_its_paths() {
        let root = tempfile::tempdir().unwrap();
        let vodka = root.path().join("app.someone.vodka");
        let first = root.path().join("app.someone.godfather");
        let own = root.path().join("io.github.sidrxd.godfather");
        config(&vodka, &vodka.join("data").to_string_lossy().to_uppercase());
        fs::create_dir_all(vodka.join("data").join("saves")).unwrap();
        fs::write(vodka.join("data").join("saves").join("slot"), b"progress").unwrap();
        config(&first, &first.join("data").to_string_lossy());

        assert_eq!(base_dir_with(own.clone(), 1), own);
        assert!(!vodka.exists());
        assert_eq!(fs::read(own.join("data").join("saves").join("slot")).unwrap(), b"progress");
        let paths = &saved(&own)["paths"];
        // Matched without regard to case; the rest keeps its own.
        assert_eq!(paths["dataDir"], own.join("DATA").to_string_lossy().as_ref());
        assert_eq!(paths["cacheDir"], own.join("cache").to_string_lossy().as_ref());
        assert_eq!(paths["gameDir"], "E:/games/title");
        // 1.0.0's folder is left as it was.
        assert!(first.join(CONFIG).is_file());

        // Once the launcher has its own configuration, nothing moves.
        assert_eq!(base_dir_with(own.clone(), 1), own);
        assert!(first.join(CONFIG).is_file());
    }

    #[test]
    fn takes_the_first_release_folder_when_it_is_the_only_one() {
        let root = tempfile::tempdir().unwrap();
        let first = root.path().join("app.someone.godfather");
        let own = root.path().join("io.github.sidrxd.godfather");
        config(&first, &first.join("data").to_string_lossy());
        fs::create_dir_all(&own).unwrap();

        assert_eq!(base_dir_with(own.clone(), 1), own);
        assert!(!first.exists());
        assert_eq!(saved(&own)["paths"]["dataDir"], own.join("data").to_string_lossy().as_ref());
    }

    #[test]
    fn matches_launcher_folders_and_skips_others() {
        let root = tempfile::tempdir().unwrap();
        let own = root.path().join("godfather-launcher");
        config(&root.path().join("vodka-launcher"), "D:/saves");
        config(&root.path().join("app.someone.notvodka"), "D:/other");
        fs::create_dir_all(root.path().join("app.someone.larp")).unwrap();

        assert_eq!(base_dir_with(own.clone(), 1), own);
        assert!(!root.path().join("vodka-launcher").exists());
        assert_eq!(saved(&own)["paths"]["dataDir"], "D:/saves");
        assert!(root.path().join("app.someone.notvodka").exists());
        assert!(root.path().join("app.someone.larp").exists());
    }

    #[test]
    fn without_an_earlier_folder_nothing_is_made() {
        let root = tempfile::tempdir().unwrap();
        let own = root.path().join("io.github.sidrxd.godfather");
        assert_eq!(base_dir_with(own.clone(), 1), own);
        assert!(!own.exists());
    }

    #[cfg(windows)]
    #[test]
    fn uses_the_earlier_folder_while_it_cannot_be_moved() {
        use std::os::windows::fs::OpenOptionsExt;
        let root = tempfile::tempdir().unwrap();
        let vodka = root.path().join("app.someone.vodka");
        let own = root.path().join("io.github.sidrxd.godfather");
        config(&vodka, &vodka.join("data").to_string_lossy());
        let held = fs::OpenOptions::new().read(true).share_mode(0).open(vodka.join(CONFIG)).unwrap();

        assert_eq!(base_dir_with(own.clone(), 1), vodka);
        assert!(!own.exists());
        drop(held);
        assert_eq!(base_dir_with(own.clone(), 1), own);
        assert!(!vodka.exists());
    }
}
