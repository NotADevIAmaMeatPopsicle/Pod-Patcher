<p align="center">
  <img src="assets/icon.png" width="112" alt="Pod Patcher icon">
</p>

<h1 align="center">Pod Patcher</h1>

<p align="center">
  Single-file, cross-platform native desktop app (Windows, macOS, Linux) for flashing, upgrading, backing up, and provisioning the <strong>Mersive Solstice Pod Gen3 (<code>SP8096</code>)</strong>.
</p>

Companion tool for **[Solstice-Pod-TV](https://github.com/NotADevIAmaMeatPopsicle/Solstice-Pod-TV)** (Android 15 / LineageOS 22.2 for SP8096), built in pure Rust (`eframe` / `egui`) with zero Python, zero local web servers, and zero external prerequisites.

## Download

Grab the latest prebuilt single-file executable (Windows x64, macOS Apple Silicon, Linux x64) and `SHA256SUMS.txt` from **[Pod Patcher Releases](https://github.com/NotADevIAmaMeatPopsicle/Pod-Patcher/releases/latest)**.

## OS Targets

| OS Target | Status | Notes |
| --- | --- | --- |
| **Android 15 TV** (`LineageOS 22.2`) | **Active** | Full clean install, keep-data upgrade, backup/restore, and 33-app vetted App Picker for **[Solstice-Pod-TV](https://github.com/NotADevIAmaMeatPopsicle/Solstice-Pod-TV)** |
| **Linux / Docker** (`Mainline 6.12 LTS`) | **Work in Progress** | Mainline Linux 6.12 LTS boots on SP8096 hardware via RAM-boot; full peripheral & Docker Engine support in progress |
| **Windows ARM64** | **Work in Progress** | Experimental APQ8096 UEFI / driver research; not ready for flashing yet |

## Features

- **Zero-prereq setup:** Live startup self-checks verify `adb`/`fastboot`, OS images, and Windows fastboot USB drivers. If Platform Tools are missing, click **Download Platform Tools** to fetch and extract Google's official release into a space-free local directory automatically.
- **Easy & Advanced Modes:**
  - **Easy Mode (default):** Clean, safe TV defaults (skips setup wizard, hides battery icon and phone status bar, locks landscape, disables leftover phone apps; Wireless ADB and USB MTP stay off by default, and Backup/Restore protects factory partitions).
  - **Advanced Mode:** Unlocks granular per-feature toggles (including opt-in **Wireless ADB on port 5555** and **USB MTP + ADB**), ADB-only provisioning, per-partition backup selection, and confirmed factory-partition restore.
- **Live Pod Detection (USB & Wireless ADB):** Detects connected Pods in Fastboot or Android (ADB) mode every 2 seconds, plus a built-in **Wireless ADB** connect bar (`192.168.x.x:5555`) so you can manage, install apps on, or back up already-enclosed Pods over Wi-Fi.
- **OS Target Selector:** Supports **Android 15 TV** today, with **Linux / Docker** and **Windows ARM64** tracked as work in progress.
- **Install, Upgrade & Auto-Resume:** Clean install (never touches `persist`, `modem`, or `bt_firmware`), keep-data OS upgrade, and pass/fail verification checklist.
- **Vetted App Picker (33 apps):** Vanilla default checks only **Projectivy Launcher** and **Aptoide TV**; 31 additional vetted, actively maintained open-source/official apps (`Just Video Player`, `Wholphin`, `TizenTubeCobalt`, `Nuvio`, `WG Tunnel`, `Termux`, `Tailscale`, `Syncthing`, `Home Assistant`, `Jellyfin`, `Nova Video Player`, `RetroArch`, `DuckStation`, `LocalSend`, `Material Files`, `Obtainium`, `F-Droid`, `FCast`, etc.) are opt-in and fetched directly from official upstream releases (zero APKs are stored in this repo).
- **Backup & Restore:** ADB root partition backup with `SHA-256` manifest (`backup-manifest.json`), plus Fastboot restore with `SHA-256` verification and a safety lock protecting sensitive factory partitions (`persist`, `modem`, `bluetooth`).

## Unsigned Binary Note (SmartScreen / Gatekeeper)

Prebuilt release binaries are open-source and unsigned (no paid Authenticode or Apple Developer certificate):
- **Windows:** If Microsoft Defender SmartScreen shows *"Windows protected your PC"*, click **More info -> Run anyway** (or build from source below).
- **macOS:** Right-click `PodPatcher` and choose **Open** (or build from source below).

## Building from Source

```bash
cargo build --release
```

The standalone executable is written to `target/release/PodPatcher` (or `target/release/PodPatcher.exe` on Windows).

## License

Apache-2.0. Independent open-source project unaffiliated with Mersive Technologies.
