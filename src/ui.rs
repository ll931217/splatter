use super::*;
use crate::icons::*;
use rune::{
    Color, Cursor, Cx, El, FileDialogOptions, Icon, SurfaceFit, TextStyle, col, el, icon, row,
    spacer, text, text_input,
};

const BG: u32 = 0x10151e;
const BAR: u32 = 0x191f2b;
const PANEL_BG: u32 = 0x151b26;
const BUTTON: u32 = 0x283346;
const WHITE: u32 = 0xf6f8ff;
const LIGHT: u32 = 0xc4cddd;
const MUTED: u32 = 0x96a6be;
const BLUE: u32 = 0x4ebaff;
const PRIMARY: u32 = 0x0875dc;
const LINE: u32 = 0x2a3444;

fn c(hex: u32) -> Color {
    Color::srgb(hex)
}
fn label(s: impl rune::IntoTextStr, size: f32, weight: f32, color: u32) -> El {
    text(s).font(TextStyle::new(size, weight)).color(c(color))
}
fn glyph(i: &'static Icon, size: f32, color: u32) -> El {
    icon(i, size).color(c(color))
}
fn control(key: impl Into<String>, name: &str) -> El {
    row()
        .key(key.into())
        .role("button")
        .label(name)
        .focusable(true)
        .cursor(Cursor::Pointer)
        .center()
        .gap(9.)
        .radius(5.)
        .hover(Color::WHITE.alpha(0.09))
        .press(Color::BLACK.alpha(0.18))
}
fn button(key: &str, name: &'static str, primary: bool) -> El {
    control(key, name)
        .px(16.)
        .h(40.)
        .fill(c(if primary { PRIMARY } else { BUTTON }))
        .child(label(name, 14., 620., WHITE))
}
fn tool(key: &str, name: &str, i: &'static Icon) -> El {
    control(key, name)
        .help(name)
        .size(36., 36.)
        .child(glyph(i, 19., LIGHT))
}
fn link(key: &str, name: &'static str, url: &'static str) -> El {
    control(key, name)
        .h(34.)
        .gap(5.)
        .px(7.)
        .child(label(name, 14., 560., LIGHT))
        .child(glyph(&ARROW, 13., MUTED))
        .on_press(move |s: &mut State, tx: &mut Tx| {
            if let Err(e) = tx.open_url(url) {
                s.notice = Some(format!("Can't open browser ({e})"));
            }
        })
}
fn rule() -> El {
    el().h(1.).fill(c(LINE))
}
fn divider() -> El {
    el().w(1.).h(25.).fill(c(LINE))
}
fn layer() -> El {
    el().pin(Some(0.), Some(0.), Some(0.), Some(0.))
}
fn art(s: &State, index: usize) -> El {
    el().pixels_fit(s.images[index].pixels(), SurfaceFit::Fill)
}
fn header(s: &State) -> El {
    let active = s.page != Page::Settings;
    let games = control("games", "Games")
        .h_full()
        .px(11.)
        .child(glyph(&GAMEPAD, 21., if active { BLUE } else { LIGHT }))
        .child(label("Games", 16., 660., WHITE))
        .on_press(|s: &mut State| {
            s.page = Page::Game;
            s.notice = None;
        });
    row()
        .h(64.)
        .center_y()
        .px(22.)
        .gap(16.)
        .fill(c(BAR))
        .child(
            row()
                .center_y()
                .gap(7.)
                .child(glyph(&LOGO, 32., BLUE))
                .child(label("Splatter", 21., 760., WHITE)),
        )
        .child(divider())
        .child(if active {
            games.child(
                el().pin(Some(6.), None, Some(6.), Some(0.))
                    .h(3.)
                    .fill(c(BLUE)),
            )
        } else {
            games
        })
        .child(link("shop", "Shop", "https://shop.battle.net/"))
        .child(link("news", "News", "https://news.blizzard.com/"))
        .child(spacer())
        .child(tool("settings", "Launcher settings", &SETTINGS).on_press(State::settings))
        .child(divider())
        .child(
            control("account", "Battle.net account")
                .h(42.)
                .px(6.)
                .child(
                    el().size(33., 33.)
                        .radius(17.)
                        .center()
                        .fill(c(0x354359))
                        .child(glyph(&PERSON, 20., LIGHT)),
                )
                .child(label("Account", 14., 600., WHITE))
                .child(glyph(&ARROW, 14., MUTED))
                .on_press(|s: &mut State, tx: &mut Tx| {
                    if let Err(err) = tx.open_url("https://account.battle.net/") {
                        s.notice = Some(err.to_string());
                    }
                }),
        )
        .child(
            tool("social", "Toggle social panel", &PANEL)
                .on_press(|s: &mut State| s.social = !s.social),
        )
}

