# Laboratorio `flutter_gpui_lab` (plan 3 de 3) — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Una app Flutter de escritorio que aloja overlays GPUI (fork `gpui_overlays`) y
gpui-kit (fork `gpui-kit_overlays`) en el mismo proceso a través de flutter_rust_bridge v2,
y que demuestra y mide los escenarios L1–L6 del diseño en macOS.

**Architecture:** Un crate Rust `lab_overlays` (cdylib, `panic = "unwind"`) con tres capas:
`core` (lógica pura con tests), `host` (GPUI: vistas de overlay, consumidor de comandos en el
ejecutor de primer plano, arranque por plataforma) y `api` (superficie frb). Tras `start`,
toda llamada del anfitrión es un `Command` enviado por canal a una tarea del ejecutor de
primer plano de GPUI, así que corre dentro de la frontera de panic y no depende del hilo
desde el que llama Dart. Solo `start`/`stop` difieren por plataforma (`cfg_select!`).

**Tech Stack:** Flutter 3.50.1 / Dart 3.14.0, flutter_rust_bridge 2.13.0 (crate, codegen y
paquete Dart), Rust 1.100.0 edición 2024, GPUI y gpui-component de los forks en
`paceforge/main`.

**Spec:** `docs/superpowers/specs/2026-12-21-gpui-flutter-overlays-design.md` (§5.4, §5.5,
§7). Base: `gpui_overlays` `paceforge/main` en `98f4d46d`, `gpui-kit_overlays`
`paceforge/main` en `01440308`.

## Global Constraints

- Repo nuevo y local: `~/Development/flutter_gpui_lab`, rama `main`, sin remoto.
- **Commits solo si Bruno lo autoriza al ejecutar.** Sin autorización, cada paso «Commit»
  queda como «cambios listos, sin commitear». Nunca `push`, `merge` ni `rebase`, y nunca en
  los repos de los forks.
- Versiones fijadas exactamente: `flutter_rust_bridge = "=2.13.0"` (Rust),
  `flutter_rust_bridge: 2.13.0` (Dart), `cargo install flutter_rust_bridge_codegen --version 2.13.0 --locked`.
- `rust/rust-toolchain.toml` con `channel = "1.100.0"`, igual que los forks.
- Los forks se enlazan por ruta (aún no están subidos):
  `[patch.crates-io]` en `rust/Cargo.toml` hacia `../../gpui_overlays-paceforge/crates/{gpui,gpui_platform,gpui_platform_apple,gpui_platform_web,sum_tree}`
  y `gpui-pre-macros` hacia `../../gpui-kit_overlays-paceforge/crates/gpui-pre-macros`. Comentario
  `shortcut:` que diga que pasa a `git` + `rev` cuando los forks estén subidos.
- `panic = "unwind"` en todos los perfiles del crate: ningún `panic = "abort"`.
- `gpui_platform` con `default-features = false` (sin `windows-manifest`): el manifiesto del
  runner de Windows declara Common Controls v6 y DPI PerMonitorV2 (P0).
- Notas para anfitriones de `PACEFORGE_PATCHES.md` del fork, todas obligatorias:
  - no llamar a `set_app_identity`;
  - cerrar las ventanas de GPUI antes de soltar el `ApplicationHandle`;
  - toda llamada del anfitrión entra por el ejecutor de primer plano o va dentro de
    `gpui::platform_panic_boundary`;
  - tras `gpui::platform_poisoned()` o el gancho, no se vuelve a llamar a GPUI;
  - el gancho de `gpui::set_platform_panic_hook` no llama a GPUI.
- Overlays: `WindowKind::Overlay(OverlayOptions { taskbar: TaskbarPresence::Hidden })`,
  `titlebar: None`, `focus: false`, `is_resizable: true`,
  `window_background: WindowBackgroundAppearance::Transparent`, tamaño inicial `320 × 120`
  lógicos, botón interactivo en `Bounds::new(point(px(212.), px(8.)), size(px(100.), px(32.)))`
  (los mismos valores que `crates/gpui/examples/overlay.rs` del fork, del que se copia la
  lógica de bordes para mover y redimensionar).
