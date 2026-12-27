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
| P12 (macOS: estado de Metal compartido y dos drawables por overlay) | 512e15de | local | candidato |
| P13 (`Window::paint_antialiased_rect` y `paint_antialiased_outline`: bordes fraccionarios como Direct2D) | d0dbc9cd | local | candidato |
| P14 (Windows: el hilo de vsync que despierta tarde no pierde otro refresco) | 51b1a21a | local | candidato |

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

- P13: al subir a `paceforge/main`, la CI «PaceForge Windows» compila el HLSL y pasa los tests. A mano: compilar con `fxc` y pasar `cargo test -p gpui_platform --test renderer`.
- P14: `cargo test -p gpui_platform_windows vsync` y contar frames perdidos a 240 Hz con el simulador cargando la CPU.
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

## Memoria y CPU de overlays (P12)
- `gpui_renderer_metal`: dispositivo, cola y pipelines viven en `DeviceState`, uno por contexto de renderer, no uno por ventana.
  La cola admite 512 command buffers: con los 64 por defecto, 22 ventanas ocupadas (3 en vuelo cada una) bloquearían el hilo principal.
  El búfer de instancias empieza en 256 KiB, no en 2 MiB, y crece si hace falta.
- `gpui_platform_macos`: los overlays usan 2 drawables; el resto de ventanas sigue con 3.
- El atlas de glifos sigue siendo por ventana a propósito: el desalojo y `take_glyphs_invalidated` suponen un solo consumidor.
- Unos 194 MB del footprint son del driver de Metal y no dependen de GPUI: un programa mínimo que solo limpia una textura ya los gasta. Solo se ocupan mientras se dibuja: con todo quieto pasan a ser recuperables y un proceso con un overlay baja a 21–29 MB (medido 2026-12-26).
- Un overlay sin cambios visibles no pinta ni despierta al display link. Lo que más CPU ahorra es comparar el modelo ya formateado
  (`PartialEq`) antes de `cx.notify()`. Ejemplo: `PfOverlay` en `flutter_gpui_lab`.

## Fusión con upstream (2026-12-27)
`main` (dae5f999) fusionado en `paceforge/main` con un merge, no un rebase, para conservar los hashes de la tabla. Lo que cambia en los parches:

- P9: upstream ahora espera dentro de `open_window`. Esa espera pasa por `outliving_app()`, para que soltar la `App` la cancele sin panic.
- Modo embebido: upstream separó el modo headless en macOS (`HeadlessWindows`). `MacPlatformMode` convive con él: `Embedded` nunca crea ventanas headless.
- P5: el `cursor_update` nuevo de upstream consulta el estado de la ventana dentro de `guarded!`.
- P10: la ventana de test guarda `frame_callback_pending` para el dibujo temprano.

Comprobado en este Mac: `cargo test --workspace` → 1.472 ok y 7 fallos de `gpui_visual_tests` (`fonts` e `invariants`) porque faltaba la
fuente CJK. Tras descargarla con `crates/gpui_visual_tests/fonts/fetch-cjk-font.sh`, los 16 tests de ese crate pasan. Git ignora la fuente:
hay que descargarla en cada worktree. Clippy del workspace verde; para Windows, con `cargo xwin` y sin
manifiesto, compila. El ejemplo `overlay` sigue vivo a los 6 s. Linux, iOS y web sin compilar (faltan los targets). Windows, pendiente de QA.

gpui-kit usa API de GPUI main que no está en 0.3.0 (`ScrollDelta::Pages`, `BgraImage`), así que ya no compila contra el GPUI publicado.
En los dos repos, los tests entregan los frames a mano (`run_frame`, `run_until_parked_with_frame`): GPUI main ya no redibuja solo.

## Notas de rebase
- P5 en macOS no tiene un punto de entrada común: ≈100 métodos de AppKit van envueltos a mano con `guarded!`.
  Ese envoltorio reindenta los cuerpos, así que al rebasar se revisan los conflictos con `git diff -w`; casi todos son espacios.

## Bordes fraccionarios (P13)
`paint_quad` redondea los bordes a píxel; Direct2D los antialiasa. Las dos funciones nuevas usan la primitiva `Shadow`
sin desenfoque, que ya existía en Metal, HLSL y WGSL. El contorno necesita que la sombra interior rasterice medio píxel
más por lado: es el único cambio de shader, repetido en los tres.

Instrucciones por frame, 10 overlays, 240 envíos/s, macOS (M3 Max, 2026-12-26):

| Overlay del lab | Quads redondeados a píxel | Bordes exactos con `Path` | Bordes exactos con P13 |
|---|---|---|---|
| Standings, todo cambia en cada frame | 3,40 M | 4,15 M | 3,32 M |
| Input Telemetry con traza | sin medir | 1,03 M | 0,73 M |

