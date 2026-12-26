PREFIX ?= $(HOME)/.local
UMU_VERSION := 1.4.4
UMU_SHA256 := eb590691841f7fad3fc3ad8fd5db4ccb87849fe7948e62b28ece7a4ee48cc851
UMU_URL := https://github.com/Open-Wine-Components/umu-launcher/releases/download/$(UMU_VERSION)/umu-launcher-$(UMU_VERSION)-zipapp.tar
UMU_DIR := target/umu-$(UMU_VERSION)

BLOOD_CC ?= $(CURDIR)/target/cc/bin/clang
export BLOOD_CC

.DEFAULT_GOAL := build
.PHONY: wgpu compiler build test run install install-umu

wgpu:
	tools/install-wgpu

compiler:
	@tools/setup-cc

build: compiler
	mkdir -p target
	blood build -o target/splatter

test: compiler
	blood test

# Keep the optional zipapp in the build directory, off the system PATH.
$(UMU_DIR)/umu-run:
	mkdir -p "$(UMU_DIR)"
	curl --fail --location --proto '=https' "$(UMU_URL)" -o "$(UMU_DIR)/umu.tar"
	echo "$(UMU_SHA256)  $(UMU_DIR)/umu.tar" | sha256sum --check -
	tar -xf "$(UMU_DIR)/umu.tar" -C "$(UMU_DIR)" --strip-components=1 umu/umu-run

install-umu: $(UMU_DIR)/umu-run
	install -Dm755 "$<" "$(DESTDIR)$(PREFIX)/bin/umu-run"

run: build
	@if command -v umu-run >/dev/null; then \
		exec target/splatter; \
	else \
		$(MAKE) "$(UMU_DIR)/umu-run" && PATH="$(CURDIR)/$(UMU_DIR):$$PATH" exec target/splatter; \
	fi

install: build
	install -Dm755 target/splatter "$(DESTDIR)$(PREFIX)/bin/splatter"
	install -Dm644 assets/icon.svg "$(DESTDIR)$(PREFIX)/share/icons/hicolor/scalable/apps/splatter.svg"
	install -Dm644 assets/splatter.desktop "$(DESTDIR)$(PREFIX)/share/applications/splatter.desktop"
	install -d "$(DESTDIR)$(PREFIX)/share/splatter/games" "$(DESTDIR)$(PREFIX)/share/splatter/icons"
	install -m644 assets/icon.svg "$(DESTDIR)$(PREFIX)/share/splatter/"
	install -m644 assets/games/*.jpg "$(DESTDIR)$(PREFIX)/share/splatter/games/"
	install -m644 assets/icons/*.png "$(DESTDIR)$(PREFIX)/share/splatter/icons/"
	install -d "$(DESTDIR)$(PREFIX)/share/splatter/fonts"
	install -m644 assets/fonts/*.ttf assets/fonts/*-OFL.txt "$(DESTDIR)$(PREFIX)/share/splatter/fonts/"