- Los tests de GPUI del crate nunca provocan un panic: el envenenamiento es de todo el
  proceso y rompería el resto de tests. L5 se prueba solo en la app.
- Windows solo se comprueba con `cargo check --target x86_64-pc-windows-msvc` (con
  `export PATH=/opt/homebrew/opt/llvm/bin:$PATH`). Todo lo visual queda **pendiente de QA en
  Windows**: decirlo, no afirmarlo.
- Flutter: seguir `flutter-engineering-guardrails`; Rust: `rust-engineering-guardrails`.

## Review Focus

1. **Llamadas tras un panic.** Después de L5, `push`, `set_*` y `stop` devuelven
   `Err(LabError::Poisoned)` sin tocar GPUI ni bloquear; la app Flutter sigue viva. → test de
   `Lifecycle` (Task 1) y comprobación en L5 (Task 7).
2. **Orden de vida.** Cualquier llamada antes de `start` → `NotRunning`; `start` dos veces →
   `AlreadyRunning`; tras `stop`, `start` → `Stopped` (el laboratorio no relanza GPUI). → test
   de `Lifecycle` (Task 1).
3. **Ráfagas de `push`.** Mil `push` seguidos sin que GPUI corra no hacen crecer ninguna cola:
   la vista pinta el último valor. → test `push_burst_keeps_only_latest` (Task 2).
4. **Overlays nuevos heredan el estado.** Al pasar de 1 a 27 overlays con bloqueo y región
   puestos, los nuevos nacen bloqueados con la misma región. → test
   `new_overlays_inherit_lock_and_region` (Task 2).
5. **`stop` con overlays abiertos.** Cierra las ventanas y suelta el `ApplicationHandle` en un
   turno posterior de la cola principal, sin envenenar GPUI. → paso de `stop` en Task 7
   (comprueba `platform_poisoned() == false` tras `Stopped`).

---

### Task 0: Esqueleto del repo, flutter_rust_bridge y enlace a los forks

**Files:**
- Create: `~/Development/flutter_gpui_lab/` (app de `flutter create`), `rust/` y
  `rust_builder/` (de `flutter_rust_bridge_codegen integrate`), `rust/rust-toolchain.toml`,
  `flutter_rust_bridge.yaml`, `README.md`.
- Modify: `rust/Cargo.toml`, `pubspec.yaml`.

**Interfaces:**
- Produces: crate `lab_overlays` (`crate-type = ["cdylib", "staticlib"]`) con módulos vacíos
  `api`, `core`, `host`; codegen que lee `crate::api` y escribe en `lib/src/rust`.

- [ ] **Step 1: Instalar el codegen**

Run: `cargo install flutter_rust_bridge_codegen --version 2.13.0 --locked`
Expected: `flutter_rust_bridge_codegen --version` imprime `2.13.0`.

- [ ] **Step 2: Crear la app**

Run: `cd ~/Development && flutter create --platforms=macos,windows --org dev.paceforge --project-name flutter_gpui_lab flutter_gpui_lab && cd flutter_gpui_lab && git init -b main`
Expected: `flutter analyze` sin errores.

- [ ] **Step 3: Integrar frb**

Mirar `flutter_rust_bridge_codegen integrate --help` y crear el crate con nombre
`lab_overlays` en `rust/`. Fijar `flutter_rust_bridge = "=2.13.0"` en `rust/Cargo.toml` y
`flutter_rust_bridge: 2.13.0` en `pubspec.yaml`. `flutter_rust_bridge.yaml`:
`rust_input: crate::api`, `rust_root: rust/`, `dart_output: lib/src/rust`.

- [ ] **Step 4: Toolchain y forks**

`rust/rust-toolchain.toml` con `1.100.0`. Dependencias de `lab_overlays`: `gpui = "0.3"`,
`gpui_platform = { version = "0.3", default-features = false, features = ["font-kit"] }`,
`gpui-component = { path = "../../gpui-kit_overlays-paceforge/crates/component", default-features = false, features = ["gpui-pre"] }`,
`async-channel = "2.5"`, `anyhow = "1"`, `log = "0.4"`; en macOS `dispatch2 = "0.3"` (el mismo
que usa el fork para la cola principal). Dev: `gpui = { version = "0.3", features = ["test-support"] }`.
Añadir el `[patch.crates-io]` de Global Constraints.

