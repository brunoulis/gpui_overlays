# Parches PaceForge sobre GPUI

Base: ver `UPSTREAM`. Rama: `paceforge/main`. Un commit por parche.

| Parche | Commit | Estado | Upstream |
|--------|--------|--------|----------|
| P0 | c2f6e191 + 1a31d823 | local | - |
| P1 | d26ab730 + 95b09aa6 | local | - |
| P2/P3 | c949e599 + 37e7df05 | local | - |
| P5 | b68312d9 + b1eca1f3 | local | - |
| P6 | 193b2c2d + 0ea26487 + 51db4954 | local | - |
| P7 (Task 12) | este commit | local | - |

## Línea base
Medida sobre la base sin parches (a923622d), 2026-12-21:

- macOS: `cargo check -p gpui -p gpui_platform_macos --features gpui_platform_macos/runtime_shaders` → verde.
  Sin `runtime_shaders` falla por entorno (falta el Metal Toolchain: `xcodebuild -downloadComponent MetalToolchain`), no por el código.
- Windows: `cargo check -p gpui_platform -p gpui_platform_windows --target x86_64-pc-windows-msvc` → **falla de base** (entorno):
  `crates/gpui_platform_windows/build.rs:15` panic `NotAttempted("llvm-rc")`; falta `llvm-rc` en esta máquina.
  Pendiente: instalar llvm (`llvm-rc`) para poder comprobar el target; hasta entonces, «pending Windows QA».

## Cómo comprobar en este Mac
Faltan el Metal Toolchain y `llvm-rc`, así que se usan estas rutas:

- macOS: `cargo check -p gpui_platform --features runtime_shaders`
- Windows sin manifiesto (no necesita `llvm-rc`):
  - `cargo check -p gpui_platform --target x86_64-pc-windows-msvc --no-default-features`
  - `cargo check -p gpui_platform_windows --target x86_64-pc-windows-msvc --no-default-features --features gpui/default,d3d11`

Con `windows-manifest` activo (por defecto) el build de Windows incrusta el manifiesto y falla aquí: pending Windows QA.
