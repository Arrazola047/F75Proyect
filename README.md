# Proyecto F75 — TUI en Rust para EPOMAKER x AULA F75 MAX

Aplicación de terminal (**TUI + CLI**) escrita en **Rust** para controlar todos los aspectos del teclado mecánico **EPOMAKER x AULA F75 MAX** (iluminación RGB, pantalla TFT 128×128, remapeo de teclas, macros, batería y rendimiento), reemplazando el software oficial por una interfaz rápida, minimalista y 100% navegable por teclado al estilo **Neovim / LazyVim**.

---

## Objetivos del Proyecto

1. **Reemplazar el software oficial** por una herramienta ligera, rápida y agradable que corra directamente en la terminal de **Linux**.
2. **Aprender Rust con un proyecto real:** aplicar buenas prácticas, tipado fuerte, manejo de errores y arquitectura modular desde cero.
3. **Soporte dual (TUI + CLI):**
   - Ejecutar `f75` sin argumentos abre la interfaz interactiva en pantalla completa dentro de la terminal.
   - Ejecutar subcomandos como `f75 status`, `f75 rgb off` o `f75 screen sync-time` permite automatización y scripts rápidos.
4. **Instalación nativa en el `PATH`:** compilación e instalación mediante `cargo install --path .` para lanzarlo desde cualquier directorio como `nvim` o `lazygit`.

---

## Stack Tecnológico

| Área | Crate / Herramienta | Propósito |
| :--- | :--- | :--- |
| Lenguaje | **Rust** (Edition 2024) | Seguridad de memoria, rendimiento y aprendizaje |
| Interfaz TUI | `ratatui` + `crossterm` | Renderizado en terminal, layouts, widgets y eventos de teclado |
| Comunicación USB | `hidapi` | Lectura/escritura de reportes HID en Linux (`hidraw` / `libudev`) sin drivers extra |
| Procesamiento de imágenes | `image` | Redimensionado (128×128), decodificación de PNG/JPG/GIF y conversión a `RGB565` |
| Argumentos CLI | `clap` (derive) | Parsing de subcomandos y flags (`f75 --help`) |
| Manejo de errores | `anyhow` + `thiserror` | Errores tipados en el protocolo y mensajes claros en la app |
| Configuración | `serde` + `toml` | Perfiles locales, temas y preferencias del usuario |
| Logging | `tracing` | Registro en archivo local (para no ensuciar la TUI) |

---

## Mapa de Documentación

| Documento | Contenido |
| :--- | :--- |
| [01-ARQUITECTURA.md](./01-ARQUITECTURA.md) | Estructura de carpetas, módulos, patrón TEA/Elm y flujo de datos |
| [02-PROTOCOLO-HID.md](./02-PROTOCOLO-HID.md) | Comunicación USB HID del F75 MAX, canales, formato TFT RGB565 y pruebas seguras |
| [03-DISENO-TUI.md](./03-DISENO-TUI.md) | Mockups ASCII de la interfaz, pestañas, atajos tipo Vim y subcomandos CLI |
| [04-ROADMAP.md](./04-ROADMAP.md) | Fases de desarrollo incrementales con checklist de tareas y criterios de éxito |
| [05-GUIA-RUST-INICIAL.md](./05-GUIA-RUST-INICIAL.md) | Conceptos esenciales de Rust aplicados paso a paso a este proyecto |

---

## Requisitos Previos

- **Linux (recomendado)** — el proyecto está orientado principalmente a Linux (desarrollado y probado en Manjaro / Arch Linux) con un emulador de terminal que soporte colores TrueColor 24-bit y símbolos Unicode/Nerd Fonts (por ejemplo Kitty, Alacritty, Ghostty o WezTerm).
- **Dependencias del sistema para HID:** compilador C (`gcc`), `pkg-config`, `libudev` y `hidapi` (y permisos de lectura/escritura en `/dev/hidraw*` mediante `uaccess` o una regla `udev`).
- **Rustup + Cargo** instalados (`rustc`, `cargo`).
- **Teclado EPOMAKER x AULA F75 MAX** conectado por cable USB (recomendado durante el desarrollo) o dongle 2.4 GHz.
