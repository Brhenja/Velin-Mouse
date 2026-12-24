//! Ventana de configuración dibujada con GDI, con la paleta de Velin (medieval).
use crate::{config::*, elevate, ffi::*, hotkeys, mouse};

const ADMIN_ROW: usize = COUNT + 2;
const EXTRA: usize = COUNT + 3;
const HOLD_ROW: usize = EXTRA + 5;
const DELAY_ROW: usize = EXTRA + 7;
const PAUSE_ROW: usize = EXTRA + 8;
const CLEAR_ROW: usize = EXTRA + 9;
const GSIDE: usize = EXTRA + 10;
const GKEY: usize = EXTRA + 11;
static mut SIDE: usize = 0;

pub const DARK: u32 = 0x2A1A0D;
pub const BG: u32 = 0x3B2714;
pub const CTL: u32 = 0x5A3D22;
pub const TEXT: u32 = 0xF0E1C0;
pub const PAPER: u32 = 0xE8D9B5;
pub const ACCENT: u32 = 0xB98A4F;
pub const WIDTH: i32 = 520;
pub const HEIGHT: i32 = 564;
#[inline(never)]
unsafe fn rows() -> usize { match TAB { 0 => 12, 3 => 10, 4 => 10, _ => ACTIONS } }

pub static mut TAB: usize = 0;
static mut ROW: usize = 0;
static mut CAPTURE: usize = usize::MAX;
pub static mut DPI: i32 = 96;

/// Registra las fuentes incrustadas solo para este proceso (Windows 2000 o posterior).
#[inline(never)]
pub unsafe fn load_fonts() {
    for f in [&include_bytes!("../assets/title.ttf")[..], &include_bytes!("../assets/body.ttf")[..]] {
        let mut n = 0;
        AddFontMemResourceEx(f.as_ptr(), f.len() as u32, 0, &mut n);
    }
}
pub unsafe fn s(v: i32) -> i32 { v * DPI / 96 }
#[inline(never)]
unsafe fn redraw() { InvalidateRect(crate::WIN, 0, 0); }

fn item(r: usize) -> usize {
    unsafe {
        match TAB {
            0 => match r { 0..=4 => r, 5 => ADMIN_ROW, 6..=9 => r - 1, _ => COUNT + r - 10 },
            3 => if r == 0 { GSIDE } else { GKEY + SIDE * 9 + r - 1 },
            4 => EXTRA + r,
            t => LEFT + (t - 1) * ACTIONS + r,
        }
    }
}

fn label(i: usize) -> &'static str {
    let en = unsafe { OPT[6] != 0 };
    let head: [&str; LEFT] = if en {
        ["Sensitivity (start)", "Maximum speed", "Acceleration", "Wheel steps", "Start with Windows", "Enable left hand", "Enable right hand", "Mouse on / off", "Open settings"]
    } else {
        ["Sensibilidad (inicial)", "Velocidad máxima", "Aceleración", "Pasos de rueda", "Iniciar con Windows", "Activar mano izquierda", "Activar mano derecha", "Activar / desactivar mouse", "Abrir configuración"]
    };
    let act: [&str; ACTIONS] = if en {
        ["Move up", "Move left", "Move down", "Move right", "Left click", "Right click", "Double click", "Drag / drop", "Wheel up", "Wheel down", "Precision (hold)", "Middle click", "Wheel left", "Wheel right", "Jump"]
    } else {
        ["Mover arriba", "Mover a la izquierda", "Mover abajo", "Mover a la derecha", "Clic izquierdo", "Clic derecho", "Doble clic", "Arrastrar / soltar", "Rueda arriba", "Rueda abajo", "Precisión (mantener)", "Clic central", "Rueda izquierda", "Rueda derecha", "Salto rápido"]
    };
    let extra: [&str; 7] = if en {
        ["Momentary mode", "Jump type", "Pause in full screen", "Label next to cursor", "Switch sound", "Momentary mode key", "Idioma / Language"]
    } else {
        ["Modo momentáneo", "Tipo de salto", "Pausa en pantalla completa", "Etiqueta junto al cursor", "Sonido de switch", "Tecla del modo momentáneo", "Idioma / Language"]
    };
    let (admin, restore, quit) = if en { ("Run as administrator", "Restore defaults", "Quit Velin Mouse") }
        else { ("Iniciar como administrador", "Restaurar valores predeterminados", "Salir de Velin Mouse") };
    if i >= GKEY {
        let cells: [&str; 9] = if en { ["Top left", "Top", "Top right", "Left", "Center", "Right", "Bottom left", "Bottom", "Bottom right"] }
            else { ["Arriba izquierda", "Arriba", "Arriba derecha", "Izquierda", "Centro", "Derecha", "Abajo izquierda", "Abajo", "Abajo derecha"] };
        cells[(i - GKEY) % 9]
    }
    else if i == GSIDE { if en { "Hand" } else { "Mano" } }
    else if i == DELAY_ROW { if en { "Momentary delay" } else { "Espera del modo momentáneo" } }
    else if i == PAUSE_ROW { if en { "Pause current program" } else { "Pausar programa actual" } }
    else if i == CLEAR_ROW { if en { "Paused programs (Enter: clear)" } else { "Programas pausados (Enter: borrar)" } }
    else if i >= EXTRA { extra[i - EXTRA] }
    else if i == ADMIN_ROW { admin }
    else if i == COUNT { restore }
    else if i > COUNT { quit }
    else if i < LEFT { head[i] }
    else { act[(i - LEFT) % ACTIONS] }
}

