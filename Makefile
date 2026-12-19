PREFIX ?= $(HOME)/.local
UMU_VERSION := 1.4.4
UMU_SHA256 := eb590691841f7fad3fc3ad8fd5db4ccb87849fe7948e62b28ece7a4ee48cc851
UMU_URL := https://github.com/Open-Wine-Components/umu-launcher/releases/download/$(UMU_VERSION)/umu-launcher-$(UMU_VERSION)-zipapp.tar
UMU_DIR := target/umu-$(UMU_VERSION)

.PHONY: build run install

build:
	cargo build --release --locked

# Keep the optional zipapp in the build directory, off the system PATH.
$(UMU_DIR)/umu-run:
	mkdir -p "$(UMU_DIR)"
	curl --fail --location --proto '=https' "$(UMU_URL)" -o "$(UMU_DIR)/umu.tar"
	echo "$(UMU_SHA256)  $(UMU_DIR)/umu.tar" | sha256sum --check -
	tar -xf "$(UMU_DIR)/umu.tar" -C "$(UMU_DIR)" --strip-components=1 umu/umu-run

run: build
	@if command -v umu-run >/dev/null; then \
		exec target/release/splatter; \
	else \
		$(MAKE) "$(UMU_DIR)/umu-run" && PATH="$(CURDIR)/$(UMU_DIR):$$PATH" exec target/release/splatter; \
	fi

install: build
	install -Dm755 target/release/splatter "$(DESTDIR)$(PREFIX)/bin/splatter"
	install -Dm644 assets/icon.svg "$(DESTDIR)$(PREFIX)/share/icons/hicolor/scalable/apps/splatter.svg"
	install -Dm644 assets/splatter.desktop "$(DESTDIR)$(PREFIX)/share/applications/splatter.desktop"
