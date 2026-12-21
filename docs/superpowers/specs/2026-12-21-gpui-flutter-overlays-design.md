# Forks de GPUI y gpui-kit para overlays dentro de un proceso Flutter

Fecha: 21 dic 2026. Base revisada: `gpui_overlays` `main` en `a923622d` (20 dic 2026,
GPUI 0.3.0 + cambios sin publicar) y `gpui-kit_overlays` `main` en `75cdb358`
(gpui-kit 1.0.0).

Sustituye, para la parte de forks, a la revisión 2 del plan «PaceForge — Overlays sobre
GPUI» (10 dic 2026). De aquella se conserva la variante §2.0 (GPUI en el mismo proceso) y
se descartan el proceso aparte (§2.1/§2.2) y la capa `pf_draw` (§2.3).

## 1. Intención

Los overlays futuros de PaceForge se reescriben **al 100 % con GPUI y gpui-kit**, con un
único código de render para Windows y macOS. PaceForge es una app Flutter y **Flutter sigue
siendo dueño del hilo principal y del bucle de la app**. GPUI vive dentro del mismo proceso,
sin un segundo ejecutable ni IPC.

Esta fase prepara solo los cimientos: dos forks enfocados a lo que necesitan los overlays y
un laboratorio aparte que demuestre que funcionan dentro de una app Flutter. **Nada se toca
en PaceForge.**

## 2. Objetivos, no objetivos y anti-objetivos

Objetivos:

- `gpui_overlays`: GPUI con modo incrustado en macOS, ventanas overlay (sin foco, encima de
  todo, clic a través conmutable) en Windows y macOS, y panics que no tumban al anfitrión.
- `gpui-kit_overlays`: gpui-kit compilando contra `gpui_overlays`, con lo necesario para
  overlays (componentes, gráficas, temas, `gpui-fps`).
- `flutter_gpui_lab`: app Flutter de pruebas que aloja overlays GPUI y mide el coste.

No objetivos (esta fase):

- Portar ningún overlay real ni tocar `pf_overlays`, `pf_native` o el runner de PaceForge.
- Atajos globales, nivel de micrófono, ocultar overlays a capturas: siguen siendo capa de
  plataforma del anfitrión, fuera de GPUI.
- Preview sin ventana para la UI de Flutter (vendrá después; el renderer sin ventana de
  Windows ya está en `main`).
- Linux, web e iOS para overlays.

Anti-objetivos (fracaso aunque «funcione»):

- Que el fork se aleje tanto de upstream que no se pueda rebasar por versión publicada.
- Que GPUI se adueñe de `NSApplication`, del delegado o del AppUserModelID del proceso
  Flutter.
- Que un panic de GPUI aborte la app Flutter.
- Que los overlays en macOS degraden la UI de Flutter de forma perceptible sin que lo
  hayamos medido.

## 3. Restricciones

- Máquina de desarrollo: macOS Apple Silicon. Windows solo se comprueba con
  `cargo check --target x86_64-pc-windows-msvc` (target aún sin instalar). Todo lo visual en
  Windows queda **pendiente de QA en Windows**.
- Reglas de `AGENTS.md` y `docs/platform-backends.md` del fork: capacidades decididas en
  cada backend (método de trait requerido, casos no soportados explícitos), nada síncrono
  desde callbacks del SO, `match` exhaustivo sobre `WindowKind`, fragmento en
  `release_notes/` por cambio visible, test de regresión que falle antes del arreglo.
- `gpui` declara `links = "gpui"`: un solo GPUI en todo el grafo. gpui-kit y el laboratorio
  deben resolver al mismo `gpui_overlays`, por `rev`.
- Toolchain 1.100.0, edición 2024 (fijados por GPUI).
- Licencias Apache-2.0 en los dos forks: aviso de cambios en ficheros modificados.
- Sin commits, push ni merge salvo que Bruno lo pida.

## 4. Enfoques considerados

**Base de los forks.**

- **A. `main` de upstream (elegido).** Los parches se proponen upstream sin portar. Trae lo
  que los overlays van a usar y no está en 0.3.0: renderer sin ventana en Windows, mover y
  redimensionar interactivo en Windows, vsync en reposo, frames bajo demanda. Coste:
  gpui-kit necesita su propio fork adaptado a los cambios incompatibles de `main` hasta que
  upstream publique GPUI 0.4 y la gpui-kit que la siga.
