# 02 — Protocolo HID del EPOMAKER x AULA F75 MAX

El **AULA F75 MAX** no utiliza QMK/VIA de forma nativa; se comunica mediante un **protocolo propietario sobre USB HID** (Human Interface Device). Este documento resume lo que ya está documentado por la comunidad open-source y cómo validarlo de forma segura con tu unidad física.

---

## 1. Identificación del Dispositivo (VID / PID)

Dependiendo de la revisión del hardware y del modo de conexión (cable USB vs. dongle 2.4 GHz), los teclados de la familia AULA F75 / F75 MAX suelen reportar alguno de estos **Vendor IDs (VID)**:

| VID | Fabricante / Chipset asociado | Notas |
| :--- | :--- | :--- |
| `0x3554` | OEM / AULA F75 Max | Reportado en implementaciones recientes de F75 Max |
| `0x258A` | BY Tech / Sinowealth | Común en variantes AULA F75 |
| `0x0C45` | Sonix Technology Co., Ltd. | Común en microcontroladores Sonix con pantalla TFT |

> **Importante:** Antes de escribir cualquier comando que modifique el teclado, la **Fase 0** consiste en ejecutar un pequeño programa de solo lectura (`hidapi`) que liste exactamente el `VID`, `PID`, `usage_page`, `usage` y `interface_number` de **tu teclado** en modo cableado y en modo 2.4 GHz.

---

## 2. Canales HID (Usage Pages)

Un mismo teclado USB expone varias interfaces HID simultáneas (teclado estándar, teclas multimedia, y canales propietarios para configuración). En el F75 MAX, las implementaciones de la comunidad identifican canales específicos por `usage_page`:

| Usage Page | Canal / Uso típico |
| :--- | :--- |
| `0xFF13` | **Canal de comandos principales:** iluminación RGB, brillo, velocidad, lectura de batería, polling rate, sleep timer |
| `0xFF68` | **Canal de pantalla TFT:** gestión de la pantalla 128×128, envío de frames/GIFs y sincronización de reloj |
| `0xFF59` / `0xFF60` | **Enrutamiento inalámbrico 2.4 GHz:** comunicación a través del dongle receptor |

*(Estos valores deben confirmarse contra la enumeración real de tu unidad en Fase 0).*

### Enumeración Real Confirmada (Unidad del Usuario)

#### Modo Dongle 2.4 GHz (Manjaro Linux, verificado con `cargo run -- info`)

- **VID / PID**: `0x05AC:0x024F` *(el dongle emula el VID/PID de teclado Apple para compatibilidad con teclas multimedia/macOS)*
- **Product String**: `2.4G Dongle`
- **Interfaces detectadas**:

| If# | Usage Page | Usage | Dispositivo Linux | Uso / Notas |
| :--- | :--- | :--- | :--- | :--- |
| `0` | `0x0001` | `0x0006` | `/dev/hidraw4` | Teclado estándar |
| `1` | `0x0001` | `0x0002` | `/dev/hidraw5` | Ratón / puntero |
| `2` | `0x0001` / `0x000C` / `0xFFFF` | `0x0006`, `0x000E`, `0x0080`, `0x0001` | `/dev/hidraw6` | Teclas multimedia / sistema / vendor |
| `3` | **`0xFF60`** | **`0x0061`** | `/dev/hidraw7` | **Canal propietario dongle 2.4 GHz** |
| `4` | **`0xFF59`** | **`0x0061`** | `/dev/hidraw8` | **Canal propietario dongle 2.4 GHz** |

#### Modo Cable USB (Manjaro Linux, verificado con `cargo run -- info`)

- **VID / PID**: `0x0C45:0x800A` *(Sonix Technology Co., Ltd.)*
- **Product String**: `AULA F75Max`
- **Interfaces detectadas**:

| If# | Usage Page | Usage | Dispositivo Linux | Uso / Notas |
| :--- | :--- | :--- | :--- | :--- |
| `0` | `0x0001` | `0x0006` | `/dev/hidraw9` | Teclado estándar |
| `1` | `0x0001` / `0x000C` / `0xFFFF` | `0x0002`, `0x0006`, `0x0080`, `0x0001` | `/dev/hidraw10` | Ratón / teclas multimedia / sistema / vendor |
| `2` | **`0xFF68`** | **`0x0061`** | `/dev/hidraw11` | **Canal pantalla TFT (128×128 / reloj)** |
| `3` | **`0xFF13`** | **`0x0001`** | `/dev/hidraw12` | **Canal de comandos principales (RGB / batería / config)** |

---

## 3. Pantalla TFT (128×128) y Formato `RGB565`

Una de las funciones más llamativas del F75 MAX es su pantalla TFT a color:

- **Resolución nativa:** `128 × 128` píxeles (`16,384` píxeles por frame).
- **Formato de color:** **`RGB565`** (16 bits / 2 bytes por píxel):
  - 5 bits para Rojo (`R >> 3`)
  - 6 bits para Verde (`G >> 2`)
  - 5 bits para Azul (`B >> 3`)
  - Tamaño de 1 frame sin comprimir: `128 × 128 × 2 = 32,768 bytes` (32 KB).
- **Pipeline de conversión en Rust (`image` crate):**
  1. Cargar PNG / JPG / WebP / GIF animado.
  2. Redimensionar con recorte centrado (*cover*) o ajuste (*contain*) a `128×128`.
  3. Convertir cada píxel RGB888 a `u16` en `RGB565` (cuidando *endianness*: big-endian vs little-endian según el firmware).
  4. Dividir los datos en bloques (*chunks*, típicamente de 4 KB o paquetes HID de 64 bytes según el canal) y enviar la secuencia de confirmación (*commit*).
- **Reloj y fecha:** el teclado mantiene la hora internamente, pero suele perderla si se queda sin batería; un comando rápido `f75 screen sync-time` enviará la hora local actual del sistema usando el crate `chrono`.

---

## 4. Estrategia de Seguridad al Probar el Protocolo

Para evitar cualquier problema o bloqueo temporal del teclado durante el desarrollo:

1. **Empezar siempre con comandos de solo lectura:** enumeración HID, versión de firmware y nivel de batería.
2. **Nunca enviar comandos desconocidos de actualización de firmware (OTA/bootloader).** Nuestro proyecto **NO** implementará flasheo de firmware.
3. **Probar primero por cable USB:** la comunicación es más estable y evita pérdida de paquetes al subir imágenes a la pantalla TFT.
4. **Permisos HID en Linux (`uaccess` / `udev`):** asegúrate de tener acceso de lectura/escritura sobre los nodos `/dev/hidraw*` del teclado y evita abrir la misma interfaz desde dos procesos a la vez.
5. **Logs en archivo:** registrar todos los paquetes enviados/recibidos en hexadecimal en un archivo (`f75.log`) cuando se ejecute con `--debug-hid`, para depurar sin romper la TUI.

---

## 5. Proyectos Open-Source de Referencia

Para consultar detalles exactos de encabezados, *Report IDs* y *checksums* sin tener que hacer ingeniería inversa desde cero con Wireshark/`usbmon`:

- **`Chrispsz/f75-max-web-driver`** — Driver WebHID específico para EPOMAKER x AULA F75 Max (RGB, rendimiento, batería, consola de paquetes hex y cargador RGB565 para la pantalla 128×128).
- **`VitalyArt/Aula-F75-Max-Driver`** — Utilidad nativa multiplataforma orientada al F75 Max.
- **`SibteProf/keylux`** — Crate de Rust con documentación `PROTOCOL.md` para el ecosistema AULA.
- **`not-ayan/openaula`** — Referencia de tablas de keymap y reportes HID.
