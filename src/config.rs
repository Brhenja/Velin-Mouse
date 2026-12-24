//! Valores, persistencia (%APPDATA%\VelinMouse.ini) e inicio automático.
use crate::ffi::*;

pub const SENS: usize = 0;
pub const SPEED: usize = 1;
pub const ACCEL: usize = 2;
pub const WHEEL: usize = 3;
pub const AUTO: usize = 4;
pub const HOT: usize = 5; // 4 atajos: izquierdo, derecho, desactivar, configurar
pub const LEFT: usize = 9;
pub const ACTIONS: usize = 15;
pub const COUNT: usize = LEFT + 2 * ACTIONS;
const CTRL: i32 = 2 << 8;

const DEFAULTS: [i32; COUNT] = [
    3, 24, 4, 1, 0,
    CTRL | 0x31, CTRL | 0x32, CTRL | 0x30, CTRL | 0x33,
    // arriba, izq, abajo, der, clic, clic der, doble, arrastrar, rueda+, rueda-, precisión
    0x57, 0x41, 0x53, 0x44, 0x51, 0x45, 0x52, 0x46, 0x54, 0x47, 0x10, 0x58, 0x5A, 0x43, 0x56,
    0x49, 0x4A, 0x4B, 0x4C, 0x55, 0x4F, 0x59, 0x48, 0x4E, 0x4D, 0x10, 0x38, 0xBC, 0xBE, 0x50,
];
// momentáneo, cuadrícula, pausa en pantalla completa, etiqueta, sonido, tecla momentánea
// idioma, espera (x50 ms), atajo de pausa por programa
const OPTS: [i32; 9] = [1, 1, 0, 1, 1, 0x20, 0, 3, CTRL | 0x34];
const GRIDS: [i32; 18] = [0x51, 0x57, 0x45, 0x41, 0x53, 0x44, 0x5A, 0x58, 0x43, 0x55, 0x49, 0x4F, 0x4A, 0x4B, 0x4C, 0x4D, 0xBC, 0xBE];
pub static mut GRID: [i32; 18] = GRIDS;
fn gkey(i: usize) -> W { let mut k = W::new("g"); k.num(i as i32); k } // el último es el idioma: 1 = inglés
pub unsafe fn tr<'a>(es: &'a str, en: &'a str) -> &'a str { if OPT[6] != 0 { en } else { es } }
pub static mut OPT: [i32; 9] = OPTS;
fn okey(i: usize) -> W { let mut k = W::new("o"); k.num(i as i32); k }
pub static mut ADMIN: bool = false;
pub static mut V: [i32; COUNT] = DEFAULTS;

/// Texto UTF-16 en un búfer fijo, siempre terminado en cero.
pub struct W { pub b: [u16; 300], pub n: usize }
impl W {
    pub fn new(s: &str) -> W { let mut w = W { b: [0; 300], n: 0 }; w.s(s); w }
    pub fn push(&mut self, c: u16) { if self.n < 299 { self.b[self.n] = c; self.n += 1; } }
    pub fn s(&mut self, s: &str) { for c in s.encode_utf16() { self.push(c) } }
    pub fn num(&mut self, v: i32) { if v >= 10 { self.num(v / 10) } self.push(48 + (v % 10) as u16) }
    pub fn p(&self) -> *const u16 { self.b.as_ptr() }
}

pub fn range(i: usize) -> (i32, i32) {
    match i { SENS => (1, 20), SPEED => (1, 80), ACCEL => (0, 20), _ => (1, 10) }
}

#[inline(never)]
pub unsafe fn path() -> W {
    let mut w = W::new("");
    let n = GetEnvironmentVariableW(W::new("APPDATA").p(), w.b.as_mut_ptr(), 260) as usize;
    if n < 260 { w.n = n; }
    w.s("\\VelinMouse.ini");
    w
}
// Las acciones nuevas van al final (k31+) para conservar configuraciones anteriores.
fn key(mut i: usize) -> W {
    if i >= LEFT {
        let (side, a) = ((i - LEFT) / ACTIONS, (i - LEFT) % ACTIONS);
        i = if a < 11 { LEFT + side * 11 + a } else { 31 + side * 4 + a - 11 };
    }
    let mut k = W::new("k");
    k.num(i as i32);
    k
}

