# Plan: making Java (Minecraft: Java Edition) run on mobile — 2026-12-17

Task: run the Java engine of DayzMC on mobile devices (Android first, iOS as
research). All engine code and content lives in `engine/java/mobile/`.
This document is the plan the implementation follows; the scaffold from
commit `17.12.26/17` is its first materialization.

## 1. What "Java on mobile" means here

Minecraft: Java Edition is a desktop JVM application that expects:

| Desktop assumption | Mobile reality (Android) |
|---|---|
| HotSpot JVM (OpenJDK) for desktop OS/libc | No JVM shipped with Android; OpenJDK must be built/ported for Android (bionic libc, no glibc) |
| OpenGL 2.1 → 4.x core via LWJGL | Only OpenGL ES 2/3 or Vulkan exposed by the platform |
| GLFW window/input via LWJGL natives | No desktop; windows are surfaces owned by the app, input comes as touch/key events |
| Keyboard + mouse | Touch screen, virtual controls, gamepad |
| 4–8 GB heap, desktop GC | 2–6 GB total device RAM, low-memory kills, 32-bit/64-bit ABI differences |

So the engine must solve four problems: **JVM provisioning**, **graphics
translation**, **input/window bridging**, and **resource tuning** — exactly
the problems solved by prior-art launchers below.

## 2. Prior art

### PojavLauncher (GPL-3.0, PojavLauncherTeam)

The reference implementation; a GPL-3 Android launcher for Minecraft: Java
Edition. Architecture (relevant pieces we learn from):

- **Runtime builds**: ships prebuilt OpenJDK-based runtimes for Android
  ABIs (`jre8` for MC ≤ 1.16, `jre17` for 1.17–1.20.4, `jre21` for
  1.20.5+), selectable per instance.
- **JVM start**: creates the JVM in-process through JNI
  (`JNI_CreateJavaVM` with custom args: `-Xmx`, `-Djava.library.path`,
  LWJGL override properties) instead of spawning a `java` binary, because
  Android apps cannot exec arbitrary binaries.
- **LWJGL port**: maintains Android natives for LWJGL 3 so Minecraft's
  window/input/audio natives resolve to Android implementations (surface
  instead of window, touch instead of mouse).
- **Graphics translation**, selectable renderers:
  - **gl4es** — OpenGL → OpenGL ES 2 translator (older MC, ≤ 1.16-style
    pipeline);
  - **ANGLE**-based paths for 1.17+ (GLES 3 backend);
  - **Zink (OpenGL-on-Vulkan)** with device drivers like Freedreno/Turnip
    for modern devices.
- **Input**: on-screen virtual controls (configurable), virtual mouse,
  physical keyboard/mouse and gamepad support routed into the LWJGL
  callbacks.
- **Memory**: tunable `-Xmx`, per-instance JVM args, GC choice.

### Fold Craft Launcher (FCL)

A popular fork of PojavLauncher with extra QoL (runtime manager, control
editor, per-instance JVM args, mod support). Lesson: the runtime manager and
control editor are as important as the core bridge; both belong in our
engine's UI-facing API from day one.

### Boardwalk (historic)

The original Android-JVM-Minecraft experiment (ran ancient MC versions by
bundling a ported JVM + GL shim). Lesson: per-version runtime selection is
unavoidable — one JVM build does not cover all MC versions.

### Implication for DayzMC

PojavLauncher's stack is GPL-3.0 like DayzMC, so we **may** reuse and link
its components, but we will treat it as a *dependency and reference*, not a
copy source, and attribute accordingly. DayzMC's Rust core and
Material 3 UI stay ours; the engine crate only *orchestrates* runtimes,
renderers and input.

## 3. Target architecture

```text
Android app (Kotlin/Compose shell — Android/DayzMC)
└── engine/java/mobile (Rust, compiled aarch64-linux-android) ← dayzmc-mobile-java
    ├── catalog:   which JRE build fits an instance (MC version → jre8/17/21)
    ├── provision: download + verify (SHA-256) + unpack JRE bundles to the
    │              launcher data folder (`dayz-mc/engine/jres/<id>/`)
    ├── bridge:    JNI surface — start JVM in-process with instance args,
    │              register natives, hand over the ANativeWindow
    ├── render:    renderer selection — gl4es / ANGLE / Zink(+Turnip)
    │              shared-object bundles, per-device pick
    ├── input:     virtual controls + touch/key/gamepad → LWJGL callback
    │              bridge (event queue owned by the engine)
    └── launch:    instance → JVM command line (classpath, natives dir,
                   LWJGL override props, memory, GC) → spawn + supervise
```

