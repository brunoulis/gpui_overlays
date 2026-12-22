# Parches PaceForge sobre GPUI

Base: ver `UPSTREAM`. Rama: `paceforge/main`. Cada parche tiene su commit principal, a veces seguido de commits de corrección.

| Parche | Commit | Estado | Upstream |
|--------|--------|--------|----------|
| P0 | c2f6e191 + 1a31d823 | local | - |
| P1 | d26ab730 + 95b09aa6 | local | - |
| P2/P3 | c949e599 + 37e7df05 + 819c4a56 + 08756059 | local | - |
| P5 | b68312d9 + b1eca1f3 | local | - |
| P6 | 193b2c2d + 0ea26487 + 51db4954 | local | - |
| P7 (Task 12) | 487035cf | local | - |
| Task 13 (ejemplo `overlay` y cierre) | ff7bb2e1 + f7396934 | local | - |
| Revisión final (F1–F15) | 04cd592f | local | - |
| P8 (`TestAppContext::set_asset_source`, para los tests de gpui-kit) | 98f4d46d | local | candidato |
| P9 (liveness of foreground tasks after the app is released) | cdc5b764 + a04bab7a + 508f509f | local | candidato |
| P10 (`Window::request_early_frame`: dibujo temprano tras un push) | 96b93c5a + 86bfd709 | local | candidato |
| P11 (`OverlayOptions::presentation`: `Immediate` sin display sync) | c19410c5 + 78e13ffa | local | candidato |

## Línea base
Medida sobre la base sin parches (a923622d), 2026-12-21:

- macOS: `cargo check -p gpui -p gpui_platform_macos --features gpui_platform_macos/runtime_shaders` → verde.
  Sin `runtime_shaders` falla por entorno (falta el Metal Toolchain: `xcodebuild -downloadComponent MetalToolchain`), no por el código.
  Resuelto: el Metal Toolchain está instalado desde el 2026-12-22.
- Windows: `cargo check -p gpui_platform -p gpui_platform_windows --target x86_64-pc-windows-msvc` → **falla de base** (entorno):
  `crates/gpui_platform_windows/build.rs:15` panic `NotAttempted("llvm-rc")`; falta `llvm-rc` en esta máquina.
  Resuelto el 2026-12-21: `llvm-rc` está en `/opt/homebrew/opt/llvm/bin` (ver «Cómo comprobar en este Mac»).

## Cómo comprobar en este Mac
El Metal Toolchain ya está instalado, así que `runtime_shaders` no hace falta (comprobado el 2026-12-22):

- macOS: `cargo check -p gpui_platform`
- Windows sin manifiesto (no necesita `llvm-rc`):
  - `cargo check -p gpui_platform --target x86_64-pc-windows-msvc --no-default-features`
  - `cargo check -p gpui_platform_windows --target x86_64-pc-windows-msvc --no-default-features --features gpui/default,d3d11`

Con `windows-manifest` activo (por defecto) el build script necesita `llvm-rc`, que no está en el PATH por defecto:
`PATH="/opt/homebrew/opt/llvm/bin:$PATH" cargo check -p gpui_platform -p gpui_platform_windows --target x86_64-pc-windows-msvc`
(también `--tests` con `-p gpui_platform_windows`, y `-p gpui --example overlay`) → verde el 2026-12-21 en `865a1430`.

## Ejemplo `overlay` y verificación manual (macOS)
Ejemplo: `crates/gpui/examples/overlay.rs` (overlay transparente de 320×120 con contador a 60 FPS y botón «Clic aquí»,
más una ventana de control con «Bloquear», «Solo botón» y «Desbloquear»).

Comando (`runtime_shaders` evita depender del Metal Toolchain):
`cargo run -p gpui --example overlay --features gpui_platform/runtime_shaders`

Humo automático: arranca, sigue vivo a los 6 s y no escribe nada en stderr. Nada más se ha comprobado a ojo.

| Comprobación | Estado |
|--------------|--------|
| (a) El overlay nunca roba el foco a la ventana de control ni a otra app | pendiente de verificación manual (macOS) |
| (b) Bloqueado: el clic llega a la app de debajo (p. ej. Finder) | pendiente de verificación manual (macOS) |
| (c) «Solo botón»: el botón recibe su clic y el resto deja pasar el clic | pendiente de verificación manual (macOS) |
| (d) Desbloqueado: se mueve y redimensiona sin activarse | pendiente de verificación manual (macOS) |
| (e) Se ve en todos los escritorios y sobre una app a pantalla completa | pendiente de verificación manual (macOS) |

