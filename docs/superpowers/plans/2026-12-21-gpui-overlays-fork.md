# Fork `gpui_overlays` (plan 1 de 3) — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Dejar `gpui_overlays` en una rama `paceforge/main` con los parches P0, P1, P2/P3,
P5 y P6, cada uno como commit propio, probados en macOS y compilando para Windows.

**Architecture:** Parches pequeños sobre `main` de upstream. La lógica compartida (frontera de
panic, decisión de la región de entrada) vive en `gpui`, con tests puros que corren en el Mac.
Cada backend aplica lo nativo. Los tests de ventana reales usan los arneses existentes
`crates/gpui_platform/tests/native` (ventanas) y `tests/lifecycle` (procesos hijo).

**Tech Stack:** Rust 1.100.0, edición 2024, objc2 (macOS), crate `windows` 0.62 (Windows).

**Spec:** `docs/superpowers/specs/2026-12-21-gpui-flutter-overlays-design.md`

Planes siguientes, que se escriben cuando este esté hecho: **plan 2**, `gpui-kit_overlays`
(§5.3 del diseño); **plan 3**, `flutter_gpui_lab` con flutter_rust_bridge (§5.4, escenarios
L1–L6).

## Global Constraints

- Toolchain `1.100.0`, edición 2024, versión del workspace sin cambiar (`0.3.0`).
- **Commits solo si Bruno lo autoriza al ejecutar.** Sin autorización, cada paso «Commit»
  queda como «cambios listos, sin commitear». Nunca `push`, `merge` ni `rebase`.
- Cada parche es un commit propio sobre `paceforge/main`, con un fragmento en
  `release_notes/` (`added/`, `changed/` o `breaking/`) y `./script/release-notes check` en
  verde.
- Reglas de `AGENTS.md`:
  - `match` exhaustivo sobre `WindowKind`, sin `_`, `matches!` ni `if let` que oculten
    variantes.
  - Un comentario `SAFETY` por cada bloque `unsafe`.
  - Módulos `#[cfg(test)]` al final del fichero.
  - Nada síncrono sobre `App` desde un callback del SO.
  - Test de regresión primero, verlo fallar, y romper el código a mano para comprobar que el
    test lo detecta.
- Windows solo se comprueba con `cargo check --target x86_64-pc-windows-msvc` (también
  `--tests`). Todo lo visual queda **pendiente de QA en Windows**: decirlo, no afirmarlo.
- Las regiones de entrada van en coordenadas lógicas de ventana (`Pixels`), como la API
  existente `Window::set_input_region`.
- La frontera de panic solo tiene efecto con `panic = "unwind"` (perfil por defecto de tests).

## Review Focus

1. **Monitores con distinto DPI (Windows):** el cursor llega en píxeles físicos de pantalla y
   la región en lógicos de ventana. La conversión usa la escala actual de esa ventana →
   test `cursor_conversion_uses_window_scale` (Task 9).
2. **Ventana movida o redimensionada con región parcial:** la conversión se hace en cada tick
   con el marco actual, nunca con uno guardado → test
   `cursor_conversion_uses_current_frame` (Tasks 9 y 10).
3. **Región cambiada a mitad de un arrastre:** el ratón sigue en la ventana hasta soltar el
   botón → test `region_change_keeps_grab_until_release` (Task 8).
4. **Overlay cerrado con seguimiento activo:** el temporizador se para y no hay callbacks
   sobre una ventana destruida → test nativo `closing_overlay_with_partial_region` (Task 10).
5. **El gancho de panic entra en panic:** no puede abortar → test
   `panicking_hook_does_not_abort` (Task 2).

---

### Task 0: Rama, remotos y línea base

**Files:**
- Create: `UPSTREAM`
- Create: `PACEFORGE_PATCHES.md`

- [ ] **Step 1: Remoto y rama**

```bash
git remote add upstream https://github.com/zed-industries/gpui.git
git fetch upstream
git switch -c paceforge/main
```

- [ ] **Step 2: Escribir `UPSTREAM`**

Una línea: `zed-industries/gpui <sha de main sobre el que se crea la rama> <fecha>`.

- [ ] **Step 3: Escribir `PACEFORGE_PATCHES.md`**

Una tabla con columnas `Parche | Commit | Estado | Upstream`, con filas P0, P1, P2/P3, P5 y
P6, todas en estado `local`.

- [ ] **Step 4: Instalar el target de Windows y medir la línea base**

```bash
rustup target add x86_64-pc-windows-msvc
cargo check -p gpui -p gpui_platform -p gpui_platform_macos
cargo check -p gpui_platform -p gpui_platform_windows --target x86_64-pc-windows-msvc
```

Expected: las dos terminan en verde. Si la de Windows falla en `main` sin parches, anotar el
error en `PACEFORGE_PATCHES.md` como «falla de base» y seguir.

- [ ] **Step 5: Commit** (`paceforge: Track upstream base and patch ledger`)

---

### Task 1: P0 — Manifiesto de Windows opcional

**Files:**
- Modify: `crates/gpui_platform/Cargo.toml` (`[features]` y la dependencia de la línea 117)
- Create: `release_notes/changed/windows-manifest-optional-in-gpui-platform.md`