#[inline(never)]
unsafe fn key_name(w: &mut W, v: i32) {
    for (bit, m) in [(2, "Ctrl+"), (1, "Alt+"), (4, tr("Mayús+", "Shift+")), (8, "Win+")] {
        if v >> 8 & bit != 0 { w.s(m) }
    }
    let vk = (v & 0xFF) as u32;
    let ext = ((0x21..=0x2E).contains(&vk) || vk == 0x6F) as u32;
    let mut b = [0u16; 32];
    let n = GetKeyNameTextW((MapVirtualKeyW(vk, 0) << 16 | ext << 24) as i32, b.as_mut_ptr(), 32);
    for &c in &b[..n as usize] { w.push(c) }
}

#[inline(never)]
unsafe fn value(i: usize) -> W {
    let mut w = W::new("");
    let yes = |on: bool| if on { tr("Sí", "Yes") } else { "No" };
    if i == CAPTURE { w.s(tr("Pulse una tecla…", "Press a key…")) }
    else if i < AUTO { w.s("‹  "); w.num(V[i]); w.s("  ›") }
    else if i == AUTO { w.s(yes(V[i] != 0)) }
    else if i == ADMIN_ROW { w.s(yes(ADMIN)) }
    else if i < COUNT { key_name(&mut w, V[i]) }
    else if i >= GKEY { key_name(&mut w, GRID[i - GKEY]) }
    else if i == GSIDE { w.s(if SIDE == 0 { tr("Izquierda", "Left") } else { tr("Derecha", "Right") }) }
    else if i == CLEAR_ROW { w.num(crate::extra::count()) }
    else if i == DELAY_ROW { w.s("‹  "); w.num(OPT[7] * 50); w.s(" ms  ›") }
    else if i == HOLD_ROW || i == PAUSE_ROW { key_name(&mut w, OPT[i - EXTRA]) }
    else if i == EXTRA + 1 { w.s(if OPT[1] != 0 { "3 × 3" } else { tr("Mitades", "Halves") }) }
    else if i == EXTRA + 6 { w.s(tr("Español", "English")) }
    else { w.s(yes(OPT[i - EXTRA] != 0)) }
    w
}

fn rgb(c: u32) -> u32 { c.swap_bytes() >> 8 }
#[inline(never)]
pub unsafe fn fill(dc: H, x: i32, y: i32, w: i32, h: i32, c: u32) {
    let b = CreateSolidBrush(rgb(c));
    FillRect(dc, &Rect { l: s(x), t: s(y), r: s(x + w), b: s(y + h) }, b);
    DeleteObject(b);
}
#[inline(never)]
pub unsafe fn text(dc: H, t: &W, x: i32, y: i32, w: i32, h: i32, c: u32, align: u32) {
    SetTextColor(dc, rgb(c));
    let mut r = Rect { l: s(x), t: s(y), r: s(x + w), b: s(y + h) };
    DrawTextW(dc, t.p(), t.n as i32, &mut r, align | 0x824); // una línea, centrado vertical
}
#[inline(never)]
pub unsafe fn font(face: &str, size: i32, weight: i32) -> H {
    CreateFontW(-s(size), 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 4, 0, W::new(face).p())
}

