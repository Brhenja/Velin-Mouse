//! Ejecución como administrador e inicio con Windows.
//! Con ambas opciones se usa una tarea programada (Vista+), que arranca elevada sin pedir permiso.
use crate::{config::*, ffi::*};

pub static mut MUTEX: H = 0;

#[inline(never)]
pub unsafe fn elevated() -> bool { IsUserAnAdmin() != 0 }
#[inline(never)]
pub unsafe fn lock() -> bool {
    MUTEX = CreateMutexW(0, 0, W::new("VelinMouseMutex").p());
    // 183: ya existe; 5: existe y pertenece a una instancia elevada.
    !matches!(GetLastError(), 183 | 5)
}
#[inline(never)]
unsafe fn exe() -> W {
    let mut w = W::new("");
    w.n = (GetModuleFileNameW(0, w.b.as_mut_ptr(), 260) as usize).min(260);
    w
}
#[inline(never)]
pub unsafe fn relaunch() -> bool {
    ShellExecuteW(0, W::new("runas").p(), exe().p(), core::ptr::null(), core::ptr::null(), 1) > 32
}
/// Aplica un cambio en "Iniciar con Windows" o "Iniciar como administrador".
#[inline(never)]
pub unsafe fn change() {
    save();
    if ADMIN && !elevated() {
        CloseHandle(MUTEX);
        if relaunch() { PostQuitMessage(0); return }
        // Permiso rechazado: la opción queda desactivada.
        lock();
        ADMIN = false;
        save();
    }
    sync();
}
#[inline(never)]
pub unsafe fn sync() {
    let auto = V[AUTO] != 0;
    if auto && ADMIN && elevated() && create_task() {
        autostart(Some(false));
    } else {
        if elevated() { schtasks(W::new("/delete /f /tn VelinMouse")); }
        autostart(Some(auto));
    }
}
#[inline(never)]
unsafe fn env(name: &str) -> W {
    let mut w = W::new("");
    let n = GetEnvironmentVariableW(W::new(name).p(), w.b.as_mut_ptr(), 260) as usize;
    if n < 260 { w.n = n }
    w
}
#[inline(never)]
unsafe fn put(f: H, t: &[u16]) {
    let mut n = 0;
    WriteFile(f, t.as_ptr() as *const u8, t.len() as u32 * 2, &mut n, 0);
}
#[inline(never)]
unsafe fn text(f: H, s: &str) { for c in s.encode_utf16() { put(f, &[c]) } }
#[inline(never)]
unsafe fn escaped(f: H, w: &W) {
    for &c in &w.b[..w.n] {
        match c { 38 => text(f, "&amp;"), 60 => text(f, "&lt;"), _ => put(f, &[c]) }
    }
}
#[inline(never)]
unsafe fn user(f: H) {
    text(f, "<UserId>");
    escaped(f, &env("USERDOMAIN"));
    text(f, "\\");
    escaped(f, &env("USERNAME"));
    text(f, "</UserId>");
}
#[inline(never)]
unsafe fn create_task() -> bool {
    let mut path = env("APPDATA");
    path.s("\\VelinMouse-tarea.xml");
    let f = CreateFileW(path.p(), 0x40000000, 0, 0, 2, 0x80, 0);
    if f == -1 { return false }
    put(f, &[0xFEFF]);
    text(f, "<?xml version=\"1.0\" encoding=\"UTF-16\"?><Task version=\"1.2\" xmlns=\"http://schemas.microsoft.com/windows/2004/02/mit/task\"><Triggers><LogonTrigger>");
    user(f);
    text(f, "</LogonTrigger></Triggers><Principals><Principal>");
    user(f);
    // Sin límites de batería ni de tiempo, y con prioridad normal.
    text(f, "<LogonType>InteractiveToken</LogonType><RunLevel>HighestAvailable</RunLevel></Principal></Principals><Settings><DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries><StopIfGoingOnBatteries>false</StopIfGoingOnBatteries><ExecutionTimeLimit>PT0S</ExecutionTimeLimit><Priority>4</Priority></Settings><Actions><Exec><Command>");
    escaped(f, &exe());
    text(f, "</Command></Exec></Actions></Task>");
    CloseHandle(f);
    let mut args = W::new("/create /f /tn VelinMouse /xml \"");
    for &c in &path.b[..path.n] { args.push(c) }
    args.s("\"");
    let ok = schtasks(args);
    DeleteFileW(path.p());
    ok
}
/// Ejecuta schtasks.exe del sistema, sin ventana, y espera el resultado.
#[inline(never)]
pub unsafe fn schtasks(args: W) -> bool {
    let mut app = W::new("");
    app.n = GetSystemDirectoryW(app.b.as_mut_ptr(), 260) as usize;
    app.s("\\schtasks.exe");
    let mut cmd = W::new("schtasks ");
    for &c in &args.b[..args.n] { cmd.push(c) }
    let Some(process) = spawn(&app, &mut cmd) else { return false };
    WaitForSingleObject(process, 10_000);
    let mut code = 1;
    GetExitCodeProcess(process, &mut code);
    CloseHandle(process);
    code == 0
}
/// Lanza un proceso sin ventana y devuelve su manejador.
#[inline(never)]
pub unsafe fn spawn(app: &W, cmd: &mut W) -> Option<H> {
    let mut start = [0u32; 17]; // STARTUPINFOW (32 bits)
    start[0] = 68;
    let mut pi = [0 as H; 4];
    if CreateProcessW(app.p(), cmd.b.as_mut_ptr(), 0, 0, 0, 0x08000000, 0, 0, start.as_ptr(), pi.as_mut_ptr()) == 0 { return None }
    CloseHandle(pi[1]);
    Some(pi[0])
}