Comprobado en macOS: catálogo visual idéntico (86 imágenes a 1x y 1,5x, sin la fuente CJK), tests compartidos de
`crates/gpui_platform/tests/renderer.rs` y WGSL validado con naga. **El HLSL no se ha compilado**: no hay `fxc` en este
Mac. Pendiente de QA en Windows.

## Ritmo a 240 Hz en Windows (P14)
Si el hilo de vsync empezaba a esperar a menos de 1 ms del siguiente refresco, `wait_for_vsync` lo tomaba por un monitor
dormido y dormía un intervalo entero. A 240 Hz basta con 3,2 ms de retraso. Ahora una espera corta vale si el hilo
pasó al menos medio intervalo fuera. Encontrado leyendo el código: falta medir en Windows cuántos frames recupera. Los
tests del módulo solo se han ejecutado aquí sobre una copia de la lógica sin tipos de Windows.

## Presupuesto de un refresco a 240 Hz (4,17 ms)
Banco `rust/overlay_bench` de `flutter_gpui_lab`, sin pantalla, con GPU y texto reales, un paso cada 1/240 s, escala 2x,
en un M3 Max (2026-12-26). Tiempo desde que llega el dato hasta que la CPU termina de pintar **las 10 ventanas**.
Rango de cinco pasadas por caso, con otras aplicaciones abiertas:

| Overlays | p50 | p99 | Máx. | Frames fuera de plazo |
|---|---|---|---|---|
| 10 Input Telemetry en curva, cada uno con otras opciones | 0,24–0,35 ms | 0,67–1,02 ms | 1,50–2,38 ms | 0 de 117.750 |
| 5 Input Telemetry + 5 Standings (2 cambios/s) | 0,21–0,22 ms | 0,65–1,74 ms | 2,12–7,14 ms | 29 de 59.125, todos en una pasada |
| 10 Standings, todo el texto cambia en cada frame | 1,16–1,30 ms | 2,30–2,84 ms | 3,41–8,98 ms | 66 de 117.750, en dos pasadas |

Segunda sesión del mismo día, con Docker al 100 % de un núcleo y RustDesk capturando la pantalla. Cinco pasadas por caso,
alternadas:

| Overlays | p50 | p99 | Máx. | Frames fuera de plazo |
|---|---|---|---|---|
| 5 Input Telemetry + 5 Standings (2 cambios/s) | 0,40–0,41 ms | 1,57–1,67 ms | 6,38–6,92 ms | 192 de 59.125 (0,32 %) |
| Los cuatro tipos; Fuel y Relative a 60 cambios/s | 0,35–0,36 ms | 2,72–2,85 ms | 5,55–14,68 ms | 122 de 47.135 (0,26 %) |
| Carrera: 7 tipos en 10 ventanas; Inputs, Delta, Radar y Tacómetro a 240 datos/s | 0,19–0,28 ms | 0,77–1,44 ms | 1,50–3,09 ms | 0 de 57.080 |
| Lo mismo, repetido más tarde | 0,25–0,29 ms | 1,97–2,20 ms | 3,99–4,66 ms | 13 de 57.080 (0,02 %) |
| Diez tipos en 10 ventanas (13 tandas), con Crono, Ángulo muerto y Bandera | 0,19–0,33 ms (5 tandas) | 1,44–2,15 ms | 2,88–9,40 ms y una parada suelta de 123 ms, sin explicar | 226 de 171.704 (0,13 %), 187 de ellos por esa parada |
| Los mismos diez, en otra sesión (5 tandas) | 0,14–0,23 ms | 0,63–1,57 ms | 1,15–12,56 ms | 8 de 66.040 (0,01 %) |
| Doce tipos en 12 ventanas, con Neumáticos y Barra de información (5 tandas, alternadas con las anteriores) | 0,16–0,24 ms | 0,71–1,83 ms | 1,33–3,41 ms | 0 de 78.350 |
| Los mismos doce, en otra sesión (5 tandas) | 0,25–0,36 ms | 1,87–2,22 ms | 3,66–7,47 ms | 8 de 78.350 (0,01 %) |
| Dieciséis tipos en 16 ventanas, con cuatro avisos que parpadean o laten (5 tandas, alternadas con las anteriores) | 0,32–0,35 ms | 2,00–2,15 ms | 3,30–12,42 ms | 25 de 118.305 (0,02 %) |
| Los mismos dieciséis, en otra sesión (5 tandas) | 0,26–0,37 ms | 0,83–2,20 ms | 1,85–10,72 ms | 11 de 118.305 (0,01 %) |
| Veinte tipos en 20 ventanas, con Ayuda de boxes, Batalla, Viento y Tiempo (5 tandas, alternadas con las anteriores) | 0,32–0,33 ms | 1,70–1,99 ms | 3,23–5,03 ms | 1 de 154.285 |
| Los mismos veinte, más tarde (5 tandas) | 0,32–0,36 ms | 1,05–1,95 ms | 2,21–10,33 ms | 13 de 154.285 (0,01 %) |
| Veinticuatro tipos en 24 ventanas, con Nombre de curva, Chat de Twitch, Inspector y Mapa plano (5 tandas, alternadas con las anteriores) | 0,38–0,42 ms | 1,24–2,09 ms | 2,43–3,62 ms, y una parada de 29,95 ms sin explicar | 72 de 188.765 (0,04 %), todos en la tanda de esa parada |
| Los mismos veinticuatro, más tarde (5 tandas) | 0,38–0,42 ms | 1,21–4,07 ms | 2,29–15,18 ms | 367 de 185.398 (0,20 %), 355 de ellos en una sola tanda |
| Veintiséis tipos en 26 ventanas, con Mapa de pista y Minimapa (5 tandas, alternadas con las anteriores) | 0,40–0,44 ms | 1,38–2,20 ms | 3,21–13,45 ms | 25 de 215.665 (0,01 %) |
| Diez mapas: cinco de pista y cinco minimapas (5 tandas) | 0,51–0,59 ms | 1,22–2,42 ms | 2,65–10,75 ms | 54 de 117.750 (0,05 %) |
| Los mismos veintiséis, más tarde (5 tandas) | 0,39–0,41 ms | 2,16–2,26 ms | 3,82–5,69 ms | 11 de 215.665 (0,01 %) |
| Veintinueve tipos en 29 ventanas, con Corner Coach, Black Box e Instrument Display (5 tandas, alternadas con las anteriores) | 0,40–0,43 ms | 1,93–2,21 ms | 3,37–5,63 ms | 16 de 240.695 (0,01 %) |
| Diez paneles: solo esos tres tipos (5 tandas) | 0,61–0,62 ms | 2,11–2,15 ms | 3,28–8,32 ms | 35 de 117.730 (0,03 %) |