#[inline(never)]
pub unsafe fn paint(h: H) {
    let mut ps: Paint = core::mem::zeroed();
    let screen = BeginPaint(h, &mut ps);
    let dc = CreateCompatibleDC(screen);
    let bmp = CreateCompatibleBitmap(screen, s(WIDTH), s(HEIGHT));
    let old_bmp = SelectObject(dc, bmp);
    SetBkMode(dc, 1);
    let (title, body) = (font("Cinzel", 30, 700), font("Velin Sharp", 16, 400));

    fill(dc, 0, 0, WIDTH, HEIGHT, BG);
    fill(dc, 0, 0, WIDTH, 68, DARK);
    fill(dc, 0, 68, WIDTH, 3, ACCENT);
    let old_font = SelectObject(dc, title);
    // Tamaño exacto del recurso (48 px) para que el pixel art no se deforme.
    let icon = LoadImageW(GetModuleHandleW(core::ptr::null()), 1, 1, s(64), s(64), 0x8000);
    DrawIconEx(dc, s(8), s(2), icon, s(64), s(64), 0, 0, 3);
    text(dc, &W::new("Velin Mouse"), 82, 8, 300, 52, TEXT, 0);
    SelectObject(dc, body);
    let state = [tr("Desactivado", "Off"), tr("Mano izquierda", "Left hand"), tr("Mano derecha", "Right hand")][mouse::MODE];
    text(dc, &W::new(state), 270, 8, 196, 52, ACCENT, 2);

    // Borde y botón de cerrar propios (la ventana no tiene marco de Windows).
    for (x, y, w, h) in [(0, 0, WIDTH, 1), (0, HEIGHT - 1, WIDTH, 1), (0, 0, 1, HEIGHT), (WIDTH - 1, 0, 1, HEIGHT)] {
        fill(dc, x, y, w, h, ACCENT);
    }
    fill(dc, 480, 19, 28, 28, CTL);
    text(dc, &W::new("×"), 480, 19, 28, 28, TEXT, 1);
    for (t, name) in ["General", tr("Izquierda", "Left"), tr("Derecha", "Right"), tr("Cuadrícula", "Grid"), "Extras"].iter().enumerate() {
        let x = 16 + t as i32 * 99;
        let on = t == TAB;
        fill(dc, x, 80, 93, 30, if on { ACCENT } else { CTL });
        text(dc, &W::new(name), x, 80, 93, 30, if on { DARK } else { TEXT }, 1);
    }
    for r in 0..rows() {
        let (i, y, on) = (item(r), 118 + r as i32 * 26, r == ROW);
        if on {
            fill(dc, 16, y, 488, 25, CTL);
            fill(dc, 16, y, 4, 25, ACCENT);
        }
        text(dc, &W::new(label(i)), 30, y, 300, 25, TEXT, 0);
        if i < COUNT || i >= ADMIN_ROW {
            let box_color = if i == CAPTURE { ACCENT } else { PAPER };
            fill(dc, 346, y + 3, 150, 22, box_color);
            text(dc, &value(i), 346, y + 3, 150, 22, DARK, 1);
        }
    }
    fill(dc, 0, 514, WIDTH, 49, DARK);
    let i = item(ROW);
    let hint = if CAPTURE != usize::MAX { tr("Pulse la tecla nueva  ·  Esc cancela", "Press the new key  ·  Esc cancels") }
        else if i < AUTO { tr("Flechas izquierda y derecha: ajustar", "Left and right arrows: adjust") }
        else if i < COUNT && i != AUTO { tr("Enter  cambiar la tecla", "Enter  change key") }
        else { tr("Enter  confirmar", "Enter  confirm") };
    text(dc, &W::new(hint), 16, 516, 488, 22, TEXT, 1);
    text(dc, &W::new(tr("Arriba y abajo: elegir  ·  Tab: pestaña  ·  Esc: ocultar", "Up and down: select  ·  Tab: next tab  ·  Esc: hide")), 16, 538, 488, 22, ACCENT, 1);

    BitBlt(screen, 0, 0, s(WIDTH), s(HEIGHT), dc, 0, 0, 0x00CC0020);
    SelectObject(dc, old_font);
    SelectObject(dc, old_bmp);
    DeleteObject(title);
    DeleteObject(body);
    DeleteObject(bmp);
    DeleteDC(dc);
    EndPaint(h, &ps);
}

/// Etiqueta junto al cursor: "I" (izquierda) o "D" (derecha).
#[inline(never)]
pub unsafe fn paint_tip(h: H) {
    let mut ps: Paint = core::mem::zeroed();
    let dc = BeginPaint(h, &mut ps);
    SetBkMode(dc, 1);
    fill(dc, 0, 0, 22, 20, ACCENT);
    fill(dc, 1, 1, 20, 18, DARK);
    let f = font("Velin Sharp", 15, 400);
    let old = SelectObject(dc, f);
    text(dc, &W::new(if mouse::MODE == 2 { "D" } else { "I" }), 0, 0, 22, 20, TEXT, 1);
    SelectObject(dc, old);
    DeleteObject(f);
    EndPaint(h, &ps);
}