fn favorites(s: &State) -> El {
    let mut bar = row()
        .h(70.)
        .px(23.)
        .gap(14.)
        .center_y()
        .fill(c(PANEL_BG))
        .child(
            control("all", "All Games")
                .h(38.)
                .px(13.)
                .fill(c(BUTTON))
                .child(glyph(&GRID, 16., LIGHT))
                .child(label("All Games", 14., 600., WHITE))
                .on_press(|s: &mut State| s.page = Page::Library),
        )
        .child(divider());
    for id in &s.config.favorites {
        let Some((i, game)) = GAMES.iter().enumerate().find(|(_, g)| g.id == id) else {
            continue;
        };
        let active = s.page == Page::Game && i == s.game;
        let mut item = control(format!("fav-{id}"), game.name)
            .help(game.name)
            .size(48., 57.)
            .child(
                el().size(46., 46.)
                    .radius(23.)
                    .center()
                    .border(2., if active { c(BLUE) } else { Color::TRANSPARENT })
                    .child(art(s, i).size(38., 38.).radius(19.)),
            )
            .on_press(move |s: &mut State| s.select(i));
        if active {
            item = item.child(
                el().absolute(8., 60.)
                    .size(32., 3.)
                    .radius(2.)
                    .fill(c(BLUE)),
            );
        }
        bar = bar.child(item);
    }
    bar.child(
        tool("edit-favorites", "Manage favorites", &PLUS)
            .on_press(|s: &mut State| s.page = Page::Library),
    )
    .child(spacer())
    .child(
        control("client", "Open Battle.net")
            .px(12.)
            .h(38.)
            .child(glyph(&OUT, 16., MUTED))
            .child(label("Open Battle.net", 14., 560., LIGHT))
            .on_press(|s: &mut State| s.open(Target::Client)),
    )
}

fn star(s: &State, i: usize) -> El {
    let pinned = s.config.favorites.iter().any(|id| id == GAMES[i].id);
    let name = if pinned {
        "Remove from favorites"
    } else {
        "Add to favorites"
    };
    control(format!("star-{i}"), name)
        .size(36., 36.)
        .help(name)
        .child(glyph(
            if pinned { &PINNED } else { &STAR },
            19.,
            if pinned { 0xffcb60 } else { LIGHT },
        ))
        .on_press(move |s: &mut State| s.favorite(i))
}

fn version_picker(s: &State) -> El {
    use launch::WowVersion::{Classic, Era, Retail};
    if !s.ready || GAMES[s.game].id != "WoW" {
        return el();
    }
    let mut versions = row().gap(3.).h(44.).items_start();
    for (name, version) in [
        ("Retail", Retail),
        ("Classic", Classic),
        ("Classic Era", Era),
    ] {
        let active = s.config.wow_version == version;
        versions = versions.child(
            control(format!("version-{version:?}"), name)
                .h(33.)
                .px(12.)
                .fill(c(if active { 0x214768 } else { BAR }))
                .child(label(name, 13., 610., if active { BLUE } else { LIGHT }))
                .on_press(move |s: &mut State| {
                    s.config.wow_version = version;
                    s.persist_library();
                }),
        );
    }
    versions
}

