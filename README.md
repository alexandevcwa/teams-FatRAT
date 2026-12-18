# Teams-FatRAT

Aplicación de consola multiplataforma (**Windows** y **Linux X11 / Wayland**) escrita en **Rust** que evita el bloqueo/apagado de pantalla y el estado ausente (*Away*) moviendo el cursor mediante estrategias configurables mientras despliega una **rata gorda en Pixel-Art (*Desktop Pet* 100% *click-through*)** caminando sobre el escritorio, con una interfaz de terminal estilo **`msfconsole` (Metasploit / Kali Linux)**.

## Características

- **Consola Híbrida Estilo Metasploit**:
  - Banner ASCII coloreado con arte de rata gorda y logo **Teams-FatRAT**.
  - Shell interactiva `fatrat6 payload(desktop/pixel_rat) >` (`exploit` / `run`, `stop`, `show options`, `set`, `status`, `banner`, `help`, `exit`).
  - Ejecución directa por argumentos CLI (`--run`, `--no-shell`, `--strategy`, `--interval`, `--scale`, `--speed`).
- **Mascota Pixel-Art Transparente y *Click-Through***:
  - Sprites originales de `32x24` embebidos en el binario (cero dependencias de archivos externos).
  - Tres estados autónomos (Patrón **State**): caminata con balanceo de panza (`Walking`), olfateo (`Sniffing`) y pausa sentada comiendo queso cheddar (`EatingCheese`).
  - Soporte nativo **Wayland `zwlr_layer_shell_v1`** (`Layer::Overlay`, sin icono en barra de tareas, *click-through* vía `wl_region` vacía) + soporte multiplataforma **`winit` + `softbuffer`** para **Windows 10/11** (`WS_EX_TRANSPARENT` + `skip_taskbar`) y **Linux X11** (`override_redirect`).
- **Movimiento de Mouse + Anti-Suspensión Multiplataforma**:
  - **Windows**: Win32 `SendInput` + `SetThreadExecutionState`.
  - **Linux (Cadena de Responsabilidad)**: `/dev/uinput` virtual mouse $\rightarrow$ Wayland XDG `RemoteDesktop` Portal (D-Bus) $\rightarrow$ X11 `XTest`, combinado con `org.freedesktop.ScreenSaver` D-Bus Inhibit.

## Compilación y Uso

```bash
# Compilar en modo release
cargo build --release

# 1. Iniciar en modo consola interactiva estilo Metasploit
cargo run --release

# 2. Desplegar inmediatamente la rata gorda + keep-awake desde CLI
cargo run --release -- --run --strategy jiggle --interval 15 --scale 4

# 3. Modo directo sin shell interactiva (se detiene con Ctrl+C)
cargo run --release -- --run --no-shell --strategy sync --interval 10
```

### Comandos dentro de `fatrat6 >`

| Comando | Descripción |
| :--- | :--- |
| `show options` | Muestra la tabla de parámetros estilo Metasploit (`STRATEGY`, `INTERVAL`, `PIXELS`, `SPEED`, `SCALE`, `INHIBIT_SLEEP`, `OVERLAY`). |
| `set <OPCIÓN> <VALOR>` | Modifica cualquier parámetro en caliente (ej. `set STRATEGY sync`, `set SCALE 6`, `set INTERVAL 10`). |
| `exploit` / `run` | Despliega la rata gorda en pantalla, bloquea el apagado del monitor e inicia el movimiento de mouse. |
| `stop` / `kill` | Oculta el overlay y libera el bloqueo de suspensión sin salir de la consola. |
| `status` | Muestra telemetría en vivo (backends activos, movimientos inyectados, coordenadas y actividad de la rata). |
| `banner` | Rota entre los banners ASCII de Teams-FatRAT. |
| `exit` / `quit` | Cierra limpiamente todos los subsistemas. |

## Arquitectura SOLID y Patrones de Diseño

- **Arquitectura Hexagonal (`domain`, `application`, `infrastructure`, `presentation`)**: El núcleo de negocio y orquestación depende exclusivamente de puertos (`traits` en `src/domain/ports.rs`).
- **Patrón Strategy**: `MicroJiggleStrategy`, `SyncWithRatStrategy`, `RandomWalkStrategy`.
- **Patrón State**: `WalkingState`, `SniffingState`, `EatingCheeseState`.
- **Patrón Command**: `CommandRegistry` y objetos `CliCommand` desacoplados para la consola interactiva.
- **Patrones Abstract Factory + Adapter + Chain of Responsibility**: `PlatformFactory` y `FallbackMouseActuator`.

## CI/CD y Publicación en GitHub (GitHub Actions)

El proyecto cuenta con dos pipelines automatizados en `.github/workflows/`:

1. **Integración Continua (`.github/workflows/ci.yml`)**:
   - Se ejecuta en cada `push` o `pull_request` hacia `trunk` / `main`.
   - Valida formato (`cargo fmt --check`), linter estricto (`cargo clippy -- -D warnings`), suite de tests (`cargo test`) y compilación `--release` en matriz **Linux (`ubuntu-latest`)** y **Windows (`windows-latest`)**.
2. **Compilación y Publicación de Releases (`.github/workflows/release.yml`)**:
   - Se dispara automáticamente al publicar un tag `v*` (o manualmente desde la pestaña *Actions* con `workflow_dispatch`).
   - Compila binarios optimizados (`lto = "thin"`, `strip = true`), empaqueta `.tar.gz` (Linux) y `.zip` + `.exe` (Windows), genera `SHA256SUMS.txt` y crea el **GitHub Release** con notas automáticas.

### Cómo publicar una nueva versión en GitHub

```bash
git add .
git commit -m "feat: release teams-fatrat v0.1.0"
git push origin trunk

# Crear y subir el tag para disparar la publicación del Release
git tag v0.1.0
git push origin v0.1.0
```