/// Cancela una reasignación a medias y recupera los atajos.
#[inline(never)]
pub unsafe fn cancel() {
    if CAPTURE != usize::MAX { CAPTURE = usize::MAX; hotkeys(true); redraw() }
}
#[inline(never)]
pub unsafe fn open(tab: usize) { TAB = tab; ROW = 0; redraw() }

#[inline(never)]
pub unsafe fn click(x: i32, y: i32) {
    let (x, y) = (x * 96 / DPI, y * 96 / DPI);
    if y < 68 && x >= 476 { cancel(); ShowWindow(crate::WIN, 0); return }
    if CAPTURE != usize::MAX { return }
    if (80..110).contains(&y) { open(((x - 16) / 99).clamp(0, 4) as usize) }
    else if (118..118 + rows() as i32 * 26).contains(&y) {
        ROW = ((y - 118) / 26) as usize;
        let i = item(ROW);
        if i >= AUTO { key(0x0D); } else if x >= 346 { key(if x < 421 { 0x25 } else { 0x27 }); }
        redraw()
    }
}

/// Devuelve true si la tecla queda consumida.
#[inline(never)]
pub unsafe fn key(vk: i32) -> bool {
    let i = item(ROW);
    if CAPTURE != usize::MAX {
        if vk != 0x1B && !capture(i, vk) { return true }
        cancel();
        return true;
    }
    match vk {
        0x1B => { ShowWindow(crate::WIN, 0); }
        0x26 => ROW = (ROW + rows() - 1) % rows(),
        0x28 => ROW = (ROW + 1) % rows(),
        0x09 => open((TAB + if GetKeyState(0x10) < 0 { 4 } else { 1 }) % 5),
        0x25 | 0x27 if i < AUTO => {
            let (lo, hi) = range(i);
            V[i] = (V[i] + vk - 0x26).clamp(lo, hi);
            save();
        }
        0x25 | 0x27 if i == DELAY_ROW => { OPT[7] = (OPT[7] + vk - 0x26).clamp(1, 10); save() }
        0x25 | 0x27 if i == GSIDE => SIDE ^= 1,
        0x0D | 0x20 => activate(i),
        _ => return false,
    }
    redraw();
    true
}
#[inline(never)]
unsafe fn activate(i: usize) {
    if i == AUTO { V[AUTO] ^= 1; elevate::change() }
    else if i == ADMIN_ROW { ADMIN = !ADMIN; elevate::change() }
    else if (i >= HOT && i < COUNT) || i == HOLD_ROW || i == PAUSE_ROW || i >= GKEY { CAPTURE = i; hotkeys(false) }
    else if i == COUNT { reset(); save(); hotkeys(true) }
    else if i == COUNT + 1 { PostQuitMessage(0) }
    else if i == GSIDE { SIDE ^= 1 }
    else if i == CLEAR_ROW { crate::extra::clear() }
    else if i == DELAY_ROW { OPT[7] = OPT[7] % 10 + 1; save() }
    else if i >= EXTRA { OPT[i - EXTRA] ^= 1; save(); crate::tray(1) }
}
/// Guarda la tecla pulsada. Devuelve false si hay que seguir esperando.
#[inline(never)]
unsafe fn capture(i: usize, vk: i32) -> bool {
    let hot = i < LEFT || i == PAUSE_ROW;
    if matches!(vk, 0x11 | 0x12 | 0x5B | 0x5C) || (hot && vk == 0x10) { return false }
    let mut v = vk;
    if hot {
        for (k, bit) in [(0x11, 2), (0x12, 1), (0x10, 4), (0x5B, 8), (0x5C, 8)] {
            if GetKeyState(k) < 0 { v |= bit << 8 }
        }
        // Sin modificador, un atajo secuestraría la tecla en todo el sistema.
        let used = (i != PAUSE_ROW && OPT[8] == v) || (HOT..HOT + 4).any(|j| j != i && V[j] == v);
        if v < 0x100 || used { MessageBeep(0x30); return false }
    }
    if i == HOLD_ROW || i == PAUSE_ROW { OPT[i - EXTRA] = v }
    else if i >= GKEY {
        let n = i - GKEY;
        if (n / 9 * 9..n / 9 * 9 + 9).any(|j| j != n && GRID[j] == v) { MessageBeep(0x30); return false }
        GRID[n] = v;
    } else {
        let (a, len) = if hot { (HOT, 4) } else { (i - (i - LEFT) % ACTIONS, ACTIONS) };
        if !hot && (a..a + len).any(|j| j != i && V[j] == v) { MessageBeep(0x30); return false }
        V[i] = v;
    }
    save();
    true
}
