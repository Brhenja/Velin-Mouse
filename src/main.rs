//! Velin Mouse: ventana oculta, bandeja, atajos y configuración por teclado.
#![no_std]
#![no_main]
#![windows_subsystem = "windows"]
#![allow(static_mut_refs, unknown_lints)]
mod config;
mod ffi;
mod mouse;
use config::*;
use ffi::*;

static mut WIN: H = 0;
static mut LIST: H = 0;
static mut CAPTURE: usize = usize::MAX;
static mut TASKBAR: u32 = 0;
const ROWS: usize = COUNT + 2; // + restaurar y salir
const SHOW: u32 = 0x8001;
const TRAY: u32 = 0x8002;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! { unsafe { ExitProcess(1) } }

unsafe fn key_name(w: &mut W, v: i32) {
    for (bit, s) in [(2, "Ctrl+"), (1, "Alt+"), (4, "Mayús+"), (8, "Win+")] {
        if v >> 8 & bit != 0 { w.s(s) }
    }
    let vk = (v & 0xFF) as u32;
    let ext = ((0x21..=0x2E).contains(&vk) || vk == 0x6F) as u32;
    let mut b = [0u16; 32];
    let n = GetKeyNameTextW((MapVirtualKeyW(vk, 0) << 16 | ext << 24) as i32, b.as_mut_ptr(), 32);
    for &c in &b[..n as usize] { w.push(c) }
}

unsafe fn row(i: usize) -> W {
    const HEAD: [&str; 9] = ["Sensibilidad (inicial)", "Velocidad máxima", "Aceleración", "Pasos de rueda",
        "Iniciar con Windows", "Atajo modo izquierdo", "Atajo modo derecho", "Atajo desactivar", "Atajo configuración"];
    const ACT: [&str; ACTIONS] = ["Arriba", "Izquierda", "Abajo", "Derecha", "Clic izquierdo", "Clic derecho",
        "Doble clic", "Arrastrar", "Rueda arriba", "Rueda abajo", "Precisión"];
    if i == COUNT { return W::new("Restaurar valores predeterminados") }
    if i > COUNT { return W::new("Salir de Velin Mouse") }
    let mut w = W::new("");
    if i < LEFT { w.s(HEAD[i]) } else {
        w.s(if i < LEFT + ACTIONS { "[Izq] " } else { "[Der] " });
        w.s(ACT[(i - LEFT) % ACTIONS]);
    }
    w.s(": ");
    if i == CAPTURE { w.s("pulse una tecla (Esc cancela)") }
    else if i < AUTO { w.num(V[i]) }
    else if i == AUTO { w.s(if V[i] != 0 { "Sí" } else { "No" }) }
    else { key_name(&mut w, V[i]) }
    w
}

unsafe fn refresh(sel: usize) {
    SendMessageW(LIST, 0x184, 0, 0);
    for i in 0..ROWS { SendMessageW(LIST, 0x180, 0, row(i).p() as isize); }
    SendMessageW(LIST, 0x186, sel, 0);
}

unsafe fn hotkeys(on: bool) {
    let mut failed = false;
    for i in 0..4 {
        UnregisterHotKey(WIN, i);
        let v = V[HOT + i as usize];
        if on && RegisterHotKey(WIN, i, (v >> 8) as u32, (v & 0xFF) as u32) == 0 { failed = true }
    }
    if failed {
        MessageBoxW(WIN, W::new("Algún atajo global está en uso por otro programa. Cámbielo en la configuración.").p(), W::new("Velin Mouse").p(), 0x30);
    }
}

unsafe fn tray(op: u32) {
    let mut t = Tray { size: core::mem::size_of::<Tray>() as u32, hwnd: WIN, id: 1, flags: 7, msg: TRAY, icon: LoadIconW(0, 32512), tip: [0; 64] };
    let tip = W::new(["Velin Mouse: desactivado", "Velin Mouse: modo izquierdo", "Velin Mouse: modo derecho"][mouse::MODE]);
    t.tip[..tip.n].copy_from_slice(&tip.b[..tip.n]);
    Shell_NotifyIconW(op, &t);
}

unsafe fn mode(m: usize) {
    mouse::set_mode(m);
    KillTimer(WIN, 1);
    if m != 0 { SetTimer(WIN, 1, 15, 0); }
    tray(1);
}

unsafe fn show() {
    mode(0);
    refresh(0);
    ShowWindow(WIN, 5);
    SetForegroundWindow(WIN);
    SetFocus(LIST);
}

