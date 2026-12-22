#!/bin/sh
# Requiere: cargo-1.97 rustc-1.97 rust-1.97-src gcc-mingw-w64-i686
set -e
export PATH=/usr/lib/rust-1.97/bin:$PATH RUSTC_BOOTSTRAP=1
export __CARGO_TESTS_ONLY_SRC_ROOT="$(ls -d /usr/src/rustc-1.97*)/library"
for f in rsbegin rsend; do rustc --target i686-pc-windows-gnu --emit=obj -Cpanic=abort -o $f.o $__CARGO_TESTS_ONLY_SRC_ROOT/rtstartup/$f.rs; done
cargo build --release --target i686-pc-windows-gnu -Zbuild-std=core,panic_abort
rm rsbegin.o rsend.o
