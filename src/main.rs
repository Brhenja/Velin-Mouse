//! Velin Mouse: ventana oculta, bandeja, atajos y configuración por teclado.
#![no_std]
#![no_main]
#![windows_subsystem = "windows"]
#![allow(static_mut_refs, unknown_lints)]
mod config;
mod elevate;
mod extra;
mod ffi;
mod mouse;
mod setup;
mod ui;
use config::*;
use ffi::*;

static mut WIN: H = 0;
static mut HOOK: H = 0;
static mut TIP: H = 0; // indicador junto al cursor
static mut SEEN: Point = Point { x: -1, y: -1 };
static mut TASKBAR: u32 = 0;
const SHOW: u32 = 0x8001;
const TRAY: u32 = 0x8002;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! { unsafe { ExitProcess(1) } }

#[inline(never)]
unsafe fn hotkeys(on: bool) {
    let mut failed = false;
    for i in 0..5 {
        UnregisterHotKey(WIN, i);
        let v = if i == 4 { OPT[8] } else { V[HOT + i as usize] };
        if on && RegisterHotKey(WIN, i, (v >> 8) as u32, (v & 0xFF) as u32) == 0 { failed = true }
    }
    if failed {
        MessageBoxW(WIN, W::new(tr("Algún atajo global está en uso por otro programa. Cámbielo en la configuración.", "A global shortcut is used by another program. Change it in settings.")).p(), W::new("Velin Mouse").p(), 0x30);
    }
}

#[inline(never)]
unsafe fn tray(op: u32) {
    let mut t = Tray { size: core::mem::size_of::<Tray>() as u32, hwnd: WIN, id: 1, flags: 7, msg: TRAY, icon: LoadIconW(GetModuleHandleW(core::ptr::null()), 2 + mouse::MODE), tip: [0; 64] };
    let tip = W::new([tr("Velin Mouse: desactivado", "Velin Mouse: off"), tr("Velin Mouse: modo izquierdo", "Velin Mouse: left mode"), tr("Velin Mouse: modo derecho", "Velin Mouse: right mode")][mouse::MODE]);
    t.tip[..tip.n].copy_from_slice(&tip.b[..tip.n]);
    Shell_NotifyIconW(op, &t);
}

#[inline(never)]
unsafe fn hook() {
    if HOOK != 0 { UnhookWindowsHookEx(HOOK); }
    HOOK = SetWindowsHookExW(13, mouse::hook, GetModuleHandleW(core::ptr::null()), 0);
}

#[inline(never)]
unsafe fn mode(m: usize) {
    let before = mouse::MODE;
    if m != 0 { mouse::LAST = m }
    mouse::set_mode(m);
    // Windows puede quitar el hook sin avisar: se vuelve a instalar al activar.
    if m != 0 { hook() }
    KillTimer(WIN, 1);
    if before != m { feedback() }
}

/// Bandeja, ventana, etiqueta y sonido según el modo actual.
#[inline(never)]
unsafe fn feedback() {
    let on = mouse::MODE != 0;
    tray(1);
    InvalidateRect(WIN, 0, 0);
    InvalidateRect(TIP, 0, 0);
    if on && OPT[3] != 0 {
        SEEN.x = -1;
        SetTimer(WIN, 2, 30, 0);
        ShowWindow(TIP, 8);
    } else {
        KillTimer(WIN, 2);
        ShowWindow(TIP, 0);
    }
    if OPT[4] != 0 {
        let wav: &[u8] = if on { include_bytes!("../assets/on.wav") } else { include_bytes!("../assets/off.wav") };
        PlaySoundW(wav.as_ptr(), 0, 7);
    }
}

#[inline(never)]
unsafe fn show() {
    let tab = mouse::MODE;
    mode(0);
    ui::open(tab);
    ShowWindow(WIN, 5);
    SetForegroundWindow(WIN);
    SetFocus(WIN);
}

/// Menú del icono de la bandeja (clic derecho).
#[inline(never)]
unsafe fn menu() {
    let m = CreatePopupMenu();
    let toggle = if mouse::MODE == 0 { tr("Activar mouse", "Turn mouse on") } else { tr("Desactivar mouse", "Turn mouse off") };
    for (id, label) in [(1, toggle), (2, tr("Abrir", "Open")), (3, tr("Cerrar", "Exit"))] {
        AppendMenuW(m, 0, id, W::new(label).p());
    }
    AppendMenuW(m, 1, 0, W::new("Velin Mouse 0.1.2").p()); // versión, en gris
    let mut p = Point { x: 0, y: 0 };
    GetCursorPos(&mut p);
    SetForegroundWindow(WIN); // para que el menú se cierre al hacer clic fuera
    let choice = TrackPopupMenu(m, 0x182, p.x, p.y, 0, WIN, 0);
    DestroyMenu(m);
    match choice {
        1 => mode(if mouse::MODE == 0 { mouse::LAST } else { 0 }),
        2 => show(),
        3 => PostQuitMessage(0),
        _ => {}
    }
}