- [ ] **Step 5: Comprobar que compila y que cargokit usa 1.100.0**

Run: `cd rust && cargo check && cd .. && flutter build macos --debug 2>&1 | tee /tmp/lab-build.log`
Expected: build verde. En el log, la compilación Rust usa 1.100.0. Si cargokit no respeta
`rust-toolchain.toml`, configurarlo en `rust_builder/cargokit` para que lo haga y anotarlo
en el README.

- [ ] **Step 6: Commit**

```bash
git add -A && git commit -m "lab: Scaffold Flutter app with flutter_rust_bridge 2.13.0 and the GPUI forks"
```

### Task 1: Núcleo puro (`rust/src/core/`)

**Files:**
- Create: `rust/src/core/mod.rs`, `rust/src/core/lifecycle.rs`, `rust/src/core/input.rs`,
  `rust/src/core/layout.rs`, `rust/src/core/metrics.rs`, `rust/src/api/types.rs`.

**Interfaces:**
- Produces (tipos en `api/types.rs`, para que frb los refleje):
  - `pub enum LabError { NotRunning, AlreadyRunning, Stopped, Poisoned, Unsupported(String) }` (con `Display`).
  - `pub enum LabInputRegion { Full, Empty, ButtonOnly }`.
  - `pub enum OverlayKind { Basic, Chart }`.
  - `pub enum LabEvent { Started { started_on_main_thread: bool }, Stopped, PanicCaught { message: String }, OverlayMoved { id: u32, x: f64, y: f64 }, OverlayResized { id: u32, width: f64, height: f64 }, Stats(LabStats) }`.
  - `pub struct LabStats { pub overlays: u32, pub fps_min: f64, pub fps_avg: f64, pub push_latency_ms_max: f64, pub push_latency_ms_avg: f64 }`.
- Produces (core):
  - `pub enum Phase { Idle, Starting, Running, Stopping, Stopped, Poisoned }` y
    `pub struct Lifecycle` con `fn begin_start(&mut self) -> Result<(), LabError>`,
    `fn started(&mut self)`, `fn check_running(&self) -> Result<(), LabError>`,
    `fn begin_stop(&mut self) -> Result<(), LabError>`, `fn stopped(&mut self)`,
    `fn poisoned(&mut self)`.
  - `pub fn effective_input_region(locked: bool, region: LabInputRegion, button: Bounds<Pixels>) -> Option<Vec<Bounds<Pixels>>>`.
  - `pub fn overlay_origin(index: u32, size: Size<Pixels>, display: Bounds<Pixels>) -> Point<Pixels>`.
  - `pub struct FpsCounter` con `fn frame(&mut self, at: Instant)` y `fn fps(&self, now: Instant) -> f64`.
  - `pub struct PushLatency` con `fn pushed(&mut self, at: Instant)`, `fn rendered(&mut self, at: Instant) -> Option<Duration>`.

- [ ] **Step 1: Tests que fallan**

```rust
// lifecycle.rs
#[test] fn calls_before_start_are_not_running()      // check_running() == Err(NotRunning)
#[test] fn start_twice_is_already_running()          // begin_start ok, begin_start == Err(AlreadyRunning)
#[test] fn start_after_stop_is_stopped()             // ... stopped(); begin_start == Err(Stopped)
#[test] fn poison_is_terminal()                      // poisoned(); check_running, begin_stop, begin_start == Err(Poisoned)
// input.rs
#[test] fn unlocked_takes_all_input()                // effective_input_region(false, *, b) == None, para las tres regiones
#[test] fn locked_regions()                          // (true, Full) == None; (true, Empty) == Some(vec![]); (true, ButtonOnly) == Some(vec![b])
// layout.rs
#[test] fn origins_stay_on_a_1440x900_display()      // 27 orígenes de 320x120: cada Bounds cabe entera en (0,0)-(1440,900)
#[test] fn first_overlay_is_at_the_margin()          // overlay_origin(0, ..) == point(px(40.), px(40.))
// metrics.rs
#[test] fn sixty_frames_a_second()                   // 61 frames cada 16_667 µs: (fps(now) - 60.0).abs() < 1.0
#[test] fn latency_is_reported_once_per_push()       // pushed(t0); rendered(t0+5ms) == Some(5ms); rendered(t0+21ms) == None
```

