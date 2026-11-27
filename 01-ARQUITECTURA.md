# 01 — Arquitectura del Proyecto

La arquitectura está diseñada para separar estrictamente la **comunicación de hardware (HID)**, el **protocolo del teclado**, el **estado de la aplicación** y la **interfaz visual (TUI)**. Esto facilita tanto aprender Rust por piezas pequeñas como probar la interfaz incluso sin tener el teclado conectado (modo *mock*).

---

## Estructura de Carpetas Propuesta

```text
proyectoF75/
├── Cargo.toml                  # Metadatos y dependencias de Rust
├── Cargo.lock                  # Versiones bloqueadas de dependencias
├── README.md                   # Documentación principal
├── docs/                       # (Opcional) Capturas, notas de paquetes HID
└── src/
    ├── main.rs                 # Punto de entrada: parsea CLI y decide TUI o subcomando
    ├── cli.rs                  # Definición de subcomandos con `clap`
    ├── config.rs               # Carga/guardado de configuración local (TOML)
    │
    ├── hid/                    # Capa 1: Transporte USB HID de bajo nivel
    │   ├── mod.rs              # Trait `HidTransport` (real + mock para pruebas)
    │   ├── discovery.rs        # Escaneo de dispositivos (VID/PID, Usage Pages)
    │   └── device.rs           # Implementación real con `hidapi`
    │
    ├── protocol/               # Capa 2: Protocolo específico del AULA F75 MAX
    │   ├── mod.rs              # Tipos comunes, checksums y construcción de paquetes
    │   ├── status.rs           # Batería, modo de conexión, polling rate, sleep timer
    │   ├── rgb.rs              # Efectos, brillo, velocidad, color y per-key RGB
    │   ├── screen.rs           # Conversión a RGB565, chunks de 4 KB, reloj/fecha
    │   ├── keymap.rs           # Lectura/escritura de remapeo de teclas y capas
    │   └── macros.rs           # Codificación y envío de macros
    │
    ├── app/                    # Capa 3: Estado y lógica de la TUI (patrón Elm / TEA)
    │   ├── mod.rs              # Struct `App` (estado global) y bucle principal
    │   ├── action.rs           # Enum `Action` (todas las acciones posibles)
    │   ├── event.rs            # Captura de teclas (`crossterm`) y ticks periódicos
    │   └── state.rs            # Sub-estados por pestaña (RgbState, ScreenState, etc.)
    │
    └── ui/                     # Capa 4: Renderizado puro con `ratatui`
        ├── mod.rs              # Layout principal (header, body, footer, popups)
        ├── theme.rs            # Paleta de colores (estilo Catppuccin / TokyoNight)
        ├── components/         # Widgets reutilizables (keyboard_grid, slider, help_popup)
        └── tabs/               # Vistas individuales por pestaña
            ├── status.rs
            ├── rgb.rs
            ├── screen.rs
            ├── keymap.rs
            └── macros.rs
```

---

## Patrón de Diseño de la TUI (TEA — The Elm Architecture)

En `ratatui`, la forma más limpia y mantenible de estructurar una app es el ciclo unidireccional:

```text
  [ Evento de Teclado / Tick / Respuesta HID ]
                      │
                      ▼
             Traducir a `Action`
                      │
                      ▼
       `app.update(action)` (muta `State`)
                      │
                      ▼
      `ui::render(frame, &app)` (solo lectura)
```

### ¿Por qué este patrón es ideal para aprender Rust?
1. **`ui::render` solo toma `&App` (referencia inmutable):** evita peleas con el *borrow checker* al dibujar la pantalla.
2. **Las acciones son un `enum`:** el compilador de Rust te obliga a manejar cada acción en el `match`, reduciendo bugs.
3. **Desacoplamiento total del hardware:** mediante un `trait HidTransport`, puedes ejecutar `f75 --mock` para diseñar y probar toda la interfaz aunque el teclado no esté conectado.

---

## Separación de Responsabilidades por Capa

### 1. Capa `hid` (Transporte)
- Solo sabe abrir interfaces HID, enviar buffers de bytes (`&[u8]`) y leer respuestas.
- No sabe qué significa "brillo" o "RGB565".
- Define un `trait`:
  ```rust
  pub trait HidTransport {
      fn send_feature_report(&self, data: &[u8]) -> Result<()>;
      fn get_feature_report(&self, buf: &mut [u8]) -> Result<usize>;
      fn write_output(&self, data: &[u8]) -> Result<usize>;
      fn read_timeout(&self, buf: &mut [u8], timeout_ms: i32) -> Result<usize>;
  }
  ```

### 2. Capa `protocol` (Dominio del F75 MAX)
- Traduce tipos seguros de Rust (por ejemplo `RgbEffect::Breathing`, `Brightness(80)`) a los paquetes exactos que espera el firmware del F75 MAX.
- Valida rangos antes de enviar cualquier paquete al teclado (por ejemplo brillo `0..=4` o `0..=100`, imágenes exactamente de `128x128`).

### 3. Capa `app` (Estado y Control)
- Mantiene el estado actual sincronizado con el teclado.
- Maneja operaciones lentas (como subir un GIF a la pantalla TFT) sin congelar la TUI, mostrando una barra de progreso en tiempo real (usando hilos o canales `std::sync::mpsc`).

### 4. Capa `ui` (Presentación)
- Dibuja los widgets de `ratatui` según el estado de `App`.
- Adapta el diseño si el usuario redimensiona la ventana de la terminal.

---

## Dependencias Iniciales (`Cargo.toml` de referencia)

```toml
[package]
name = "f75"
version = "0.1.0"
edition = "2024"
description = "TUI y CLI en Rust para controlar el teclado EPOMAKER x AULA F75 MAX"

[dependencies]
ratatui = "0.29"
crossterm = "0.28"
hidapi = "2.6"
clap = { version = "4.5", features = ["derive"] }
anyhow = "1.0"
thiserror = "2.0"
image = "0.25"
serde = { version = "1.0", features = ["derive"] }
toml = "0.8"
chrono = "0.4"
```

*(Las versiones exactas se verificarán al inicializar el proyecto con `cargo add`).*
