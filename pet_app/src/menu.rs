use pet_core::{Pet, Species};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Continue(Pet),
    New(Species),
}

pub struct Menu {
    pub items: Vec<Item>,
    pub selected: usize,
}

impl Menu {
    pub fn new(saved: Option<Pet>) -> Self {
        let mut items = Vec::new();
        if let Some(pet) = saved {
            items.push(Item::Continue(pet));
        }
        for species in Species::ALL {
            items.push(Item::New(species));
        }
        Self { items, selected: 0 }
    }

    pub fn up(&mut self) {
        self.selected = self.selected.saturating_sub(1);
    }

    pub fn down(&mut self) {
        self.selected = (self.selected + 1).min(self.items.len() - 1);
    }

    pub fn selected_item(&self) -> &Item {
        &self.items[self.selected]
    }
}