- [ ] **Step 2: Verlos fallar** — Run: `cd rust && cargo test core::` → no compila / FAIL.

- [ ] **Step 3: Implementar**

`overlay_origin`: rejilla desde el margen `(40, 40)` con hueco `8`, columnas que caben en el
ancho del display; si una fila se sale por abajo, vuelve arriba desplazada `16` px en diagonal
(cascada). `FpsCounter`: frames dentro del último segundo. `PushLatency`: guarda el instante
del push más antiguo aún no pintado; `rendered` lo consume.

- [ ] **Step 4: Verlos pasar y romper a mano** — `cargo test core::` en verde; invertir una
  condición de `effective_input_region` y del `Lifecycle`, ver fallar, deshacer.

- [ ] **Step 5: Commit** — `git commit -am "lab: Add pure lifecycle, input region, layout and metrics core"`

### Task 2: Host GPUI: vistas y consumidor de comandos (`rust/src/host/`)

**Files:**
- Create: `rust/src/host/mod.rs`, `rust/src/host/commands.rs`, `rust/src/host/overlay.rs`,
  `rust/src/host/chart.rs`, `rust/src/host/events.rs`.

**Interfaces:**
- Consumes: todo lo de Task 1.
- Produces:
  - `pub trait EventSink: Send + Sync + 'static { fn send(&self, event: LabEvent); }`.
  - `pub enum Command { SetOverlays { count: u32, kind: OverlayKind }, SetLocked(bool), SetInputRegion(LabInputRegion), Wake, Panic, Stop }`.
  - `pub struct Latest` (compartido, `Send + Sync`): `fn push(&self, value: f64, at: Instant)` y
    `fn take(&self) -> Option<(f64, Instant)>`; el último valor gana.
  - `pub struct HostHandle { pub commands: async_channel::Sender<Command>, pub latest: Arc<Latest> }`.
  - `pub fn spawn_host(cx: &mut App, sink: Arc<dyn EventSink>, on_stop: Box<dyn FnOnce(&mut App)>) -> HostHandle`:
    crea un canal `async_channel::bounded(64)` y una tarea con `cx.spawn` que consume
    comandos y, cada segundo (`cx.background_executor().timer`), envía `LabEvent::Stats`.
  - `OverlayView` (contenido `Basic`): fondo semitransparente, texto con el último valor y FPS,
    barras animadas con `window.request_animation_frame()`, el botón «Clic aquí» con contador,
    borde en capa absoluta. Desbloqueado: `start_window_move` al pulsar el cuerpo y
    `start_window_resize(edge)` en los bordes de 8 px (lógica de `edge_at` del ejemplo del
    fork). Registra `FpsCounter` y `PushLatency` al pintar.
  - `ChartOverlay` (contenido `Chart`, L4): un `gpui_component::chart::LineChart` con los
    últimos 120 valores de `push`, dentro de `gpui_component::Root`.
  - Bloqueo y región: cada overlay aplica
    `window.set_input_region(effective_input_region(..).as_deref())` al cambiar.
  - Movido/redimensionado: `cx.observe_window_bounds` → `OverlayMoved` / `OverlayResized`.

`push` no usa el canal para el valor: escribe en `Latest` y hace `try_send(Command::Wake)`,
ignorando `Full`. Así una ráfaga no hace crecer ninguna cola (Review Focus 3).

- [ ] **Step 1: Tests que fallan** (`#[gpui::test]`, con un `EventSink` que guarda en un
  `Mutex<Vec<LabEvent>>`)