- B. 0.3.0 publicada. gpui-kit sin tocar, pero cada parche se porta dos veces (a `main` para
  proponerlo y a 0.4 al rebasar) y se pierde lo anterior.
- Descartado: mantener las dos bases en paralelo.

Bruno eligió A y creó `brunoulis/gpui-kit_overlays`.

**Clic a través.**

- **Implementar `Window::set_input_region` en Windows y macOS (elegido).** La API ya existe
  upstream (Wayland y X11); en Windows y macOS hoy no hace nada. Encaja con upstream y no
  añade API.
- Descartado: `Window::set_overlay_options` nuevo (plan del 10 dic). Duplica una API que ya
  existe.

**Ventana overlay.**

- **`WindowKind::Overlay(OverlayOptions)` (elegido).** Un tipo explícito obliga a cada
  backend a decidir (exhaustividad) y deja claro el comportamiento sin foco.
- Descartado: reutilizar `PopUp` con banderas. `PopUp` en Windows usa `WS_EX_TOOLWINDOW`
  (fuera de la barra de tareas) y sí se activa al hacer clic; cambiarlo rompe a sus usuarios.

**Panics.** Se capturan en la frontera con el SO, no se intenta seguir pintando: la
instancia GPUI queda envenenada y el anfitrión decide (ver P5).

## 5. Diseño

### 5.1 Repositorios y ramas

| Repo | Ruta local | Upstream | Ramas |
|---|---|---|---|
| `brunoulis/gpui_overlays` | `~/Development/gpui_overlays` | `zed-industries/gpui` (remoto `upstream`, por añadir) | `main` = espejo de upstream; `paceforge/main` = `main` + parches |
| `brunoulis/gpui-kit_overlays` | `~/Development/gpui-kit_overlays` | `longbridge/gpui-kit` (remoto `upstream`, por añadir) | `main` = espejo; `paceforge/main` = adaptación a `gpui_overlays` |
| `flutter_gpui_lab` (nuevo, local) | `~/Development/flutter_gpui_lab` | — | `main` |

Cada fork lleva `UPSTREAM` (revisión base) y `PACEFORGE_PATCHES.md` (parche, estado:
local / propuesto / aceptado, enlace a Discussion o PR). Cada parche es un commit propio y
rebasable. Rebase solo cuando upstream publique versión, o cuando un parche nuestro se acepte.

Versiones sin cambiar (`0.3.0` en GPUI) para que `[patch.crates-io]` redirija también las
dependencias de gpui-kit.

### 5.2 Parches en `gpui_overlays`

**P0 — Manifiesto opcional (Windows).** `gpui_platform` activa siempre `windows-manifest`
de `gpui_platform_windows` (`crates/gpui_platform/Cargo.toml:117`). Se mueve a una feature
por defecto de `gpui_platform` que el anfitrión puede desactivar con
`default-features = false`. El anfitrión (exe Flutter) ya declara Common Controls v6 y DPI
PerMonitorV2 en su manifiesto; el laboratorio lo comprueba.

**P5 — Frontera de panic.**

- Windows: hay dos procedimientos de ventana. El de la ventana de mensajes de la plataforma
  (`crates/gpui_platform_windows/src/platform.rs:1788`) solo captura en debug y luego llama
  a `abort()`. El de las ventanas reales, donde ocurren la entrada, el pintado y el
  redimensionado (`crates/gpui_platform_windows/src/window.rs:2235`, `handle_msg` en
  `:2268`), no captura nunca. Los dos pasan a capturar siempre. Tras un panic: la
  instancia queda envenenada (no vuelve a entrar en `handle_msg`, devuelve
  `DefWindowProcW`), se invoca un gancho público registrado por el anfitrión y se pide salir
  del bucle de mensajes del hilo de GPUI. El anfitrión puede relanzar el hilo.
- macOS: hay unas 150 funciones `extern "C"` registradas en clases Objective-C; un panic que
  las cruce aborta el proceso Flutter. Se captura en el punto común por el que esos callbacks
  entran en el estado de GPUI (callbacks de ventana, display link, despacho de la cola
  principal), no envolviendo las 150 a mano. Tras un panic: instancia envenenada, ventanas
  ocultas, gancho al anfitrión. Relanzar en el hilo principal queda fuera de esta fase.
