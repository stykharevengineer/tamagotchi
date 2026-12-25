use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Species {
    #[default]
    Capybara,
    Stitch,
    Meerkat,
    Otter,
}

impl Species {
    pub const ALL: [Species; 4] = [
        Species::Capybara,
        Species::Stitch,
        Species::Meerkat,
        Species::Otter,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Species::Capybara => "Kapibara",
            Species::Stitch => "Stitch",
            Species::Meerkat => "Surikat",
            Species::Otter => "Vydra",
        }
    }

    pub fn is_available(self) -> bool {
        self == Species::Capybara
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_capybara_is_available() {
        for species in Species::ALL {
            assert_eq!(species.is_available(), species == Species::Capybara);
        }
    }
}
