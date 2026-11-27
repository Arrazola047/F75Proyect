# 03 — Diseño de la Interfaz TUI y Comandos CLI

La interfaz busca sentirse tan fluida, limpia y orientada al teclado como **Neovim / LazyVim**, **lazygit** o **btop**, aprovechando colores TrueColor y bordes redondeados Unicode en terminales Linux (Kitty, Alacritty, Ghostty, WezTerm, etc.).

---

## 1. Layout General de la TUI

```text
╭─ AULA F75 MAX ───────────────────────────────────────── [USB] [BAT 87%] ─╮
│ [1] Status   [2] RGB   [3] Screen   [4] Keymap   [5] Macros              │
├──────────────────────────────────────────────────────────────────────────┤
│                                                                          │
│   ╭─ Efecto RGB ───────────────╮   ╭─ Vista Previa (Layout 75%) ──────╮  │
│   │ > Static                   │   │ [Esc][F1][F2]...[F12] [TFT] (O)  │  │
│   │   Breathing                │   │ [ ` ][1][2]...[Bksp]  [Del]      │  │
│   │   Wave                     │   │ [Tab][Q][W]...[ \ ]   [PgUp]     │  │
│   │   Reactive                 │   │ [Cap][A][S]...[Entr]  [PgDn]     │  │
│   │   Per-Key Custom           │   │ [Shf][Z][X]...[Shf][^][End]      │  │
│   ╰────────────────────────────╯   │ [Ctr][Wn][Al][____][<][v][>]     │  │
│                                    ╰──────────────────────────────────╯  │
│   ╭─ Parámetros ───────────────╮                                         │
│   │ Brillo    ████████░░  80%  │   Color: #7AA2F7  ██████                │
│   │ Velocidad █████░░░░░  50%  │   Dirección: → Derecha                  │
│   ╰────────────────────────────╯                                         │
├──────────────────────────────────────────────────────────────────────────┤
│ hjkl/←↓↑→: Navegar │ Tab/1-5: Pestañas │ Enter: Aplicar │ ?: Ayuda │ q   │
╰──────────────────────────────────────────────────────────────────────────╯
```

---

## 2. Pestañas de la Aplicación

### `[1] Status` (Panel Principal)
- Estado de conexión: `USB Cableado` / `2.4 GHz` / `Desconectado` (con reconexión automática).
- Indicador gráfico de batería (`gauge`) y estado de carga.
- Selector de **Polling Rate** (ej. 125 / 250 / 500 / 1000 Hz).
- Configuración de **Sleep Timer** (apagado de LEDs / suspensión profunda).
- Modo de sistema operativo (`Windows` / `Mac`) y bloqueo de tecla `Win`.

### `[2] RGB` (Iluminación)
- Lista navegable de efectos integrados del teclado.
- Controles tipo slider para **Brillo** y **Velocidad** (ajustables con `h`/`l` o `←`/`→`).
- Selector de color (presets rápidos + entrada HEX manual como `#FF5500`).
- **Modo Per-Key:** seleccionar teclas en el mapa 75% y pintarlas individualmente o por grupos (ej. `WASD`, flechas, fila de función).

### `[3] Screen` (Pantalla TFT 128×128)
- Botón rápido para **sincronizar fecha y hora** del sistema.
- Explorador ligero de archivos para elegir un `.png`, `.jpg` o `.gif`.
- Vista previa aproximada en la terminal usando bloques Unicode *half-block* (`▀` con color foreground/background TrueColor).
- Barra de progreso durante la subida de los bloques `RGB565` al teclado.

### `[4] Keymap` (Remapeo y Capas)
- Selector de capa (`Base`, `Fn1`, etc.) y perfil (`Perfil 1..3`).
- Mapa interactivo del layout 75% (incluyendo la perilla/knob).
- Popup para asignar una nueva tecla, combinación (`Ctrl+C`), acción multimedia o macro.

### `[5] Macros`
- Lista de macros guardadas en el teclado o en archivos locales TOML.
- Editor paso a paso: acción (`KeyDown` / `KeyUp`), tecla y retardo en milisegundos (`delay ms`).
- Exportar/importar macros desde texto legible (`TOML`).

---

## 3. Atajos de Teclado (Estilo Neovim / LazyVim)

| Tecla | Acción |
| :--- | :--- |
| `1` – `5` / `Tab` / `Shift+Tab` | Cambiar entre pestañas |
| `h` `j` `k` `l` o Flechas | Navegar listas, sliders y mapa de teclas |
| `Enter` / `Space` | Seleccionar, alternar o confirmar |
| `Esc` | Cerrar popup / cancelar edición |
| `r` | Refrescar estado desde el teclado |
| `s` | Guardar/aplicar cambios al teclado |
| `?` | Abrir ventana flotante de ayuda (*which-key*) |
| `:` | (Opcional futuro) Paleta de comandos rápida tipo Vim |
| `q` / `Ctrl+C` | Salir limpiamente restaurando la terminal |

---

## 4. Subcomandos CLI (Modo Rápido sin TUI)

Además de abrir la TUI al ejecutar `f75`, el mismo binario ofrecerá comandos directos:

```bash
f75                           # Abre la interfaz TUI completa
f75 --mock                    # Abre la TUI en modo simulación (sin teclado conectado)
f75 info                      # Muestra VID/PID, interfaces HID y estado del teclado
f75 battery                   # Imprime el porcentaje de batería actual
f75 rgb set --effect breathing --color "#7AA2F7" --brightness 80
f75 rgb off                   # Apaga la iluminación RGB
f75 screen sync-time          # Sincroniza la hora local del sistema en la TFT
f75 screen upload ./gif.gif   # Convierte y sube una imagen/GIF a la pantalla 128x128
```