- Despachadores: los trampolines `extern` del pool de hilos de Windows
  (`crates/gpui_platform_windows/src/dispatcher.rs:261,269`) y el `trampoline` de GCD
  (`crates/gpui_platform_apple/src/dispatcher.rs:214`), por donde pasa también el trabajo en
  segundo plano, se cubren igual. Son pocos puntos y cierran la vía más común. *(Decisión
  mía.)*
- Relanzar GPUI tras un panic **no** entra en esta fase, en ninguna plataforma: se envenena,
  se avisa al anfitrión y se sale. *(Decisión mía.)*
- Solo tiene efecto con `panic = "unwind"`. El `cdylib` del laboratorio lo usa. Ver §7 sobre
  PaceForge.
- Por qué envenenar y no seguir: tras un panic a mitad de actualización puede quedar un
  `RefCell` prestado o un estado a medias.

**P6 — Modo incrustado en macOS.** Nueva función `gpui_platform::embedded()` que devuelve
una `Application` para `run_embedded` (`crates/gpui/src/app.rs:371`). En macOS:

- `MacPlatform` con modo `Embedded` (enum junto a `headless`, no un segundo `bool`).
- `run` llama al callback de arranque y vuelve. No llama a `sharedApplication` sobre
  `GPUIApplication`, ni instala delegado, ni escribe los ivars, ni llama a `[NSApp run]`.
  Usa el `NSApp` que ya creó Flutter.
- Los avisos que hoy llegan por el delegado de `GPUIApplication` (cambio de pantallas, de
  distribución de teclado, reposo y despertar) se registran con un objeto observador propio
  en `NSNotificationCenter` / `NSWorkspace`, para que sigan llegando.
- Lo que depende de los ivars (`get_mac_platform`: menús, dock, abrir URL, reapertura,
  terminar) se declara no soportado en modo incrustado, de forma explícita.
- Política de activación: no se toca.
- Windows: `embedded()` no existe; el anfitrión crea un hilo y llama al `Application::run`
  normal, que bloquea ese hilo. El dispatcher toma como principal el hilo que crea la
  plataforma. El laboratorio encapsula la diferencia con un `cfg_select!`.
- Linux, web, iOS: `embedded()` no se ofrece (web ya tiene su camino propio).
- En modo incrustado no se llama a `set_app_identity`. `timeBeginPeriod(1)` afecta a todo el
  proceso mientras GPUI lo pida: se documenta, no se cambia.

**P1 — `WindowKind::Overlay(OverlayOptions)`.**

```rust
pub struct OverlayOptions {
    /// Si la ventana aparece agrupada con la app en la barra de tareas (Windows).
    pub taskbar: TaskbarPresence, // Grouped (WS_EX_APPWINDOW) | Hidden (WS_EX_TOOLWINDOW)
}
```

- Windows: `WS_POPUP` (+ `WS_THICKFRAME` si `is_resizable`, para redimensionar por bordes),
  `WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_NOREDIRECTIONBITMAP` + `WS_EX_APPWINDOW` o
  `WS_EX_TOOLWINDOW` según `taskbar`. `WM_MOUSEACTIVATE` → `MA_NOACTIVATE` para estas
  ventanas (hoy siempre `MA_ACTIVATE`, `window/events.rs:69`). Nunca se muestra con
  activación.
- macOS: `NSPanel` con `NonactivatingPanel`, `canBecomeKeyWindow` → NO y
  `canBecomeMainWindow` → NO (hoy `yes` fijo), nivel por encima de ventanas normales,
  `collectionBehavior` en todos los escritorios y sobre apps a pantalla completa,
  `hidesOnDeactivate` → NO. `taskbar` no aplica.
- Por defecto `inactive_frame_interval: None` para `Overlay` (un overlay nunca tiene foco y
  GPUI limita las ventanas sin foco a ~30 FPS).
