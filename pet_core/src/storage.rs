use std::error::Error;
use std::fmt;
use std::fs;
use std::io;
use std::path::Path;
use std::time::{SystemTime, SystemTimeError, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::pet::Pet;

#[derive(Debug)]
pub enum StorageError {
    Io(io::Error),
    Json(serde_json::Error),
    Time(SystemTimeError),
}

#[derive(Serialize, Deserialize)]
struct SaveFile {
    saved_at: u64,
    pet: Pet,
}

pub fn current_time() -> Result<u64, StorageError> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs())
}

pub fn save(path: &Path, pet: &Pet, now: u64) -> Result<(), StorageError> {
    let file = SaveFile {
        saved_at: now,
        pet: pet.clone(),
    };
    let json = serde_json::to_string_pretty(&file)?;
    fs::write(path, json)?;
    Ok(())
}

pub fn load(path: &Path, now: u64) -> Result<Option<Pet>, StorageError> {
    if !path.exists() {
        return Ok(None);
    }

    let json = fs::read_to_string(path)?;
    let file: SaveFile = serde_json::from_str(&json)?;

    let mut pet = file.pet;
    let seconds_away = now.saturating_sub(file.saved_at);
    pet.pass_time(seconds_away / 60);
    Ok(Some(pet))
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            StorageError::Io(error) => write!(f, "chyba pri práci so súborom: {error}"),
            StorageError::Json(error) => write!(f, "neplatný formát súboru: {error}"),
            StorageError::Time(error) => write!(f, "nesprávny systémový čas: {error}"),
        }
    }
}

impl Error for StorageError {}

impl From<io::Error> for StorageError {
    fn from(error: io::Error) -> Self {
        StorageError::Io(error)
    }
}

impl From<serde_json::Error> for StorageError {
    fn from(error: serde_json::Error) -> Self {
        StorageError::Json(error)
    }
}

impl From<SystemTimeError> for StorageError {
    fn from(error: SystemTimeError) -> Self {
        StorageError::Time(error)
    }
}

#[cfg(test)]
mod tests {
    use std::env;
    use std::path::PathBuf;
    use std::process;

    use super::*;
    use crate::species::Species;

    fn test_file(name: &str) -> PathBuf {
        env::temp_dir().join(format!("tamagotchi_{}_{name}.json", process::id()))
    }

    #[test]
    fn missing_file_returns_none() {
        let path = test_file("missing");

        assert!(load(&path, 0).unwrap().is_none());
    }

    #[test]
    fn saved_pet_can_be_loaded() {
        let path = test_file("saved");
        let mut pet = Pet::new("Kapibara", Species::Capybara);
        pet.play().unwrap();

        save(&path, &pet, 1000).unwrap();
        let loaded = load(&path, 1000).unwrap();
        fs::remove_file(&path).unwrap();

        assert_eq!(loaded, Some(pet));
    }

    #[test]
    fn old_save_without_species_is_capybara() {
        let path = test_file("old");
        let json = r#"{"saved_at": 0, "pet": {"name": "Miša", "sleeping": false, "age_minutes": 0,
            "stats": {"hunger": 0, "mood": 100, "energy": 100, "health": 100}}}"#;
        fs::write(&path, json).unwrap();

        let pet = load(&path, 0).unwrap().unwrap();
        fs::remove_file(&path).unwrap();

        assert_eq!(pet.species, Species::Capybara);
    }

    #[test]
    fn time_away_changes_stats() {
        let path = test_file("away");
        save(&path, &Pet::new("Kapibara", Species::Capybara), 1000).unwrap();

        let one_hour_later = 1000 + 60 * 60;
        let pet = load(&path, one_hour_later).unwrap().unwrap();
        fs::remove_file(&path).unwrap();

        assert_eq!(pet.age_minutes, 60);
        assert_eq!(pet.stats.hunger, 6);
    }

    #[test]
    fn broken_file_returns_error() {
        let path = test_file("broken");
        fs::write(&path, "toto nie je JSON").unwrap();

        let result = load(&path, 0);
        fs::remove_file(&path).unwrap();

        assert!(matches!(result, Err(StorageError::Json(_))));
    }
}
