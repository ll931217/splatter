use rune::Icon;

macro_rules! outline {
    ($name:ident, $path:literal) => {
        pub static $name: Icon = Icon {
            name: concat!("splatter-", stringify!($name)),
            view: 24.,
            body: concat!(r#"<path fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" d=""#, $path, r#""/>"#),
        };
    };
}
outline!(GRID, "M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z");
outline!(OUT, "M9 5H4v15h15v-5M12 12l9-9M13 3h8v8");
outline!(ARROW, "M5 19L19 5M6 5h13v13");
outline!(RIGHT, "M9 5l7 7-7 7");
outline!(DOWN, "M5 9l7 7 7-7");
outline!(PLUS, "M5 12h14M12 5v14");
outline!(CLOSE, "M6 6l12 12M6 18L18 6");
outline!(
    PERSON,
    "M16 8a4 4 0 1 1-8 0 4 4 0 1 1 8 0M4 21v-2a5 5 0 0 1 5-5h6a5 5 0 0 1 5 5v2"
);
outline!(
    PEOPLE,
    "M13 8a4 4 0 1 1-8 0 4 4 0 1 1 8 0M2 20v-1a4 4 0 0 1 4-4h6a4 4 0 0 1 4 4v1M16 4a4 4 0 0 1 0 8M18 15q4 1 4 5"
);
outline!(
    CHAT,
    "M6 4h12q3 0 3 3v8q0 3-3 3H9l-6 4V7q0-3 3-3zM7 10h.4M12 10h.4M17 10h.4"
);
outline!(
    HEADSET,
    "M3 15V11a9 9 0 0 1 18 0v5q0 6-6 6h-3M3 12h4v6H4q-1 0-1-1zM21 12h-4v6h3"
);
outline!(
    SETTINGS,
    "M9 4l1-2h4l1 2 2 1 2-.1 2 3.5-1.5 2v3l1.5 2-2 3.5-2-.1-2 1-1 2h-4l-1-2-2-1-2 .1-2-3.5 1.5-2v-3L3 8.4l2-3.5L7 5zM15.5 12a3.5 3.5 0 1 1-7 0 3.5 3.5 0 1 1 7 0"
);
outline!(FOLDER, "M2 6q0-2 2-2h6l2 3h8q2 0 2 2v9q0 2-2 2H4q-2 0-2-2z");
outline!(
    STAR,
    "M12 2l3 6.5 7 .9-5.2 5 .1.6 1.3 6.5-6.2-3.4-6.2 3.4 1.4-7.1L2 9.4l7-.9z"
);
outline!(DOWNLOAD, "M12 3v12M6 9l6 6 6-6M3 16v5h18v-5");
outline!(
    GAMEPAD,
    "M7 5h10q3 0 4 5l1 7q0 4-3 2l-4-4H9l-4 4q-3 2-3-2l1-7q1-5 4-5zM6 10h4M8 8v4M15 11h.2M18 9h.2"
);
outline!(PANEL, "M3 4h18v16H3zM15 4v16");
outline!(
    GLOBE,
    "M22 12A10 10 0 1 1 2 12a10 10 0 1 1 20 0M2 12h20M12 2q-8 10 0 20 8-10 0-20"
);
pub static PLAY: Icon = Icon {
    name: "splatter-play",
    view: 24.,
    body: r#"<path fill="currentColor" d="M5 3L21 12 5 21Z"/>"#,
};
pub static PINNED: Icon = Icon {
    name: "splatter-pinned",
    view: 24.,
    body: r#"<path fill="currentColor" d="M12 1l3.2 7 7.8 1-5.6 5.6 1.4 7.4-6.8-3.6L5.2 22l1.4-7.4L1 9l7.8-1Z"/>"#,
};
pub static LOGO: Icon = Icon {
    name: "splatter-mark",
    view: 32.,
    body: r#"<path fill="currentColor" d="M12 2h19l-6 7H13l-3 4h17L16 27H1l5-7h10l2-2H0Z"/>"#,
};
