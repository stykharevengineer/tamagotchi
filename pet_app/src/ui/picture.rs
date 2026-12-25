use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use super::panel;
use crate::art::{PICTURE_HEIGHT, PICTURE_WIDTH};

const BODY: Color = Color::Indexed(137);
const SHADOW: Color = Color::Indexed(94);
const DARK: Color = Color::Indexed(238);
const SHELL: Color = Color::Indexed(230);
const SPOT: Color = Color::Indexed(180);
const GRASS: Color = Color::Indexed(71);
const EYES: &str = "o-^x";

pub fn draw(frame: &mut Frame, area: Rect, title: String, picture: &str) {
    let block = panel(title);
    let inside = block.inner(area);
    let width = usize::from(inside.width);
    let height = usize::from(inside.height).saturating_sub(1);

    let rows = scale(picture, width, height);
    let mut lines = vec![Line::default(); height - rows.len()];
    lines.extend(rows.iter().map(|row| paint(row)));
    lines.push(Line::from("▄".repeat(width)).fg(GRASS));

    frame.render_widget(Paragraph::new(lines).centered().block(block), area);
}

fn scale(picture: &str, max_width: usize, max_height: usize) -> Vec<String> {
    let rows: Vec<Vec<char>> = picture
        .lines()
        .map(|line| format!("{line:<PICTURE_WIDTH$}").chars().collect())
        .collect();
    if rows.len() != PICTURE_HEIGHT {
        return Vec::new();
    }

    let width = max_width.min(max_height * PICTURE_WIDTH / PICTURE_HEIGHT);
    let height = width * PICTURE_HEIGHT / PICTURE_WIDTH;
    (0..height)
        .map(|y| {
            let top = y * PICTURE_HEIGHT / height;
            let bottom = ((y + 1) * PICTURE_HEIGHT / height).max(top + 1);
            (0..width)
                .map(|x| {
                    let left = x * PICTURE_WIDTH / width;
                    let right = ((x + 1) * PICTURE_WIDTH / width).max(left + 1);
                    pick_symbol(&rows[top..bottom], left, right)
                })
                .collect()
        })
        .collect()
}

fn pick_symbol(rows: &[Vec<char>], left: usize, right: usize) -> char {
    rows.iter()
        .flat_map(|row| &row[left..right])
        .copied()
        .find(|symbol| EYES.contains(*symbol))
        .unwrap_or(rows[0][left])
}

fn paint(line: &str) -> Line<'static> {
    line.chars()
        .map(|symbol| Span::styled(symbol.to_string(), symbol_style(symbol)))
        .collect()
}

fn symbol_style(symbol: char) -> Style {
    match symbol {
        '#' => Style::new().fg(BODY).bg(BODY),
        '=' => Style::new().fg(SHADOW).bg(SHADOW),
        '%' => Style::new().fg(DARK).bg(DARK),
        '@' => Style::new().fg(SHELL).bg(SHELL),
        ':' => Style::new().fg(SPOT).bg(SPOT),
        'o' => Style::new().fg(Color::White).bg(Color::Black).bold(),
        '-' | '^' | 'x' => Style::new().fg(Color::Black).bg(BODY).bold(),
        ',' => Style::new().fg(Color::Blue).bg(BODY).bold(),
        '\\' | '|' | '/' => Style::new().fg(Color::Green),
        'O' => Style::new().fg(Color::Red).bold(),
        _ => Style::new().fg(Color::Cyan),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picture_grows_and_keeps_its_shape() {
        let picture = "#\n".repeat(PICTURE_HEIGHT);

        let rows = scale(&picture, 2 * PICTURE_WIDTH, 100);

        assert_eq!(rows.len(), 2 * PICTURE_HEIGHT);
        assert!(rows[0].starts_with("## "));
    }

    #[test]
    fn eyes_stay_visible_in_small_window() {
        let picture = "#####o####\n".repeat(PICTURE_HEIGHT);

        for width in 10..PICTURE_WIDTH {
            assert!(scale(&picture, width, 100)[0].contains('o'));
        }
    }
}