Key decisions:

1. **In-process JNI JVM** (Pojav model). Android forbids `exec()` of
   downloaded binaries; the only viable JVM hosting is `JNI_CreateJavaVM`
   from a `libjvm.so` loaded inside our own `.so`.
2. **Rust owns the pipeline**; the Kotlin shell only provides a surface
   (`ANativeWindow`) and lifecycle events. This keeps the desktop launcher
   and the mobile launcher sharing `launcher/java/instances/*` formats
   (already true today via `InstanceConfig`).
3. **Runtime bundles are content, not code**: JRE/renderer bundles are
   downloaded artifacts under the data folder, versioned by SHA-256, never
   compiled into the app (keeps the APK small and bundles upgradable).
4. **Per-instance everything**: JRE version, renderer, JVM args, memory and
   control profile are all fields on the instance (extend
   `InstanceConfig` rather than inventing a sidecar).

## 4. Module map (`engine/java/mobile`)

| Path | Purpose | Status |
|---|---|---|
| `src/lib.rs` | crate root, re-exports | scaffold |
| `src/catalog.rs` | MC version → required Java feature level → JRE bundle id | scaffold |
| `src/provision.rs` | bundle download/verify/unpack layout (paths + checksum model) | scaffold |
| `src/runtime.rs` | `JreRuntime`, `JvmSpec`, `JvmOptions` (memory, GC, properties) | scaffold |
| `src/bridge.rs` | `JniBridge` trait: create JVM, register natives, attach surface — implemented later over `jni` crate | scaffold |
| `src/input.rs` | `InputEvent`, `InputBridge`, `ControlProfile` (virtual buttons model) | scaffold |
| `src/render.rs` | renderer backends enum + device capability model | scaffold |
| `docs/prior-art.md` | the research notes above, kept in-repo | done |
| `docs/phases.md` | the phase plan below, kept in-repo | done |

The scaffold is intentionally **zero-dependency** (pure model types +
docs) so it compiles everywhere including CI without an Android NDK.

## 5. Phases

- **P0 — Scaffold (this session)**: crate + model types + prior art +
  phase docs; desktop `cargo check` clean. `17.12.26/17`
- **P1 — Runtime catalog + provisioning**: pin real JRE bundle metadata
  (URLs, SHA-256, ABIs), implement download/verify/unpack against the
  `dayz-mc/engine/jres/` layout; desktop-testable.
- **P2 — JNI bridge prototype**: `jni`-crate based `JniBridge` on
  aarch64-linux-android that starts a JVM and runs a hello-world `.jar`
  headless (no rendering) under an NDK integration test.
- **P3 — Graphics**: bundle gl4es + ANGLE (+ Zink/Turnip where available),
  pick renderer per device, drive a GL clear loop on an ANativeWindow
  through the bridge.
- **P4 — Input**: control profile model → JSON on disk; touch/key/gamepad
  event routing into the LWJGL callback bridge; virtual mouse.
- **P5 — Launch pipeline**: `InstanceConfig` → JVM cmdline → Minecraft
  boot on device; log capture into the existing launcher log system;
  crash/supervise/restart policy.
- **P6 — Polish**: per-instance JVM args UI, control editor UI, memory
  tuning presets, device compatibility matrix (SoC → renderer
  recommendation).
- **P7 (research) — iOS**: JIT restrictions (interpreter-only JVM or
  ahead-of-time story) — do not commit to a timeline until researched.

## 6. Verification strategy

- P0–P1: desktop `cargo check`/`cargo test` (bundle parsing, version
  mapping table tests).
- P2–P5: NDK-based integration tests in CI (reuse the Horizon workflow's
  Android SDK setup pattern; add `cargo ndk` build of the crate).
- Every phase lands with its docs updated in this file + the session plan
  tracker.
