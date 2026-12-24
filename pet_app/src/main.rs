//! Spustiteľná aplikácia Tamagoči v termináli.

use pet_core::Stats;

fn main() {
    let stats = Stats::default();

    println!("Tamagoči v termináli");
    println!("Hlad:    {}", stats.hunger);
    println!("Nálada:  {}", stats.mood);
    println!("Energia: {}", stats.energy);
    println!("Zdravie: {}", stats.health);
}
