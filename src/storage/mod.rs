//! Local files: settings and high scores. Writes go to a temporary file that replaces the
//! old one, and unreadable files are set aside so the game always starts.

pub mod scores;
pub mod settings;

use crate::cabinets::CABINETS;
use crate::engine::rules::Ranking;
use scores::ScoreBook;
use serde::Serialize;
use serde::de::DeserializeOwned;
use settings::Settings;
use std::fs;
use std::path::{Path, PathBuf};

const PORTABLE_MARKER: &str = "portable.txt";
const SETTINGS_FILE: &str = "settings.json";
const SCORES_FILE: &str = "scores.json";

pub struct Storage {
    pub dir: PathBuf,
    pub portable: bool,
    pub notice: Option<String>,
}

fn exe_dir() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()?
        .parent()
        .map(Path::to_path_buf)
}

fn installed_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local").join("share")))
        .unwrap_or_else(std::env::temp_dir)
        .join("PHOSPHOR84")
}

impl Storage {
    /// Portable mode is on when `portable.txt` sits next to the executable.
    pub fn locate() -> Storage {
        let portable_dir = exe_dir().filter(|d| d.join(PORTABLE_MARKER).exists());
        match portable_dir {
            Some(d) => Storage {
                dir: d.join("data"),
                portable: true,
                notice: None,
            },
            None => Storage {
                dir: installed_dir(),
                portable: false,
                notice: None,
            },
        }
    }

    /// Folders searched for mods: beside the executable, then in the data folder.
    pub fn mod_folders(&self) -> Vec<PathBuf> {
        exe_dir()
            .map(|d| d.join("mods"))
            .into_iter()
            .chain(std::iter::once(self.dir.join("mods")))
            .collect()
    }

    pub fn at(dir: PathBuf) -> Storage {
        Storage {
            dir,
            portable: false,
            notice: None,
        }
    }

    fn read<T: DeserializeOwned + Default>(&mut self, name: &str) -> T {
        let path = self.dir.join(name);
        let Ok(text) = fs::read_to_string(&path) else {
            return T::default();
        };
        match serde_json::from_str(&text) {
            Ok(v) => v,
            Err(err) => {
                let stamp = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0, |d| d.as_secs());
                let aside = self.dir.join(format!("{name}.corrupt-{stamp}"));
                let _ = fs::rename(&path, &aside);
                self.notice = Some(format!("{name} WAS UNREADABLE AND HAS BEEN RESET"));
                eprintln!("{}: {err}", path.display());
                T::default()
            }
        }
    }

    fn write<T: Serialize>(&mut self, name: &str, value: &T) -> Result<(), String> {
        let json = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
        write_atomic(&self.dir.join(name), json.as_bytes()).map_err(|e| {
            let msg = format!("COULD NOT SAVE {name}: {e}");
            self.notice = Some(msg.clone());
            msg
        })
    }

    pub fn load_settings(&mut self) -> Settings {
        let mut s: Settings = self.read(SETTINGS_FILE);
        s.sanitize();
        s
    }

    pub fn save_settings(&mut self, s: &Settings) -> Result<(), String> {
        self.write(SETTINGS_FILE, s)
    }

    pub fn load_scores(&mut self) -> ScoreBook {
        let mut book: ScoreBook = self.read(SCORES_FILE);
        book.sanitize(ranking_of);
        book
    }

    pub fn save_scores(&mut self, book: &ScoreBook) -> Result<(), String> {
        self.write(SCORES_FILE, book)
    }

    /// Writes a copy of the scores the player can keep; returns its path.
    pub fn export_scores(&mut self, book: &ScoreBook) -> Result<PathBuf, String> {
        let name = format!("scores-export-{}.json", scores::today());
        self.write(&name, book)?;
        Ok(self.dir.join(name))
    }

    /// Moves the data folder between the executable's folder and the user profile.
    pub fn set_portable(
        &mut self,
        on: bool,
        settings: &Settings,
        book: &ScoreBook,
    ) -> Result<(), String> {
        let exe = exe_dir().ok_or("EXECUTABLE FOLDER NOT FOUND")?;
        let marker = exe.join(PORTABLE_MARKER);
        if on {
            fs::write(
                &marker,
                "Delete this file to store PHOSPHOR '84 data in your user profile.\n",
            )
            .map_err(|e| format!("CANNOT WRITE NEXT TO THE GAME: {e}"))?;
            self.dir = exe.join("data");
        } else {
            let _ = fs::remove_file(&marker);
            self.dir = installed_dir();
        }
        self.portable = on;
        self.save_settings(settings)?;
        self.save_scores(book)
    }
}

fn ranking_of(key: &str) -> Ranking {
    for cab in &CABINETS {
        for choice in crate::mods::choices(cab.id) {
            let mode = choice.mode();
            if key.starts_with(&format!("{}/{}", cab.key, mode.key)) {
                return mode.ranking;
            }
        }
    }
    Ranking::Score
}

pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path)
}