- Linux, web, iOS: rechazo explícito con error, como `AnchoredPopup`.
- Mover y redimensionar en modo edición: `start_window_move` / `start_window_resize`, ya
  existentes en Windows. En macOS solo existe `start_window_move`
  (`crates/gpui_platform_macos/src/window.rs:2579`); `start_window_resize` cae en el no-op
  del trait (`crates/gpui/src/platform.rs:1477`) y **hay que implementarlo**, por ejemplo
  activando `NSWindowStyleMask::Resizable` mientras el overlay está desbloqueado. Hay que
  comprobar en las dos plataformas que mover y redimensionar no activan la ventana.

**P2/P3 — `set_input_region` en Windows y macOS.**

- Hoy es un método por defecto que no hace nada (`crates/gpui/src/platform.rs:1553`). Pasa a
  ser requerido, como pide `docs/platform-backends.md`: cada backend (también web e iOS)
  declara explícitamente si lo soporta.

- `None`: la ventana recibe ratón. `Some(&[])`: ningún evento, todo pasa a lo de debajo
  (incluido otro proceso, p. ej. el juego). Se puede cambiar en ejecución.
- Windows: `Some(&[])` → añadir `WS_EX_TRANSPARENT | WS_EX_LAYERED` y `WM_NCHITTEST` →
  `HTTRANSPARENT`; `None` → quitarlos. Es la receta que PaceForge ya usa en producción con
  DirectComposition.
- macOS: `setIgnoresMouseEvents:`.
- **Regiones parciales** (`Some(rects)` no vacío): soportadas en las dos plataformas, con el
  mismo mecanismo de **seguimiento del cursor**. Para otro proceso, ni Windows ni macOS
  pueden dejar pasar el clic solo en una parte de la ventana mediante el hit-test:
  - Windows: `HTTRANSPARENT` solo cede el clic a ventanas **del mismo hilo**, y
    `SetWindowRgn` recorta también lo que se pinta, así que no sirve para un overlay que
    pinta fuera de su zona interactiva.
  - macOS: el servidor de ventanas no consulta `hitTest:` de la vista para decidir a qué app
    va el clic.

  Mecanismo: mientras la región sea parcial, en cada tick de frame de la ventana (el hilo de
  vsync en Windows, el display link en macOS) se lee la posición del cursor (`GetCursorPos`
  / `NSEvent.mouseLocation`), se pasa a coordenadas de la ventana con su factor de escala y
  se comprueba si cae en alguno de los rectángulos:
  - Dentro: la ventana recibe ratón (quitar `WS_EX_TRANSPARENT` /
    `setIgnoresMouseEvents:NO`).
  - Fuera: la ventana deja pasar todo (poner `WS_EX_TRANSPARENT` /
    `setIgnoresMouseEvents:YES`).
  - Solo se cambia el estilo al cruzar el borde, no en cada frame.
  - Si se pulsa un botón dentro de la región, la ventana conserva el ratón hasta soltarlo,
    aunque el cursor salga (arrastres y redimensionados). Se lee con
    `GetAsyncKeyState` / `NSEvent.pressedMouseButtons`.
  - Si la ventana está oculta o minimizada, el seguimiento se para. Con `None` o `Some(&[])`
    no hay seguimiento: el estado es fijo.
  - Latencia del cambio: como mucho un frame. Si el ritmo de frames de la ventana baja, por
    ejemplo en reposo, el seguimiento mantiene su propio ritmo mínimo de 60 Hz mientras la
    región sea parcial.

  Se descarta el gancho global de ratón (`WH_MOUSE_LL`, lo que usa Electron para
  `setIgnoreMouseEvents(…, {forward: true})`). Añade latencia a todo el ratón del sistema y
  los antitrampas de los simuladores lo miran con lupa. Leer el cursor no necesita permisos
  en ninguna de las dos plataformas. *(Decisión mía.)*

  La decisión (¿dentro?, ¿botón pulsado?, ¿hay que cambiar?) es una función pura compartida
  por los dos backends, con tests que corren en el Mac. Lo que cambia por plataforma es solo
  leer el cursor y aplicar el estilo.

**Por plataforma, para upstream.** P1–P3 se proponen con una Discussion
(`docs/feature-process.md`: problema, prior art con GLFW `GLFW_MOUSE_PASSTHROUGH`, Electron
`setIgnoreMouseEvents`, winit `set_cursor_hittest`), y luego un PR con las dos plataformas,
fragmento en `release_notes/` y un ejemplo `examples/overlay.rs`. P6 se propone apoyándose
en que `run_embedded` ya documenta el caso «vista GPUI dentro de una app nativa ajena».

