//! Hook de teclado y emulación del ratón.
use crate::{config::*, ffi::*};

pub const ACT: u32 = 0x8003;
pub const HOLD: u32 = 0x8004;
const OURS: usize = 0x564D; // marca de las teclas que reenviamos
pub static mut LAST: usize = 1;
static mut PENDING: u8 = 0; // 0 libre, 1 tecla pulsada, 2 modo momentáneo
static mut SINCE: u32 = 0;
static mut CELL: u32 = 0;
static mut VKS: [u32; 16] = [0; 16]; // tecla física de cada acción pulsada
static mut ALIVE: u32 = 0; // última señal de una tecla pulsada
static mut OWNER: H = 0; // ventana activa al pulsar
pub static mut MODE: usize = 0; // 0 apagado, 1 izquierda, 2 derecha
static mut JUMP: bool = false;
static mut AREA: Rect = Rect { l: 0, t: 0, r: 0, b: 0 };
const MOVING: u32 = 0x330F; // direcciones y rueda
static mut HELD: u32 = 0;
static mut DRAG: bool = false;
static mut TICKS: i32 = 0;
static mut WTICKS: i32 = 0;

unsafe fn button(flag: u32) { mouse_event(flag, 0, 0, 0, 0) }

/// Cambia de modo y suelta cualquier botón que haya quedado pulsado.
pub unsafe fn set_mode(m: usize) {
    if DRAG || HELD & (1 << 4) != 0 { button(4) }
    if HELD & (1 << 5) != 0 { button(0x10) }
    if HELD & (1 << 11) != 0 { button(0x40) }
    JUMP = false;
    PENDING = 0;
    DRAG = false;
    HELD = 0;
    MODE = m;
}

pub unsafe extern "system" fn hook(code: i32, w: usize, l: isize) -> isize {
    if code == 0 && release(w, &*(l as *const Key)) { return 1 }
    if code == 0 && (w == 0x100 || w == 0x104) && ((OPT[2] != 0 && fullscreen()) || crate::extra::paused()) { return CallNextHookEx(0, code, w, l) }
    if code == 0 && pre(w, &*(l as *const Key)) { return 1 }
    if code == 0 && MODE != 0 {
        let mut vk = *(l as *const u32) as i32;
        if (0xA0..=0xA5).contains(&vk) { vk = 0x10 + (vk - 0xA0) / 2; }
        let base = LEFT + (MODE - 1) * ACTIONS;
        if let Some(a) = (0..ACTIONS).find(|&a| V[base + a] == vk) {
            let bit = 1u32 << a;
            let down = w == 0x100 || w == 0x104;
            // Con Ctrl, Alt o Win se respetan los atajos normales.
            let modified = [0x11, 0x12, 0x5B, 0x5C].iter().any(|&k| GetAsyncKeyState(k) < 0);
            if down && !modified {
                HELD |= bit;
                // La dirección contraria cancela una que hubiera quedado pegada.
                if a < 4 { HELD &= !(1 << ((a + 2) % 4)) }
                VKS[a] = vk as u32;
                ALIVE = GetTickCount();
                OWNER = GetForegroundWindow();
                PostMessageW(crate::WIN, ACT, a, 1);
                return 1;
            }
        }
    }
    CallNextHookEx(0, code, w, l)
}

unsafe fn center() {
    SetCursorPos((AREA.l + AREA.r) / 2, (AREA.t + AREA.b) / 2);
    button(1);
}

/// Temporizador: movimiento con aceleración y rueda.
pub unsafe fn tick() {
    // Freno de seguridad: Windows no entrega la tecla soltada si la ventana activa pasó a ser
    // una de administrador. Una tecla mantenida se autorrepite; sin señales, se detiene.
    if GetForegroundWindow() != OWNER || GetTickCount().wrapping_sub(ALIVE) > 1200 { HELD &= !MOVING }
    if HELD & MOVING == 0 {
        KillTimer(crate::WIN, 1);
        TICKS = 0;
        WTICKS = 0;
        return;
    }
    let on = |a: u32| (HELD >> a & 1) as i32;
    let (dx, dy) = if JUMP { (0, 0) } else { (on(3) - on(1), on(2) - on(0)) };
    if dx != 0 || dy != 0 {
        let v = if on(10) != 0 { 1 } else { (V[SENS] + V[ACCEL] * TICKS / 8).min(V[SPEED]) };
        TICKS = (TICKS + 1).min(10_000);
        let mut p = Point { x: 0, y: 0 };
        GetCursorPos(&mut p);
        SetCursorPos(p.x + dx * v, p.y + dy * v);
        button(1); // movimiento nulo: avisa a las apps durante el arrastre
    } else {
        TICKS = 0;
    }
    let wheel = on(8) - on(9);
    let side = on(13) - on(12);
    if wheel != 0 || side != 0 {
        if WTICKS % 6 == 0 {
            if wheel != 0 { mouse_event(0x800, 0, 0, (wheel * 120 * V[WHEEL]) as u32, 0) }
            if side != 0 { mouse_event(0x1000, 0, 0, (side * 120 * V[WHEEL]) as u32, 0) } // Vista+
        }
        WTICKS = (WTICKS + 1) % 6;
    } else {
        WTICKS = 0;
    }
}

