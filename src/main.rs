#![forbid(unsafe_code)]

mod catalog;
mod icons;
mod launch;
#[cfg(test)]
mod tests;
mod ui;

use std::{fs, path::PathBuf, process::Child, sync::Arc, time::Duration};

use catalog::GAMES;
use launch::{Config, Target};
use rune::{AppSpec, Image, ImageCache, TextEdit, Tx};

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Game,
    Library,
    Settings,
}

struct State {
    config: Config,
    config_file: PathBuf,
    page: Page,
    game: usize,
    images: Vec<Image>,
    social: bool,
    guide: Option<usize>,
    fields: [TextEdit; 5],
    ready: bool,
    running: Vec<(Target, Child)>,
    notice: Option<String>,
}

impl State {
    fn load() -> Self {
        let path = Config::path();
        match Config::read(&path) {
            Ok(config) => Self::new(config, path),
            Err(err) => {
                // Don't overwrite unreadable settings just by browsing games.
                let mut state = Self::new(Config::default(), PathBuf::new());
                state.notice = Some(format!(
                    "Can't load settings ({err}). Save settings to replace the file."
                ));
                state
            }
        }
    }

    fn new(config: Config, config_file: PathBuf) -> Self {
        let cache = ImageCache::new(Arc::new(|| {}));
        let images: Vec<_> = GAMES.iter().map(|game| cache.load(game.image)).collect();
        for image in &images {
            image.wait().expect("embedded cover art");
        }
        let game = GAMES
            .iter()
            .position(|g| g.id == config.selected)
            .unwrap_or(0);
        Self {
            fields: Self::fields_for(&config),
            ready: config.find_client().is_some() && config.find_umu().is_some(),
            config,
            config_file,
            page: Page::Game,
            game,
            images,
            social: true,
            guide: None,
            running: vec![],
            notice: None,
        }
    }

    fn fields_for(cfg: &Config) -> [TextEdit; 5] {
        [
            &cfg.prefix,
            cfg.client.as_ref().unwrap_or(&PathBuf::new()),
            &cfg.umu,
            &cfg.proton,
            &PathBuf::new(),
        ]
        .map(|p| TextEdit::new(p.to_string_lossy()))
    }

    fn settings(&mut self) {
        self.page = Page::Settings;
        self.fields = Self::fields_for(&self.config);
        self.notice = None;
    }

    fn save_fields(&mut self) -> bool {
        let [prefix, client, umu, proton, _] = self
            .fields
            .each_ref()
            .map(|field| PathBuf::from(field.text.trim()));
        let cfg = Config {
            prefix,
            client: (!client.as_os_str().is_empty()).then_some(client),
            umu,
            proton,
            ..self.config.clone()
        };
        if let Err(msg) = cfg.validate() {
            self.notice = Some(msg);
            return false;
        }
        let path = if self.config_file.as_os_str().is_empty() {
            Config::path()
        } else {
            self.config_file.clone()
        };
        if let Err(err) = cfg.save(&path) {
            self.notice = Some(format!("Couldn't save settings ({err})"));
            return false;
        }
        self.config_file = path;
        self.config = cfg;
        self.ready = self.config.find_client().is_some() && self.config.find_umu().is_some();
        self.notice = None;
        true
    }

    fn save_settings(&mut self) {
        if !self.save_fields() {
            return;
        }
        self.page = Page::Game;
        self.notice = Some(
            if self.config.find_umu().is_none() {
                "Saved. Install umu-launcher or browse for umu-run."
            } else if !self.ready {
                "Saved. Install Battle.net or locate its executable."
            } else {
                "Launcher settings saved."
            }
            .into(),
        );
    }

    fn install(&mut self) {
        let path = PathBuf::from(self.fields[4].text.trim());
        if path.as_os_str().is_empty() {
            self.notice =
                Some("Choose Blizzard’s Windows installer in the Installer field first.".into());
            return;
        }
        if self.save_fields() {
            self.open(Target::Installer(path));
        }
    }

    fn persist_library(&mut self) {
        if !self.config_file.as_os_str().is_empty()
            && let Err(err) = self.config.save(&self.config_file)
        {
            self.notice = Some(format!("Couldn't save your library ({err})"));
        }
    }

    fn select(&mut self, index: usize) {
        self.page = Page::Game;
        self.game = index;
        self.config.selected = GAMES[index].id.to_string();
        self.notice = None;
        self.persist_library();
    }

    fn favorite(&mut self, index: usize) {
        let ids = &mut self.config.favorites;
        let id = GAMES[index].id;
        if ids.iter().any(|s| s == id) {
            ids.retain(|s| s != id);
        } else {
            ids.push(id.into());
        }
        self.persist_library();
    }

    fn open(&mut self, target: Target) {
        if self.running.iter().any(|(active, _)| {
            matches!(active, Target::Installer(_)) || matches!(target, Target::Installer(_))
        }) {
            self.notice = Some(
                "Close the running Battle.net session before installing or launching again.".into(),
            );
            return;
        }
        let result = self.config.command(&target).and_then(|mut cmd| {
            fs::create_dir_all(&self.config.prefix)
                .and_then(|_| cmd.spawn())
                .map_err(|err| format!("Couldn't start UMU ({err})"))
        });
        match result {
            Err(msg) => {
                if self.page != Page::Settings {
                    self.settings();
                }
                self.notice = Some(msg);
            }
            Ok(child) => {
                self.notice = Some(match target {
                    Target::Client => "Battle.net requested. Use the official window for sign-in and social features.".into(),
                    Target::Installer(_) => "Installer started. Finish setup in the Battle.net window.".into(),
                    Target::Game(i) => format!("Sent {} to Battle.net. Check the official window for updates or sign-in.", GAMES[i].name),
                });
                self.running.push((target, child));
            }
        }
    }

    fn poll(&mut self, _: f64, tx: &mut Tx) -> bool {
        let before = self.running.len();
        self.running
            .retain_mut(|(_, child)| match child.try_wait() {
                Ok(None) => true,
                Ok(Some(status)) => {
                    if !status.success() {
                        self.notice = Some(format!(
                            "UMU stopped ({status}). Check the terminal and launcher settings."
                        ));
                    }
                    false
                }
                Err(err) => {
                    self.notice = Some(format!("Can't check UMU status ({err})"));
                    false
                }
            });
        if !self.running.is_empty() {
            tx.wake_after(Duration::from_millis(750));
        }
        if before != self.running.len() {
            self.ready = self.config.find_client().is_some() && self.config.find_umu().is_some();
            return true;
        }
        false
    }
}

fn main() {
    rune::run(AppSpec {
        min_size: Some((960., 680.)),
        scenes: &[
            ("settings", State::settings),
            ("library", |s| s.page = Page::Library),
            ("voice", |s| s.guide = Some(2)),
            ("diablo", |s| s.game = 1),
        ],
        poll: Some(State::poll),
        on_key: Some(|s, key, _| {
            if key.key == rune::Key::Escape && s.page != Page::Game {
                s.page = Page::Game;
                s.notice = None;
                return true;
            }
            false
        }),
        ..AppSpec::new("Splatter", (1280., 800.), State::load, ui::view)
    });
}