```rust
#[gpui::test] fn set_overlays_opens_and_closes_windows(cx)        // SetOverlays{3,Basic} → cx.windows().len() == 3; {1,..} → 1
#[gpui::test] fn push_reaches_the_view_and_notifies(cx)            // push(4.2); run_until_parked → la vista 0 muestra 4.2
#[gpui::test] fn push_burst_keeps_only_latest(cx)                  // 1000 push sin parking → tras parking la vista muestra el último; commands.len() <= 1
#[gpui::test] fn locking_applies_the_effective_region(cx)          // SetLocked(true)+SetInputRegion(ButtonOnly) → la ventana de test registra Some([botón])
#[gpui::test] fn new_overlays_inherit_lock_and_region(cx)          // bloqueo+Empty con 1 overlay; SetOverlays{27} → las 27 con Some([])
#[gpui::test] fn stop_closes_windows_then_calls_on_stop(cx)        // Stop → windows vacías antes de on_stop; luego evento Stopped
```

Para leer la región aplicada en una ventana de test, usar lo que exponga `TestWindow` del
fork; si no expone la región, añadirla al `OverlayView` como estado observable en el test, no
tocar los forks.

- [ ] **Step 2: Verlos fallar** — `cargo test host::`.

- [ ] **Step 3: Implementar** según Interfaces.

- [ ] **Step 4: Verlos pasar y romper a mano** — quitar la herencia de estado en
  `SetOverlays` y el `try_send` coalescente; ver fallar los tests 4 y 3; deshacer.

- [ ] **Step 5: Commit** — `git commit -am "lab: Add GPUI overlay views and the foreground command consumer"`

### Task 3: Arranque y parada por plataforma (`rust/src/host/platform.rs`)

**Files:**
- Create: `rust/src/host/platform.rs`.
- Modify: `rust/src/host/mod.rs`.

**Interfaces:**
- Produces:
  - `pub fn start(sink: Arc<dyn EventSink>) -> Result<(), LabError>` y
    `pub fn send(command: Command) -> Result<(), LabError>`,
    `pub fn push(value: f64) -> Result<(), LabError>`; estado global en un
    `static STATE: Mutex<Global>` con `Lifecycle` y `Option<HostHandle>`.
  - Gancho: `start` registra una sola vez `gpui::set_platform_panic_hook`, que pone el
    `Lifecycle` en `Poisoned` y manda `LabEvent::PanicCaught` al sink. No toca GPUI.
  - Antes de cada llamada, si `gpui::platform_poisoned()` → `Err(Poisoned)`.

Comportamiento con `cfg_select!`:

- macOS: `run_on_main(f)`. Si `pthread_main_np() != 0`, llama a `f` dentro de
  `gpui::platform_panic_boundary`. Si no, la encola con `dispatch2::DispatchQueue::main().exec_async`,
  también dentro de la frontera. `f` hace `gpui_platform::embedded().run_embedded(|cx| spawn_host(..))`
  y guarda el `ApplicationHandle` en un `thread_local!` del hilo principal. `Started`
  indica si `start` llegó ya en el hilo principal.
  Para `Stop`, el consumidor cierra las ventanas y luego `on_stop` llama a `run_on_main`, que
  saca el `ApplicationHandle` del `thread_local!` y lo suelta en un turno posterior de la cola
  principal.
- Windows: `start` crea un hilo `std::thread::Builder::new().name("gpui")` que llama a
  `gpui_platform::application().run(|cx| spawn_host(..))`. `on_stop` llama a `cx.quit()`.
  Nunca se llama a `set_app_identity`.
- Resto de plataformas: `Err(LabError::Unsupported("…"))`.

- [ ] **Step 1: Test** — `#[test] fn commands_before_start_are_not_running()`:
  `send(Command::Wake) == Err(NotRunning)` y `push(1.0) == Err(NotRunning)`, sin GPUI.

- [ ] **Step 2–4:** ver fallar, implementar, ver pasar.

- [ ] **Step 5: Windows** — Run: `cd rust && cargo check --target x86_64-pc-windows-msvc`
  Expected: verde. Pendiente de QA en Windows.

- [ ] **Step 6: Commit** — `git commit -am "lab: Start GPUI embedded on macOS and on its own thread on Windows"`

