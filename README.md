<div align="center">

<img width="640" alt="DayzMC Banner" src="https://github.com/Astral-Org/DayzMC/blob/main/assets/dayzmc_nobackground.png?raw=true" />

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
| **Horizon Engine In-Repo** | The Rust reimplementation of Minecraft: Java Edition is vendored in `Horizon/` — build it locally and launch it straight from the launcher's Home page. |

---

## Community & Support

Have questions, want to share feedback, or looking to follow development updates? Join our official Discord server!

<div align="center">

[![Join DayzMC Discord](https://discord.com/api/guilds/1501674362150060204/widget.png?style=banner2)](https://discord.gg/VKNT9GPxPr)

</div>

---

## Getting Started

**Everything compiles locally from source — there is no CI and no prebuilt
artifacts.** You run the builds yourself.

### Prerequisites
* **Rust** (latest stable toolchain via `rustup`)
* **Java Development Kit (JDK)** 17 or 21 (for running modern Minecraft versions)
* **Git**

### Build the launcher

```bash
# 1. Clone the repository
git clone https://github.com/Astral-Org/DayzMC.git
cd DayzMC

# 2. Build and run the desktop launcher (from the repository root)
cargo run --release
```

### Build the Horizon engine (the Rust mode)

```bash
# One-time: the engine builds the wasm std from the Rust source distribution
rustup component add rust-src

# Build the desktop client
cd Horizon
./ci/build-desktop.sh fast          # -> dist/horizon-client
./ci/build-desktop.sh release       # optimized build
```

The launcher picks a built client up automatically — launch it from the
**Horizon engine** card on the launcher's Home page, or via Engine Select →
*Choose Rust*.

---

## Repository layout

```
DayzMC/
├── assets/     Banner and README images
├── Docs/       Internal reference docs (logging, data folder, startup flow)
├── Horizon/    The Horizon engine — the Rust reimplementation of Minecraft: Java Edition
├── dplan/      Implementation plan records
├── engine/     Java-on-mobile engine research (Minecraft: Java Edition on Android)
├── src/        The desktop launcher — the Java UI
├── LICENSE
└── README.md
```

The Android port of this launcher lives in the
[Astral-Ports](https://github.com/Astral-Org/Astral-Ports) repository.

---

## Star History

If you enjoy using **DayzMC**, please consider giving the repository a star to support the project!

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

## License

Distributed under the **GNU General Public License v3.0**. See [`LICENSE`](https://github.com/Astral-Org/DayzMC/blob/main/LICENSE) information.