**Interfaces:**
- Produces: la feature `windows-manifest` de `gpui_platform`, incluida en `default`.

- [ ] **Step 1: Comprobar el estado actual**

Run: `cargo tree -p gpui_platform --target x86_64-pc-windows-msvc --no-default-features -e features -i embed-resource`
Expected: aparece `embed-resource`. Ese es el fallo: el manifiesto se incrusta aunque se
quiten las features por defecto.

- [ ] **Step 2: Mover la feature**

- Quitar `"windows-manifest"` de la dependencia `gpui_platform_windows` en la línea 117 y
  declararla allí con `default-features = false`, conservando las features que hoy trae por
  defecto, salvo el manifiesto.
- Añadir `windows-manifest = ["gpui_platform_windows/windows-manifest"]` y meterla en
  `default`.

- [ ] **Step 3: Verificar**

Run: el mismo `cargo tree` del Step 1.
Expected: `embed-resource` ya no aparece.

Run: `cargo tree -p gpui_platform --target x86_64-pc-windows-msvc -e features -i embed-resource`
Expected: con las features por defecto, sí aparece.

Run: `cargo check -p gpui_platform --target x86_64-pc-windows-msvc --no-default-features`
Expected: en verde.

- [ ] **Step 4: Fragmento de release notes y `./script/release-notes check`**

Texto: `gpui_platform: The Windows manifest is now the default `windows-manifest` feature. Hosts that embed GPUI in a process with its own manifest can turn it off with `default-features = false`.`

- [ ] **Step 5: Commit** (`gpui_platform: Make the Windows manifest an optional default feature`)

---

### Task 2: P5 — Frontera de panic común

**Files:**
- Create: `crates/gpui/src/platform/panic_boundary.rs`
- Modify: `crates/gpui/src/platform.rs` (declarar el módulo)
- Modify: `crates/gpui/src/gpui.rs` (reexportar)

**Interfaces:**
- Produces:
  - `pub struct PlatformPanic { pub message: String, pub location: Option<String> }`
  - `pub fn set_platform_panic_hook(hook: impl Fn(&PlatformPanic) + Send + Sync + 'static)`
  - `pub fn platform_poisoned() -> bool`
  - `#[doc(hidden)] pub fn platform_panic_boundary<R>(fallback: impl FnOnce() -> R, f: impl FnOnce() -> R) -> R`

  Reglas: si la instancia ya está envenenada, devuelve `fallback()` sin llamar a `f`. Si `f`
  entra en panic: marca el envenenamiento (un `AtomicBool` del proceso), llama al gancho una
  sola vez (el gancho va dentro de su propio `catch_unwind`) y devuelve `fallback()`. El
  envenenamiento es de todo el proceso, porque el diseño usa una sola instancia GPUI por
  proceso.

- [ ] **Step 1: Escribir los tests que fallan** (módulo `#[cfg(test)]` al final de
  `panic_boundary.rs`)

```rust
#[test] fn boundary_returns_closure_result() {
    assert_eq!(platform_panic_boundary(|| 0, || 7), 7);
}
#[test] fn panic_returns_fallback_poisons_and_calls_hook_once() {
    // gancho que cuenta llamadas y guarda el mensaje
    assert_eq!(platform_panic_boundary(|| 0, || panic!("boom")), 0);
    assert!(platform_poisoned());
    assert_eq!(calls(), 1); assert_eq!(last_message(), "boom");
}
#[test] fn poisoned_boundary_skips_closure() {
    // tras envenenar: f no se ejecuta (un flag que f pondría a true sigue en false)
}
#[test] fn panicking_hook_does_not_abort() {
    // el gancho llama a panic!; la frontera devuelve fallback igualmente
}
```

El estado es global, así que cada test lo reinicia con un helper
`#[cfg(test)] fn reset_for_test()` y los tests se ejecutan en serie (un `Mutex` estático en
el módulo de test).

- [ ] **Step 2: Ejecutar y ver que fallan**

Run: `cargo test -p gpui panic_boundary`
Expected: FAIL (no compila: las funciones no existen).

- [ ] **Step 3: Implementar el módulo**

Mensaje: el `&str` o el `String` del payload; si es otra cosa, `"<non-string panic payload>"`.
`location`: `None`. El payload de `catch_unwind` no la trae, y el hook global de panics del
proceso no se toca, porque es del anfitrión.

- [ ] **Step 4: Ejecutar y ver que pasan.** Luego romper a mano (no marcar el envenenamiento),
  ver que falla `poisoned_boundary_skips_closure` y revertir.

Run: `cargo test -p gpui panic_boundary`
Expected: PASS, 4 tests.

- [ ] **Step 5: Commit** (forma parte del commit de P5; ver Task 4)

---

### Task 3: P5 — Windows