- El primer caso empeora por la máquina, no por el código: el pintor anterior, alternado con el nuevo, da 36–40 retrasos por
  pasada y el nuevo 41–68. Son unas cuatro ventanas por cada cambio de Standings, lo que encaja con varias tablas repintando a la vez.

- CPU de la app Flutter entera en release (100 % = un núcleo), con 240 datos/s y pantalla a 120 Hz, tres pasadas. El
  indicador giratorio de la página del laboratorio repinta Flutter en cada refresco y ensuciaba las medidas anteriores:

  | Overlays | Indicador parado | Indicador girando |
  |---|---|---|
  | Ninguno, sin datos | 0,3–0,7 % | 13,8–14,6 % |
  | 2 Viento | 10,3–14,3 % | 26,8–28,8 % |
  | 10 Tiempo | 26,6–39,5 % | 40,1–43,4 % |
  | 10 Input Telemetry | 35,3–44,2 % | 46,4–50,9 % |
  | 27 Batalla | 59,4–69,5 % | 74,3–82,9 % |

- El porcentaje de CPU depende de la frecuencia del núcleo. Para comparar tipos sirven mejor las instrucciones de toda la app
  por cada fotograma de los overlays (2 ventanas, 240 datos/s, pantalla a 120 Hz, tres pasadas):

  | Tipo | Millones de instrucciones por fotograma | CPU |
  |---|---|---|
  | Input Telemetry | 3,8–4,9 | 30,5–36,7 % |
  | Black Box | 3,8–4,0 | 22,7–24,8 % |
  | Instrument Display | 2,9–3,1 | 35,9–37,4 % |
  | Corner Coach | 2,2–2,3 | 22,6–23,9 % |

- Huella de memoria de la app en release (`footprint`, tres arranques): 316–478 MB con GPUI apagado y 331–484 MB con GPUI
  arrancado sin overlays. En el mismo estado de la memoria gráfica, GPUI añade unos 15–20 MB. Esa memoria gráfica (200–350 MB)
  la reserva Flutter y sube o baja de golpe unos 130 MB, también sin GPUI: compara solo medidas en el mismo estado. Con ella
  en el nivel bajo, 4 Corner Coach dejan la app en 347–370 MB.
- La GPU va aparte: 0,2–0,4 ms por ventana (p50). No incluye el compositor ni la presentación.
- Demuestra que el trabajo cabe, no que Windows presente 240 frames por segundo.
- Sin marcar el ritmo, el banco encola más trabajo del que la GPU termina y salen tirones de cientos de ms que la app
  no tiene: allí cada ventana espera a sus búferes.
- Abrir y cerrar 300 overlays en la app Flutter deja el footprint entre 154 y 168 MB: no hay fuga. Con Fuel y Relative, 100 de
  cada uno, se estabiliza en 417 y 406 MB; la app Flutter sola, sin GPUI, ya ocupaba 444–460 MB en esa sesión (328–344 MB son
  memoria gráfica).