Todo lo de Windows queda pendiente de QA en Windows.

## Tests de Windows en CI
`.github/workflows/paceforge_windows.yml` ejecuta los tests y Clippy de upstream en `windows-2022` con cada push a `paceforge/main`
que cambie algo más que documentación. Los tests de Windows no corren en el Mac: allí solo se compilan. La CI no sustituye a la QA
visual: no comprueba que el clic llegue a otra aplicación ni cómo se ve el overlay.

## QA en Windows (pendiente)
Las mismas comprobaciones (a)–(e), dos veces: con DirectComposition (por defecto) y con
`GPUI_DISABLE_DIRECT_COMPOSITION=1`.

- (d) Arrastrar una ventana `WS_EX_NOACTIVATE` puede mostrar solo el contorno durante el arrastre.
  Arreglo conocido si pasa: tratar `WM_MOVING`/`WM_SIZING`.
- Un overlay no se activa desde el menú de sistema ni desde el botón de la barra de tareas
  (minimizar, restaurar; maximizar está deshabilitado).
- Tras un panic, las ventanas del hilo de GPUI se ocultan y dejan de tapar el juego.

## Verificación automática (2026-12-21)
Cada comando tal como se ejecutó, con su propio flag:

- `cargo test -p gpui --features gpui_platform/runtime_shaders panic_boundary` → 5 ok; con `input_region` → 12 ok; con `overlay_windows_ignore_inactive_frame_interval` → 1 ok.
- `cargo test -p gpui_platform --features gpui_platform/runtime_shaders --test native` → 18 ok, 2 ignorados; `--test lifecycle` → 4 ok.
- `cargo test -p gpui_platform_macos --features runtime_shaders` → 42 ok + 12 ok (3 ignorados).
- `cargo clippy -p gpui -p gpui_platform -p gpui_platform_macos --features gpui_platform_macos/runtime_shaders -- -D warnings` → verde.
  Con `--features gpui_platform/runtime_shaders` esa ejecución multi-`-p` falló por el Metal Toolchain.
- `cargo clippy -p gpui --example overlay --features gpui_platform/runtime_shaders -- -D warnings` → verde.
- `./script/release-notes check` → verde (273 notas).
- Windows (manifest-free): `cargo check -p gpui_platform_windows --no-default-features --features gpui/default,d3d11 --target x86_64-pc-windows-msvc`,
  `cargo check -p gpui_platform --no-default-features --target x86_64-pc-windows-msvc` y clippy de `gpui_platform_windows` con `-D warnings` → verdes.
- Workspace entero para Windows: `cargo check --target ...` a secas falla en el build script de `alloca v0.4.0` (`malloc.h`; el
  compilador C de macOS no trae cabeceras de MSVC). Con `cargo xwin`, que las trae, y `llvm-rc` en el PATH pasa:
  `PATH="/opt/homebrew/opt/llvm/bin:$PATH" cargo xwin check --workspace --target x86_64-pc-windows-msvc --tests` → verde, sin avisos,
  el 2026-12-21 en `865a1430`. Compilar no es ver: el comportamiento sigue pendiente de QA en Windows.

## Notas para anfitriones
- En un proceso ajeno (p. ej. Flutter) no se llama a `set_app_identity`, porque cambia el AppUserModelID de todo el proceso.
- `timeBeginPeriod(1)` afecta a todo el proceso mientras GPUI lo pida.
- Sin la feature `windows-manifest`, el manifiesto del exe tiene que declarar Common Controls v6 y DPI PerMonitorV2.
- Con `panic = "abort"`, la frontera de panic no tiene efecto.
- En modo embebido, cerrar las ventanas de GPUI antes de soltar el `ApplicationHandle` sigue siendo obligatorio (soltarlo con ventanas
  abiertas no está verificado). Desde P9, el trabajo de cierre de ventanas que quede en cola al soltarlo es seguro:
  las tareas de primer plano de una `App` liberada se cancelan en vez de ejecutarse. Pero, soltada la `App`, hacer `.await` o `block_on`
  sobre un `Task` normal de esa `App` hace panic («Task polled after completion»). Dentro de una tarea de GPUI lo captura la frontera
  de panic, pero GPUI queda envenenado para siempre; en código del anfitrión, fuera de la frontera, llega al anfitrión o aborta Flutter.
  Para esperar una tarea que puede sobrevivir a la `App`, usar `.fallible()`, que da `None` si se canceló.
