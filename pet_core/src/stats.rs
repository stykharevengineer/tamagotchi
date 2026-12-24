//! Štatistiky zvieratka.

/// Najvyššia hodnota, ktorú môže štatistika dosiahnuť.
pub const MAX_STAT: u8 = 100;

/// Štyri štatistiky zvieratka, každá v rozsahu od 0 do [`MAX_STAT`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stats {
    /// Hlad: 0 znamená sýte, 100 veľmi hladné zvieratko.
    pub hunger: u8,
    /// Nálada: 100 je najlepšia.
    pub mood: u8,
    /// Energia: 100 znamená úplne oddýchnuté zvieratko.
    pub energy: u8,
    /// Zdravie: pri hodnote 0 zvieratko zomrie.
    pub health: u8,
}

impl Default for Stats {
    /// Vráti štatistiky nového zvieratka: je sýte, veselé, oddýchnuté a zdravé.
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
