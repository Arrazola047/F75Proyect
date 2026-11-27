# 04 — Roadmap de Desarrollo

El desarrollo está dividido en **6 fases incrementales**. Cada fase entrega algo funcional y verificable, permitiendo aprender Rust de forma progresiva sin abrumarse.

---

## Fase 0 — Entorno Rust y Descubrimiento HID
**Objetivo:** Tener Rust funcionando y confirmar que podemos ver y abrir el teclado desde código propio.

- [x] Instalar/verificar `rustup`, `cargo` y `rustc` (Manjaro Linux + `rust-analyzer` en LazyVim).
- [x] Inicializar el proyecto con `cargo init` dentro de `proyectoF75`.
- [x] Agregar `hidapi` y `anyhow` a `Cargo.toml`.
- [x] Escribir el módulo `src/hid/discovery.rs` para listar todas las interfaces HID del AULA F75 MAX (`VID`, `PID`, `usage_page`, `usage`, `product_string`).
- [x] Documentar en `02-PROTOCOLO-HID.md` los IDs exactos detectados en tu unidad (cable USB y dongle 2.4 GHz).

**Criterio de éxito:** Ejecutar `cargo run -- info` imprime las interfaces HID exactas de tu F75 MAX sin errores.

---

## Fase 1 — Esqueleto TUI y Pestaña `Status`
**Objetivo:** Tener la aplicación corriendo en terminal con navegación tipo Vim y lectura real de estado/batería.

- [ ] Agregar `ratatui`, `crossterm` y `clap`.
- [ ] Implementar el ciclo TEA (`Event → Action → Update → Render`) y restauración segura de la terminal al salir o ante pánico (*panic hook*).
- [ ] Crear el layout base: barra superior (conexión + batería), pestañas `1-5`, cuerpo y barra inferior de atajos.
- [ ] Implementar modo `--mock` para probar la UI sin hardware.
- [ ] Implementar popup de ayuda `?` (*which-key*).
- [ ] Conectar la pestaña **Status** al canal de comandos (`0xFF13`) para leer batería y ajustar *polling rate* / *sleep timer*.

**Criterio de éxito:** `cargo run` abre la TUI, responde a `hjkl`/`Tab`/`?`/`q` y muestra el porcentaje real de batería del teclado.

---

## Fase 2 — Control Completo de RGB
**Objetivo:** Controlar toda la iluminación del teclado desde la TUI y la CLI.

- [ ] Implementar `src/protocol/rgb.rs` (efectos, brillo, velocidad, dirección y color RGB).
- [ ] Construir la pestaña **RGB** con lista de efectos, sliders y selector de color.
- [ ] Dibujar el widget interactivo del layout 75% en `src/ui/components/keyboard_grid.rs`.
- [ ] Añadir soporte **Per-Key RGB** (pintar teclas individuales y guardar perfil).
- [ ] Añadir subcomandos CLI: `f75 rgb set ...` y `f75 rgb off`.

**Criterio de éxito:** Cambiar efectos, brillo y colores desde la TUI refleja el cambio instantáneamente en el teclado físico.

---

## Fase 3 — Pantalla TFT (128×128)
**Objetivo:** Controlar el reloj y subir imágenes/GIFs animados desde la terminal.

- [ ] Implementar sincronización de fecha/hora (`f75 screen sync-time`) con `chrono`.
- [ ] Agregar el crate `image` y crear el conversor a `128×128` en formato `RGB565`.
- [ ] Implementar el envío por bloques (*chunks*) al canal de pantalla (`0xFF68`) con barra de progreso en un hilo secundario (`mpsc`) para no congelar la TUI.
- [ ] Añadir vista previa *half-block* (`▀`) de la imagen seleccionada dentro de la TUI.
- [ ] Añadir soporte para GIFs animados (extracción de frames y retardos).

**Criterio de éxito:** Subir un PNG y un GIF desde la TUI o con `f75 screen upload` y verlos correctamente en la pantallita del F75 MAX.

---

## Fase 4 — Remapeo de Teclas, Capas y Macros
**Objetivo:** Cubrir las funciones avanzadas de productividad y gaming.

- [ ] Implementar lectura y escritura de la tabla de keymap (`Base` y `Fn`).
- [ ] Conectar el widget del layout 75% en la pestaña **Keymap** con popup selector de teclas/acciones.
- [ ] Implementar editor de **Macros** (secuencia de teclas + delays en ms).
- [ ] Soportar exportación e importación de perfiles y macros en archivos `.toml`.

**Criterio de éxito:** Remapear una tecla y crear una macro desde la TUI, verificando que persisten en la memoria del teclado.

---

## Fase 5 — Pulido, Configuración e Instalación Global
**Objetivo:** Dejar la app lista para uso diario como cualquier herramienta profesional de terminal.

- [ ] Archivo de configuración en `~/.config/f75/config.toml` (XDG: tema de colores, perfiles favoritos, carpeta de GIFs).
- [ ] Temas intercambiables (ej. *Tokyo Night*, *Catppuccin Mocha*, *Gruvbox*).
- [ ] Manejo elegante de reconexión si desconectas/conectas el cable USB con la TUI abierta.
- [ ] Compilar e instalar globalmente con `cargo install --path .` para ejecutar `f75` desde cualquier terminal.