### Task 4: API frb (`rust/src/api/lab.rs`) y bindings Dart

**Files:**
- Create: `rust/src/api/mod.rs`, `rust/src/api/lab.rs`; generados en `lib/src/rust/` y
  `rust/src/frb_generated.rs`.

**Interfaces:**
- Produces (Rust → Dart, nombres Dart en lowerCamelCase generados por frb):
  - `pub fn events(sink: StreamSink<LabEvent>) -> Result<(), LabError>`: guarda el sink (un
    adaptador `EventSink`) para el `start` siguiente.
  - `#[frb(sync)] pub fn start() -> Result<(), LabError>`
  - `pub fn stop() -> Result<(), LabError>`
  - `pub fn set_overlays(count: u32, kind: OverlayKind) -> Result<(), LabError>`
  - `pub fn set_locked(locked: bool) -> Result<(), LabError>`
  - `pub fn set_input_region(region: LabInputRegion) -> Result<(), LabError>`
  - `pub fn push(value: f64) -> Result<(), LabError>` (asíncrona: corre en el pool de frb, «otro hilo» de L3)
  - `pub fn trigger_panic() -> Result<(), LabError>` (envía `Command::Panic`; el panic ocurre
    en la tarea del ejecutor de primer plano, dentro de la frontera)
  - `#[frb(sync)] pub fn dart_thread_is_main() -> bool` (`pthread_main_np() != 0` en macOS,
    `false` en el resto; lo usa L6 para saber si el hilo plataforma/UI está fusionado).

- [ ] **Step 1: Generar** — Run: `flutter_rust_bridge_codegen generate`
  Expected: `lib/src/rust/api/lab.dart` con `start`, `stop`, `setOverlays`, `setLocked`,
  `setInputRegion`, `push`, `triggerPanic`, `dartThreadIsMain`, `events`.

- [ ] **Step 2: Comprobar** — `cd rust && cargo test && cd .. && flutter analyze` en verde.

- [ ] **Step 3: Commit** — `git commit -am "lab: Expose the lab API through flutter_rust_bridge"`

### Task 5: UI Flutter (`lib/`)

**Files:**
- Modify: `lib/main.dart`.
- Create: `lib/src/lab_page.dart`, `lib/src/lab_controller.dart`, `lib/src/frame_stats.dart`,
  `test/frame_stats_test.dart`, `test/lab_page_test.dart`.
- Modify: `pubspec.yaml` (dev: `mocktail`).

**Interfaces:**
- Consumes: la API de Task 4.
- Produces:
  - `class FrameStats` con `void add({required Duration build, required Duration raster})` y
    getters `buildP50`, `buildP90`, `rasterP50`, `rasterP90` (`Duration`), sobre los últimos
    240 frames, percentil por rango más cercano (el valor en la posición `ceil(p · n)` de la
    lista ordenada). La página lo alimenta desde
    `SchedulerBinding.instance.addTimingsCallback` con `buildDuration` y `rasterDuration` de
    cada `FrameTiming`.
  - `class LabController extends ChangeNotifier`: estado de la UI y llamadas a la API.
    Captura cada `LabError` y lo muestra; nunca deja escapar una excepción a la UI.
    Envío automático de `push(sin(t))` a 60 Hz con `Timer.periodic(Duration(microseconds: 16667))`
    mientras esté activo.
  - `LabPage`:
    - controles: Start/Stop; overlays `1 / 10 / 27` (`SegmentedButton`); contenido
      `Basic / Chart`; interruptor «Bloqueado»; región `Full / Empty / ButtonOnly`;
      «Push automático»; «Provocar panic» (rojo);
    - estado: `dartThreadIsMain`, últimas `LabStats`, `FrameStats` p50/p90 y registro de los
      últimos 50 eventos;
    - un `CircularProgressIndicator` siempre animado, para ver que Flutter sigue
      respondiendo (L1).

- [ ] **Step 1: Tests que fallan**