/// Devuelve true en la primera ejecución.
#[inline(never)]
pub unsafe fn load() -> bool {
    let f = path();
    for i in 0..COUNT {
        let v = GetPrivateProfileIntW(W::new("velin").p(), key(i).p(), DEFAULTS[i], f.p()) as i32;
        V[i] = if i < AUTO { v.clamp(range(i).0, range(i).1) } else { v & 0xFFF };
    }
    V[AUTO] = (V[AUTO] != 0 || autostart(None)) as i32;
    // Sin elección guardada, se usa el idioma de Windows (0x0A = español).
    let english = (GetUserDefaultUILanguage() & 0x3FF != 0x0A) as i32;
    for i in 0..9 { OPT[i] = GetPrivateProfileIntW(W::new("velin").p(), okey(i).p(), if i == 6 { english } else { OPTS[i] }, f.p()) as i32 & 0xFFF; }
    OPT[7] = OPT[7].clamp(1, 10);
    for i in 0..18 { GRID[i] = GetPrivateProfileIntW(W::new("velin").p(), gkey(i).p(), GRIDS[i], f.p()) as i32 & 0xFF; }
    crate::extra::load();
    // La tecla momentánea no puede ser a la vez la de precisión.
    for a in [LEFT + 10, LEFT + ACTIONS + 10] {
        if OPT[0] != 0 && V[a] == OPT[5] { V[a] = 0x10 }
    }
    ADMIN = GetPrivateProfileIntW(W::new("velin").p(), W::new("admin").p(), 0, f.p()) != 0;
    GetFileAttributesW(f.p()) == u32::MAX
}
#[inline(never)]
pub unsafe fn save() {
    let f = path();
    WritePrivateProfileStringW(W::new("velin").p(), W::new("admin").p(), W::new(if ADMIN { "1" } else { "0" }).p(), f.p());
    for i in 0..18 {
        let mut v = W::new("");
        v.num(GRID[i]);
        WritePrivateProfileStringW(W::new("velin").p(), gkey(i).p(), v.p(), f.p());
    }
    for i in 0..9 {
        let mut v = W::new("");
        v.num(OPT[i]);
        WritePrivateProfileStringW(W::new("velin").p(), okey(i).p(), v.p(), f.p());
    }
    for i in 0..COUNT {
        let mut v = W::new("");
        v.num(V[i]);
        WritePrivateProfileStringW(W::new("velin").p(), key(i).p(), v.p(), f.p());
    }
}
#[inline(never)]
pub unsafe fn reset() {
    let auto = V[AUTO];
    V = DEFAULTS;
    let language = OPT[6];
    OPT = OPTS;
    OPT[6] = language;
    GRID = GRIDS;
    V[AUTO] = auto;
}
/// None consulta; Some(x) activa o desactiva. Usa HKCU: no requiere administrador.
#[inline(never)]
pub unsafe fn autostart(set: Option<bool>) -> bool {
    let mut k: H = 0;
    let sub = W::new("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
    let hkcu = 0x80000001u32 as i32 as H;
    if RegCreateKeyExW(hkcu, sub.p(), 0, 0, 0, 0x2001F, 0, &mut k, 0) != 0 { return false; }
    let name = W::new("VelinMouse");
    match set {
        Some(true) => {
            let mut exe = [0u16; 260];
            let n = GetModuleFileNameW(0, exe.as_mut_ptr(), 260) as usize;
            let mut q = W::new("\"");
            for &c in &exe[..n.min(260)] { q.push(c) }
            q.s("\"");
            RegSetValueExW(k, name.p(), 0, 1, q.p(), (q.n as u32 + 1) * 2);
        }
        Some(false) => { RegDeleteValueW(k, name.p()); }
        None => {}
    }
    let on = RegQueryValueExW(k, name.p(), 0, 0, 0, 0) == 0;
    RegCloseKey(k);
    on
}
