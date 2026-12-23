//! Instalador y desinstalador, con la misma apariencia que la app.
//! El mismo .exe instala si su nombre contiene "setup" y desinstala con /uninstall.
use crate::{config::*, elevate, ffi::*, ui::*};

pub const QUIT: u32 = 0x8005;
const W_: i32 = 520;
const H_: i32 = 340;
static mut UNINSTALL: bool = false;
static mut ROW: usize = 0;
static mut OPTS: [bool; 3] = [false, false, true]; // inicio, administrador, escritorio

#[inline(never)]
unsafe fn rows() -> ([&'static str; 6], usize) {
    if UNINSTALL { ([tr("Desinstalar", "Uninstall"), tr("Cancelar", "Cancel"), "", "", "", ""], 2) }
    else {
        ([tr("Iniciar con Windows", "Start with Windows"), tr("Iniciar como administrador", "Run as administrator"),
          tr("Acceso directo en el escritorio", "Desktop shortcut"), "Idioma / Language", tr("Instalar", "Install"), tr("Cancelar", "Cancel")], 6)
    }
}

/// Si corresponde instalar o desinstalar, lo atiende y devuelve true.
#[inline(never)]
pub unsafe fn run() -> bool {
    let mut exe = [0u16; 260];
    let n = (GetModuleFileNameW(0, exe.as_mut_ptr(), 260) as usize).min(260);
    let start = exe[..n].iter().rposition(|&c| c == 92).map_or(0, |i| i + 1);
    let named = exe[start..n].windows(5).any(|s| s.iter().zip(b"setup").all(|(&a, &b)| a | 32 == b as u16));
    let cmd = GetCommandLineW();
    let mut len = 0;
    while *cmd.add(len) != 0 { len += 1 }
    let line = core::slice::from_raw_parts(cmd, len);
    UNINSTALL = line.windows(10).any(|s| s.iter().copied().eq("/uninstall".encode_utf16()));
    if !named && !UNINSTALL { return false }
    if !elevate::elevated() {
        let args = W::new(if UNINSTALL { "/uninstall" } else { "" });
        ShellExecuteW(0, W::new("runas").p(), exe.as_ptr(), args.p(), core::ptr::null(), 1);
        return true;
    }
    load_fonts();
    let dc = GetDC(0);
    DPI = GetDeviceCaps(dc, 88);
    ReleaseDC(0, dc);
    load();
    OPTS[0] = V[AUTO] != 0;
    OPTS[1] = ADMIN;
    let inst = GetModuleHandleW(core::ptr::null());
    let class = W::new("VelinSetupWnd");
    RegisterClassW(&WndClass { style: 0, proc_: wndproc, cls: 0, wnd: 0, inst, icon: LoadIconW(inst, 1), cursor: LoadCursorW(0, 32512), bg: 0, menu: core::ptr::null(), name: class.p() });
    let (w, h) = (s(W_), s(H_));
    let win = CreateWindowExW(0, class.p(), W::new(tr("Instalar Velin Mouse", "Install Velin Mouse")).p(), 0x90080000, (GetSystemMetrics(0) - w) / 2, (GetSystemMetrics(1) - h) / 2, w, h, 0, 0, inst, 0);
    SetForegroundWindow(win);
    let mut msg: Msg = core::mem::zeroed();
    while GetMessageW(&mut msg, 0, 0, 0) > 0 { DispatchMessageW(&msg); }
    true
}

unsafe extern "system" fn wndproc(h: H, m: u32, w: usize, l: isize) -> isize {
    let count = rows().1;
    match m {
        0x0F => paint(h),
        0x14 => return 1,
        0x10 => PostQuitMessage(0),
        0x100 => {
            match w {
                0x26 => ROW = (ROW + count - 1) % count,
                0x28 | 0x09 => ROW = (ROW + 1) % count,
                0x1B => PostQuitMessage(0),
                0x0D | 0x20 => activate(h),
                _ => {}
            }
            InvalidateRect(h, 0, 0);
        }
        0x201 => {
            let y = (l >> 16) as i32 * 96 / DPI;
            if y >= 90 && y < 90 + count as i32 * 34 {
                ROW = ((y - 90) / 34) as usize;
                activate(h);
                InvalidateRect(h, 0, 0);
            }
        }
        _ => return DefWindowProcW(h, m, w, l),
    }
    0
}

#[inline(never)]
unsafe fn paint(h: H) {
    let mut ps: Paint = core::mem::zeroed();
    let dc = BeginPaint(h, &mut ps);
    SetBkMode(dc, 1);
    let (title, body) = (font("Cinzel", 28, 700), font("Velin Sharp", 17, 400));
    fill(dc, 0, 0, W_, H_, BG);
    fill(dc, 0, 0, W_, 68, DARK);
    fill(dc, 0, 68, W_, 3, ACCENT);
    let old = SelectObject(dc, title);
    let icon = LoadImageW(GetModuleHandleW(core::ptr::null()), 1, 1, s(48), s(48), 0x8000);
    DrawIconEx(dc, s(16), s(10), icon, s(48), s(48), 0, 0, 3);
    text(dc, &W::new("Velin Mouse"), 76, 8, 400, 52, TEXT, 0);
    SelectObject(dc, body);
    let (names, count) = rows();
    for (r, name) in names[..count].iter().enumerate() {
        let y = 90 + r as i32 * 34;
        if r == ROW {
            fill(dc, 16, y, 488, 30, CTL);
            fill(dc, 16, y, 4, 30, ACCENT);
        }
        text(dc, &W::new(name), 30, y, 340, 30, TEXT, 0);
        if !UNINSTALL && r < 4 {
            fill(dc, 396, y + 4, 100, 22, PAPER);
            text(dc, &W::new(if r == 3 { tr("Español", "English") } else if OPTS[r] { tr("Sí", "Yes") } else { "No" }), 396, y + 4, 100, 22, DARK, 1);
        }
    }
    text(dc, &W::new(tr("Arriba y abajo: elegir  ·  Enter: confirmar  ·  Esc: salir", "Up and down: select  ·  Enter: confirm  ·  Esc: quit")), 16, H_ - 40, 488, 30, ACCENT, 1);
    SelectObject(dc, old);
    DeleteObject(title);
    DeleteObject(body);
    EndPaint(h, &ps);
}

#[inline(never)]
unsafe fn activate(h: H) {
    let last = rows().1 - 1;
    if ROW == last { PostQuitMessage(0) }
    else if UNINSTALL { remove(); message(h, tr("Velin Mouse se desinstaló. Su configuración se conserva.", "Velin Mouse was uninstalled. Your settings were kept.")); PostQuitMessage(0) }
    else if ROW < 3 { OPTS[ROW] = !OPTS[ROW] }
    else if ROW == 3 { OPT[6] ^= 1 }
    else if install() { message(h, tr("Velin Mouse se instaló correctamente.", "Velin Mouse was installed.")); launch(); PostQuitMessage(0) }
    else { message(h, tr("No se pudo copiar. Cierre Velin Mouse (General, Salir) e intente de nuevo.", "Copy failed. Quit Velin Mouse (General, Quit) and try again.")) }
}
#[inline(never)]
unsafe fn message(h: H, t: &str) { MessageBoxW(h, W::new(t).p(), W::new("Velin Mouse").p(), 0x40); }

#[inline(never)]
unsafe fn join(mut w: W, tail: &str) -> W { w.s(tail); w }
#[inline(never)]
unsafe fn folder(csidl: i32) -> W {
    let mut w = W::new("");
    if SHGetFolderPathW(0, csidl, 0, 0, w.b.as_mut_ptr()) == 0 { while w.b[w.n] != 0 { w.n += 1 } }
    w
}
#[inline(never)]
unsafe fn dir() -> W { join(folder(0x26), "\\Velin Mouse") } // Archivos de programa
#[inline(never)]
unsafe fn target() -> W { join(dir(), "\\velin-mouse.exe") }
#[inline(never)]
unsafe fn links() -> [W; 2] { [join(folder(0x17), "\\Velin Mouse.lnk"), join(folder(0x19), "\\Velin Mouse.lnk")] }
#[inline(never)]
unsafe fn quoted(path: &W, tail: &str) -> W {
    let mut q = W::new("\"");
    for &c in &path.b[..path.n] { q.push(c) }
    q.s("\"");
    q.s(tail);
    q
}
#[inline(never)]
unsafe fn close_app() {
    let running = FindWindowW(W::new("VelinMouseWnd").p(), core::ptr::null());
    if running != 0 { PostMessageW(running, QUIT, 0, 0); Sleep(800); }
}
const KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\VelinMouse";
fn hklm() -> H { 0x80000002u32 as i32 as H }

#[inline(never)]
unsafe fn reg(k: H, name: &str, v: W) {
    RegSetValueExW(k, W::new(name).p(), 0, 1, v.p(), (v.n as u32 + 1) * 2);
}
#[inline(never)]
unsafe fn install() -> bool {
    close_app();
    CreateDirectoryW(dir().p(), 0);
    let mut me = [0u16; 260];
    GetModuleFileNameW(0, me.as_mut_ptr(), 259);
    if CopyFileW(me.as_ptr(), target().p(), 0) == 0 { return false }
    let [menu, desktop] = links();
    shortcut(&menu);
    if OPTS[2] { shortcut(&desktop) }
    let mut k: H = 0;
    if RegCreateKeyExW(hklm(), W::new(KEY).p(), 0, 0, 0, 0x2001F, 0, &mut k, 0) == 0 {
        reg(k, "DisplayName", W::new("Velin Mouse"));
        reg(k, "DisplayVersion", W::new("0.1.0"));
        reg(k, "Publisher", W::new("Brhenja"));
        reg(k, "DisplayIcon", target());
        reg(k, "UninstallString", quoted(&target(), " /uninstall"));
        RegCloseKey(k);
    }
    // La app aplica estas opciones al arrancar, ya desde su carpeta definitiva.
    V[AUTO] = OPTS[0] as i32;
    ADMIN = OPTS[1];
    if !OPTS[0] { autostart(Some(false)); }
    save();
    true
}
/// Se abre mediante el Explorador para que no herede los permisos del instalador.
#[inline(never)]
unsafe fn launch() {
    ShellExecuteW(0, core::ptr::null(), W::new("explorer.exe").p(), quoted(&target(), "").p(), core::ptr::null(), 1);
}
#[inline(never)]
unsafe fn append(to: &mut W, part: &W) { for &u in &part.b[..part.n] { to.push(u) } }
#[inline(never)]
unsafe fn remove() {
    close_app();
    autostart(Some(false));
    elevate::schtasks(W::new("/delete /f /tn VelinMouse"));
    for l in links() { DeleteFileW(l.p()); }
    RegDeleteKeyW(hklm(), W::new(KEY).p());
    // Un .exe no puede borrarse mientras corre: cmd lo hace unos segundos después.
    let mut app = W::new("");
    app.n = GetSystemDirectoryW(app.b.as_mut_ptr(), 260) as usize;
    app.s("\\cmd.exe");
    let mut c = W::new("cmd /c ping -n 4 127.0.0.1 >nul & del ");
    append(&mut c, &quoted(&target(), " & rmdir "));
    append(&mut c, &quoted(&dir(), ""));
    if let Some(process) = elevate::spawn(&app, &mut c) { CloseHandle(process); }
}

#[repr(C)] struct Guid(u32, u16, u16, [u8; 8]);
const COM: [u8; 8] = [0xC0, 0, 0, 0, 0, 0, 0, 0x46];
#[inline(never)]
unsafe fn method<F: Copy>(obj: H, i: usize) -> F {
    let table = *(obj as *const *const usize);
    core::mem::transmute_copy(&*table.add(i))
}
/// Acceso directo .lnk mediante IShellLinkW (disponible desde XP).
#[inline(never)]
unsafe fn shortcut(path: &W) {
    type Set = unsafe extern "system" fn(H, *const u16) -> i32;
    type Query = unsafe extern "system" fn(H, *const Guid, *mut H) -> i32;
    type Save = unsafe extern "system" fn(H, *const u16, i32) -> i32;
    type Release = unsafe extern "system" fn(H) -> u32;
    CoInitialize(0);
    let mut link: H = 0;
    if CoCreateInstance(&Guid(0x21401, 0, 0, COM) as *const _ as _, 0, 1, &Guid(0x214F9, 0, 0, COM) as *const _ as _, &mut link) == 0 {
        method::<Set>(link, 20)(link, target().p()); // SetPath
        let mut file: H = 0;
        if method::<Query>(link, 0)(link, &Guid(0x10B, 0, 0, COM), &mut file) == 0 {
            method::<Save>(file, 6)(file, path.p(), 1);
            method::<Release>(file, 2)(file);
        }
        method::<Release>(link, 2)(link);
    }
}
