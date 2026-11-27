# 05 — Guía Rápida de Rust Aplicada a Este Proyecto

Como este será tu primer proyecto en Rust, esta guía resume los conceptos exactos que vas a usar y en qué parte del proyecto aparecerá cada uno, para que no tengas que aprender todo el lenguaje de golpe.

---

## 1. Comandos de Cargo que usarás todos los días

```powershell
cargo new f75          # Crea un proyecto nuevo (o `cargo init` en carpeta existente)
cargo check            # Verifica que compile (muy rápido, sin generar binario final)
cargo run              # Compila y ejecuta el proyecto en modo debug
cargo run -- info      # Pasa el argumento `info` a tu app (después de `--`)
cargo test             # Ejecuta pruebas unitarias
cargo clippy           # Linter oficial: te enseña a escribir Rust idiomático
cargo fmt              # Formatea el código automáticamente
cargo install --path . # Compila en release e instala `f75` en tu PATH
```

---

## 2. Los 6 Conceptos Clave de Rust en `proyectoF75`

### A. `struct` y `enum` (Modelado de datos)
En Rust los `enum` son mucho más poderosos que en otros lenguajes porque pueden llevar datos adentro. Los usaremos para representar acciones de la TUI y modos RGB:

```rust
pub enum RgbEffect {
    Off,
    Static { r: u8, g: u8, b: u8 },
    Breathing { r: u8, g: u8, b: u8, speed: u8 },
    Wave { speed: u8, reverse: bool },
}
```

### B. `match` (Pattern Matching exhaustivo)
Si agregas una nueva pestaña o un nuevo efecto al `enum`, el compilador te avisará en todos los `match` donde falte manejarlo.

### C. `Result<T, E>` y `Option<T>` (Sin `null` ni excepciones)
- `Option<T>`: algo que puede existir (`Some(valor)`) o no (`None`), por ejemplo el teclado conectado.
- `Result<T, E>`: una operación que puede fallar (`Ok(valor)` o `Err(error)`), como abrir un puerto USB HID.
- El operador **`?`** propaga el error automáticamente hacia arriba sin escribir `try/catch`:
  ```rust
  let api = hidapi::HidApi::new()?;
  ```

### D. Ownership y Borrowing (`&T` vs `&mut T`)
- **`&App`** (referencia inmutable): "solo voy a leer". Lo usa toda la capa `ui/` para dibujar la pantalla.
- **`&mut App`** (referencia mutable): "voy a modificar". Lo usa `app.update(action)`.
- Regla de oro para empezar: si el compilador se queja de *ownership*, pregúntate si la función realmente necesita ser dueña del dato o solo leerlo (`&`).

### E. `trait` (Interfaces)
Un `trait` define comportamiento compartido. Lo usaremos en `HidTransport` para poder intercambiar el teclado real por un teclado simulado (`MockKeyboard`) al pasar `--mock`.

### F. Slices de bytes (`&[u8]`)
El protocolo HID trabaja con arreglos de bytes (por ejemplo paquetes de 64 bytes `[0u8; 64]`). Rust hace que manipular bytes, bitmasks y conversión a `RGB565` sea muy seguro porque siempre verifica límites de memoria.

---

## 3. Consejos para Disfrutar tu Primer Proyecto en Rust

1. **Lee los mensajes del compilador:** `rustc` y `cargo clippy` suelen decirte exactamente cómo arreglar el error.
2. **Usa `cargo check` seguido:** valida tus cambios en menos de un segundo.
3. **Empieza pequeño:** antes de preocuparte por hilos o asincronía (`tokio`), haremos todo síncrono con `std` y canales simples (`std::sync::mpsc`) solo donde haga falta (como subir GIFs).
4. **Escribe tests unitarios para el protocolo:** probar que `rgb_to_rgb565(255, 0, 0)` devuelve `0xF800` te da confianza total antes de enviar nada al teclado real.
