use super::*;
use rune::{Env, Runtime};
use std::{os::unix::fs::PermissionsExt, path::Path, time::SystemTime};

struct Sandbox(PathBuf);

impl Sandbox {
    fn new() -> Self {
        let name = format!(
            "splatter test {} {}",
            std::process::id(),
            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let dir = std::env::temp_dir().join(name);
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }

    fn config(&self) -> Config {
        let prefix = self.0.join("prefix with spaces");
        let dir = prefix.join("drive_c/Program Files (x86)/Battle.net");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("Battle.net.exe"), []).unwrap();
        let umu = self.0.join("umu-run");
        fs::write(
            &umu,
            r#"#!/bin/sh
printf '%s\n' "$WINEPREFIX" "$PROTONPATH" "$GAMEID" "$#" "$@" > "$WINEPREFIX/args"
"#,
        )
        .unwrap();
        fs::set_permissions(&umu, fs::Permissions::from_mode(0o700)).unwrap();
        Config {
            prefix,
            umu,
            ..Config::default()
        }
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn every_game_uses_one_shortcut_argument_and_the_same_client() {
    let dir = Sandbox::new();
    let cfg = dir.config();
    for (i, id) in ["WoW", "Fen", "Pro", "WTCG", "S2", "Hero"]
        .iter()
        .enumerate()
    {
        let status = cfg.command(&Target::Game(i)).unwrap().status().unwrap();
        assert!(status.success());
        let args = fs::read_to_string(cfg.prefix.join("args")).unwrap();
        assert_eq!(
            args,
            format!(
                "{}\nGE-Proton\numu-default\n2\n{}\n--exec=launch {id}\n",
                cfg.prefix.display(),
                cfg.find_client().unwrap().display()
            )
        );
    }
    assert!(cfg.command(&Target::Game(usize::MAX)).is_err());
}

#[test]
fn installer_and_social_launch_have_no_game_arguments() {
    let dir = Sandbox::new();
    let mut cfg = dir.config();
    let proton = dir.0.join("GE-Proton local");
    fs::create_dir(&proton).unwrap();
    std::os::unix::fs::symlink(&cfg.umu, proton.join("proton")).unwrap();
    cfg.proton = proton.clone();
    let client = cfg.find_client().unwrap();
    let cmd = cfg.command(&Target::Client).unwrap();
    assert_eq!(cmd.get_args().collect::<Vec<_>>(), [client.as_os_str()]);
    assert!(
        cmd.get_envs()
            .any(|(k, v)| k == "PROTONPATH" && v == Some(proton.as_os_str()))
    );
    fs::remove_file(client).unwrap();
    assert!(cfg.command(&Target::Client).is_err());
    let setup = dir.0.join("Battle.net-Setup.exe");
    fs::write(&setup, []).unwrap();
    let cmd = cfg.command(&Target::Installer(setup.clone())).unwrap();
    assert_eq!(cmd.get_args().collect::<Vec<_>>(), [setup.as_os_str()]);
    assert_eq!(cmd.get_current_dir(), Some(dir.0.as_path()));
}

#[test]
fn invalid_paths_fail_before_spawning() {
    let dir = Sandbox::new();
    let mut cfg = dir.config();
    assert!(cfg.command(&Target::Installer(cfg.umu.clone())).is_err());
    cfg.client = Some(cfg.umu.clone());
    assert!(cfg.command(&Target::Client).is_err());
    cfg.client = None;
    cfg.proton = dir.0.clone();
    assert!(cfg.validate().is_err());
    cfg.proton = "GE-Proton".into();
    for path in ["/", "relative", ""] {
        cfg.prefix = path.into();
        assert!(cfg.validate().is_err());
    }
}

#[test]
fn settings_round_trip_and_malformed_input_is_reported() {
    let dir = Sandbox::new();
    let cfg = dir.config();
    let path = dir.0.join("settings/settings.json");
    cfg.save(&path).unwrap();
    assert_eq!(Config::read(&path).unwrap(), cfg);
    fs::write(&path, b"invalid").unwrap();
    assert!(Config::read(&path).is_err());
}

fn desktop(config: Config, path: &Path) -> Runtime<State> {
    let mut rt = Runtime::new(
        State::new(config, path.to_owned()),
        ui::view,
        (960., 680.),
        Env {
            system_dark: true,
            scale: 1.,
        },
    );
    rt.frame(0.);
    rt
}

fn click(rt: &mut Runtime<State>, key: &str) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("Missing {key}"));
    assert!(
        x > 0. && x < 960. && y > 0. && y < 680.,
        "{key} offscreen at {x}, {y}"
    );
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1. / 60.);
}