**Files:**
- Modify: `crates/gpui_platform_windows/src/platform.rs:1786-1795` (procedimiento de la ventana de mensajes)
- Modify: `crates/gpui_platform_windows/src/window.rs:2235` (`window_procedure` de las ventanas reales; `handle_msg` en `:2268`)
- Modify: `crates/gpui_platform_windows/src/dispatcher.rs:261,269` (trampolines del pool de hilos)
- Modify: `crates/gpui_platform_windows/src/platform.rs:1317` (bucle `GetMessageW` de `run`)

**Interfaces:**
- Consumes: `platform_panic_boundary`, `platform_poisoned` (Task 2).

- [ ] **Step 1: Envolver los dos procedimientos de ventana**

Siempre, no solo en debug. Se quita el `abort()`. El fallback es
`DefWindowProcW(hwnd, msg, wparam, lparam)`. La liberación de `GWLP_USERDATA` en
`WM_NCDESTROY` se hace fuera de la frontera, para que no se pierda tras un panic.

- [ ] **Step 2: Envolver los trampolines del despachador** (el fallback es `()`).

- [ ] **Step 3: Salir del bucle si la instancia está envenenada**

En el bucle de `run` (`platform.rs:1317`), después de despachar cada mensaje: si
`platform_poisoned()`, salir del bucle. `Application::run` vuelve y el hilo del anfitrión
termina.

- [ ] **Step 4: Verificar**

Run: `cargo check -p gpui_platform_windows --target x86_64-pc-windows-msvc --tests`
Expected: en verde. La prueba de comportamiento la hace el escenario de lifecycle de la
Task 4, que también corre en Windows: **pendiente de QA en Windows**.

---

### Task 4: P5 — macOS y escenario de proceso

**Files:**
- Modify: `crates/gpui_platform_apple/src/dispatcher.rs:214` (`trampoline` de GCD)
- Modify: `crates/gpui_platform_macos/src/window.rs`, `crates/gpui_platform_macos/src/platform.rs` (todas las funciones `extern "C"` / `extern "C-unwind"` registradas en clases Objective-C)
- Modify: `crates/gpui_platform/tests/lifecycle/shutdown.rs` (nuevo escenario)
- Create: `release_notes/changed/platform-panic-boundary.md`

**Interfaces:**
- Consumes: Task 2.

- [ ] **Step 1: Escribir el escenario de regresión** `Scenario::PanicInRender` en
  `tests/lifecycle/shutdown.rs`

El hijo:
1. Registra con `set_platform_panic_hook` un gancho que escribe `HOOK:<mensaje>` en stderr y
   llama a `std::process::exit(42)`.
2. Abre una ventana cuya `render` hace `panic!("lifecycle render panic")` en el segundo frame.

El padre exige: código de salida `42` y que stderr contenga
`HOOK:lifecycle render panic`. Si el proceso aborta (SIGABRT en macOS, `0xC0000409` en
Windows), el escenario falla.

- [ ] **Step 2: Ejecutar y ver que falla**

Run: `cargo test -p gpui_platform --test lifecycle`
Expected: FAIL en `panic_in_render`, por terminación anormal y no por exit 42.

- [ ] **Step 3: Envolver los puntos de entrada de macOS**

- Una macro `guarded!(fallback, body)` en un módulo nuevo,
  `crates/gpui_platform_macos/src/panic_guard.rs`, aplicada al cuerpo de cada función
  registrada con `add_method`. Para encontrarlas:
  `grep -n 'extern "C' crates/gpui_platform_macos/src/{window,platform}.rs`.
- El fallback de cada una es el valor neutro de su tipo de retorno: `()`, `NO` para `Bool` y
  `null` para punteros.
- En el `trampoline` de GCD, el fallback es `()`.

- [ ] **Step 4: Ocultar las ventanas tras el primer panic en macOS**

Al envenenarse, encolar en la cola principal un `orderOut:` de todas las ventanas GPUI. No se
cierran: el estado podría estar a medias.

- [ ] **Step 5: Ejecutar y ver que pasa.** Luego romper a mano (quitar la macro de
  `displayLayer:` o de su equivalente de frame), ver que vuelve el SIGABRT y revertir.

Run: `cargo test -p gpui_platform --test lifecycle`
Expected: PASS.

- [ ] **Step 6: Fragmento de release notes, `./script/release-notes check` y `cargo check` de
  Windows** (Task 3, Step 4)

- [ ] **Step 7: Commit** (`gpui: Catch panics at platform callback boundaries`; incluye las
  Tasks 2–4)

---

### Task 5: P6 — Modo incrustado en macOS

**Files:**
- Modify: `crates/gpui_platform_macos/src/platform.rs`:
  - `headless: bool` (línea 230) pasa a `mode: MacPlatformMode`
  - `new` (`:275`)
  - `run` (`:531`)
  - `quit` y las funciones que usan `get_mac_platform`
  - registro de observadores (`:1352-1420`)
- Modify: `crates/gpui_platform/src/gpui_platform.rs` (nueva `embedded()`)
- Create: `crates/gpui_platform_macos/tests/embedded.rs` (`harness = false`) y su entrada `[[test]]` en `crates/gpui_platform_macos/Cargo.toml`
- Create: `release_notes/added/macos-embedded-platform.md`

