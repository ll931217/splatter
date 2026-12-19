use std::{
    env, fs, io,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use serde::{Deserialize, Serialize};

use crate::catalog::GAMES;

#[derive(Serialize, Deserialize, Clone, Copy, Default, Debug, PartialEq)]
pub enum WowVersion {
    #[default]
    Retail,
    Classic,
    Era,
}

impl WowVersion {
    fn code(self) -> &'static str {
        match self {
            Self::Retail => "WoW",
            Self::Classic => "WoW_wow_classic",
            Self::Era => "WoW_wow_classic_era",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Config {
    pub prefix: PathBuf,
    pub client: Option<PathBuf>,
    pub umu: PathBuf,
    pub proton: PathBuf,
    pub favorites: Vec<String>,
    pub selected: String,
    #[serde(default)]
    pub wow_version: WowVersion,
}

fn home() -> PathBuf {
    env::var_os("HOME").map(PathBuf::from).unwrap_or_default()
}

fn xdg(var: &str, fallback: &str) -> PathBuf {
    env::var_os(var)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| home().join(fallback))
        .join("splatter")
}

impl Default for Config {
    fn default() -> Self {
        Self {
            prefix: xdg("XDG_DATA_HOME", ".local/share").join("battlenet"),
            client: None,
            umu: "umu-run".into(),
            proton: "GE-Proton".into(),
            favorites: GAMES.iter().map(|g| g.id.to_string()).collect(),
            selected: GAMES[0].id.into(),
            wow_version: WowVersion::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Target {
    Client,
    Game(usize),
    Installer(PathBuf),
}

fn executable(path: &Path) -> bool {
    path.metadata()
        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

impl Config {
    pub fn path() -> PathBuf {
        xdg("XDG_CONFIG_HOME", ".config").join("settings.json")
    }

    pub fn read(path: &Path) -> io::Result<Self> {
        match fs::read(path) {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        fs::create_dir_all(path.parent().unwrap())?;
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        fs::rename(tmp, path)
    }

    pub fn find_umu(&self) -> Option<PathBuf> {
        if self.umu.is_absolute() {
            return executable(&self.umu).then(|| self.umu.clone());
        }
        if self.umu != Path::new("umu-run") {
            return None;
        }
        env::split_paths(&env::var_os("PATH")?)
            .filter(|p| p.is_absolute())
            .map(|dir| dir.join("umu-run"))
            .find(|p| executable(p))
    }

    pub fn find_client(&self) -> Option<PathBuf> {
        if let Some(p) = &self.client {
            return (p.is_absolute() && p.is_file() && client_name(p)).then(|| p.clone());
        }
        ["Program Files (x86)", "Program Files"]
            .into_iter()
            .flat_map(|dir| {
                ["Battle.net.exe", "Battle.net Launcher.exe"].map(|file| {
                    self.prefix
                        .join("drive_c")
                        .join(dir)
                        .join("Battle.net")
                        .join(file)
                })
            })
            .find(|p| p.is_file())
    }

    pub fn validate(&self) -> Result<(), String> {
        if !self.prefix.is_absolute()
            || self.prefix.parent().is_none()
            || self.prefix == home()
            || self.prefix.is_file()
        {
            return Err("Choose an absolute path to a dedicated Wine prefix.".into());
        }
        if self.prefix.is_dir()
            && !self.prefix.join("drive_c").is_dir()
            && fs::read_dir(&self.prefix)
                .map_err(|e| e.to_string())?
                .next()
                .is_some()
        {
            return Err("Choose an empty folder or a Wine prefix containing drive_c.".into());
        }
        if self
            .client
            .as_ref()
            .is_some_and(|p| !client_name(p) || !p.is_absolute() || !p.is_file())
        {
            return Err("Choose Battle.net.exe or Battle.net Launcher.exe, or clear the field for auto-detection.".into());
        }
        if self.umu != Path::new("umu-run") && (!self.umu.is_absolute() || !executable(&self.umu)) {
            return Err("Choose an executable umu-run file or use umu-run from PATH.".into());
        }
        if self.proton != Path::new("GE-Proton")
            && (!self.proton.is_absolute() || !executable(&self.proton.join("proton")))
        {
            return Err("Select a GE-Proton directory containing the proton executable.".into());
        }
        Ok(())
    }

    pub fn command(&self, target: &Target) -> Result<Command, String> {
        self.validate()?;
        let runner = self
            .find_umu()
            .ok_or("Install umu-launcher or set the full path to umu-run.")?;
        let program = match target {
            Target::Installer(path) => {
                let name = path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_lowercase();
                if !path.is_absolute()
                    || !path.is_file()
                    || !name.starts_with("battle.net-setup")
                    || !name.ends_with(".exe")
                {
                    return Err(
                        "Select the Battle.net-Setup.exe file downloaded from Blizzard.".into(),
                    );
                }
                path.clone()
            }
            _ => self
                .find_client()
                .ok_or("Locate or install Battle.net in Launcher settings.")?,
        };
        let mut cmd = Command::new(runner);
        cmd.env("WINEPREFIX", &self.prefix)
            .env("PROTONPATH", &self.proton)
            .env("GAMEID", "umu-default")
            .env("PROTON_VERB", "waitforexitandrun")
            .current_dir(program.parent().unwrap())
            .stdin(Stdio::null())
            .arg(program);
        if let Target::Game(i) = target {
            let game = GAMES.get(*i).ok_or("Unknown game")?;
            let id = if game.id == "WoW" {
                self.wow_version.code()
            } else {
                game.id
            };
            cmd.arg(format!("--exec=launch {id}"));
        }
        Ok(cmd)
    }
}

fn client_name(p: &Path) -> bool {
    let name = p.file_name().unwrap_or_default().to_string_lossy();
    ["Battle.net.exe", "Battle.net Launcher.exe"]
        .iter()
        .any(|n| n.eq_ignore_ascii_case(&name))
}
