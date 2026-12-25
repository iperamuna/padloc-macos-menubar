# Siyalude Vault — macOS Menubar App (Tauri 2)

A lightweight native macOS menu bar wrapper for self-hosted [Padloc](https://github.com/iperamuna/padloc/tree/iperamuna-siyalude-vault) built with Tauri 2.

## Features
- Lives cleanly in the macOS menu bar (`ActivationPolicy::Accessory`, no Dock icon)
- Multi-monitor popover positioning directly beneath the clicked menu bar icon
- Auto-locks the vault whenever the popover closes or loses focus (stays open during Touch ID prompts)
- Native macOS **Touch ID** (`LocalAuthentication` + Keychain) via `plugins/biometric-keystore`
- Full **offline support**, including **Offline Touch ID Unlock**

## Building
1. Build the Padloc Tauri macOS frontend from [iperamuna/padloc](https://github.com/iperamuna/padloc/tree/iperamuna-siyalude-vault) (`packages/tauri`):
   ```sh
   TAURI_ENV_PLATFORM=macos PL_SERVER_URL="https://vault.siyalude.io/api" npx webpack
   ```
   Copy `packages/tauri/dist` into `./dist`.
2. Build the macOS `.app` bundle:
   ```sh
   tauri build --bundles app
   ```
   Output: `src-tauri/target/release/bundle/macos/Siyalude Vault.app`