### 5.3 `gpui-kit_overlays`

- `paceforge/main` apunta a `gpui_overlays` por `git` + `rev` (`[patch.crates-io]` para
  `gpui`, `gpui_platform`, `gpui_platform_apple`, `gpui_platform_web`, `gpui_sum_tree`).
- Se adapta solo lo necesario para que compilen y pasen sus tests: `gpui-component` (con
  `default-features = false` + `gpui-pre`), `gpui-base`, `gpui-kit-assets`,
  `gpui-component-macros`, `gpui-fps`. El resto de crates (`webview`, `shell`, `story-web`,
  `native-http`) no se borra, para no complicar el rebase; si no compila, se excluye del
  workspace en la rama con un commit propio. *(Decisión mía.)*
- `story` (la galería) se intenta mantener compilando: es la forma más rápida de ver en el
  Mac que los componentes pintan igual.
- `gpui-kit` usa como crate de macros `gpui-pre-macros` 0.3.16 de crates.io, que no está en
  ningún fork. La medición compila con él. Si el código que genera deja de encajar con
  `main` (derive de `Action`, macro de test), se cambia al `gpui-macros` del fork, sin un
  tercer fork. *(Decisión mía.)*
- Medición inicial (21 dic): compila con dos cambios de una línea; el motor `gpui-fast` se
  quita del workspace. Ver §7.

### 5.4 `flutter_gpui_lab`

App Flutter de escritorio (macOS ahora; runner de Windows generado para la QA posterior) con
un crate Rust `lab_overlays` unido con **flutter_rust_bridge v2** (requisito de Bruno, 21
dic; es el puente que PaceForge usará para los overlays). API mínima: `start`, `stop`,
`set_locked(bool)`, `set_input_region(...)`, `push(f64)`, `trigger_panic()`, y un
`StreamSink` de eventos de vuelta (panic capturado, overlay movido o redimensionado).
Versión de frb y de `flutter_rust_bridge_codegen` fijadas en el laboratorio (el codegen no
está instalado todavía).
frb ejecuta las funciones en su pool de hilos, o en el hilo de Dart si son `#[frb(sync)]`.
Ninguna supone en qué hilo corre: en macOS, si no está en el hilo principal, salta a la cola
principal de GCD (GPUI exige el hilo de AppKit,
`crates/gpui_platform_macos/src/platform.rs:276`); en Windows, envía un mensaje por canal
al hilo de GPUI. L6 registra si Flutter usa el hilo
fusionado plataforma/UI (Flutter 3.50.1 instalado), porque cambia lo que se mide.

Escenarios, cada uno con su criterio de aceptación:

| # | Escenario | Se acepta si |
|---|---|---|
| L1 | Un overlay GPUI (texto + rectángulos animados) sobre la app Flutter | Pinta a 60 FPS, transparente, encima de otras apps y en todos los escritorios; Flutter sigue respondiendo |
| L2 | Clic a través y foco | Bloqueado: el clic llega a la ventana de debajo (otra app) y el foco no cambia. Desbloqueado: se mueve y redimensiona sin robar el foco a Flutter |
| L2b | Región parcial | Con un botón interactivo dentro de un overlay bloqueado: el clic en el botón llega al overlay y el clic en el resto llega a la app de debajo; arrastrar desde el botón hacia fuera no pierde el ratón |
| L3 | Datos Dart → Rust → GPUI | `lab_push` desde otro hilo llega por canal al ejecutor de primer plano y la vista hace `notify`; latencia ≤ 1 frame |
| L4 | gpui-kit | Una gráfica de `gpui-component` en un overlay |
| L5 | Panic | `lab_panic()` no cierra la app Flutter; el gancho se dispara |
| L6 | Coste en macOS (hilo compartido con Dart) | Con 1, 10 y 27 overlays a 60 FPS: tiempo de frame de Flutter (DevTools) y CPU del proceso. Se registran los números; el umbral se decide con ellos |

En Windows: `cargo check --target x86_64-pc-windows-msvc` de los tres repos y un escenario
L1–L5 preparado para cuando haya máquina Windows. **Pendiente de QA en Windows.**