fn game_page(s: &State, w: f32, h: f32) -> El {
    let game = &GAMES[s.game];
    let compact = w < 790. || h < 600.;
    let pad = if compact { 25. } else { 38. };
    let title_size = if compact { 39. } else { 51. };
    let (a, b) = match s.game {
        0 => ("World of", "Warcraft"),
        5 => ("Heroes of", "the Storm"),
        _ => (game.name, ""),
    };
    let mut title = col().child(label(a, title_size, 790., WHITE));
    if !b.is_empty() {
        title = title.child(label(b, title_size, 790., WHITE));
    }
    let (action, icon) = if s.ready {
        ("Play", &PLAY)
    } else {
        ("Set up Battle.net", &DOWNLOAD)
    };
    let launch = control("play", action)
        .h(54.)
        .w(if compact { 201. } else { 229. })
        .fill(c(PRIMARY))
        .hover_fill(c(0x1789ed))
        .child(glyph(icon, 21., WHITE))
        .child(label(action, 17., 670., WHITE))
        .on_press(|s: &mut State| {
            if s.ready {
                s.open(Target::Game(s.game))
            } else {
                s.settings()
            }
        });
    let hero = col()
        .grow(1.)
        .min_h(0.)
        .fill(c(BG))
        .clip_soft(0.)
        .child(art(s, s.game).pin(Some(w * 0.14), Some(0.), Some(0.), Some(0.)))
        .child(layer().linear_gradient(
            std::f32::consts::FRAC_PI_2,
            [
                (0., c(BG)),
                (0.14, c(BG)),
                (0.34, c(BG).alpha(0.84)),
                (0.63, c(BG).alpha(0.03)),
                (1., c(BG).alpha(0.06)),
            ],
        ))
        .child(layer().linear_gradient(
            std::f32::consts::PI,
            [
                (0., c(BG).alpha(0.12)),
                (0.52, c(BG).alpha(0.)),
                (1., c(BG)),
            ],
        ))
        .child(
            col()
                .w_full()
                .h_full()
                .padding(pad)
                .items_start()
                .child(
                    row()
                        .center_y()
                        .gap(7.)
                        .child(label(game.genre.to_uppercase(), 12., 730., BLUE))
                        .child(star(s, s.game)),
                )
                .child(el().h(6.))
                .child(title)
                .child(el().h(13.))
                .child(
                    row()
                        .center_y()
                        .gap(4.)
                        .child(link("site", "Game site", game.site))
                        .child(divider())
                        .child(link("forums", "Forums", game.forums)),
                )
                .child(spacer())
                .child(version_picker(s))
                .child(
                    row().center_y().gap(9.).child(launch).child(
                        tool("options", "Launcher settings", &SETTINGS)
                            .size(54., 54.)
                            .fill(c(BUTTON))
                            .on_press(State::settings),
                    ),
                )
                .child(el().h(12.))
                .child(label("UMU   •   GE-Proton", 12., 550., MUTED)),
        );
    let mut tiles = row().gap(13.).h(if compact { 104. } else { 131. });
    let count = if w < 840. { 4 } else { 5 };
    for (i, g) in GAMES
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != s.game)
        .take(count)
    {
        let width = (w - pad * 2. - 13. * (count - 1) as f32) / count as f32;
        tiles = tiles.child(
            control(format!("more-{}", g.id), g.name)
                .w(width)
                .h_full()
                .clip_rounded(7.)
                .child(art(s, i).pin(Some(0.), Some(0.), Some(0.), Some(0.)))
                .child(layer().linear_gradient(
                    std::f32::consts::PI,
                    [
                        (0., Color::TRANSPARENT),
                        (0.4, c(BG).alpha(0.08)),
                        (1., c(0x050810).alpha(0.96)),
                    ],
                ))
                .child(
                    label(g.name, if width < 155. { 12. } else { 14. }, 660., WHITE).pin(
                        Some(10.),
                        None,
                        Some(5.),
                        Some(11.),
                    ),
                )
                .child(
                    layer()
                        .radius(7.)
                        .border(1., Color::WHITE.alpha(0.13))
                        .hover_fill(Color::WHITE.alpha(0.1)),
                )
                .on_press(move |s: &mut State| s.select(i)),
        );
    }
    col().w(w).child(hero).child(
        col()
            .px(pad)
            .gap(15.)
            .child(label("More games", 18., 680., WHITE))
            .child(tiles)
            .child(el().h(12.)),
    )
}

