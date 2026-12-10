.DEFAULT_GOAL := help

# These targets assume mise is activated in your shell so that `tauri`, `cargo`,
# and `npm` are on PATH. If not, run: mise install  (then reopen your shell).

dev: ## Run the app in dev mode (Tauri + Vite hot reload)
	tauri dev

build: ## Build the desktop app bundle for the current platform
	tauri build

build-frontend: ## Build the Svelte frontend static assets (frontend/build)
	npm --prefix frontend run build

icons: ## Regenerate app, tray, favicon and Android icons from assets/logo/chitta.png
	scripts/generate-icons.sh

# Android: the SDK and NDK paths default to Android Studio's / sdkmanager's
# locations on macOS. The frontend's own Tauri CLI is used so it matches the
# version Gradle calls back into (gen/android/buildSrc).
ANDROID_HOME ?= $(HOME)/Library/Android/sdk
NDK_HOME ?= $(lastword $(sort $(wildcard $(ANDROID_HOME)/ndk/*)))
ANDROID_ENV = ANDROID_HOME=$(ANDROID_HOME) NDK_HOME=$(NDK_HOME)
TAURI_LOCAL = ../frontend/node_modules/.bin/tauri

android-dev: ## Run on a connected Android device or emulator with hot reload
	cd src-tauri && $(ANDROID_ENV) $(TAURI_LOCAL) android dev

android-build: ## Build a release APK and AAB for every Android architecture
	cd src-tauri && $(ANDROID_ENV) $(TAURI_LOCAL) android build --apk --aab

android-debug: ## Build a debug APK for ARM64 (phones and Apple Silicon emulators)
	cd src-tauri && $(ANDROID_ENV) $(TAURI_LOCAL) android build --debug --apk --target aarch64

lint: ## Lint and format-check the frontend
	npm --prefix frontend run lint

check: ## Type-check the frontend
	npm --prefix frontend run check

test: ## Run frontend tests
	npm --prefix frontend run test

.PHONY: dev build build-frontend icons android-dev android-build android-debug lint check test help
help: ## Show this help
	@echo "Chitta Makefile"
	@echo ""
	@echo "Usage: make [target]"
	@echo ""
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | sort | awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-16s\033[0m %s\n", $$1, $$2}'