**Interfaces:**
- Produces:
  - `pub enum MacPlatformMode { Windowed, Headless, Embedded }`
  - `impl MacPlatform { pub fn new(headless: bool) -> Self /* sin cambios para quien la usa */; pub fn new_embedded() -> Self }`
  - `#[cfg(target_os = "macos")] pub fn gpui_platform::embedded() -> gpui::Application`
    (para usar con `Application::run_embedded`)

- [ ] **Step 1: Escribir el test que falla** `crates/gpui_platform_macos/tests/embedded.rs`

Un binario propio, porque necesita el hilo principal:
1. Crea `NSApplication.sharedApplication` (la clase base, no `GPUIApplication`) e instala un
   delegado propio, `TestDelegate`.
2. Llama a `Application::with_platform(Rc::new(MacPlatform::new_embedded())).run_embedded(..)`.

Comprueba, en este orden:
- `run_embedded` vuelve antes de llamar a `[NSApp run]`.
- `NSApp.delegate` sigue siendo `TestDelegate` y la clase de `NSApp` sigue siendo
  `NSApplication`.
- Dentro del callback se abre una ventana y su primer frame se pinta. Se comprueba con un
  `oneshot` que se resuelve en `on_next_frame`.
- Publicar `NSApplicationDidChangeScreenParametersNotification` dispara el observador de
  pantallas de GPUI.
- `cx.quit()` no termina el proceso: tras un tick del run loop, el test sigue vivo.
- El test termina con `[NSApp stop:]` y `exit(0)`. Si algo falla: exit 1 con el motivo en
  stderr.

- [ ] **Step 2: Ejecutar y ver que falla**

Run: `cargo test -p gpui_platform_macos --test embedded`
Expected: FAIL (no compila: `new_embedded` no existe).

- [ ] **Step 3: Implementar**

- `run` en modo `Embedded`: llama a `on_finish_launching()` y vuelve. No llama a
  `sharedApplication` sobre `APP_CLASS`, ni a `setDelegate:`, ni escribe ivars, ni llama a
  `[app run]`.
- Observadores: sacar el registro de `did_finish_launching` a una función
  `register_platform_observers(observer)`. En modo incrustado, `observer` es una instancia de
  una clase nueva, `GPUIEmbeddedObserver`, con los cuatro selectores
  (`onKeyboardLayoutChange:`, `onScreenParametersChange:`, `onSystemSleep:`,
  `onSystemWake:`) y el ivar del puntero a la plataforma. Su ciclo de vida va atado a
  `MacPlatform`: se da de baja en `Drop`.
- No soportado en modo incrustado, con `log::warn!` una vez y sin hacer nada: `quit`,
  `set_menus`, menú del dock, abrir URL, reapertura, `activate`, `hide`, `unhide` y
  `set_activation_policy`.
- `gpui_platform::embedded()` solo con `cfg(target_os = "macos")`, documentado como «para
  `Application::run_embedded`, cuando otro framework es dueño de `NSApplication`».

- [ ] **Step 4: Ejecutar y ver que pasa.** Luego romper a mano (registrar los observadores
  solo en `did_finish_launching`), ver que falla la aserción de pantallas y revertir.

Run: `cargo test -p gpui_platform_macos --test embedded && cargo test -p gpui_platform --test native`
Expected: PASS los dos. El segundo comprueba que el modo con ventana no cambia.

- [ ] **Step 5: Fragmento de release notes y `./script/release-notes check`**

- [ ] **Step 6: Commit** (`gpui_platform_macos: Add an embedded mode for hosts that own NSApplication`)

---

### Task 6: P1 — `WindowKind::Overlay` en `gpui` y backends que lo rechazan

**Files:**
- Modify: `crates/gpui/src/platform.rs:3323` (`WindowKind`) y nuevo `crates/gpui/src/platform/overlay.rs`
- Modify: `crates/gpui/src/window.rs:1421` (`minimum_frame_interval`) y quien lo llama (`:1702`, `:2047`)
- Modify: los `match` sobre `WindowKind` en `gpui_platform_linux` (wayland y x11), `gpui_platform_web/src/platform.rs` e iOS
- Modify: `crates/gpui/src/platform/test/window.rs` (aceptar `Overlay`)
- Create: `release_notes/added/window-kind-overlay.md`

**Interfaces:**
- Produces:

```rust
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OverlayOptions { pub taskbar: TaskbarPresence }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TaskbarPresence { #[default] Grouped, Hidden }
// WindowKind::Overlay(OverlayOptions)
#[derive(Debug, thiserror::Error)] #[error("overlay windows are not supported on this platform")]
pub struct OverlayNotSupportedError;
```

- [ ] **Step 1: Escribir el test que falla** en el módulo de tests de `crates/gpui/src/window.rs`

```rust
#[test] fn overlay_windows_ignore_inactive_frame_interval() {
    // minimum_frame_interval con kind Overlay, inactivo y Some(33 ms) → None
    // el mismo caso con kind Normal → Some(33 ms)
}
```

`minimum_frame_interval` recibe un parámetro nuevo, `is_overlay: bool`, que el llamador
saca de `WindowKind`.

- [ ] **Step 2: Ejecutar y ver que falla**

