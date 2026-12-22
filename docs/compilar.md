# Compilar y compatibilidad

Objetivo de 32 bits (funciona también en Windows de 64 bits).

En Ubuntu 24.04 (Rust 1.97 de apt, compilando `core` desde fuente):

    sudo apt install cargo-1.97 rustc-1.97 rust-1.97-src gcc-mingw-w64-i686
    export PATH=/usr/lib/rust-1.97/bin:$PATH RUSTC_BOOTSTRAP=1
    export __CARGO_TESTS_ONLY_SRC_ROOT=/usr/src/rustc-1.97.1/library
    for f in rsbegin rsend; do rustc --target i686-pc-windows-gnu --emit=obj -Cpanic=abort -o $f.o $__CARGO_TESTS_ONLY_SRC_ROOT/rtstartup/$f.rs; done
    cargo build --release --target i686-pc-windows-gnu -Zbuild-std=core,panic_abort

Son opciones internas de Cargo y pueden cambiar entre versiones.

Resultado: `target/i686-pc-windows-gnu/release/velin-mouse.exe`.

## Compatibilidad (XP a 11)
- `no_std` y FFI propia: la biblioteca estándar de Rust actual exige Windows 10, así que no se usa.
- `SetProcessDPIAware` se busca en ejecución porque XP no la tiene.
- Subsistema PE 5.01 para que XP acepte el ejecutable.
- El runtime de MinGW debe enlazar con `msvcrt.dll` (no UCRT).

## Estructura
`main.rs` (ventana, bandeja, atajos), `ui.rs` (interfaz), `mouse.rs` (hook y ratón), `config.rs` (ajustes), `ffi.rs` (Win32).

## Pruebas manuales por versión
Ambos modos, clics, arrastre, rueda, reasignar teclas, reiniciar la app y arranque con Windows.
