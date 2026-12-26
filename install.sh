#!/bin/sh
# Install Splatter for the current user, from GitHub or a local checkout.
set -eu

fail() {
    printf 'splatter: %s\n' "$*" >&2
    exit 1
}

install_splatter() {
    [ "$(uname -sm)" = "Linux x86_64" ] || fail 'This installer supports Linux x86-64.'
    for tool in git curl make tar gzip unzip sha256sum pkg-config install; do
        command -v "$tool" >/dev/null || fail "Install $tool and try again."
    done
    pkg-config --print-errors --exists wayland-client xcb xcb-randr xkbcommon \
        freetype2 harfbuzz fontconfig dbus-1 gio-2.0 || fail 'Install the development packages listed in the README.'
    if ! command -v umu-run >/dev/null; then
        command -v python3 >/dev/null || fail 'Install Python 3 or umu-launcher.'
    fi

    prefix=$HOME/.local/lib/splatter
    data=${XDG_DATA_HOME:-"$HOME/.local/share"}
    cache=${XDG_CACHE_HOME:-"$HOME/.cache"}/splatter
    mkdir -p "$cache"
    work=$(mktemp -d "$cache/install.XXXXXXXX")
    trap 'rm -rf "$work"' EXIT
    trap 'exit 1' HUP INT TERM

    case "$1" in
        --local)
            cd "$(dirname "$0")"
            [ -f package.blood ] && [ -f tools/install-wgpu ] || fail 'Run ./install.sh --local from a Splatter checkout.'
            ;;
        "")
            echo 'Fetching Splatter from GitHub...'
            git clone --quiet --depth 1 --branch main https://github.com/ll931217/splatter.git "$work/src"
            cd "$work/src"
            ;;
        *) fail 'Usage: install.sh [--local]' ;;
    esac

    # Some distros only provide a versioned clang executable.
    for cc in clang clang-23 clang-22 clang-21 clang-20 clang-19; do
        command -v "$cc" >/dev/null || continue
        if "$cc" --version | grep -Eq 'clang version (19|[2-9][0-9])\.'; then
            ln -s "$(command -v "$cc")" "$work/clang"
            break
        fi
    done
    [ -x "$work/clang" ] || fail 'Install Clang 19 or newer.'
    export PATH="$work:$PATH"

    # Use a temporary compiler without changing the user's default toolchain.
    export BLOOD_TOOLCHAIN=local
    if ! blood --version 2>/dev/null | grep -q '^blood 0\.0\.21 '; then
        echo 'Downloading Blood 0.0.21...'
        curl -fsSL --proto '=https' --retry 3 \
            https://github.com/anomalyco/blood/releases/download/v0.0.21/blood-0.0.21-linux-x86_64.tar.gz \
            -o "$work/blood.tar.gz"
        echo "d04da5052614a835d88a8b8f8e6a49d1a0351bdb8d20b0428f71d397247ab53c  $work/blood.tar.gz" | sha256sum -c -
        mkdir "$work/compiler"
        tar -xzf "$work/blood.tar.gz" -C "$work/compiler"
        export PATH="$work/compiler:$PATH"
    fi

    export WGPU_PREFIX="$prefix/wgpu-v29.0.1.1"
    if [ ! -f "$WGPU_PREFIX/lib/libwgpu_native.so" ] || [ ! -f "$WGPU_PREFIX/include/webgpu/wgpu.h" ]; then
        make wgpu
    fi
    blood pkg fetch
    if ! command -v umu-run >/dev/null; then
        make install-umu PREFIX="$prefix"
    fi
    make install PREFIX="$prefix"

    # The private UMU fallback is only on the launcher's PATH.
    cat > "$work/splatter" <<'LAUNCHER'
#!/bin/sh
export PATH="$PATH:$HOME/.local/lib/splatter/bin"
exec "$HOME/.local/lib/splatter/bin/splatter" "$@"
LAUNCHER
    launcher=$HOME/.local/bin/splatter
    install -Dm755 "$work/splatter" "$launcher"
    install -Dm644 assets/icon.svg "$data/icons/hicolor/scalable/apps/splatter.svg"
    # Desktop sessions may not have ~/.local/bin on PATH.
    while IFS= read -r line; do
        case "$line" in
            Exec=*) printf 'Exec="%s"\n' "$launcher" ;;
            *) printf '%s\n' "$line" ;;
        esac
    done < assets/splatter.desktop > "$work/splatter.desktop"
    install -Dm644 "$work/splatter.desktop" "$data/applications/splatter.desktop"
    printf 'Installed Splatter. Open it from your app menu or run "%s".\n' "$launcher"
}

# Keep the entry point last so a truncated pipe cannot start installation.
install_splatter "${1:-}"