Run: `cargo test -p gpui overlay_windows_ignore_inactive_frame_interval`
Expected: FAIL (no compila).

- [ ] **Step 3: Implementar**

- La variante, los tipos y el parámetro.
- Linux, web e iOS devuelven `OverlayNotSupportedError` desde `open_window`, igual que hacen
  con `AnchoredPopup` donde no lo soportan.
- `TestWindow` lo acepta.
- macOS y Windows, de momento, con `todo!()` dentro de su rama: se sustituyen en las
  Tasks 7 y 8. **No se hace commit con `todo!()`:** las Tasks 6–8 van en un solo commit.

- [ ] **Step 4: Ejecutar y ver que pasa**

Run: `cargo test -p gpui overlay_windows_ignore_inactive_frame_interval && cargo check -p gpui_platform --features x11,wayland`
Expected: PASS y en verde. La comprobación de Linux puede requerir sus dependencias de
sistema; si no están, anotarlo y seguir.

---

### Task 7: P1 — Overlay en macOS

**Files:**
- Modify: `crates/gpui_platform_macos/src/window.rs`:
  - clases en `:84-109` (nueva `OVERLAY_PANEL_CLASS`)
  - `build_window_class` (`:421`; `canBecomeKeyWindow` / `canBecomeMainWindow` en `:428-435`)
  - creación (`:1081`) y configuración (`:1363`)
- Create: `crates/gpui_platform/tests/native/overlay.rs` y el `mod overlay;` en `tests/native/main.rs`

**Interfaces:**
- Consumes: `WindowKind::Overlay(OverlayOptions)` (Task 6).

- [ ] **Step 1: Escribir los tests nativos que fallan** en `tests/native/overlay.rs`

```rust
#[test] async fn overlay_never_becomes_active(cx: &mut AsyncApp) {
    // abre una ventana normal con focus: true y espera a que esté activa;
    // abre un Overlay con focus: true y show: true;
    // tras un frame: overlay.is_window_active() == false y la normal sigue activa
}
#[test] async fn overlay_renders_without_focus(cx: &mut AsyncApp) {
    // dos frames seguidos del overlay llegan sin que se active (on_next_frame dos veces)
}
```

- [ ] **Step 2: Ejecutar y ver que fallan**

Run: `cargo test -p gpui_platform --test native overlay`
Expected: FAIL (`todo!()` de la Task 6).

- [ ] **Step 3: Implementar**

- `OVERLAY_PANEL_CLASS = build_window_class(c"GPUIOverlayPanel", NSPanel)` con
  `canBecomeKeyWindow` y `canBecomeMainWindow` → `NO`. Hace falta un parámetro nuevo en
  `build_window_class`, porque hoy es `yes` fijo.
- Máscara: `Borderless | NonactivatingPanel`, más `Resizable` si `is_resizable`.
- Nivel: `NSPopUpWindowLevel`.
- `collectionBehavior`: `CanJoinAllSpaces | FullScreenAuxiliary | Stationary | IgnoresCycle`.
- `setHidesOnDeactivate:NO`.
- Fondo transparente y sin sombra.
- Mostrar con `orderFrontRegardless`, nunca con `makeKeyAndOrderFront:`, aunque
  `focus: true`.

- [ ] **Step 4: Ejecutar y ver que pasan.** Luego romper a mano (`canBecomeKeyWindow` → YES)
  y ver que falla `overlay_never_becomes_active`. Revertir.

Run: `cargo test -p gpui_platform --test native overlay`
Expected: PASS.

---

### Task 8: P1 — Overlay en Windows

**Files:**
- Modify: `crates/gpui_platform_windows/src/window.rs:878`, `:907-930`, `:1026` (estilos y creación)
- Modify: `crates/gpui_platform_windows/src/window/events.rs:69` (`WM_MOUSEACTIVATE`)
- Modify: el código que muestra la ventana: `ShowWindow` / `SetWindowPos` en `window.rs`
- Create: `release_notes` (ya creado en la Task 6; ampliar el texto)

**Interfaces:**
- Consumes: Task 6.
- Produces: `fn overlay_styles(options: OverlayOptions, is_resizable: bool) -> (WINDOW_EX_STYLE, WINDOW_STYLE)`
  en `window.rs`.

- [ ] **Step 1: Escribir el test** (módulo de tests de `window.rs`; solo compila para Windows)

```rust
#[test] fn overlay_styles_never_activate() {
    let (ex, st) = overlay_styles(OverlayOptions { taskbar: TaskbarPresence::Grouped }, true);
    assert!(ex.contains(WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_NOREDIRECTIONBITMAP | WS_EX_APPWINDOW));
    assert!(!ex.contains(WS_EX_TOOLWINDOW));
    assert!(st.contains(WS_POPUP | WS_THICKFRAME));
    let (ex, st) = overlay_styles(OverlayOptions { taskbar: TaskbarPresence::Hidden }, false);
    assert!(ex.contains(WS_EX_TOOLWINDOW) && !ex.contains(WS_EX_APPWINDOW));
    assert!(!st.contains(WS_THICKFRAME));
}
```

- [ ] **Step 2: Implementar**

