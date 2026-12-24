//! Pausa por programa, posiciones guardadas (1-3) y salto entre monitores (Tab).
use crate::{config::*, ffi::*};

static mut LIST: [u16; 1024] = [0; 1024]; // ";a.exe;b.exe"
static mut LEN: usize = 0;
static mut SEEN: (H, bool) = (-1, false);

pub unsafe fn load() {
    LEN = GetPrivateProfileStringW(W::new("velin").p(), W::new("paused").p(), W::new("").p(), LIST.as_mut_ptr(), 1023, path().p()) as usize;
}
unsafe fn store() {
    LIST[LEN] = 0;
    SEEN.0 = -1;
    WritePrivateProfileStringW(W::new("velin").p(), W::new("paused").p(), LIST.as_ptr(), path().p());
}
/// ";nombre.exe" en minúsculas del programa dueño de la ventana.
unsafe fn program(h: H) -> W {
    let mut pid = 0;
    GetWindowThreadProcessId(h, &mut pid);
    let mut p = OpenProcess(0x1000, 0, pid);
    if p == 0 { p = OpenProcess(0x400, 0, pid) } // XP
    let mut b = [0u16; 260];
    let n = if p == 0 { 0 } else { GetProcessImageFileNameW(p, b.as_mut_ptr(), 260) as usize };
    if p != 0 { CloseHandle(p); }
    let start = b[..n].iter().rposition(|&c| c == 92).map_or(0, |i| i + 1);
    let mut w = W::new(";");
    for &c in &b[start..n] { w.push(if (65..=90).contains(&c) { c + 32 } else { c }) }
    w
}
/// Posición de la entrada exacta dentro de la lista.
unsafe fn find(w: &W) -> Option<usize> {
    if w.n < 2 { return None }
    (0..LEN).find(|&i| i + w.n <= LEN && LIST[i..i + w.n] == w.b[..w.n] && (i + w.n == LEN || LIST[i + w.n] == 59))
}
pub unsafe fn paused() -> bool {
    let h = GetForegroundWindow();
    if SEEN.0 != h { SEEN = (h, LEN > 0 && find(&program(h)).is_some()) }
    SEEN.1
}
pub unsafe fn count() -> i32 { LIST[..LEN].iter().filter(|&&c| c == 59).count() as i32 }
pub unsafe fn clear() { LEN = 0; store() }
/// Atajo global: pausa o reanuda el programa que está delante.
pub unsafe fn toggle() {
    let name = program(GetForegroundWindow());
    if name.n < 2 { MessageBeep(0x30); return }
    let mut msg = W::new("");
    if let Some(i) = find(&name) {
        LIST.copy_within(i + name.n..LEN, i);
        LEN -= name.n;
        msg.s(tr("Reanudado en ", "Resumed in "));
    } else if LEN + name.n < 1023 {
        LIST[LEN..LEN + name.n].copy_from_slice(&name.b[..name.n]);
        LEN += name.n;
        msg.s(tr("Pausado en ", "Paused in "));
    }
    store();
    for &c in &name.b[1..name.n] { msg.push(c) }
    MessageBoxW(0, msg.p(), W::new("Velin Mouse").p(), 0x40040);
}

struct Screens { n: usize, r: [Rect; 8] }
unsafe extern "system" fn add(_: H, _: H, r: *const Rect, data: isize) -> i32 {
    let s = &mut *(data as *mut Screens);
    if s.n < 8 { s.r[s.n] = core::ptr::read(r); s.n += 1 }
    1
}
unsafe fn next_monitor() {
    let mut s: Screens = core::mem::zeroed();
    EnumDisplayMonitors(0, 0, add, &mut s as *mut _ as isize);
    if s.n < 2 { return }
    let mut p = Point { x: 0, y: 0 };
    GetCursorPos(&mut p);
    let now = s.r[..s.n].iter().position(|r| p.x >= r.l && p.x < r.r && p.y >= r.t && p.y < r.b).unwrap_or(0);
    let r = &s.r[(now + 1) % s.n];
    SetCursorPos((r.l + r.r) / 2, (r.t + r.b) / 2);
}
unsafe fn position(n: i32, save: bool) {
    let (mut kx, mut ky) = (W::new("x"), W::new("y"));
    kx.num(n);
    ky.num(n);
    let (app, f) = (W::new("velin"), path());
    let mut p = Point { x: 0, y: 0 };
    if save {
        GetCursorPos(&mut p);
        for (k, v) in [(&kx, p.x), (&ky, p.y)] {
            let mut w = W::new("");
            w.num(v + 32768); // las coordenadas pueden ser negativas
            WritePrivateProfileStringW(app.p(), k.p(), w.p(), f.p());
        }
        MessageBeep(0x40);
    } else {
        let x = GetPrivateProfileIntW(app.p(), kx.p(), 0, f.p()) as i32;
        let y = GetPrivateProfileIntW(app.p(), ky.p(), 0, f.p()) as i32;
        if x != 0 { SetCursorPos(x - 32768, y - 32768); }
    }
}
/// Teclas fijas del modo mouse. Devuelve true si la consume.
pub unsafe fn key(vk: u32, down: bool, saving: bool) -> bool {
    match vk {
        0x31..=0x33 => { if down { position(vk as i32 - 0x30, saving) } true }
        0x09 if GetSystemMetrics(80) > 1 => { if down { next_monitor() } true }
        _ => false,
    }
}
