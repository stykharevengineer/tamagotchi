use std::error::Error;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::species::Species;
use crate::stats::{MAX_STAT, Stats};

const FEED_HUNGER: u8 = 25;
const PLAY_MOOD: u8 = 20;
const PLAY_ENERGY: u8 = 15;
const HUNGER_INTERVAL_MINUTES: u64 = 10;
const MOOD_INTERVAL_MINUTES: u64 = 15;
const ENERGY_INTERVAL_MINUTES: u64 = 20;
const HEALTH_INTERVAL_MINUTES: u64 = 30;
const BABY_AGE_MINUTES: u64 = 10;
const ADULT_AGE_MINUTES: u64 = 24 * 60;
const HUNGRY_LIMIT: u8 = 70;
const SAD_LIMIT: u8 = 30;

#[derive(Debug, PartialEq, Eq)]
pub enum PetError {
    Dead,
    Sleeping,
    TooTired,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Egg,
    Baby,
    Adult,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    Happy,
    Sad,
    Hungry,
    Sleeping,
    Dead,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pet {
    pub name: String,
    #[serde(default)]
    pub species: Species,
    pub stats: Stats,
    pub sleeping: bool,
    pub age_minutes: u64,
}

impl fmt::Display for PetError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            PetError::Dead => write!(f, "zvieratko už nežije"),
            PetError::Sleeping => write!(f, "zvieratko práve spí"),
            PetError::TooTired => write!(f, "zvieratko je príliš unavené"),
        }
    }
}

impl Error for PetError {}

impl Pet {
    pub fn new(name: &str, species: Species) -> Self {
        Self {
            name: name.to_string(),
            species,
            stats: Stats::default(),
            sleeping: false,
            age_minutes: 0,
        }
    }

    pub fn feed(&mut self) -> Result<(), PetError> {
        self.check_ready()?;
        self.stats.hunger = self.stats.hunger.saturating_sub(FEED_HUNGER);
        Ok(())
    }

    pub fn play(&mut self) -> Result<(), PetError> {
        self.check_ready()?;
        if self.stats.energy < PLAY_ENERGY {
            return Err(PetError::TooTired);
        }
        self.stats.mood = (self.stats.mood + PLAY_MOOD).min(MAX_STAT);
        self.stats.energy -= PLAY_ENERGY;
        Ok(())
    }

    pub fn sleep(&mut self) -> Result<(), PetError> {
        self.check_ready()?;
        self.sleeping = true;
        Ok(())
    }

    pub fn pass_time(&mut self, minutes: u64) {
        for _ in 0..minutes {
            if self.is_dead() {
                return;
            }
            self.pass_minute();
        }
    }

    pub fn is_dead(&self) -> bool {
        self.stats.health == 0
    }

    pub fn stage(&self) -> Stage {
        if self.age_minutes < BABY_AGE_MINUTES {
            Stage::Egg
        } else if self.age_minutes < ADULT_AGE_MINUTES {
            Stage::Baby
        } else {
            Stage::Adult
        }
    }

    pub fn look(&self) -> Look {
        if self.is_dead() {
            Look::Dead
        } else if self.sleeping {
            Look::Sleeping
        } else if self.stats.hunger >= HUNGRY_LIMIT {
            Look::Hungry
        } else if self.stats.mood <= SAD_LIMIT {
            Look::Sad
        } else {
            Look::Happy
        }
    }

    fn pass_minute(&mut self) {
        self.age_minutes += 1;

        if self.age_minutes.is_multiple_of(HUNGER_INTERVAL_MINUTES) {
            self.stats.hunger = (self.stats.hunger + 1).min(MAX_STAT);
        }
        if self.age_minutes.is_multiple_of(MOOD_INTERVAL_MINUTES) {
            self.stats.mood = self.stats.mood.saturating_sub(1);
        }

        if self.sleeping {
            self.stats.energy = (self.stats.energy + 1).min(MAX_STAT);
            if self.stats.energy == MAX_STAT {
                self.sleeping = false;
            }
        } else if self.age_minutes.is_multiple_of(ENERGY_INTERVAL_MINUTES) {
            self.stats.energy = self.stats.energy.saturating_sub(1);
        }

        let neglected = self.stats.hunger == MAX_STAT || self.stats.mood == 0;
        if neglected && self.age_minutes.is_multiple_of(HEALTH_INTERVAL_MINUTES) {
            self.stats.health = self.stats.health.saturating_sub(1);
        }
    }