```dart
// frame_stats_test.dart
test('percentiles over the last 240 frames', ...)   // 300 tiempos 1..300 ms → buildP50 == 180 ms, buildP90 == 276 ms (ventana 61..300)
// lab_page_test.dart (RustLib.initMock con un mocktail de RustLibApi)
testWidgets('start calls the API and shows Started', ...)    // tap «Start» → verify start(); evento Started → texto «Started» en el registro
testWidgets('a LabError is shown, not thrown', ...)          // setLocked lanza LabError.poisoned → aparece «Poisoned», sin excepción
```

- [ ] **Step 2–4:** ver fallar (`flutter test`), implementar, ver pasar.

- [ ] **Step 5: Comprobar** — `flutter analyze` y `flutter test` en verde; `flutter run -d macos`
  abre la ventana con todos los controles.

- [ ] **Step 6: Commit** — `git commit -am "lab: Add the Flutter control page and frame statistics"`

### Task 6: Preparación de Windows

**Files:**
- Modify: `windows/runner/runner.exe.manifest`.
- Create: `docs/windows-qa.md`.

- [ ] **Step 1:** añadir al manifiesto la dependencia de Common Controls v6
  (`Microsoft.Windows.Common-Controls` 6.0.0.0) junto al `dpiAwareness` PerMonitorV2 que ya trae
  el runner de Flutter.
- [ ] **Step 2:** `cd rust && cargo check --target x86_64-pc-windows-msvc` en verde.
- [ ] **Step 3:** `docs/windows-qa.md`: pasos de L1–L5 para la máquina Windows (con
  `GPUI_DISABLE_DIRECT_COMPOSITION=1` como segunda pasada de L1/L2, como pide la lista de QA
  de `PACEFORGE_PATCHES.md`), y qué anotar en cada uno.
- [ ] **Step 4: Commit** — `git commit -am "lab: Prepare the Windows runner manifest and QA checklist"`

### Task 7: Escenarios L1–L5 en macOS y medición L6

**Files:**
- Create: `tool/measure_cpu.sh`, `docs/scenarios.md`, `docs/l6-results.md`.

**Interfaces:**
- `tool/measure_cpu.sh <pid> <segundos>`: muestrea `ps -o %cpu= -p <pid>` cada segundo e
  imprime media y máximo.

- [ ] **Step 1: L1–L5** — con `flutter run -d macos`, seguir y anotar en `docs/scenarios.md`
  (resultado, fecha, captura si aplica) cada criterio de §5.4:
  - **L1:** overlay sobre otras apps y en otro escritorio, con FPS ≈ 60 en `LabStats` y el
    indicador de Flutter girando.
  - **L2:** bloqueado, el clic llega a Finder y el foco sigue en Flutter; desbloqueado, mover
    y redimensionar sin que Flutter pierda el foco.
  - **L2b:** región `ButtonOnly` con bloqueo: el clic en el botón cuenta y el clic fuera llega
    a la app de debajo; arrastrar desde el botón hacia fuera no pierde el ratón.
  - **L3:** `push_latency_ms_max ≤ 16.7` con push automático.
  - **L4:** contenido `Chart` dibuja la gráfica con los valores de push.
  - **L5:** «Provocar panic» → evento `PanicCaught`; la app Flutter sigue respondiendo; las
    llamadas siguientes muestran `Poisoned`. Repetir L5 con `flutter build macos --release`
    y la app resultante.
  - **Stop (Review Focus 5):** Start → 10 overlays → Stop → evento `Stopped`, sin
    `PanicCaught`.
  Lo que no se pueda comprobar desde aquí (p. ej. otro escritorio) se marca así, no se da por
  bueno.
- [ ] **Step 2: L6** — `flutter run --profile -d macos`. Para 0, 1, 10 y 27 overlays con push
  automático, 30 s cada uno: `FrameStats` p50/p90 de build y raster, `LabStats.fps_min` y
  `fps_avg`, y CPU con `tool/measure_cpu.sh`. Tabla en `docs/l6-results.md` con
  `dartThreadIsMain`, modelo del Mac y versión de macOS. No se fija umbral: se registran los
  números (§5.4).
- [ ] **Step 3: Commit** — `git commit -am "lab: Record macOS scenario results and L6 measurements"`