fn library(s: &State, w: f32, h: f32) -> El {
    let mut body = col().w(w).padding(26.).gap(16.).child(
        row()
            .center_y()
            .child(label("All Games", 26., 720., WHITE))
            .child(spacer())
            .child(label("Star a game to pin it above", 13., 500., MUTED)),
    );
    for (r, games) in GAMES.chunks(3).enumerate() {
        let mut line = row().gap(16.);
        for (j, game) in games.iter().enumerate() {
            let i = r * 3 + j;
            let width = (w - 84.) / 3.;
            let tile = col()
                .w(width)
                .radius(8.)
                .clip_rounded(8.)
                .fill(c(BAR))
                .child(
                    control(format!("game-{}", game.id), game.name)
                        .w_full()
                        .h(((h - 213.) / 2.).min(245.))
                        .child(art(s, i).w_full().h_full())
                        .on_press(move |s: &mut State| s.select(i)),
                )
                .child(
                    row()
                        .center_y()
                        .px(6.)
                        .h(50.)
                        .child(
                            control(format!("name-{}", game.id), game.name)
                                .px(5.)
                                .h(36.)
                                .child(label(
                                    game.name,
                                    if width < 220. { 13. } else { 15. },
                                    650.,
                                    WHITE,
                                ))
                                .on_press(move |s: &mut State| s.select(i)),
                        )
                        .child(spacer())
                        .child(star(s, i)),
                );
            line = line.child(tile);
        }
        body = body.child(line);
    }
    body
}

fn sidebar(s: &State, w: f32, h: f32) -> El {
    let mut panel = col()
        .w(w)
        .fill(c(PANEL_BG))
        .px(18.)
        .gap(if h < 620. { 6. } else { 13. })
        .child(
            row()
                .h(58.)
                .center_y()
                .gap(10.)
                .child(glyph(&PEOPLE, 20., BLUE))
                .child(label("Social", 18., 660., WHITE))
                .child(spacer())
                .child(
                    tool("collapse", "Hide social panel", &CLOSE)
                        .on_press(|s: &mut State| s.social = false),
                ),
        )
        .child(rule())
        .child(el().h(5.))
        .child(label("Connect with friends", 16., 660., WHITE))
        .child(
            label(
                "Sign in through the official Battle.net app to use social features.",
                14.,
                440.,
                MUTED,
            )
            .wrap(),
        )
        .child(
            button("social-client", "Open Battle.net", false)
                .child(glyph(&OUT, 15., LIGHT))
                .on_press(|s: &mut State| s.open(Target::Client)),
        )
        .child(el().h(6.))
        .child(rule());
    let sections = [
        (
            "Friends & presence",
            &PEOPLE,
            "Use the friends list in Battle.net to add a BattleTag, accept requests or invite friends. Select your avatar to change your status.",
        ),
        (
            "Chats & groups",
            &CHAT,
            "Select a friend to send a message. Open the social window in Battle.net to start a group or manage conversations.",
        ),
        (
            "Voice chat",
            &HEADSET,
            "Open a chat or group in Battle.net and select the voice control. Choose your microphone and output in Battle.net settings. Check Linux audio routing if the mic is missing.",
        ),
    ];
    for (i, (name, ic, help)) in sections.into_iter().enumerate() {
        let active = s.guide == Some(i);
        panel = panel.child(
            control(format!("guide-{i}"), name)
                .h(34.)
                .px(5.)
                .gap(12.)
                .child(glyph(ic, 18., if active { BLUE } else { MUTED }))
                .child(label(name, 14., 570., LIGHT))
                .child(spacer())
                .child(glyph(if active { &DOWN } else { &RIGHT }, 14., MUTED))
                .on_press(move |s: &mut State| s.guide = (!active).then_some(i)),
        );
        if active {
            panel = panel.child(label(help, 13., 450., LIGHT).wrap());
        }
    }
    panel
        .child(spacer())
        .child(rule())
        .child(link(
            "support",
            "Battle.net Support",
            "https://support.battle.net/",
        ))
        .child(el().h(2.))
}