#[test]
fn library_selection_favorites_and_social_guides_work_at_minimum_size() {
    let dir = Sandbox::new();
    let path = dir.0.join("settings.json");
    let mut rt = desktop(dir.config(), &path);
    click(&mut rt, "all");
    assert!(rt.state.page == Page::Library);
    click(&mut rt, "star-5");
    assert!(rt.find("fav-Hero").is_none());
    click(&mut rt, "game-Hero");
    assert_eq!(rt.state.game, 5);
    click(&mut rt, "guide-2");
    assert_eq!(rt.state.guide, Some(2));
    assert!(rt.state.running.is_empty());
    click(&mut rt, "collapse");
    assert!(!rt.state.social);
    click(&mut rt, "social");
    click(&mut rt, "fav-Fen");
    let saved = Config::read(&path).unwrap();
    assert_eq!(saved.selected, "Fen");
    assert!(!saved.favorites.iter().any(|id| id == "Hero"));
}

#[test]
fn setup_and_play_dispatch_through_the_configured_runner() {
    let dir = Sandbox::new();
    let mut cfg = dir.config();
    let runner = cfg.umu.clone();
    cfg.umu = dir.0.join("missing");
    let mut rt = desktop(cfg, &dir.0.join("settings.json"));
    click(&mut rt, "play");
    assert!(rt.state.page == Page::Settings);
    click(&mut rt, "save");
    assert!(rt.state.notice.is_some());
    assert!(rt.state.running.is_empty());
    rt.state.fields[2] = TextEdit::new(runner.to_string_lossy());
    click(&mut rt, "save");
    assert!(rt.state.ready);
    click(&mut rt, "dismiss");
    click(&mut rt, "play");
    let (target, mut child) = rt.state.running.pop().unwrap_or_else(|| {
        panic!(
            "No launch. Notice {:?}, ready {}, game page {}",
            rt.state.notice,
            rt.state.ready,
            rt.state.page == Page::Game
        )
    });
    assert_eq!(target, Target::Game(0));
    assert!(child.wait().unwrap().success());
    assert!(
        fs::read_to_string(rt.state.config.prefix.join("args"))
            .unwrap()
            .ends_with("--exec=launch WoW\n")
    );
}

#[test]
fn wow_version_is_saved_and_only_changes_wow() {
    let dir = Sandbox::new();
    let path = dir.0.join("settings.json");
    let mut rt = desktop(dir.config(), &path);
    for (key, id) in [
        ("version-Classic", "WoW_wow_classic"),
        ("version-Era", "WoW_wow_classic_era"),
        ("version-Retail", "WoW"),
    ] {
        click(&mut rt, key);
        let cfg = Config::read(&path).unwrap();
        let arg = format!("--exec=launch {id}");
        assert_eq!(
            cfg.command(&Target::Game(0))
                .unwrap()
                .get_args()
                .nth(1)
                .unwrap(),
            arg.as_str()
        );
        assert_eq!(
            cfg.command(&Target::Game(1))
                .unwrap()
                .get_args()
                .nth(1)
                .unwrap(),
            "--exec=launch Fen"
        );
    }
}

#[test]
fn social_button_opens_only_the_official_client() {
    let dir = Sandbox::new();
    let mut rt = desktop(dir.config(), &dir.0.join("settings.json"));
    click(&mut rt, "guide-2");
    click(&mut rt, "social-client");
    let (target, mut child) = rt.state.running.pop().unwrap();
    assert_eq!(target, Target::Client);
    assert!(child.wait().unwrap().success());
    let args = fs::read_to_string(rt.state.config.prefix.join("args")).unwrap();
    assert!(args.ends_with("Battle.net.exe\n"));
    assert!(!args.contains("--exec"));
}

#[test]
fn new_install_uses_the_selected_installer_without_persisting_its_path() {
    let dir = Sandbox::new();
    let mut cfg = dir.config();
    cfg.prefix = dir.0.join("new prefix");
    let settings = dir.0.join("settings.json");
    let mut rt = desktop(cfg, &settings);
    click(&mut rt, "play");
    click(&mut rt, "install");
    assert!(rt.state.running.is_empty());
    let installer = dir.0.join("Battle.net-Setup.exe");
    fs::write(&installer, []).unwrap();
    rt.state.fields[4] = TextEdit::new(installer.to_string_lossy());
    click(&mut rt, "install");
    let (target, mut child) = rt.state.running.pop().unwrap();
    assert_eq!(target, Target::Installer(installer.clone()));
    assert!(child.wait().unwrap().success());
    let args = fs::read_to_string(rt.state.config.prefix.join("args")).unwrap();
    assert_eq!(args.lines().last(), installer.to_str());
    assert!(!fs::read_to_string(settings).unwrap().contains("Setup.exe"));
}

#[test]
fn a_nonempty_unrelated_directory_is_never_used_as_a_prefix() {
    let dir = Sandbox::new();
    let mut cfg = dir.config();
    cfg.prefix = dir.0.clone();
    assert!(cfg.validate().unwrap_err().contains("drive_c"));
}