/// Ejecuta la acción de una tecla pulsada o soltada.
pub unsafe fn act(a: usize, down: bool) {
    if MODE == 0 { return }
    if a >= 100 { grid((a - 100) as i32); return }
    if !down {
        if a == 4 { button(4) }
        if a == 5 { button(0x10) }
        if a == 11 { button(0x40) }
        return;
    }
    if matches!(a, 4..=7 | 11) { JUMP = false }
    if (1 << a) & MOVING != 0 && !(JUMP && a < 4) { SetTimer(crate::WIN, 1, 15, 0); }
        match a {
        4 => { DRAG = false; button(2) }
        5 => button(8),
        6 => for f in [2, 4, 2, 4] { button(f) },
        7 => { DRAG = !DRAG; button(if DRAG { 2 } else { 4 }) }
        11 => button(0x20),
        14 => {
            JUMP = !JUMP;
            let (x, y) = (GetSystemMetrics(76), GetSystemMetrics(77));
            AREA = Rect { l: x, t: y, r: x + GetSystemMetrics(78), b: y + GetSystemMetrics(79) };
            if JUMP { center() }
        }
        0..=3 if JUMP => {
            let (mx, my) = ((AREA.l + AREA.r) / 2, (AREA.t + AREA.b) / 2);
            match a { 0 => AREA.b = my, 1 => AREA.r = mx, 2 => AREA.t = my, _ => AREA.l = mx }
            center()
        }
        _ => {}
    }
    // Si la zona del salto ya es mínima, vuelve al movimiento normal.
    if AREA.r - AREA.l < 16 || AREA.b - AREA.t < 16 { JUMP = false }
}

unsafe fn modified() -> bool { [0x11, 0x12, 0x5B, 0x5C].iter().any(|&k| GetAsyncKeyState(k) < 0) }
unsafe fn send(vk: u32, scan: u32, up: bool) { keybd_event(vk as u8, scan as u8, if up { 2 } else { 0 }, OURS) }

/// Soltar y autorrepetir teclas ya pulsadas, antes que cualquier otra regla
/// (cuadrícula, pausa o pantalla completa), para que ninguna quede "pegada".
unsafe fn release(w: usize, k: &Key) -> bool {
    if k.extra == OURS { return false }
    let vk = if (0xA0..=0xA5).contains(&k.vk) { 0x10 + (k.vk - 0xA0) / 2 } else { k.vk };
    for a in 0..ACTIONS {
        if HELD & (1 << a) != 0 && VKS[a] == vk {
            if w == 0x100 || w == 0x104 {
                ALIVE = GetTickCount();
            } else {
                HELD &= !(1 << a);
                PostMessageW(crate::WIN, ACT, a, 0);
            }
            return true;
        }
    }
    false
}

/// Modo momentáneo y cuadrícula. Devuelve true si la tecla queda consumida.
unsafe fn pre(w: usize, k: &Key) -> bool {
    if k.extra == OURS { return false }
    let down = w == 0x100 || w == 0x104;
    let hold = OPT[5] as u32;
    let vk = if (0xA0..=0xA5).contains(&k.vk) { 0x10 + (k.vk - 0xA0) / 2 } else { k.vk };
    if OPT[0] != 0 && vk == hold {
        if down && PENDING != 0 { return true }
        if down && MODE == 0 && !modified() { PENDING = 1; SINCE = k.time; return true }
        if !down && PENDING == 1 {
            // Toque corto: se escribe la tecla normal.
            PENDING = 0;
            send(hold, 0x39, false);
            send(hold, 0x39, true);
            return true;
        }
        if !down && PENDING == 2 {
            set_mode(0);
            PostMessageW(crate::WIN, HOLD, 0, 0);
            return true;
        }
    } else if down && PENDING == 1 {
        let base = LEFT + (LAST - 1) * ACTIONS;
        if k.time.wrapping_sub(SINCE) > OPT[7] as u32 * 50 && V[base..base + ACTIONS].contains(&(vk as i32)) {
            PENDING = 2;
            MODE = LAST;
            PostMessageW(crate::WIN, HOLD, 0, 0);
        } else {
            // Era escritura rápida: primero el espacio y después esta tecla.
            PENDING = 0;
            send(hold, 0x39, false);
            send(hold, 0x39, true);
            send(k.vk, k.scan, false);
            return true;
        }
    }
    if MODE != 0 && JUMP && OPT[1] != 0 && !modified() {
        if let Some(c) = GRID[(MODE - 1) * 9..MODE * 9].iter().position(|&g| g == vk as i32) {
            if !down { CELL = 0 } else if CELL != vk {
                CELL = vk;
                PostMessageW(crate::WIN, ACT, 100 + c, 1);
            }
            return true;
        }
    }
    if MODE != 0 && !modified() {
        let base = LEFT + (MODE - 1) * ACTIONS;
        if !V[base..base + ACTIONS].contains(&(vk as i32)) {
            return crate::extra::key(vk, down, HELD & (1 << 10) != 0); // 10 = precisión
        }
    }
    false
}
unsafe fn grid(c: i32) {
    let (w, h) = ((AREA.r - AREA.l) / 3, (AREA.b - AREA.t) / 3);
    AREA.l += w * (c % 3);
    AREA.t += h * (c / 3);
    AREA.r = AREA.l + w;
    AREA.b = AREA.t + h;
    center();
    if w < 16 || h < 16 { JUMP = false }
}
/// ¿La ventana activa cubre toda la pantalla (juego, video)? El escritorio no cuenta.
unsafe fn fullscreen() -> bool {
    let h = GetForegroundWindow();
    let mut class = [0u16; 8];
    GetClassNameW(h, class.as_mut_ptr(), 8);
    let desktop = h == GetShellWindow() || (class[0] == 'W' as u16 && class[1] == 'o' as u16);
    let mut r: Rect = core::mem::zeroed();
    GetWindowRect(h, &mut r);
    !desktop && h != 0 && r.l <= 0 && r.t <= 0 && r.r >= GetSystemMetrics(0) && r.b >= GetSystemMetrics(1)
}