fn browse(tx: &mut Tx, i: usize) {
    let dialog = FileDialogOptions {
        title: FIELDS[i].into(),
        ..Default::default()
    };
    let picked = move |s: &mut State, result: rune::FileDialogResult, _: &mut Tx| match result {
        Ok(Some(path)) => s.fields[i] = TextEdit::new(path.to_string_lossy()),
        Ok(None) => {}
        Err(err) => {
            s.notice = Some(format!(
                "File picker failed ({err}). Enter the path manually."
            ))
        }
    };
    if i == 0 || i == 3 {
        tx.open_folder(dialog, picked);
    } else {
        tx.open_file(dialog, picked);
    }
}
const FIELDS: [&str; 5] = [
    "Wine prefix",
    "Battle.net executable",
    "UMU launcher",
    "GE-Proton",
    "Installer (optional)",
];
fn settings(s: &State, w: f32) -> El {
    let title = row()
        .center_y()
        .child(label("Launcher settings", 24., 710., WHITE))
        .child(spacer())
        .child(
            tool("close", "Close settings", &CLOSE).on_press(|s: &mut State| {
                s.page = Page::Game;
                s.notice = None;
            }),
        );
    let links = row().center_y().gap(10.)
        .child(link("get-umu","Get UMU","https://github.com/Open-Wine-Components/umu-launcher/releases"))
        .child(link("download","Get Battle.net for Windows","https://download.battle.net/en-us/desktop"))
        .child(link("terms","Blizzard EULA","https://www.blizzard.com/en-us/legal/08b946df-660a-40e4-a072-1fbde65173b1/blizzard-end-user-license-agreement"));
    let warning =
        "Use a dedicated prefix and trusted installers. Linux compatibility is unofficial.";
    let mut body = col()
        .w(w)
        .padding(24.)
        .gap(9.)
        .child(title)
        .child(label(warning, 14., 450., LIGHT).wrap())
        .child(links)
        .child(rule());
    for (i, title) in FIELDS.iter().enumerate() {
        let field = text_input(&s.fields[i], TextStyle::new(14., 450.).lh(24.))
            .single_line()
            .label(*title)
            .key(format!("path-{i}"))
            .color(c(WHITE))
            .grow(1.)
            .min_w(0.)
            .h(39.)
            .px(11.)
            .py(7.)
            .radius(5.)
            .border(1., c(0x364458))
            .fill(c(0x0d121b))
            .placeholder(
                match i {
                    1 => "Auto-detect in this prefix",
                    4 => "Choose Battle.net-Setup.exe for a new installation",
                    _ => "Absolute path",
                },
                c(MUTED),
            )
            .on_edit(move |s: &mut State| &mut s.fields[i]);
        body = body.child(
            row()
                .center_y()
                .gap(9.)
                .child(label(*title, 14., 560., LIGHT).w(159.))
                .child(field)
                .child(
                    tool(
                        &format!("browse-{i}"),
                        &format!("Browse for {title}"),
                        &FOLDER,
                    )
                    .fill(c(BUTTON))
                    .on_press(move |_: &mut State, tx: &mut Tx| browse(tx, i)),
                ),
        );
    }
    let note = "Use “umu-run” to search PATH and “GE-Proton” for automatic downloads. Leave the executable blank for a new installation.";
    let actions = row()
        .gap(10.)
        .child(button("install", "Save & run installer", false).on_press(State::install))
        .child(spacer())
        .child(
            button("defaults", "Reset fields", false).on_press(|s: &mut State| {
                s.fields = State::fields_for(&Config::default());
                s.notice = None;
            }),
        )
        .child(button("save", "Save settings", true).on_press(State::save_settings));
    body.child(label(note, 13., 450., MUTED).wrap())
        .child(rule())
        .child(actions)
}

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let (width, height) = cx.window_size();
    let side = if s.social && s.page != Page::Settings {
        (width * 0.22).clamp(248., 312.)
    } else {
        0.
    };
    let w = width - side;
    let h = height - 135.;
    let mut content = row().grow(1.).min_h(0.).child(match s.page {
        Page::Game => game_page(s, w, h).key("detail-page"),
        Page::Library => library(s, w, h).key("library-page"),
        Page::Settings => settings(s, w).key("settings-page"),
    });
    if side > 0. {
        content = content.child(sidebar(s, side, h).key("sidebar"));
    }
    let mut root = col()
        .w_full()
        .h_full()
        .fill(c(BG))
        .child(header(s))
        .child(rule())
        .child(favorites(s))
        .child(content);
    if let Some(msg) = &s.notice {
        root = root.child(
            row()
                .key("notice")
                .role("status")
                .pin(Some(20.), None, Some(side + 20.), Some(16.))
                .center_y()
                .gap(12.)
                .padding(10.)
                .radius(7.)
                .fill(c(0x233147))
                .border(1., c(0x48617e))
                .child(glyph(&GLOBE, 19., BLUE))
                .child(
                    label(msg.clone(), 14., 550., WHITE)
                        .wrap()
                        .grow(1.)
                        .min_w(0.),
                )
                .child(
                    tool("dismiss", "Dismiss", &CLOSE).on_press(|s: &mut State| s.notice = None),
                ),
        );
    }
    root
}
