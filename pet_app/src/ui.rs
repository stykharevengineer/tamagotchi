mod game;
mod menu;
mod picture;

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType};

use crate::app::{App, Screen};
use crate::art::Art;

const TITLE: &str = " T A M A G O Č I ";
const SIGNATURE: &str = " ♪ stykharev production ♪ ";

const BORDER: Color = Color::Indexed(99);
const PANEL: Color = Color::Indexed(61);
const ORANGE: Color = Color::Indexed(215);
const PINK: Color = Color::Indexed(212);
const YELLOW: Color = Color::Indexed(221);
const GREEN: Color = Color::Indexed(114);
const BLUE: Color = Color::Indexed(111);
const GRAY: Color = Color::Indexed(240);
const NEON: [u8; 12] = [51, 45, 75, 105, 135, 171, 207, 213, 177, 141, 111, 81];

pub fn draw(frame: &mut Frame, app: &App, art: &Art) {
    let border = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(BORDER)
        .title(neon(TITLE, app.frame / 2).centered())
        .title_bottom(neon(SIGNATURE, app.frame / 2).italic().right_aligned());
    let inside = border.inner(frame.area());
    frame.render_widget(border, frame.area());

    match &app.screen {
        Screen::Menu(menu) => menu::draw(frame, inside, menu, art, app.frame),
        Screen::Naming(species, name) => {
            menu::draw_naming(frame, inside, *species, name, art, app.frame);
        }
        Screen::Game(game) => game::draw(frame, inside, game, art, app.frame),
    }
}

fn split_screen(area: Rect) -> [Rect; 3] {
    let [top, message, _, keys] = Layout::vertical([
        Constraint::Min(0),
        Constraint::Length(3),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .areas(area);
    [top, message, keys]
}

fn split_top(area: Rect) -> [Rect; 2] {
    Layout::horizontal([Constraint::Percentage(62), Constraint::Percentage(38)]).areas(area)
}

fn draw_keys(frame: &mut Frame, area: Rect, keys: &[(&str, &str, Color)]) {
    let mut spans = Vec::new();
    for (key, action, color) in keys {
        spans.push(Span::from(format!(" {key} ")).black().bg(*color).bold());
        spans.push(Span::from(format!(" {action} ")));
    }
    frame.render_widget(Line::from(spans).centered(), area);
}

fn panel(title: String) -> Block<'static> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(PANEL)
        .title(Line::from(title).white().bold())
}

fn neon(text: &str, frame: usize) -> Line<'static> {
    text.chars()
        .enumerate()
        .map(|(index, symbol)| {
            let color = NEON[(index + frame) % NEON.len()];
            Span::from(symbol.to_string())
                .fg(Color::Indexed(color))
                .bold()
        })
        .collect()
}