- `overlay_styles` según el test.
- `WM_MOUSEACTIVATE` → `MA_NOACTIVATE` cuando la ventana es `Overlay`. Las demás siguen con
  `MA_ACTIVATE`.
- Mostrar con `SW_SHOWNOACTIVATE`, y todo `SetWindowPos` de esa ventana con
  `SWP_NOACTIVATE`.

- [ ] **Step 3: Verificar**

Run: `cargo check -p gpui_platform_windows --target x86_64-pc-windows-msvc --tests`
Expected: en verde. Los tests de la Task 7 cubren Windows cuando se ejecuten allí:
**pendiente de QA en Windows**.

- [ ] **Step 4: `./script/release-notes check` y commit**
  (`gpui: Add WindowKind::Overlay for non-activating always-on-top windows`; Tasks 6–8)

---

### Task 9: P2/P3 — Decisión de la región de entrada y método requerido

**Files:**
- Create: `crates/gpui/src/platform/input_region.rs`
- Modify: `crates/gpui/src/platform.rs:1553` (`set_input_region` pasa a ser requerido)
- Modify: los `impl PlatformWindow` sin implementación propia:
  - `crates/gpui_platform_web/src/window.rs:722`
  - `crates/gpui_platform_ios/src/ios/window.rs:837`
  - `crates/gpui_platform_linux/src/linux/headless/window.rs:62`
  - `crates/gpui/src/platform/test/window.rs:521`
- Modify: `crates/gpui/src/window.rs:2830` (doc: Windows y macOS soportados)

**Interfaces:**
- Produces:

```rust
#[doc(hidden)]
pub struct InputRegionTracker { /* region, grabbed, accepting: Option<bool> */ }
impl InputRegionTracker {
    pub fn new(region: Option<&[Bounds<Pixels>]>) -> Self;
    /// true solo con rectángulos no vacíos: hay que leer el cursor periódicamente.
    pub fn needs_tracking(&self) -> bool;
    /// cursor en coordenadas lógicas de ventana (None si no se conoce).
    /// Devuelve Some(accept) solo cuando el estado nativo debe cambiar; la primera llamada siempre.
    pub fn update(&mut self, cursor: Option<Point<Pixels>>, button_down: bool) -> Option<bool>;
    pub fn set_region(&mut self, region: Option<&[Bounds<Pixels>]>);
}
#[doc(hidden)]
pub fn cursor_to_window(cursor_screen: Point<f64>, window_origin_screen: Point<f64>, scale: f32) -> Point<Pixels>;
// TestWindow: pub fn input_region(&self) -> Option<Vec<Bounds<Pixels>>>
```

  Reglas:
  - `None`: siempre acepta.
  - `Some(&[])`: nunca acepta.
  - Rectángulos: acepta si el cursor está dentro de alguno (incluye borde izquierdo y
    superior, excluye derecho e inferior) o si hay arrastre en curso.
  - El arrastre empieza cuando se pulsa un botón con el cursor dentro y acabando de aceptar.
    Termina al soltar.
  - Un cambio de región durante un arrastre no lo corta.

- [ ] **Step 1: Escribir los tests que fallan** (final de `input_region.rs`)

```rust
#[test] fn none_always_accepts() { /* update(any) == Some(true) y luego None */ }
#[test] fn empty_never_accepts() { /* Some(false) y luego None */ }
#[test] fn inside_accepts_outside_passes_through() {
    // región [Bounds(10,10,20,20)]: (15,15)→Some(true); (15,16)→None; (40,40)→Some(false)
}
#[test] fn edges_are_half_open() { /* (10,10) dentro; (30,30) fuera */ }
#[test] fn press_inside_keeps_input_while_dragging_out() {
    // (15,15,down=false)→Some(true); (15,15,true)→None; (40,40,true)→None; (40,40,false)→Some(false)
}
#[test] fn press_outside_does_not_grab() { /* (40,40,true)→Some(false); (15,15,true)→Some(true) */ }
#[test] fn region_change_keeps_grab_until_release() { /* Review Focus 3 */ }
#[test] fn unknown_cursor_passes_through() { /* update(None, false) con rects → Some(false) */ }
#[test] fn cursor_conversion_uses_window_scale() {
    // cursor_to_window((300,300), (100,100), 2.0) == point(px(100.), px(100.))   // Review Focus 1
}
#[test] fn cursor_conversion_uses_current_frame() {
    // el mismo cursor con dos orígenes distintos da dos puntos distintos           // Review Focus 2
}
```

- [ ] **Step 2: Ejecutar y ver que fallan**

Run: `cargo test -p gpui input_region`
Expected: FAIL (no compila).

- [ ] **Step 3: Implementar el tracker, hacer el método requerido e implementar los backends
  sin soporte**

En web, iOS y Linux headless, implementación explícita vacía con el comentario
`// Unsupported: <motivo>`. `TestWindow` guarda la región.

- [ ] **Step 4: Ejecutar y ver que pasan.** Luego romper a mano (quitar la condición de
  arrastre) y ver que falla `press_inside_keeps_input_while_dragging_out`. Revertir.

