use pet_core::{Look, Species, Stage};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Stylize;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Padding, Paragraph};

use super::game::stage_name;
use super::{BLUE, GRAY, GREEN, ORANGE, YELLOW};
use super::{draw_keys, panel, picture, split_screen, split_top};
use crate::art::{Art, Scene};
use crate::menu::{Item, Menu};

pub fn draw(frame: &mut Frame, area: Rect, menu: &Menu, art: &Art, step: usize) {
    let [top, message, keys] = split_screen(area);
    let [left, right] = split_top(top);
    let happy = Scene::Idle(Look::Happy);

    match menu.selected_item() {
        Item::Continue(pet) => {
            let title = format!(" {} · {} ", pet.name, stage_name(pet.stage()));
            let scene = Scene::Idle(pet.look());
            let image = art.picture(pet.species, pet.stage(), scene, step);
            picture::draw(frame, left, title, image);
        }
        Item::New(species) => {
            let title = format!(" {} ", species.name());
            let image = art.picture(*species, Stage::Adult, happy, step);
            picture::draw(frame, left, title, image);
        }
    }

    let block = panel(String::from(" Vyber si zvieratko ")).padding(Padding::horizontal(1));
    let has_space = usize::from(block.inner(right).height) > 2 * menu.items.len();
    let mut lines = Vec::new();
    for (index, item) in menu.items.iter().enumerate() {
        if has_space {
            lines.push(Line::default());
        }
        lines.push(item_line(item, index == menu.selected));
    }
    frame.render_widget(Paragraph::new(lines).block(block), right);

    let text = Line::from(description(menu)).yellow().bold().centered();
    let block = panel(String::from(" Dobrý deň! "));
    frame.render_widget(Paragraph::new(text).block(block), message);

    let help = [
        ("W", "hore", ORANGE),
        ("S", "dole", YELLOW),
        ("Enter", "vybrať", GREEN),
        ("Esc", "koniec", BLUE),
    ];
    draw_keys(frame, keys, &help);
}

pub fn draw_naming(
    frame: &mut Frame,
    area: Rect,
    species: Species,
    name: &str,
    art: &Art,
    step: usize,
) {
    let [top, message, keys] = split_screen(area);

    let title = format!(" {} ", species.name());
    let happy = Scene::Idle(Look::Happy);
    let image = art.picture(species, Stage::Egg, happy, step);
    picture::draw(frame, top, title, image);

    let cursor = if (step / 2).is_multiple_of(2) {
        "█"
    } else {
        " "
    };
    let text = Line::from(format!("{name}{cursor}"))
        .yellow()
        .bold()
        .centered();
    let block = panel(String::from(" Daj mu meno "));
    frame.render_widget(Paragraph::new(text).block(block), message);

    let help = [("Enter", "potvrdiť", GREEN), ("Esc", "späť", BLUE)];
    draw_keys(frame, keys, &help);
}

fn item_line(item: &Item, selected: bool) -> Line<'static> {
    let (text, available) = match item {
        Item::Continue(_) => (String::from("Pokračovať"), true),
        Item::New(species) if species.is_available() => (species.name().to_string(), true),
        Item::New(species) => (format!("{} (čoskoro)", species.name()), false),
    };
    let marker = if selected { "▶ " } else { "  " };
    let text = match (available, selected) {
        (true, true) => Span::from(text).fg(GREEN).bold(),
        (true, false) => Span::from(text).white(),
        (false, _) => Span::from(text).fg(GRAY),
    };
    Line::from(vec![Span::from(marker).fg(GREEN).bold(), text])
}

fn description(menu: &Menu) -> String {
    match (menu.selected_item(), &menu.items[0]) {
        (Item::Continue(pet), _) if pet.is_dead() => format!("{} už nežije.", pet.name),
        (Item::Continue(pet), _) => format!("{} na teba čaká.", pet.name),
        (Item::New(species), _) if !species.is_available() => {
            String::from("Toto zvieratko ešte nie je dostupné.")
        }
        (Item::New(_), Item::Continue(pet)) if !pet.is_dead() => {
            format!("Pozor, nové zvieratko nahradí uložené: {}.", pet.name)
        }
        (Item::New(_), _) => String::from("Stlač Enter a daj mu meno."),
    }
}
