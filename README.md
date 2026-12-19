<div align="center">

<img width="640" alt="Fola Banner" src="https://github.com/Fola-Org/FolaMC/blob/main/assets/fola_pink_nobg.png?raw=true" />

# FolaMC

**A modern, high-performance Rust and Java Minecraft Launcher crafted with Material You (Material UI 3) design.**

[![GitHub Stars](https://img.shields.io/github/stars/Fola-Org/FolaMC?style=for-the-badge&logo=github&color=0B4F8A)](https://github.com/Fola-Org/FolaMC/stargazers)
[![GitHub Forks](https://img.shields.io/github/forks/Fola-Org/FolaMC?style=for-the-badge&logo=github&color=1565C0)](https://github.com/Fola-Org/FolaMC/network/members)
[![GitHub Issues](https://img.shields.io/github/issues/Fola-Org/FolaMC?style=for-the-badge&logo=github&color=1976D2)](https://github.com/Fola-Org/FolaMC/issues)
[![License](https://img.shields.io/github/license/Fola-Org/FolaMC?style=for-the-badge&color=2196F3)](https://github.com/Fola-Org/FolaMC/blob/main/LICENSE)
[![Discord](https://img.shields.io/discord/1501674362150060204?style=for-the-badge&logo=discord&logoColor=white&label=Join%20Discord&color=5865F2)](https://discord.gg/VKNT9GPxPr)

[Report Bug](https://github.com/Fola-Org/FolaMC/issues) · [Request Feature](https://github.com/Fola-Org/FolaMC/issues) · [Join Community](https://discord.gg/VKNT9GPxPr)

</div>

---

## Features

| Feature | Description |
| :--- | :--- |
| **Material UI 3 Design** | Clean, adaptive, and responsive interface following Material You guidelines. |
| **Java Edition First** | Instances, loaders, Modrinth + CurseForge discovery, skins and accounts for Minecraft: Java Edition. |
| **Rust Mode Ready** | The launcher can store a Rust-engine choice; the engine itself ships as a separate project. |

---

## Community & Support

Have questions, want to share feedback, or looking to follow development updates? Join our official Discord server!

<div align="center">

[![Join FolaMC Discord](https://discord.com/api/guilds/1501674362150060204/widget.png?style=banner2)](https://discord.gg/VKNT9GPxPr)

</div>

---

## Getting Started

**Everything compiles locally from source — there is no CI and no prebuilt
artifacts.** You run the builds yourself.

### Prerequisites
* **Rust** (latest stable toolchain via `rustup`)
* **Java Development Kit (JDK)** 17 or 21 (for running modern Minecraft versions)
* **Git**

### Build — the easy way

Pick your targets with one of the build scripts (they all share the same
picker):

```
Build for (0 Windows, 1 Linux, 2 MacOS, 3 Android)
> 0 1 3
```

Separate numbers with spaces — e.g. `0 1 3` builds Windows + Linux + Android
and skips 2 (macOS).

| Script | Host |
| :--- | :--- |
| `./build.sh`    | Linux / macOS / WSL (bash) |
| `build.bat`     | Windows (wraps `build.ps1`) |
| `./build.ps1`   | any host with PowerShell |

Outputs land in `Build/` (outside `src/`):

```none
Build/
├── windows/bin/folamc.exe
├── linux/bin/folamc            # the binary
├── linux/bin/FolaMC-<arch>.AppImage
├── macos/bin/folamc
└── android/<abi>/libdayzmc_mobile_java.{a,rlib}   # + .so when an NDK is present
```

Non-interactive (same picker, pre-answered):

```bash
FOLAMC_TARGETS="0 1 3" ./build.sh
```

### Build — by hand

```bash
# 1. Clone the repository
git clone https://github.com/Fola-Org/FolaMC.git
cd FolaMC

# 2. Build and run the desktop launcher (from the repository root)
cargo run --release
```

### Build the Android target

The Android target needs **nothing but Rust** — no Android SDK, no JDK, no
aapt2/d8. It builds the launcher's Android runtime library
([`src/android/lib/mobile-java`](src/android/README.md)) with plain cargo:

```bash
FOLAMC_TARGETS=3 ./build.sh
# -> Build/android/aarch64-linux-android/libdayzmc_mobile_java.{a,rlib}
# With an Android NDK on the machine it also links libdayzmc_mobile_java.so,
# the shared object an APK embeds under lib/<abi>/.

# More ABIs:
FOLAMC_ANDROID_ABIS="aarch64-linux-android armv7-linux-androideabi" ./build.sh
```

The build script **verifies** that each rustup target is installed (and
installs a missing one in the open, printing
`rustup target add aarch64-linux-android` if it ever fails) — a silently
skipped install is what produced the old
`error[E0463]: can't find crate for std`.

The desktop launcher UI itself cannot be an APK: its UI framework
(gpui-kit) ships Linux/macOS/Windows/Web backends only. The installable
Android launcher app is assembled by
[Astral-ports](https://github.com/Fola-Org/Astral-ports) — the Jetpack
Compose / Material 3 launcher port plus the Rust engine port — which links
the `dayzmc-mobile-java` library this target produces. See
[`src/android/README.md`](src/android/README.md) for the full flow.

---

## Discord Rich Presence

The launcher can show what you are doing on your Discord profile (current
screen, elapsed time and a button to the FolaMC Discord). It is controlled by
**Settings ▸ Advanced features ▸ Discord Rich Presence** (on by default) and
needs the Discord **desktop** app running.

It works out of the box using FolaMC's built-in Discord application, which
supplies the "Playing …" title and owns the `folamc` large-image art asset.
No setup is required.

Advanced users can point the card at their own Discord application instead
by entering its **Application ID** under **Settings ▸ Advanced features ▸
Custom Discord application ID** (or launching with
`FOLAMC_DISCORD_CLIENT_ID=<id>`). Create one at
<https://discord.com/developers/applications>; the card then shows under that
application's name, so upload the logo under **Rich Presence ▸ Art Assets** as
`folamc` there. Leaving the field empty keeps the built-in application.

Developers can also change the baked-in default `DEFAULT_CLIENT_ID` in
[`src/launcher/discord.rs`](src/launcher/discord.rs).

---

## Repository layout

```none
FolaMC/
├── build.sh / build.bat / build.ps1   # interactive target picker (0-3)
├── Cargo.toml / Cargo.lock            # the desktop launcher crate
├── src/
│   ├── main.rs / app.rs               # entry + application shell
│   ├── launcher/                      # logic parts (auth, versions, config, …)
│   ├── ui/                            # window shell (root view)
│   ├── lib/                           # shared components, each in its own folder
│   │   ├── gui/                       # the canonical widget library: design
│   │   │                              # tokens + one anatomy per visual pattern
│   │   ├── loginscreen/  modeselect/  javaclient/  javasidemenu/
│   │   ├── m3pill/  splitpill/  assets/
│   │   └── …
│   └── android/lib/mobile-java/       # the launcher's Android runtime library
├── Build/                             # build-script output (gitignored)
├── Docs/                              # internal reference docs
├── dplan/                             # implementation plan records
├── assets/                            # banner and README images
├── LICENSE
└── README.md
```

This repository is the launcher only — the Rust engine ships as a separate
project. The Android UI port of this launcher lives in the
[Astral-Ports](https://github.com/Fola-Org/Astral-Ports) repository.

---

## Star History

If you enjoy using **FolaMC**, please consider giving the repository a star to support the project!

<div align="center">

<a href="https://star-history.com/#Fola-Org/FolaMC&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=Fola-Org/FolaMC&type=Date&theme=dark" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=Fola-Org/FolaMC&type=Date" />
    <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=Fola-Org/FolaMC&type=Date" width="600" />
  </picture>
</a>

</div>

---

## License

Distributed under the **GNU General Public License v3.0**. See [`LICENSE`](https://github.com/Fola-Org/FolaMC/blob/main/LICENSE) information.
