use crate::world::World;
use anyhow::Result;
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};

static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

pub fn load(path: &str) -> Result<Option<World>> {
    if !Path::new(path).exists() {
        return Ok(None);
    }

    let raw = fs::read_to_string(path)?;
    let world = serde_json::from_str::<World>(&raw)?;
    Ok(Some(world))
}

pub fn save(path: &str, world: &World) -> Result<()> {
    let destination = Path::new(path);
    let parent = destination.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent)?;
    let raw = serde_json::to_string_pretty(world)?;
    let name = destination
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("rusticles-save");
    let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let temporary = parent.join(format!(".{name}.{}.{}.tmp", std::process::id(), sequence));

    let write_result = (|| -> Result<()> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;
        file.write_all(raw.as_bytes())?;
        file.sync_all()?;
        fs::rename(&temporary, destination)?;
        Ok(())
    })();
    if write_result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    write_result?;
    Ok(())
}

pub fn wipe(path: &str) -> Result<()> {
    if Path::new(path).exists() {
        fs::remove_file(path)?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_SEQUENCE: AtomicU64 = AtomicU64::new(0);

    fn test_path(label: &str) -> String {
        let sequence = TEST_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir()
            .join(format!(
                "rusticles-{label}-{}-{sequence}.json",
                std::process::id()
            ))
            .to_string_lossy()
            .into_owned()
    }

    #[test]
    fn atomic_save_replaces_and_reloads_a_world() {
        let path = test_path("atomic");
        let first = World::from_seed(11, 80, 40);
        let second = World::from_seed(12, 80, 40);

        save(&path, &first).unwrap();
        assert_eq!(load(&path).unwrap().unwrap().seed, 11);
        save(&path, &second).unwrap();
        assert_eq!(load(&path).unwrap().unwrap().seed, 12);

        fs::remove_file(path).unwrap();
    }

    #[test]
    fn malformed_save_is_reported_without_being_rewritten() {
        let path = test_path("malformed");
        fs::write(&path, "{not valid json").unwrap();

        assert!(load(&path).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "{not valid json");
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn save_reload_continuation_matches_uninterrupted_run() {
        let path = test_path("continuation");
        let mut uninterrupted = World::from_seed(0xC017, 88, 44);
        for _ in 0..25 {
            uninterrupted.step();
        }
        save(&path, &uninterrupted).unwrap();
        let mut resumed = load(&path).unwrap().unwrap();

        for _ in 0..40 {
            uninterrupted.step();
            resumed.step();
        }

        assert_eq!(
            serde_json::to_vec(&uninterrupted).unwrap(),
            serde_json::to_vec(&resumed).unwrap()
        );
        fs::remove_file(path).unwrap();
    }
}
