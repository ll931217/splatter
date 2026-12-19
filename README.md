<img src="assets/icon.svg" width="56" height="56" alt="">

# Splatter

Splatter is an unofficial native Linux launcher built in Rust with [Anomaly’s Rune](https://github.com/anomalyco/rune). It starts the official Windows Battle.net app through [UMU](https://github.com/Open-Wine-Components/umu-launcher) and [GE-Proton](https://github.com/GloriousEggroll/proton-ge-custom). Blizzard handles sign-in, game installation, patching, friends, messages, groups and voice in its own window.

![Splatter on first launch](assets/launcher.png)

## Run on Linux

From a graphical session with Rustup, a C linker, Git and Make installed, run

```sh
make run
```

This builds the release executable and uses `umu-run` from your PATH. If missing, Make downloads the [UMU 1.4.4 zipapp](https://github.com/Open-Wine-Components/umu-launcher/releases/tag/1.4.4) into the build directory and verifies the archive’s SHA-256 before extraction. That fallback needs Python 3, curl, tar and sha256sum. It doesn't install anything system-wide. With your own UMU installation, `cargo run --locked` also works.

Rune needs a Wayland or X11 desktop and the [Linux runtime libraries](https://github.com/anomalyco/rune/blob/239ec1d0ba08a6ad06d2f2a7ce4922409301cb37/crates/rune/README.md). An XDG desktop portal enables file pickers. You can also paste absolute paths. Games need compatible graphics drivers, including 32-bit support where required, and an environment that can run the Steam Linux Runtime. The launcher can render in software.

### Set up Battle.net

1. Click **Set up Battle.net**. For a new installation, keep the dedicated Wine prefix and leave **Battle.net executable** blank. Select **Get Battle.net for Windows** and download the Windows installer from [Blizzard](https://download.battle.net/en-us/desktop).
2. Choose the downloaded `Battle.net-Setup.exe` in **Installer** and click **Save & run installer**. Only run a file you trust. Splatter checks filenames and paths but cannot verify the publisher. UMU can download the runtime and GE-Proton on first use. Finish installation and sign-in in the official window.
3. For an existing install, choose its Wine prefix (the folder containing `drive_c`). Splatter looks in both default Program Files locations. For a custom location choose the corresponding `Battle.net.exe` or `Battle.net Launcher.exe`. Use a dedicated prefix or back it up before changing Proton versions.
4. Click **Save settings**. Choose a game, then **Play**. If the title needs installing, an update, or a license, complete that in Battle.net. **Open Battle.net** also works if a shortcut changes or a game isn't listed.

The six native shortcuts cover World of Warcraft (Retail, Classic, Classic Era), Diablo IV, Overwatch, Hearthstone, StarCraft II and Heroes of the Storm. The catalog is local and doesn't indicate ownership or compatibility. Stars change the favorites bar. **Shop**, **News**, **Account**, game sites and forums open in your browser. Forum links use the US sites.

**Social** opens the official client and provides guidance for friends, presence, groups, chat and voice. Splatter has no live friends list or native Battle.net voice connection. Check microphone permissions and input/output routing in both Battle.net and Linux. Voice under Proton is unverified.

### Paths and troubleshooting

* Settings, favorites, WoW version and selected game live in `$XDG_CONFIG_HOME/splatter/settings.json` (default `~/.config/splatter/settings.json`). The installer path is temporary.
* The default prefix is `$XDG_DATA_HOME/splatter/battlenet` (default `~/.local/share/splatter/battlenet`). It contains data managed by the official client. Treat it as private.
* To pin GE-Proton, choose a local build directory containing `proton`. The default `GE-Proton` tells UMU to manage the latest build. See the [UMU manual](https://github.com/Open-Wine-Components/umu-launcher/blob/main/docs/umu.1.scd).
* Launch from a terminal for UMU errors. A successful process start only confirms dispatch. If the official app is already open, check its window or tray. Close it before running the installer again.
* Optional `make install` copies the release executable, icon and desktop entry under `~/.local` by default. Ensure `~/.local/bin` is on your desktop PATH. Install UMU separately or select an absolute path to `umu-run` for the desktop entry. The Make fallback is local to `make run`.

## Blizzard API and account considerations

Reviewed December 19, 2026. This is an independent project. Blizzard has not approved this launcher. Linux, compatibility layers and individual titles can have different support and anti-cheat requirements. There is no guarantee against account enforcement. Review the terms applicable to your region and game, and use an officially supported setup if you need assurance.

* The [community API catalog](https://community.developer.battle.net/documentation), [OAuth guide](https://community.developer.battle.net/documentation/guides/using-oauth) and [Battle.net endpoints](https://community.developer.battle.net/documentation/battle-net/oauth-apis) describe identity and authorized data access. They do not document a general game login, launcher session, cross-game presence, chat, groups or voice API. See the Blizzard forum answers about [friends lists](https://us.forums.blizzard.com/en/blizzard/t/fetch-contact-friend-list-through-api-call/6923) and [friend requests and messages](https://us.forums.blizzard.com/en/blizzard/t/send-a-friend-request-via-web-api/12438). The [official app](https://download.battle.net/en-us/desktop) provides messaging and voice.
* The [Developer API Terms](https://www.blizzard.com/en-us/legal/a2989b50-5f16-43b1-abec-2ae17cc09dd6/blizzard-developer-api-terms-of-use) govern registered applications, keys and data handling. Splatter needs no API client, secret, access token or Battle.net credentials. The launcher makes no direct calls to Blizzard services.
* Section 1.C of the [Blizzard EULA](https://www.blizzard.com/en-us/legal/08b946df-660a-40e4-a072-1fbde65173b1/blizzard-end-user-license-agreement) restricts unauthorized software, data mining, protocol emulation and connections. Splatter checks local file existence and starts processes. It does not parse client databases, inspect memory or traffic, automate login or gameplay, modify the client, or bypass anti-cheat.
* **Play** passes one fixed desktop shortcut argument, such as `--exec=launch WoW`, to Battle.net. These community-observed arguments are also used by [Lutris](https://github.com/lutris/lutris/blob/master/lutris/services/battlenet.py). They can change and carry no developer API guarantee. **Open Battle.net** passes no shortcut argument.

## Development

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo run --locked -- --snap /tmp/splatter.png --scale 1
```

Rune supports headless scenes with `--scene library`, `--scene settings`, `--scene voice` and `--scene diablo`. Tests drive Rune controls and run a local stand-in for UMU in temporary directories. They never contact Blizzard or run a game. See [artwork provenance](assets/ARTWORK.md) for the original illustrations.
