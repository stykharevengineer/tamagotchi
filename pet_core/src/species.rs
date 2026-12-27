use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Species {
    #[default]
    Capybara,
    Owlet,
    Meerkat,
    Otter,
}

impl Species {
    pub const ALL: [Species; 4] = [
        Species::Capybara,
        Species::Owlet,
        Species::Meerkat,
        Species::Otter,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Species::Capybara => "Kapibara",
            Species::Owlet => "Sovíča",
            Species::Meerkat => "Surikat",
            Species::Otter => "Vydra",
        }
    }

    pub fn is_available(self) -> bool {
        matches!(self, Species::Capybara | Species::Owlet)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_finished_pets_are_available() {
        assert!(Species::Capybara.is_available());
        assert!(Species::Owlet.is_available());
        assert!(!Species::Meerkat.is_available());
        assert!(!Species::Otter.is_available());
    }
}