unsafe extern "system" fn wndproc(h: H, m: u32, w: usize, l: isize) -> isize {
    if h == TIP && h != 0 && (m == 0x0F || m == 0x14) {
        if m == 0x0F { ui::paint_tip(h) }
        return 1 - (m == 0x0F) as isize;
    }
    match m {
        setup::QUIT => PostQuitMessage(0),
        mouse::ACT => mouse::act(w, l != 0),
        mouse::HOLD => feedback(),
        0x312 => if w == 4 { extra::toggle() } else if w == 3 { show() } else { mode([1, 2, if mouse::MODE == 0 { mouse::LAST } else { 0 }][w]) }, // WM_HOTKEY
        0x113 => if w == 1 { mouse::tick() } else {
            let mut p = Point { x: 0, y: 0 };
            GetCursorPos(&mut p);
            if p.x != SEEN.x || p.y != SEEN.y {
                SEEN = Point { x: p.x, y: p.y };
                SetWindowPos(TIP, -1, p.x + 18, p.y + 18, 0, 0, 0x11);
            }
        },
        0x2B1 if w == 7 => mouse::set_mode(mouse::MODE), // bloqueo de sesión: suelta todo
        0x10 => { ui::cancel(); ShowWindow(h, 0); } // cerrar = seguir en segundo plano
        0x08 => ui::cancel(), // perdió el foco
        0x0F => ui::paint(h),
        // Arrastrar desde la cabecera, salvo sobre el botón de cerrar.
        0x84 => {
            let mut r: Rect = core::mem::zeroed();
            GetWindowRect(h, &mut r);
            let (x, y) = (l as i16 as i32 - r.l, (l >> 16) as i16 as i32 - r.t);
            return if y < ui::s(68) && x < ui::s(476) { 2 } else { 1 };
        }
        0x14 => return 1, // sin borrado: evita parpadeo
        0x201 => ui::click((l & 0xFFFF) as i32, (l >> 16 & 0xFFFF) as i32),
        0x16 if w != 0 => mouse::set_mode(0),
        SHOW => show(),
        TRAY => match l { 0x202 => show(), 0x205 => menu(), _ => {} },
        _ if m == TASKBAR => tray(0), // el Explorador se reinició
        _ => return DefWindowProcW(h, m, w, l),
    }
    0
}

#[no_mangle]
pub unsafe extern "system" fn WinMain(_: H, _: H, _: *const u8, _: i32) -> i32 {
    let class = W::new("VelinMouseWnd");
    if setup::run() { return 0 }
    let first = load();
    let running = FindWindowW(class.p(), core::ptr::null());
    if ADMIN && !elevate::elevated() {
        if running != 0 { PostMessageW(running, SHOW, 0, 0); return 0 }
        if elevate::relaunch() { return 0 }
    }
    if !elevate::lock() {
        PostMessageW(FindWindowW(class.p(), core::ptr::null()), SHOW, 0, 0);
        return 0;
    }
    // Vista+: evita el escalado DPI. No existe en XP, por eso se carga en ejecución.
    let aware = GetProcAddress(GetModuleHandleW(W::new("user32.dll").p()), b"SetProcessDPIAware\0".as_ptr());
    if aware != 0 { core::mem::transmute::<usize, unsafe extern "system" fn() -> i32>(aware)(); }

    let inst = GetModuleHandleW(core::ptr::null());
    RegisterClassW(&WndClass { style: 0, proc_: wndproc, cls: 0, wnd: 0, inst, icon: LoadIconW(inst, 1), cursor: LoadCursorW(0, 32512), bg: 0, menu: core::ptr::null(), name: class.p() });
    ui::load_fonts();
    let dc = GetDC(0);
    ui::DPI = GetDeviceCaps(dc, 88);
    ReleaseDC(0, dc);
    let (w, h) = (ui::s(ui::WIDTH), ui::s(ui::HEIGHT));
    let (x, y) = ((GetSystemMetrics(0) - w) / 2, (GetSystemMetrics(1) - h) / 2);
    // WS_POPUP | WS_SYSMENU: sin marco; Alt+F4 sigue funcionando.
    WIN = CreateWindowExW(0, class.p(), W::new("Velin Mouse").p(), 0x80080000, x, y, w, h, 0, 0, inst, 0);
    // Ventana pequeña, sin foco y que deja pasar los clics.
    TIP = CreateWindowExW(0x080800A8, class.p(), core::ptr::null(), 0x80000000, 0, 0, ui::s(22), ui::s(20), 0, 0, inst, 0);
    SetLayeredWindowAttributes(TIP, 0, 230, 2);
    WTSRegisterSessionNotification(WIN, 0);
    TASKBAR = RegisterWindowMessageW(W::new("TaskbarCreated").p());
    // Vista+: una instancia elevada debe aceptar estos mensajes de procesos normales.
    let filter = GetProcAddress(GetModuleHandleW(W::new("user32.dll").p()), b"ChangeWindowMessageFilter\0".as_ptr());
    if filter != 0 {
        let allow = core::mem::transmute::<usize, unsafe extern "system" fn(u32, u32) -> i32>(filter);
        allow(SHOW, 1);
        allow(TASKBAR, 1);
    }
    elevate::sync();
    hook();
    if HOOK == 0 { return 1 }
    tray(0);
    hotkeys(true);
    if first { save(); show() }

    let mut msg: Msg = core::mem::zeroed();
    while GetMessageW(&mut msg, 0, 0, 0) > 0 {
        if msg.hwnd == WIN && (msg.message == 0x100 || msg.message == 0x104) && ui::key(msg.w as i32) { continue }
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
    mouse::set_mode(0);
    tray(2);
    0
}
