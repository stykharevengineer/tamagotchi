use pet_core::{Pet, Species};
use ratatui::crossterm::event::KeyCode;

use crate::game::Game;
use crate::menu::{Item, Menu};

const MAX_NAME_LENGTH: usize = 16;

pub enum Screen {
    Menu(Menu),
    Naming(Species, String),
    Game(Game),
}

pub struct App {
    pub screen: Screen,
    pub running: bool,
    pub frame: usize,
    saved: Option<Pet>,
}

impl App {
    pub fn new(saved: Option<Pet>) -> Self {
        Self {
            screen: Screen::Menu(Menu::new(saved.clone())),
            running: true,
            frame: 0,
            saved,
        }
    }

    pub fn pet(&self) -> Option<&Pet> {
        match &self.screen {
            Screen::Game(game) => Some(&game.pet),
            _ => None,
        }
    }

    pub fn next_frame(&mut self) {
        self.frame = self.frame.wrapping_add(1);
        if let Screen::Game(game) = &mut self.screen {
            game.next_frame();
        }
    }

    pub fn pass_minute(&mut self) {
        if let Screen::Game(game) = &mut self.screen {
            game.pet.pass_time(1);
        }
    }

    pub fn handle_key(&mut self, key: KeyCode) {
        match &mut self.screen {
            Screen::Menu(menu) => match key {
                KeyCode::Char('w' | 'W') | KeyCode::Up => menu.up(),
                KeyCode::Char('s' | 'S') | KeyCode::Down => menu.down(),
                KeyCode::Enter => match menu.selected_item() {
                    Item::Continue(pet) => self.screen = Screen::Game(Game::new(pet.clone())),
                    Item::New(species) if species.is_available() => {
                        self.screen = Screen::Naming(*species, String::new());
                    }
                    Item::New(_) => {}
                },
                KeyCode::Esc => self.running = false,
                _ => {}
            },
            Screen::Naming(species, name) => match key {
                KeyCode::Char(symbol) if name.chars().count() < MAX_NAME_LENGTH => {
                    name.push(symbol);
                }
                KeyCode::Backspace => {
                    name.pop();
                }
                KeyCode::Enter if !name.trim().is_empty() => {
                    let pet = Pet::new(name.trim(), *species);
                    self.screen = Screen::Game(Game::new(pet));
                }
                KeyCode::Esc => self.open_menu(),
                _ => {}
            },
            Screen::Game(game) => match key {
                KeyCode::Esc => self.running = false,
                KeyCode::Char('d' | 'D') if game.pet.is_dead() => {
                    self.saved = None;
                    self.open_menu();
                }
                _ => game.handle_key(key),
            },
        }
    }

    fn open_menu(&mut self) {
        self.screen = Screen::Menu(Menu::new(self.saved.clone()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(app: &mut App, keys: &[KeyCode]) {
        for key in keys {
            app.handle_key(*key);
        }
    }

    #[test]
    fn new_pet_gets_its_name() {
        let mut app = App::new(None);

        press(&mut app, &[KeyCode::Enter, KeyCode::Enter]);
        assert!(app.pet().is_none());

        let name = [KeyCode::Char('E'), KeyCode::Char('m'), KeyCode::Char('a')];
        press(&mut app, &name);
        press(&mut app, &[KeyCode::Enter]);
        assert_eq!(app.pet(), Some(&Pet::new("Ema", Species::Capybara)));
    }

    #[test]
    fn unavailable_pet_cannot_be_chosen() {
        let mut app = App::new(None);

        press(&mut app, &[KeyCode::Down, KeyCode::Down, KeyCode::Enter]);

        assert!(matches!(app.screen, Screen::Menu(_)));
    }

    #[test]
    fn owlet_can_be_chosen() {
        let mut app = App::new(None);

        press(&mut app, &[KeyCode::Down, KeyCode::Enter]);

        assert!(matches!(app.screen, Screen::Naming(Species::Owlet, _)));
    }

    #[test]
    fn saved_pet_can_continue() {
        let pet = Pet::new("Ema", Species::Capybara);
        let mut app = App::new(Some(pet.clone()));

        press(&mut app, &[KeyCode::Enter]);

        assert_eq!(app.pet(), Some(&pet));
    }

    #[test]
    fn d_opens_menu_only_after_death() {
        let mut pet = Pet::new("Ema", Species::Capybara);
        let mut app = App::new(Some(pet.clone()));
        press(&mut app, &[KeyCode::Enter, KeyCode::Char('d')]);
        assert!(matches!(app.screen, Screen::Game(_)));

        pet.stats.health = 0;
        let mut app = App::new(Some(pet));
        press(&mut app, &[KeyCode::Enter, KeyCode::Char('d')]);
        assert!(matches!(app.screen, Screen::Menu(_)));
    }

    #[test]
    fn esc_stops_the_app() {
        let mut app = App::new(None);

        press(&mut app, &[KeyCode::Esc]);

        assert!(!app.running);
    }
}
