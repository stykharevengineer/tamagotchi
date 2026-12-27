use pet_core::stats::MAX_STAT;
use pet_core::{Stage, Stats};
use ratatui::Frame;
use ratatui::layout::{Constraint, Flex, Layout, Rect};
use ratatui::style::{Color, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Padding, Paragraph};

use super::{BLUE, GRAY, GREEN, ORANGE, PINK, YELLOW};
use super::{draw_keys, panel, picture, split_screen, split_top};
use crate::art::Art;
use crate::game::Game;

const BAD: Color = Color::Indexed(196);
const BAD_LIMIT: u8 = 30;

pub fn draw(frame: &mut Frame, area: Rect, game: &Game, art: &Art, step: usize) {
    let pet = &game.pet;
    let [top, message, keys] = split_screen(area);
    let [left, right] = split_top(top);

    let title = format!(
        " {} · {} · {} ",
        pet.name,
        pet.species.name(),
        stage_name(pet.stage())
    );
    let image = art.picture(pet.species, pet.stage(), game.scene(), game.step(step));
    picture::draw(frame, left, title, image);
    draw_stats(frame, right, &pet.stats);

    let text = Line::from(game.message.as_str()).yellow().bold().centered();
    let block = panel(format!(" {} hovorí ", pet.name));
    frame.render_widget(Paragraph::new(text).block(block), message);

    let help = [
        ("W", "nakŕmiť", ORANGE),
        ("A", "hrať sa", PINK),
        ("S", "spať", YELLOW),
        ("D", "nové", GREEN),
        ("Esc", "koniec", BLUE),
    ];
    draw_keys(frame, keys, &help);
}

fn draw_stats(frame: &mut Frame, area: Rect, stats: &Stats) {
    let block = panel(String::from(" Stav ")).padding(Padding::horizontal(1));
    let inside = block.inner(area);
    frame.render_widget(block, area);

    let stat_height = (inside.height / 4).saturating_sub(1).clamp(2, 4);
    let [hunger, mood, energy, health] = Layout::vertical([Constraint::Length(stat_height); 4])
        .flex(Flex::SpaceAround)
        .areas(inside);
    let hunger_left = MAX_STAT - stats.hunger;
    draw_stat(frame, hunger, "Hlad", stats.hunger, ORANGE, hunger_left);
    draw_stat(frame, mood, "Nálada", stats.mood, PINK, stats.mood);
    draw_stat(frame, energy, "Energia", stats.energy, YELLOW, stats.energy);
    draw_stat(frame, health, "Zdravie", stats.health, GREEN, stats.health);
}

fn draw_stat(frame: &mut Frame, area: Rect, label: &str, value: u8, color: Color, wellbeing: u8) {
    let color = if wellbeing <= BAD_LIMIT { BAD } else { color };
    let width = usize::from(area.width);
    let filled = usize::from(value) * width / usize::from(MAX_STAT);
    let name_width = width.saturating_sub(5);

    let bar = Line::from(vec![
        Span::from("█".repeat(filled)).fg(color),
        Span::from("░".repeat(width - filled)).fg(GRAY),
    ]);
    let bar_height = usize::from(area.height).saturating_sub(1);

    let mut lines = vec![Line::from(vec![
        Span::from("● ").fg(color),
        Span::from(format!("{label:<name_width$}{value:>3}")).bold(),
    ])];
    lines.extend(vec![bar; bar_height]);
    frame.render_widget(Paragraph::new(lines), area);
}

pub fn stage_name(stage: Stage) -> &'static str {
    match stage {
        Stage::Egg => "vajíčko",
        Stage::Baby => "mláďa",
        Stage::Adult => "dospelé",
    }
}