- Las llamadas del anfitrión a GPUI (`ApplicationHandle::update`, closures en la cola principal de GCD) quedan fuera de la frontera de panic:
  un panic ahí llega al anfitrión o, a través del trampolín `extern "C"` de dispatch2, aborta Flutter. Cada llamada pasa por el
  ejecutor de primer plano de GPUI o va envuelta en `gpui::platform_panic_boundary`. Cuando `gpui::platform_poisoned()` es `true`
  o el gancho ha saltado, el anfitrión deja de llamar a GPUI.
- El envenenamiento es de todo el proceso y permanente: tras un panic, GPUI está muerto hasta reiniciar el proceso.
  Relanzar el hilo o la app no lo revive.
- El gancho de `set_platform_panic_hook` corre en el hilo que hizo panic (cualquiera, quizá dentro de un callback del SO) y no debe llamar a GPUI.
- Windows, tras envenenar: `run` oculta las ventanas del hilo y vuelve. Al soltar la `App`, los `Drop` del usuario corren sin frontera
  en el hilo del anfitrión; un panic ahí llega al anfitrión (se puede capturar) y un doble panic aborta.
- Tras empujar datos a una vista (y notificarla), llamar a `window.request_early_frame()`. Para overlays que se repintan con datos,
  abrirlos con `OverlayPresentation::Immediate`. Las dos cosas van juntas: cada una por separado apenas gana. Con animación continua
  (`request_animation_frame` en cada frame) no sirve de nada: la ventana ya presenta en cada tick y el dibujo temprano no adelanta nada.

## Latencia de overlays (P10, P11)
Medido en el lab (macOS, ProMotion 120 Hz, 1 overlay transparente, 60 pushes/s, build profile): pintar sin animación continua
deja push→pantalla en 28,9 / 32,3 / 33,2 ms (p50 / p90 / p99); dibujar justo tras el push baja a 22,1 / 25,5 / 27,0 ms,
y sumarle `displaySyncEnabled = false` a 9,1 / 22,4 / 31 ms (dos tercios entre 2 y 12 ms). Sin dibujo temprano, quitar el display sync
no gana nada (24,0 / 27,8 / 30,6 ms): un commit en el tick tarda unos 19 ms en verse; uno a mitad de intervalo, unos 8 ms.

- `Window::request_early_frame` entrega el frame pendiente en cuanto vuelve la actualización en curso, sin esperar al refresco.
  Sin demanda de frame no hace nada; si la ventana ya presentó en este intervalo, el frame llega en el siguiente refresco.
- macOS 14+ (`CADisplayLink`): tarea de primer plano, una por ventana; reutiliza `can_draw_early` del dibujo tras teclado.
  Con `CVDisplayLink` (macOS < 14) espera al siguiente tick.
- Windows: tarea de primer plano que pinta con `RedrawWindow(RDW_UPDATENOW)` por `WM_PAINT` y `DrawCoordinator`. El worker de vsync
  limpia `presented` solo en las pasadas que siguen a un vblank (`ScanPacing::AfterVblank`), no en la pasada inmediata al despertar
  (`Unpaced`), así que hay como mucho un present temprano por intervalo. Compila aquí; pendiente de QA en Windows.
- Las tareas tempranas corren en el ejecutor de la plataforma, no en el de la `App`, así que P9 no las cancela. Es seguro: soltada la
  `App`, sus `update` fallan y se registran en el log, igual que un tick del display link.
- Linux (x11, wayland, headless), web e iOS: siguiente frame, con el motivo en un comentario. Sin compilar aquí (faltan los targets).
- P11: `OverlayPresentation::Immediate` pone `displaySyncEnabled = false` en la `CAMetalLayer` del overlay (macOS). En Windows ya se
  presenta con `Present(0, …)` para todas las ventanas, así que `Synced` e `Immediate` se comportan igual (documentado; sin cambio).
  Linux, la web e iOS rechazan los overlays, así que no tienen nada que decidir. Por defecto, `Synced`: igual que antes.

## Notas de rebase
- P5 en macOS no tiene un punto de entrada común: ≈100 métodos de AppKit van envueltos a mano con `guarded!`.
  Ese envoltorio reindenta los cuerpos, así que al rebasar se revisan los conflictos con `git diff -w`; casi todos son espacios.