Run: `cargo test -p gpui input_region && cargo check -p gpui_platform`
Expected: PASS y en verde.

---

### Task 10: P2/P3 — `set_input_region` en macOS

**Files:**
- Modify: `crates/gpui_platform_macos/src/window.rs` (`impl PlatformWindow for MacWindow`, `:1579`)
- Modify: `crates/gpui_platform/tests/native/overlay.rs`

**Interfaces:**
- Consumes: `InputRegionTracker` y `cursor_to_window` (Task 9).

- [ ] **Step 1: Escribir los tests nativos que fallan**

```rust
#[test] async fn input_region_round_trips_on_overlay(cx: &mut AsyncApp) {
    // sobre un Overlay: set_input_region(Some(&[])), Some(&[rect]), None, en ese orden;
    // la ventana sigue pintando frames tras cada cambio
}
#[test] async fn closing_overlay_with_partial_region(cx: &mut AsyncApp) {
    // región parcial → cerrar la ventana → esperar 3 frames de otra ventana sin panic  // Review Focus 4
}
```

- [ ] **Step 2: Ejecutar y ver que fallan**

Run: `cargo test -p gpui_platform --test native input_region closing_overlay`
Expected: FAIL. La regresión real es que hoy macOS ignora la región, cosa que estos tests no
ven. Por eso el Step 4 rompe el código a propósito y el laboratorio (plan 3, L2/L2b) lo
verifica a mano. Si los tests pasan ya en este paso, anotarlo y seguir.

- [ ] **Step 3: Implementar**

- `None` / `Some(&[])`: `setIgnoresMouseEvents:` fijo y sin temporizador.
- Rectángulos: un `NSTimer` de 1/60 s en `NSRunLoopCommonModes` que:
  1. lee `NSEvent.mouseLocation` y `NSEvent.pressedMouseButtons`;
  2. convierte el cursor con `cursor_to_window`, usando el `frame` actual (la `y` de AppKit
     crece hacia arriba: invertirla con la altura del marco) y `backingScaleFactor = 1.0`,
     porque en AppKit los puntos ya son lógicos;
  3. aplica el resultado de `update` con `setIgnoresMouseEvents:`.
- El temporizador se invalida al cambiar a una región fija, al ocultar o al cerrar la ventana
  (en `dealloc` y en `close`).

- [ ] **Step 4: Ejecutar y ver que pasan.** Luego romper a mano (no invalidar el temporizador
  al cerrar) y ver que falla `closing_overlay_with_partial_region`. Revertir.

Run: `cargo test -p gpui_platform --test native overlay`
Expected: PASS.

---

### Task 11: P2/P3 — `set_input_region` en Windows

**Files:**
- Modify: `crates/gpui_platform_windows/src/window.rs` (`impl PlatformWindow for WindowsWindow`, `:1094`)
- Modify: `crates/gpui_platform_windows/src/window/events.rs` (`WM_NCHITTEST` en `:81`, `WM_TIMER`, `WM_NCDESTROY`)

**Interfaces:**
- Consumes: Task 9.

- [ ] **Step 1: Implementar**

- No aceptar: añadir `WS_EX_TRANSPARENT | WS_EX_LAYERED` con `SetWindowLongPtrW(GWL_EXSTYLE)`
  y responder `HTTRANSPARENT` en `WM_NCHITTEST`.
- Aceptar: quitar los dos estilos y volver al hit-test normal.
- Rectángulos: `SetTimer(hwnd, INPUT_REGION_TIMER_ID, 16, None)`. En `WM_TIMER`:
  1. `GetCursorPos`;
  2. convertir con `cursor_to_window`, usando el origen actual de la ventana en pantalla y su
     escala (DPI de esa ventana);
  3. botones con `GetAsyncKeyState` (`VK_LBUTTON`, `VK_RBUTTON`, `VK_MBUTTON`);
  4. aplicar `update`.
- `KillTimer` al pasar a una región fija, al ocultar y en `WM_NCDESTROY`.
- Comentario junto al temporizador:
  `// shortcut: WM_TIMER has ~15.6 ms resolution; move to the vsync worker if switching latency matters on Windows QA.`

- [ ] **Step 2: Verificar**

Run: `cargo check -p gpui_platform_windows --target x86_64-pc-windows-msvc --tests`
Expected: en verde. Los tests de la Task 10 cubren Windows al ejecutarse allí. Riesgo
concreto que la QA tiene que mirar: `WS_EX_LAYERED` sin `SetLayeredWindowAttributes` hace
invisible una ventana normal; con `WS_EX_NOREDIRECTIONBITMAP` y DirectComposition, PaceForge
dice que funciona en producción. **Pendiente de QA en Windows.**

- [ ] **Step 3: Fragmento** `release_notes/added/input-region-windows-macos.md`,
  `./script/release-notes check` y commit
  (`gpui: Support Window::set_input_region on Windows and macOS`; Tasks 9–11)

---

### Task 12: `start_window_resize` en macOS

