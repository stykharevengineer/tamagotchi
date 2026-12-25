use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::Path;

use pet_core::{Look, Species, Stage};

pub const PICTURE_WIDTH: usize = 44;
pub const PICTURE_HEIGHT: usize = 13;

const FRAME_SEPARATOR: &str = "---\n";
const STAGES: [Stage; 3] = [Stage::Egg, Stage::Baby, Stage::Adult];
const SCENES: [Scene; 7] = [
    Scene::Idle(Look::Happy),
    Scene::Idle(Look::Sad),
    Scene::Idle(Look::Hungry),
    Scene::Idle(Look::Sleeping),
    Scene::Idle(Look::Dead),
    Scene::Eating,
    Scene::Playing,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scene {
    Idle(Look),
    Eating,
    Playing,
}

pub struct Art {
    animations: HashMap<String, Vec<String>>,
    unknown: String,
}

impl Art {
    pub fn load(folder: &Path) -> io::Result<Self> {
        let mut animations = HashMap::new();
        for species in Species::ALL {
            if species.is_available() {
                load_species(folder, species, &mut animations)?;
            }
        }
        let unknown = read_file(&folder.join("unknown.txt"))?;
        Ok(Self {
            animations,
            unknown,
        })
    }

    pub fn picture(&self, species: Species, stage: Stage, scene: Scene, frame: usize) -> &str {
        match self.animations.get(&file_name(species, stage, scene)) {
            Some(frames) => &frames[frame % frames.len()],
            None => &self.unknown,
        }
    }
}

fn load_species(
    folder: &Path,
    species: Species,
    animations: &mut HashMap<String, Vec<String>>,
) -> io::Result<()> {
    for stage in STAGES {
        for scene in SCENES {
            let name = file_name(species, stage, scene);
            let frames = load_frames(&folder.join(&name))?;
            animations.insert(name, frames);
        }
    }
    Ok(())
}

fn load_frames(path: &Path) -> io::Result<Vec<String>> {
    let frames = read_file(path)?
        .split(FRAME_SEPARATOR)
        .map(String::from)
        .collect();
    Ok(frames)
}

fn read_file(path: &Path) -> io::Result<String> {
    let text = fs::read_to_string(path)
        .map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", path.display())))?;
    Ok(text.replace('\r', ""))
}

fn file_name(species: Species, stage: Stage, scene: Scene) -> String {
    let species = match species {
        Species::Capybara => "kapibara",
        Species::Stitch => "stitch",
        Species::Meerkat => "surikat",
        Species::Otter => "vydra",
    };
    let stage = match stage {
        Stage::Egg => "egg",
        Stage::Baby => "baby",
        Stage::Adult => "adult",
    };
    let scene = match scene {
        Scene::Idle(Look::Happy) => "happy",
        Scene::Idle(Look::Sad) => "sad",
        Scene::Idle(Look::Hungry) => "hungry",
        Scene::Idle(Look::Sleeping) => "sleeping",
        Scene::Idle(Look::Dead) => "dead",
        Scene::Eating => "eating",
        Scene::Playing => "playing",
    };
    format!("{species}/{stage}/{scene}.txt")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_pictures_have_the_same_height() {
        let art = Art::load(Path::new("assets")).unwrap();

        assert_eq!(art.unknown.lines().count(), PICTURE_HEIGHT);
        for frames in art.animations.values() {
            for frame in frames {
                assert_eq!(frame.lines().count(), PICTURE_HEIGHT);
            }
        }
    }

    #[test]
    fn missing_folder_returns_error() {
        assert!(Art::load(Path::new("assets/nothing")).is_err());
    }
}
