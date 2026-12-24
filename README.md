<img src="assets/icon.svg" width="56" height="56" alt="">

# Splatter

Splatter is an unofficial native Linux launcher built with [Blood’s native UI framework](https://github.com/anomalyco/blood/tree/v0.0.21/pkg/ui). It starts the official Windows Battle.net app through [UMU](https://github.com/Open-Wine-Components/umu-launcher) and [GE-Proton](https://github.com/GloriousEggroll/proton-ge-custom). Blizzard handles sign-in, game installation, patching, friends, messages, groups and voice in its own window.

![Splatter on first launch](assets/launcher.png)

## Run on Linux

Install Blood 0.0.21, Clang 19 or newer, Make, a Vulkan driver and the development libraries for Wayland, XCB (including RandR), xkbcommon, FreeType, HarfBuzz, Fontconfig, D-Bus and GLib/GIO. On Arch Linux these include `wayland libxcb libxkbcommon freetype2 harfbuzz fontconfig dbus glib2`. Install the Vulkan driver for your GPU. Mesa Lavapipe (`vulkan-swrast` on Arch) also works for the launcher on a machine without GPU access.

The renderer requires [wgpu-native v29](https://github.com/gfx-rs/wgpu-native/releases/tag/v29.0.1.1). On Linux x86-64, the following one-time setup uses curl, unzip and sha256sum to install the verified headers and shared library under `~/.local/wgpu-native`. Skip `make wgpu` if you already have v29 under `/usr/local` or set `WGPU_PREFIX` to a custom absolute installation path containing `include/webgpu` and `lib`.

```sh
make wgpu
blood pkg fetch
```

From a Wayland or X11 session, run

```sh
make run
```

This builds the release executable and uses `umu-run` from your PATH. If missing, Make downloads the [UMU 1.4.4 zipapp](https://github.com/Open-Wine-Components/umu-launcher/releases/tag/1.4.4) into the build directory and verifies the archive’s SHA-256 before extraction. That fallback needs Python 3, curl, tar and sha256sum. It doesn't install anything system-wide. With UMU installed, you can also run `make build` and start `./target/splatter` directly.

Use **Browse** to navigate folders and filter filenames in the launcher, or paste absolute paths. **Escape** cancels browsing without losing your edits. Games need compatible graphics drivers, including 32-bit support where required, and an environment that can run the Steam Linux Runtime.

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
* Optional `make install` copies the release executable, artwork, icons and desktop entry under `~/.local` by default. Ensure `~/.local/bin` is on your desktop PATH. Install UMU separately or select an absolute path to `umu-run` for the desktop entry. The Make fallback is local to `make run`.

## Blizzard API and account considerations

Reviewed December 19, 2026. This is an independent project. Blizzard has not approved this launcher. Linux, compatibility layers and individual titles can have different support and anti-cheat requirements. There is no guarantee against account enforcement. Review the terms applicable to your region and game, and use an officially supported setup if you need assurance.

* The [community API catalog](https://community.developer.battle.net/documentation), [OAuth guide](https://community.developer.battle.net/documentation/guides/using-oauth) and [Battle.net endpoints](https://community.developer.battle.net/documentation/battle-net/oauth-apis) describe identity and authorized data access. They do not document a general game login, launcher session, cross-game presence, chat, groups or voice API. See the Blizzard forum answers about [friends lists](https://us.forums.blizzard.com/en/blizzard/t/fetch-contact-friend-list-through-api-call/6923) and [friend requests and messages](https://us.forums.blizzard.com/en/blizzard/t/send-a-friend-request-via-web-api/12438). The [official app](https://download.battle.net/en-us/desktop) provides messaging and voice.
* The [Developer API Terms](https://www.blizzard.com/en-us/legal/a2989b50-5f16-43b1-abec-2ae17cc09dd6/blizzard-developer-api-terms-of-use) govern registered applications, keys and data handling. Splatter needs no API client, secret, access token or Battle.net credentials. The launcher makes no direct calls to Blizzard services.
* Section 1.C of the [Blizzard EULA](https://www.blizzard.com/en-us/legal/08b946df-660a-40e4-a072-1fbde65173b1/blizzard-end-user-license-agreement) restricts unauthorized software, data mining, protocol emulation and connections. Splatter checks local file existence and starts processes. It does not parse client databases, inspect memory or traffic, automate login or gameplay, modify the client, or bypass anti-cheat.
* **Play** passes one fixed desktop shortcut argument, such as `--exec=launch WoW`, to Battle.net. These community-observed arguments are also used by [Lutris](https://github.com/lutris/lutris/blob/master/lutris/services/battlenet.py). They can change and carry no developer API guarantee. **Open Battle.net** passes no shortcut argument.

## Development

The package pins Blood 0.0.21. The UI uses `ui.Window`, `ui.Scene` and `ui.View`. Blood’s `image` package decodes the JPEG covers and PNG icons for upload to the renderer. GIO launches processes and opens links in the default browser. Existing settings from the Rust and GTK versions load automatically.

```sh
make test
make build
```

The test suite uses Blood’s headless scene backend for input and layout checks. Launch tests use temporary directories and local stand-ins for UMU. They never contact Blizzard or run a game.

Make prepares a Clang wrapper under `target/cc` with the WebGPU SDK headers and runtime library path. The Linux libraries are listed explicitly in `package.blood` because Blood 0.0.21 disallows the UI package’s optional inline assembly for autolinking external dependencies. For direct compiler commands, use

```sh
make compiler
export BLOOD_CC="$PWD/target/cc/bin/clang"
blood check
blood lint src
blood run --dev
```

Run development builds from the project root so they can load `assets/`. The release executable in `target/` also finds the artwork relative to its location. Installed builds use `share/splatter/`. Keep the WebGPU shared library in its build-time location.

See [artwork provenance](assets/ARTWORK.md) for the original illustrations.
