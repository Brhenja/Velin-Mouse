use std::{env, process::Command};
fn main() {
    let obj = format!("{}/res.o", env::var("OUT_DIR").unwrap());
    let ok = Command::new("i686-w64-mingw32-windres").args(["--include-dir", "assets", "assets/app.rc", &obj]).status().unwrap().success();
    assert!(ok, "windres falló");
    println!("cargo:rustc-link-arg={obj}");
    println!("cargo:rerun-if-changed=assets");
}
