use pet_core::{Pet, PetError};
use ratatui::crossterm::event::KeyCode;

use crate::art::Scene;

const ACTION_FRAMES: usize = 16;

pub struct Game {
    pub pet: Pet,
    pub message: String,
    action: Option<Scene>,
    action_frames: usize,
}

impl Game {
    pub fn new(pet: Pet) -> Self {
        Self {
            pet,
            message: String::from("Ahoj!"),
            action: None,
            action_frames: 0,
        }
    }

    pub fn handle_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char('w' | 'W') => self.feed(),
            KeyCode::Char('a' | 'A') => self.play(),
            KeyCode::Char('s' | 'S') => self.sleep(),
            KeyCode::Char('d' | 'D') => self.refuse_new_pet(),
            _ => {}
        }
    }

    pub fn next_frame(&mut self) {
        if self.action_frames > 0 {
            self.action_frames -= 1;
        } else {
            self.action = None;
        }
    }

    pub fn scene(&self) -> Scene {
        match self.action {
            Some(action) if !self.pet.is_dead() => action,
            _ => Scene::Idle(self.pet.look()),
        }
    }

    pub fn step(&self, frame: usize) -> usize {
        match self.action {
            Some(_) => ACTION_FRAMES - self.action_frames,
            None => frame,
        }
    }

    fn feed(&mut self) {
        let result = self.pet.feed();
        self.show_result(result, "Mňam!", Some(Scene::Eating));
    }

    fn play(&mut self) {
        let result = self.pet.play();
        self.show_result(result, "To je zábava!", Some(Scene::Playing));
    }

    fn sleep(&mut self) {
        let result = self.pet.sleep();
        self.show_result(result, "Dobrú noc!", None);
    }

    fn refuse_new_pet(&mut self) {
        self.message = String::from("Nové zvieratko sa dá založiť až po smrti starého.");
    }

    fn show_result(&mut self, result: Result<(), PetError>, text: &str, action: Option<Scene>) {
        match result {
            Ok(()) => {
                self.message = text.to_string();
                self.action = action;
                self.action_frames = ACTION_FRAMES;
            }
            Err(error) => self.message = format!("Nedá sa: {error}."),
        }
    }
}

#[cfg(test)]
mod tests {
    use pet_core::Species;

    use super::*;

    #[test]
    fn w_feeds_the_pet() {
        let mut game = Game::new(Pet::new("Miša", Species::Capybara));
        game.pet.stats.hunger = 50;

        game.handle_key(KeyCode::Char('w'));

        assert_eq!(game.pet.stats.hunger, 25);
        assert_eq!(game.scene(), Scene::Eating);
    }

    #[test]
    fn action_starts_from_its_first_frame() {
        let mut game = Game::new(Pet::new("Miša", Species::Capybara));
        assert_eq!(game.step(5), 5);

        game.pet.stats.hunger = 50;
        game.handle_key(KeyCode::Char('w'));
        assert_eq!(game.step(5), 0);

        game.next_frame();
        assert_eq!(game.step(6), 1);
    }
}
