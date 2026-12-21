# Parches PaceForge sobre GPUI

Base: ver `UPSTREAM`. Rama: `paceforge/main`. Un commit por parche.

| Parche | Commit | Estado | Upstream |
|--------|--------|--------|----------|
| P0 | - | local | - |
| P1 | - | local | - |
| P2/P3 | - | local | - |
| P5 | - | local | - |
| P6 | - | local | - |

## Línea base
Medida sobre la base sin parches (a923622d), 2026-12-21:

- macOS: `cargo check -p gpui -p gpui_platform_macos --features gpui_platform_macos/runtime_shaders` → verde.
  Sin `runtime_shaders` falla por entorno (falta el Metal Toolchain: `xcodebuild -downloadComponent MetalToolchain`), no por el código.
- Windows: `cargo check -p gpui_platform -p gpui_platform_windows --target x86_64-pc-windows-msvc` → **falla de base** (entorno):
  `crates/gpui_platform_windows/build.rs:15` panic `NotAttempted("llvm-rc")`; falta `llvm-rc` en esta máquina.
  Pendiente: instalar llvm (`llvm-rc`) para poder comprobar el target; hasta entonces, «pending Windows QA».
