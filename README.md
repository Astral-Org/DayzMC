<div align="center">

<img width="640" alt="DayzMC Banner" src="https://github.com/Astral-Org/DayzMC/blob/main/Readme/dayzmc_nobackground.png?raw=true" />

# DayzMC

**A modern, high-performance Rust and Java Minecraft Launcher crafted with Material You (Material UI 3) design.**

[![GitHub Stars](https://img.shields.io/github/stars/Astral-Org/DayzMC?style=for-the-badge&logo=github&color=0B4F8A)](https://github.com/Astral-Org/DayzMC/stargazers)
[![GitHub Forks](https://img.shields.io/github/forks/Astral-Org/DayzMC?style=for-the-badge&logo=github&color=1565C0)](https://github.com/Astral-Org/DayzMC/network/members)
[![GitHub Issues](https://img.shields.io/github/issues/Astral-Org/DayzMC?style=for-the-badge&logo=github&color=1976D2)](https://github.com/Astral-Org/DayzMC/issues)
[![License](https://img.shields.io/github/license/Astral-Org/DayzMC?style=for-the-badge&color=2196F3)](https://github.com/Astral-Org/DayzMC/blob/main/LICENSE)
[![Discord](https://img.shields.io/discord/1501674362150060204?style=for-the-badge&logo=discord&logoColor=white&label=Join%20Discord&color=5865F2)](https://discord.gg/VKNT9GPxPr)

[Report Bug](https://github.com/Astral-Org/DayzMC/issues) · [Request Feature](https://github.com/Astral-Org/DayzMC/issues) · [Join Community](https://discord.gg/VKNT9GPxPr)

</div>

---

## Features

| Feature | Description |
| :--- | :--- |
| **Material UI 3 Design** | Clean, adaptive, and responsive interface following Material You guidelines. |
| **Dual Rust & Java Modes** | Switch seamlessly between native Rust-based Minecraft and traditional Java Edition in one launcher. |


---

## Community & Support

Have questions, want to share feedback, or looking to follow development updates? Join our official Discord server!

<div align="center">

[![Join DayzMC Discord](https://discord.com/api/guilds/1501674362150060204/widget.png?style=banner2)](https://discord.gg/VKNT9GPxPr)

</div>

---

## Getting Started

### Prerequisites
* **Rust** (latest stable toolchain via `rustup`)
* **Java Development Kit (JDK)** 17 or 21 (for running modern Minecraft versions)
* **Git**

### Building from Source

```bash
# 1. Clone the repository
git clone https://github.com/Astral-Org/DayzMC.git
cd DayzMC

# 2. Navigate to the source directory
cd source

# 3. Build and run the launcher
cargo run --release
```

---

## Star History

If you enjoy using **DayzMC**, consider giving the repository a star to support the project!

<div align="center">

<a href="https://star-history.com/#Astral-Org/DayzMC&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=Astral-Org/DayzMC&type=Date&theme=dark" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=Astral-Org/DayzMC&type=Date" />
    <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=Astral-Org/DayzMC&type=Date" width="600" />
  </picture>
</a>

</div>

---

## The Horizon engine + Android ports

The **Horizon** engine — the Rust reimplementation of Minecraft: Java Edition
([10yukine/meridian](https://github.com/10yukine/meridian)) behind the
launcher's *"Rust engine"* mode — is vendored in
[`Horizon/`](Horizon/README.md), which owns **both build targets**: the desktop
game client (`ci/build-desktop.sh` → `dist/horizon-client`, launched by the
desktop Engine Select *"Choose Rust"* button) and the Android APK
(`ci/build-apk.sh`). DayzMC's Android places (merged from the former
[Astral-Ports](https://github.com/Astral-Org/Astral-Ports) repo) live in
[`Android/`](Android/):

| Port | Path | What it is | CI artifact |
| :--- | :--- | :--- | :--- |
| Horizon (desktop) | [`Horizon/`](Horizon/README.md) | The vendored engine's desktop client build — what the Rust mode launches | `horizon-desktop-build` → `Horizon-desktop-client` |
| Horizon (Android) | [`Horizon/`](Horizon/README.md) | Horizon on Android (NativeActivity + Vulkan + touch controls) | `horizon-android-build` → `Horizon-debug-apk` |
| DayzMC (Android) | [`Android/DayzMC/`](Android/DayzMC/README.md) | Jetpack Compose / Material 3 port of this launcher (Microsoft auth, Discover, instances, skins) | `android-build` → `DayzMC-debug-apk` |

The Engine Select *"Rust engine"* card drives the Horizon port — on desktop it
detects and launches the built client; the Android app's card is still
reserved. Both sides share the same data-folder formats where applicable.

---

## License

Distributed under the **GNU General Public License v3.0**. See [`LICENSE`](https://github.com/Astral-Org/DayzMC/blob/main/LICENSE) information.
