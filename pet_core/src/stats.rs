use serde::{Deserialize, Serialize};

pub const MAX_STAT: u8 = 100;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stats {
    pub hunger: u8,
    pub mood: u8,
    pub energy: u8,
    pub health: u8,
}

impl Default for Stats {
    fn default() -> Self {
        Self {
            hunger: 0,
            mood: MAX_STAT,
            energy: MAX_STAT,
            health: MAX_STAT,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_pet_is_full_and_healthy() {
        let stats = Stats::default();

        assert_eq!(stats.hunger, 0);
        assert_eq!(stats.mood, MAX_STAT);
        assert_eq!(stats.energy, MAX_STAT);
        assert_eq!(stats.health, MAX_STAT);
    }
}