### 5.5 Cuándo está «listo» el fork

- `paceforge/main` de los dos forks con los parches como commits propios y
  `PACEFORGE_PATCHES.md` al día.
- Tests nuevos del fork en verde en macOS (`cargo test` de los crates tocados), cada uno
  comprobado rompiendo el código a mano.
- `cargo check --target x86_64-pc-windows-msvc` en verde para `gpui_overlays` y gpui-kit.
- L1–L5 (incluido L2b) en verde en macOS y L6 medido.
- `./script/release-notes check` en verde.

## 6. Lo que queda a quien lo construya

- Nombres exactos de tipos y funciones (`TaskbarPresence`, el gancho de panic, `embedded()`).
- Dónde exactamente se sitúa la frontera de panic en macOS, siempre que cubra callbacks de
  ventana, display link y despacho.
- Orden de los commits y de las pruebas, siempre que cada parche quede como commit propio.
- Cómo se dibuja el contenido de prueba del laboratorio.

## 7. Riesgos y medición inicial

- **gpui-kit contra `main`: medido, cuesta poco.** 21 dic, en una copia en el scratchpad,
  sin tocar el fork, solo macOS. Un crate consumidor externo con `gpui-component` y
  `gpui-fps` (`default-features = false`, `gpui-pre`) y `[patch.crates-io]` a
  `gpui_overlays` **compila** con dos cambios:
  1. `crates/component/Cargo.toml:294`: quitar la feature `runtime_shaders` de `gpui_apple`
     (ya no existe; el renderer Metal salió a `gpui_renderer_metal`).
  2. `crates/component/src/time/time_field.rs:26`: `FontFeatures` ya no se construye como
     tupla. Se usa lo que ya hace la rama `gpui-fast` del mismo fichero:
     `FontFeatures::new([(FontFeatureTag::expect_valid(*b"tnum"), 1)])`.

  Quedan 36 avisos de API obsoleta (`OwnedMenu`, `OwnedMenuItem`, `percentage`, constantes
  de `ImageFormat`), que se arreglan en el fork sin prisa.
  **Tercer hallazgo:** dentro del workspace de gpui-kit, `[patch]` choca con `gpui-fast`
  (dependencia opcional que también declara `links = "gpui"`), porque Cargo resuelve las
  opcionales de todos los miembros. A un consumidor externo no le afecta. Para que el propio
  workspace de gpui-kit compile contra el fork (tests, galería `story`), `paceforge/main`
  **quita el motor `gpui-fast`**: un fork enfocado solo usa el GPUI oficial. Son unos 100
  `Cargo.toml` y unas 300 líneas con `cfg(feature = "gpui-fast")`. Es mecánico pero toca
  mucho, así que choca con el rebase: va en un commit propio. *(Decisión mía.)*
  Sin comprobar: Windows (`x86_64-pc-windows-msvc` sin instalar) y el resto de crates.
- **`panic = "abort"` en PaceForge.** `pf_overlays` compila en release con `abort`
  (`flutter_desktop/windows/rust/pf_overlays/Cargo.toml:75`, en `main` y en
  `feat/paridad-multisim`). P5 se mantiene (decisión de Bruno, 21 dic): el día que PaceForge
  adopte overlays GPUI, el crate que los aloje debe compilar con `panic = "unwind"`. Queda
  apuntado para esa fase; en esta no se toca PaceForge.
- **Hilo principal compartido en macOS.** Layout, escena y codificación Metal de los
  overlays compiten con la UI de Flutter. L6 lo mide antes de seguir.
- **`NSApp` ajeno.** Partes de la plataforma Mac pueden suponer que `NSApp` es
  `GPUIApplication` (p. ej. `sendEvent:` o atajos de teclado). Los overlays no reciben
  teclado, pero hay que comprobarlo.
- **Fork de gpui-kit costoso de mantener** si los 36 cambios incompatibles le afectan mucho.
  Mitigación: adaptar solo lo necesario y abandonar el fork cuando salga la gpui-kit para
  GPUI 0.4.
- **Windows sin QA.** Todo el comportamiento de ventana en Windows se escribe copiando la
  receta de PaceForge, pero no se ve hasta tener máquina Windows.