/// Teclas de la lista. Devuelve true si la tecla queda consumida.
unsafe fn ui_key(vk: i32) -> bool {
    let sel = SendMessageW(LIST, 0x188, 0, 0) as usize;
    if CAPTURE != usize::MAX {
        let i = CAPTURE;
        if vk != 0x1B {
            let hot = i < LEFT;
            // Los modificadores solos no valen (Mayús sí, para acciones).
            if matches!(vk, 0x11 | 0x12 | 0x5B | 0x5C) || (hot && vk == 0x10) { return true }
            let mut v = vk;
            if hot {
                for (k, bit) in [(0x11, 2), (0x12, 1), (0x10, 4), (0x5B, 8), (0x5C, 8)] {
                    if GetKeyState(k) < 0 { v |= bit << 8 }
                }
            }
            let (a, n) = if hot { (HOT, 4) } else { (i - (i - LEFT) % ACTIONS, ACTIONS) };
            // Un atajo sin modificador secuestraría la tecla en todo el sistema.
            if (hot && v < 0x100) || (a..a + n).any(|j| j != i && V[j] == v) { MessageBeep(0x30); return true }
            V[i] = v;
            save();
        }
        CAPTURE = usize::MAX;
        hotkeys(true);
    } else {
        match vk {
            0x1B => { ShowWindow(WIN, 0); return true }
            0x25 | 0x27 if sel < AUTO => {
                let (lo, hi) = range(sel);
                V[sel] = (V[sel] + vk - 0x26).clamp(lo, hi);
                save();
            }
            0x0D | 0x20 => match sel {
                AUTO => V[AUTO] = autostart(Some(V[AUTO] == 0)) as i32,
                s if s >= HOT && s < COUNT => { CAPTURE = s; hotkeys(false) }
                COUNT => { reset(); save(); hotkeys(true) }
                s if s > COUNT => { PostQuitMessage(0); return true }
                _ => return true,
            },
            _ => return false,
        }
    }
    refresh(sel);
    true
}

unsafe extern "system" fn wndproc(h: H, m: u32, w: usize, l: isize) -> isize {
    match m {
        0x312 => if w == 3 { show() } else { mode([1, 2, 0][w]) }, // WM_HOTKEY
        0x113 => mouse::tick(),
        0x10 => { ShowWindow(h, 0); } // cerrar = seguir en segundo plano
        0x07 => { SetFocus(LIST); }
        0x16 if w != 0 => mouse::set_mode(0),
        SHOW => show(),
        TRAY => if l == 0x202 || l == 0x205 { show() },
        _ if m == TASKBAR => tray(0), // el Explorador se reinició
        _ => return DefWindowProcW(h, m, w, l),
    }
    0
}

#[no_mangle]
pub unsafe extern "system" fn WinMain(_: H, _: H, _: *const u8, _: i32) -> i32 {
    let class = W::new("VelinMouseWnd");
    CreateMutexW(0, 0, W::new("VelinMouseMutex").p());
    if GetLastError() == 183 {
        PostMessageW(FindWindowW(class.p(), core::ptr::null()), SHOW, 0, 0);
        return 0;
    }
    // Vista+: evita el escalado DPI. No existe en XP, por eso se carga en ejecución.
    let aware = GetProcAddress(GetModuleHandleW(W::new("user32.dll").p()), b"SetProcessDPIAware\0".as_ptr());
    if aware != 0 { core::mem::transmute::<usize, unsafe extern "system" fn() -> i32>(aware)(); }

    let inst = GetModuleHandleW(core::ptr::null());
    RegisterClassW(&WndClass { style: 0, proc_: wndproc, cls: 0, wnd: 0, inst, icon: LoadIconW(0, 32512), cursor: 0, bg: 16, menu: core::ptr::null(), name: class.p() });
    let title = W::new("Velin Mouse — Enter: cambiar · ←/→: ajustar · Esc: ocultar");
    WIN = CreateWindowExW(0, class.p(), title.p(), 0x00C80000, 100, 80, 500, 520, 0, 0, inst, 0);
    LIST = CreateWindowExW(0x200, W::new("LISTBOX").p(), core::ptr::null(), 0x50200101, 0, 0, 484, 482, WIN, 0, inst, 0);
    SendMessageW(LIST, 0x30, GetStockObject(17) as usize, 1);

    let first = load();
    TASKBAR = RegisterWindowMessageW(W::new("TaskbarCreated").p());
    if SetWindowsHookExW(13, mouse::hook, inst, 0) == 0 { return 1 }
    tray(0);
    hotkeys(true);
    if first { save(); show() }

    let mut msg: Msg = core::mem::zeroed();
    while GetMessageW(&mut msg, 0, 0, 0) > 0 {
        if msg.hwnd == LIST && (msg.message == 0x100 || msg.message == 0x104) && ui_key(msg.w as i32) { continue }
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
    mouse::set_mode(0);
    tray(2);
    0
}
