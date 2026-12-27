use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use super::panel;
use crate::art::{PICTURE_HEIGHT, PICTURE_WIDTH};

const GRASS: Color = Color::Indexed(71);
const EYES: &str = "DG@";

pub fn draw(frame: &mut Frame, area: Rect, title: String, picture: &str) {
    let block = panel(title);
    let inside = block.inner(area);
    let width = usize::from(inside.width);
    let height = usize::from(inside.height).saturating_sub(1);

    let pixels = scale(picture, width, 2 * height);
    let mut lines = vec![Line::default(); height - pixels.len() / 2];
    lines.extend(pixels.chunks_exact(2).map(|rows| paint(&rows[0], &rows[1])));
    lines.push(Line::from("▀".repeat(width)).fg(GRASS));

    frame.render_widget(Paragraph::new(lines).centered().block(block), area);
}

fn scale(picture: &str, max_width: usize, max_height: usize) -> Vec<Vec<char>> {
    let rows: Vec<Vec<char>> = picture
        .lines()
        .map(|line| format!("{line:<PICTURE_WIDTH$}").chars().collect())
        .collect();
    if rows.len() != PICTURE_HEIGHT {
        return Vec::new();
    }

    let width = max_width.min(max_height * PICTURE_WIDTH / PICTURE_HEIGHT);
    let height = width * PICTURE_HEIGHT / PICTURE_WIDTH / 2 * 2;
    (0..height)
        .map(|y| {
            let top = y * PICTURE_HEIGHT / height;
            let bottom = ((y + 1) * PICTURE_HEIGHT / height).max(top + 1);
            (0..width)
                .map(|x| {
                    let left = x * PICTURE_WIDTH / width;
                    let right = ((x + 1) * PICTURE_WIDTH / width).max(left + 1);
                    pick_pixel(&rows[top..bottom], left, right)
                })
                .collect()
        })
        .collect()
}

fn pick_pixel(rows: &[Vec<char>], left: usize, right: usize) -> char {
    rows.iter()
        .flat_map(|row| &row[left..right])
        .copied()
        .find(|pixel| EYES.contains(*pixel))
        .unwrap_or(rows[0][left])
}

fn paint(top: &[char], bottom: &[char]) -> Line<'static> {
    top.iter()
        .zip(bottom)
        .map(|(top, bottom)| match (color(*top), color(*bottom)) {
            (Some(top), Some(bottom)) => Span::from("▀").fg(top).bg(bottom),
            (Some(top), None) => Span::from("▀").fg(top),
            (None, Some(bottom)) => Span::from("▄").fg(bottom),
            (None, None) => Span::from(" "),
        })
        .collect()
}

fn color(pixel: char) -> Option<Color> {
    let index = match pixel {
        '#' => 215,
        'W' => 166,
        '.' => 223,
        'c' => 137,
        'h' | '=' => 180,
        's' => 95,
        'k' => 239,
        'D' => 234,
        'G' => 16,
        'J' => 238,
        'j' => 243,
        'z' => 251,
        '@' => 231,
        'g' => 103,
        'y' => 221,
        'P' => 217,
        'R' => 196,
        'O' => 208,
        'L' => 71,
        'B' => 75,
        'Z' => 117,
        '%' => 80,
        _ => return None,
    };
    Some(Color::Indexed(index))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picture_grows_and_keeps_its_shape() {
        let picture = "#\n".repeat(PICTURE_HEIGHT);

        let rows = scale(&picture, 2 * PICTURE_WIDTH, 100);

        assert_eq!(rows.len(), 2 * PICTURE_HEIGHT);
        assert_eq!(rows[0][..3], ['#', '#', ' ']);
    }

    #[test]
    fn eyes_stay_visible_in_small_window() {
        let picture = "#####D####\n".repeat(PICTURE_HEIGHT);

        for width in 10..PICTURE_WIDTH {
            assert!(scale(&picture, width, 100)[0].contains(&'D'));
        }
    }

    #[test]
    fn two_pixels_share_one_symbol() {
        let line = paint(&['#', ' ', 'D', ' '], &['D', '#', ' ', ' ']);

        assert_eq!(line.to_string(), "▀▄▀ ");
        assert_eq!(line.spans[0].style.fg, color('#'));
        assert_eq!(line.spans[0].style.bg, color('D'));
    }
}
