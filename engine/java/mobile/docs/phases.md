# Phases — mobile Java engine

Lives beside the plan in `dplan/2026-12-17-mobile-java-engine.md`; update
this table as phases complete so future sessions can resume anywhere.

| Phase | Scope | Status | Notes |
|---|---|---|---|
| P0 | Scaffold: crate, model types, prior-art + phases docs | done (`17.12.26/17`) | zero-dep, `cargo check`/`cargo test` clean |
| P1 | Runtime catalog pinning + download/verify/unpack | pending | real bundle URLs + SHA-256; unpack under `dayz-mc/engine/jres/` |
| P2 | JNI bridge prototype | pending | `jni` crate on aarch64-linux-android; hello-world `.jar` headless |
| P3 | Graphics backends | pending | gl4es + ANGLE (+ Zink/Turnip) bundles; GL clear loop on surface |
| P4 | Input bridge | pending | touch/key/gamepad → LWJGL callbacks; virtual mouse; control profile JSON |
| P5 | Launch pipeline | pending | `InstanceConfig` → JVM cmdline → Minecraft boot; log capture; supervise/restart |
| P6 | Polish | pending | per-instance JVM args UI, control editor, memory presets, SoC matrix |
| P7 | iOS research | pending | JIT constraints (interpreter-only JVM / AOT) — no timeline committed |