**Files:**
- Create: `crates/gpui_platform_macos/src/window_resize.rs`
- Modify: `crates/gpui_platform_macos/src/window.rs` (`start_window_resize` junto a `start_window_move`, `:2579`; manejadores `mouseDragged:` y `mouseUp:`)
- Create: `release_notes/added/macos-start-window-resize.md`

**Interfaces:**
- Produces: `pub(crate) fn resize_frame(edge: ResizeEdge, start: Bounds<f64>, start_mouse: Point<f64>, mouse: Point<f64>, min: Size<f64>) -> Bounds<f64>`.
  Todo en coordenadas de pantalla de AppKit (origen abajo a la izquierda, `y` hacia arriba).

- [ ] **Step 1: Escribir los tests que fallan** (final de `window_resize.rs`)

```rust
#[test] fn right_edge_grows_width_only() { /* start 0,0,100x100; mouse +30x → 130x100, origen igual */ }
#[test] fn left_edge_moves_origin_and_shrinks() { /* +30x → origin.x 30, width 70 */ }
#[test] fn top_edge_grows_height_keeps_origin() { /* +20y → height 120, origin.y igual */ }
#[test] fn bottom_edge_moves_origin_down() { /* -20y → origin.y -20, height 120 */ }
#[test] fn corner_combines_both_axes() { /* TopLeft */ }
#[test] fn min_size_clamps_without_moving_opposite_edge() { /* Left con +95x y min 20 → width 20, borde derecho fijo en 100 */ }
```

- [ ] **Step 2: Ejecutar y ver que fallan**

Run: `cargo test -p gpui_platform_macos window_resize`
Expected: FAIL (no compila).

- [ ] **Step 3: Implementar `resize_frame` y conectarlo**

- `start_window_resize(edge)` guarda `ResizeDrag { edge, start_frame, start_mouse }` en el
  estado de la ventana, si es redimensionable.
- `mouseDragged:` aplica `setFrame:display:` con `resize_frame`. El mínimo es el
  `minSize` de la ventana.
- `mouseUp:` borra el arrastre.
- No se activa la ventana en ningún momento.

- [ ] **Step 4: Ejecutar y ver que pasan.** Luego romper a mano (no fijar el borde opuesto al
  limitar) y ver que falla `min_size_clamps_without_moving_opposite_edge`. Revertir.

Run: `cargo test -p gpui_platform_macos window_resize`
Expected: PASS.

- [ ] **Step 5: `./script/release-notes check` y commit**
  (`gpui_platform_macos: Implement interactive window resize`)

---

### Task 13: Ejemplo `overlay` y cierre

**Files:**
- Create: `crates/gpui/examples/overlay.rs` (y su entrada `[[example]]` si las demás la tienen)
- Modify: `PACEFORGE_PATCHES.md`, `UPSTREAM`

- [ ] **Step 1: Escribir el ejemplo**

- Un overlay de 320×120, transparente, con un contador animado a 60 FPS y un botón «Clic
  aquí» en una esquina.
- Una ventana normal de control con tres botones:
  1. «Bloquear», que aplica `set_input_region(Some(&[]))`;
  2. «Solo botón», con la región igual al rectángulo del botón;
  3. «Desbloquear», que aplica `None` y deja mover y redimensionar el overlay desde sus bordes
     con `start_window_move` / `start_window_resize`.

- [ ] **Step 2: Verificación manual en macOS**

Run: `cargo run -p gpui --example overlay`

Expected, comprobado a mano y anotado en `PACEFORGE_PATCHES.md`:
- (a) El overlay nunca roba el foco a la ventana de control ni a otra app.
- (b) Bloqueado: el clic llega a la app que haya debajo (por ejemplo Finder).
- (c) «Solo botón»: el botón recibe su clic y el resto del overlay deja pasar el clic.
- (d) Desbloqueado: se mueve y redimensiona sin activarse.
- (e) Se ve en todos los escritorios y sobre una app a pantalla completa.

- [ ] **Step 3: Verificación completa**

```bash
cargo test -p gpui panic_boundary input_region overlay_windows_ignore_inactive_frame_interval
cargo test -p gpui_platform --test native
cargo test -p gpui_platform --test lifecycle
cargo test -p gpui_platform_macos
cargo check --workspace --target x86_64-pc-windows-msvc --tests
cargo clippy -p gpui -p gpui_platform -p gpui_platform_macos -- -D warnings
./script/release-notes check
```

Expected: todo en verde. Lo que falle por razones previas al fork, anotarlo como falla de base
(Task 0), no taparlo.

- [ ] **Step 4: Actualizar `PACEFORGE_PATCHES.md`** (commit de cada parche y estado), con
  una sección «Notas para anfitriones», que es lo que el diseño pide documentar:
  - En un proceso ajeno no se llama a `set_app_identity`, porque cambia el AppUserModelID de
    todo el proceso.
  - `timeBeginPeriod(1)` afecta a todo el proceso mientras GPUI lo pida.
  - Sin la feature `windows-manifest`, el manifiesto del exe tiene que declarar Common
    Controls v6 y DPI PerMonitorV2.
  - Con `panic = "abort"`, la frontera de panic no tiene efecto.

  **Y commit** (`paceforge: Add overlay example and update patch ledger`)