    fn check_ready(&self) -> Result<(), PetError> {
        if self.is_dead() {
            return Err(PetError::Dead);
        }
        if self.sleeping {
            return Err(PetError::Sleeping);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feeding_lowers_hunger() {
        let mut pet = Pet::new("Kapibara", Species::Capybara);
        pet.stats.hunger = 60;

        pet.feed().unwrap();

        assert_eq!(pet.stats.hunger, 35);
    }

    #[test]
    fn hunger_does_not_go_below_zero() {
        let mut pet = Pet::new("Kapibara", Species::Capybara);
        pet.stats.hunger = 10;

        pet.feed().unwrap();

        assert_eq!(pet.stats.hunger, 0);
    }

    #[test]
    fn playing_raises_mood_and_costs_energy() {
        let mut pet = Pet::new("Kapibara", Species::Capybara);
        pet.stats.mood = 50;

        pet.play().unwrap();

        assert_eq!(pet.stats.mood, 70);
        assert_eq!(pet.stats.energy, 85);
    }

    #[test]
    fn tired_pet_does_not_play() {
        let mut pet = Pet::new("Kapibara", Species::Capybara);
        pet.stats.energy = 10;

        assert_eq!(pet.play(), Err(PetError::TooTired));
        assert_eq!(pet.stats.energy, 10);
    }

    #[test]
    fn sleeping_pet_cannot_be_fed() {
        let mut pet = Pet::new("Kapibara", Species::Capybara);
        pet.sleep().unwrap();

        assert_eq!(pet.feed(), Err(PetError::Sleeping));
    }

    #[test]
    fn stats_change_over_time() {
        let mut pet = Pet::new("Kapibara", Species::Capybara);

        pet.pass_time(60);

        assert_eq!(pet.stats.hunger, 6);
        assert_eq!(pet.stats.mood, 96);
        assert_eq!(pet.stats.energy, 97);
        assert_eq!(pet.stats.health, 100);
    }

    #[test]
    fn sleeping_restores_energy_and_pet_wakes_up() {
        let mut pet = Pet::new("Kapibara", Species::Capybara);
        pet.stats.energy = 40;
        pet.sleep().unwrap();

        pet.pass_time(60);

        assert_eq!(pet.stats.energy, 100);
        assert!(!pet.sleeping);
    }

    #[test]
    fn pet_grows_up() {
        let mut pet = Pet::new("Kapibara", Species::Capybara);
        assert_eq!(pet.stage(), Stage::Egg);

        pet.pass_time(BABY_AGE_MINUTES);
        assert_eq!(pet.stage(), Stage::Baby);

        pet.pass_time(ADULT_AGE_MINUTES - BABY_AGE_MINUTES);
        assert_eq!(pet.stage(), Stage::Adult);
    }

    #[test]
    fn look_depends_on_state() {
        let mut pet = Pet::new("Kapibara", Species::Capybara);
        assert_eq!(pet.look(), Look::Happy);

        pet.stats.mood = 20;
        assert_eq!(pet.look(), Look::Sad);

        pet.stats.hunger = 80;
        assert_eq!(pet.look(), Look::Hungry);

        pet.sleeping = true;
        assert_eq!(pet.look(), Look::Sleeping);
    }

    #[test]
    fn pet_is_hungry_and_sad_after_one_day() {
        let mut pet = Pet::new("Kapibara", Species::Capybara);

        pet.pass_time(24 * 60);

        assert_eq!(pet.look(), Look::Hungry);
        assert!(pet.stats.mood <= SAD_LIMIT);
        assert!(!pet.is_dead());
    }

    #[test]
    fn neglected_pet_dies() {
        let mut pet = Pet::new("Kapibara", Species::Capybara);

        pet.pass_time(7 * 24 * 60);

        assert_eq!(pet.look(), Look::Dead);
        assert_eq!(pet.feed(), Err(PetError::Dead));
    }
}
