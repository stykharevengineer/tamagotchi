mod app;
mod art;
mod game;
mod menu;
mod ui;

use std::error::Error;
use std::io;
use std::path::Path;
use std::process::ExitCode;
use std::thread;
use std::time::Duration;

use pet_core::storage;
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind};
use tokio::sync::mpsc::{self, Receiver};
use tokio::time;

use app::App;
use art::Art;

const SAVE_FILE: &str = "pet.json";
const ART_FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets");
const FRAME_TIME: Duration = Duration::from_millis(400);
const GAME_MINUTE: Duration = Duration::from_secs(1);

#[tokio::main]
async fn main() -> ExitCode {
    match start().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Chyba: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn start() -> Result<(), Box<dyn Error>> {
    let path = Path::new(SAVE_FILE);
    let saved = storage::load(path, storage::current_time()?)?;
    let mut app = App::new(saved);
    let art = Art::load(Path::new(ART_FOLDER))?;

    let mut terminal = ratatui::try_init()?;
    let result = run(&mut terminal, &mut app, &art).await;
    ratatui::try_restore()?;

    if let Some(pet) = app.pet() {
        storage::save(path, pet, storage::current_time()?)?;
    }
    result?;
    Ok(())
}

async fn run(terminal: &mut DefaultTerminal, app: &mut App, art: &Art) -> io::Result<()> {
    let mut keys = read_keys();
    let mut animation = time::interval(FRAME_TIME);
    let mut clock = time::interval(GAME_MINUTE);

    while app.running {
        terminal.draw(|frame| ui::draw(frame, app, art))?;

        tokio::select! {
            key = keys.recv() => match key {
                Some(key) => app.handle_key(key),
                None => app.running = false,
            },
            _ = animation.tick() => app.next_frame(),
            _ = clock.tick() => app.pass_minute(),
        }
    }
    Ok(())
}

fn read_keys() -> Receiver<KeyCode> {
    let (sender, receiver) = mpsc::channel(16);
    thread::spawn(move || {
        while let Ok(event) = event::read() {
            if let Event::Key(key) = event
                && key.kind == KeyEventKind::Press
                && sender.blocking_send(key.code).is_err()
            {
                return;
            }
        }
    });
    receiver
}
