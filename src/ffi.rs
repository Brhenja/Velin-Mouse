//! Declaraciones Win32 mínimas. Solo APIs presentes desde Windows XP.
#![allow(non_snake_case)]
pub type H = isize;
pub type WndProc = unsafe extern "system" fn(H, u32, usize, isize) -> isize;
pub type Hook = unsafe extern "system" fn(i32, usize, isize) -> isize;
#[repr(C)] pub struct Point { pub x: i32, pub y: i32 }
#[repr(C)] pub struct Msg { pub hwnd: H, pub message: u32, pub w: usize, pub l: isize, pub time: u32, pub pt: Point }
#[repr(C)] pub struct WndClass { pub style: u32, pub proc_: WndProc, pub cls: i32, pub wnd: i32, pub inst: H, pub icon: H, pub cursor: H, pub bg: H, pub menu: *const u16, pub name: *const u16 }
#[repr(C)] pub struct Tray { pub size: u32, pub hwnd: H, pub id: u32, pub flags: u32, pub msg: u32, pub icon: H, pub tip: [u16; 64] }

#[link(name = "user32")] extern "system" {
    pub fn RegisterClassW(c: *const WndClass) -> u16;
    pub fn CreateWindowExW(ex: u32, c: *const u16, t: *const u16, s: u32, x: i32, y: i32, w: i32, h: i32, p: H, m: H, i: H, l: H) -> H;
    pub fn DefWindowProcW(h: H, m: u32, w: usize, l: isize) -> isize;
    pub fn GetMessageW(m: *mut Msg, h: H, a: u32, b: u32) -> i32;
    pub fn TranslateMessage(m: *const Msg) -> i32;
    pub fn DispatchMessageW(m: *const Msg) -> isize;
    pub fn PostMessageW(h: H, m: u32, w: usize, l: isize) -> i32;
    pub fn FindWindowW(c: *const u16, t: *const u16) -> H;
    pub fn ShowWindow(h: H, c: i32) -> i32;
    pub fn SetForegroundWindow(h: H) -> i32;
    pub fn SetFocus(h: H) -> H;
    pub fn PostQuitMessage(c: i32);
    pub fn SetWindowsHookExW(id: i32, f: Hook, m: H, t: u32) -> H;
    pub fn CallNextHookEx(h: H, c: i32, w: usize, l: isize) -> isize;
    pub fn RegisterHotKey(h: H, id: i32, m: u32, vk: u32) -> i32;
    pub fn UnregisterHotKey(h: H, id: i32) -> i32;
    pub fn GetKeyState(vk: i32) -> i16;
    pub fn GetAsyncKeyState(vk: i32) -> i16;
    pub fn MapVirtualKeyW(c: u32, t: u32) -> u32;
    pub fn GetKeyNameTextW(l: i32, s: *mut u16, n: i32) -> i32;
    pub fn GetCursorPos(p: *mut Point) -> i32;
    pub fn SetCursorPos(x: i32, y: i32) -> i32;
    pub fn mouse_event(f: u32, x: u32, y: u32, d: u32, e: usize);
    pub fn SetTimer(h: H, id: usize, ms: u32, f: usize) -> usize;
    pub fn KillTimer(h: H, id: usize) -> i32;
    pub fn LoadIconW(i: H, n: usize) -> H;
    pub fn MessageBeep(t: u32) -> i32;
    pub fn RegisterWindowMessageW(s: *const u16) -> u32;
    pub fn MessageBoxW(h: H, t: *const u16, c: *const u16, f: u32) -> i32;
}
#[link(name = "kernel32")] extern "system" {
    pub fn GetModuleHandleW(n: *const u16) -> H;
    pub fn GetProcAddress(m: H, n: *const u8) -> usize;
    pub fn CreateMutexW(a: usize, o: i32, n: *const u16) -> H;
    pub fn GetLastError() -> u32;
    pub fn ExitProcess(c: u32) -> !;
    pub fn GetEnvironmentVariableW(n: *const u16, b: *mut u16, s: u32) -> u32;
    pub fn GetModuleFileNameW(m: H, b: *mut u16, s: u32) -> u32;
    pub fn GetFileAttributesW(p: *const u16) -> u32;
    pub fn GetPrivateProfileIntW(a: *const u16, k: *const u16, d: i32, f: *const u16) -> u32;
    pub fn WritePrivateProfileStringW(a: *const u16, k: *const u16, v: *const u16, f: *const u16) -> i32;
}
#[link(name = "advapi32")] extern "system" {
    pub fn RegCreateKeyExW(k: H, s: *const u16, r: u32, c: usize, o: u32, a: u32, sec: usize, out: *mut H, d: usize) -> i32;
    pub fn RegSetValueExW(k: H, n: *const u16, r: u32, t: u32, d: *const u16, len: u32) -> i32;
    pub fn RegDeleteValueW(k: H, n: *const u16) -> i32;
    pub fn RegQueryValueExW(k: H, n: *const u16, r: usize, t: usize, d: usize, len: usize) -> i32;
    pub fn RegCloseKey(k: H) -> i32;
}
#[link(name = "shell32")] extern "system" { pub fn Shell_NotifyIconW(m: u32, d: *const Tray) -> i32; }
#[repr(C)] pub struct Rect { pub l: i32, pub t: i32, pub r: i32, pub b: i32 }
#[repr(C)] pub struct Paint { pub dc: H, pub erase: i32, pub rc: Rect, pub restore: i32, pub inc: i32, pub res: [u8; 32] }
#[link(name = "user32")] extern "system" {
    pub fn GetWindowRect(h: H, r: *mut Rect) -> i32;
    pub fn GetSystemMetrics(i: i32) -> i32;
    pub fn SetWindowPos(h: H, after: H, x: i32, y: i32, w: i32, ht: i32, f: u32) -> i32;
    pub fn SetLayeredWindowAttributes(h: H, key: u32, a: u8, f: u32) -> i32;
    pub fn DrawIconEx(dc: H, x: i32, y: i32, i: H, w: i32, h: i32, step: u32, b: H, f: u32) -> i32;
    pub fn LoadImageW(i: H, name: usize, kind: u32, w: i32, h: i32, f: u32) -> H;
    pub fn UnhookWindowsHookEx(h: H) -> i32;
    pub fn BeginPaint(h: H, p: *mut Paint) -> H;
    pub fn EndPaint(h: H, p: *const Paint) -> i32;
    pub fn InvalidateRect(h: H, r: usize, erase: i32) -> i32;
    pub fn FillRect(dc: H, r: *const Rect, b: H) -> i32;
    pub fn DrawTextW(dc: H, t: *const u16, n: i32, r: *mut Rect, f: u32) -> i32;
    pub fn GetDC(h: H) -> H;
    pub fn ReleaseDC(h: H, dc: H) -> i32;
    pub fn LoadCursorW(i: H, n: usize) -> H;
}
#[link(name = "gdi32")] extern "system" {
    pub fn AddFontMemResourceEx(p: *const u8, len: u32, r: usize, n: *mut u32) -> H;
    pub fn CreateSolidBrush(c: u32) -> H;
    pub fn CreateFontW(h: i32, w: i32, e: i32, o: i32, weight: i32, i: u32, u: u32, s: u32, cs: u32, op: u32, cp: u32, q: u32, pf: u32, face: *const u16) -> H;
    pub fn CreateCompatibleDC(dc: H) -> H;
    pub fn CreateCompatibleBitmap(dc: H, w: i32, h: i32) -> H;
    pub fn SelectObject(dc: H, o: H) -> H;
    pub fn DeleteObject(o: H) -> i32;
    pub fn DeleteDC(dc: H) -> i32;
    pub fn SetBkMode(dc: H, m: i32) -> i32;
    pub fn SetTextColor(dc: H, c: u32) -> u32;
    pub fn GetDeviceCaps(dc: H, i: i32) -> i32;
    pub fn BitBlt(d: H, x: i32, y: i32, w: i32, h: i32, s: H, sx: i32, sy: i32, rop: u32) -> i32;
}
#[link(name = "wtsapi32")] extern "system" { pub fn WTSRegisterSessionNotification(h: H, f: u32) -> i32; }
#[link(name = "shell32")] extern "system" {
    pub fn IsUserAnAdmin() -> i32;
    pub fn ShellExecuteW(h: H, op: *const u16, file: *const u16, args: *const u16, dir: *const u16, show: i32) -> H;
}
#[link(name = "kernel32")] extern "system" {
    pub fn CloseHandle(h: H) -> i32;
    pub fn CreateFileW(p: *const u16, access: u32, share: u32, sec: usize, disp: u32, flags: u32, template: H) -> H;
    pub fn WriteFile(f: H, d: *const u8, len: u32, written: *mut u32, o: usize) -> i32;
    pub fn DeleteFileW(p: *const u16) -> i32;
    pub fn GetSystemDirectoryW(b: *mut u16, n: u32) -> u32;
    pub fn CreateProcessW(app: *const u16, cmd: *mut u16, pa: usize, ta: usize, inherit: i32, flags: u32, env: usize, dir: usize, si: *const u32, pi: *mut H) -> i32;
    pub fn WaitForSingleObject(h: H, ms: u32) -> u32;
    pub fn GetExitCodeProcess(h: H, code: *mut u32) -> i32;
}
#[repr(C)] pub struct Key { pub vk: u32, pub scan: u32, pub flags: u32, pub time: u32, pub extra: usize }
#[link(name = "user32")] extern "system" {
    pub fn keybd_event(vk: u8, scan: u8, flags: u32, extra: usize);
    pub fn GetForegroundWindow() -> H;
    pub fn GetShellWindow() -> H;
    pub fn GetClassNameW(h: H, b: *mut u16, n: i32) -> i32;
}
#[link(name = "winmm")] extern "system" { pub fn PlaySoundW(data: *const u8, m: H, flags: u32) -> i32; }
#[link(name = "kernel32")] extern "system" {
    pub fn GetCommandLineW() -> *const u16;
    pub fn CreateDirectoryW(p: *const u16, sec: usize) -> i32;
    pub fn CopyFileW(from: *const u16, to: *const u16, fail: i32) -> i32;
    pub fn Sleep(ms: u32);
}
#[link(name = "advapi32")] extern "system" { pub fn RegDeleteKeyW(k: H, s: *const u16) -> i32; }
#[link(name = "shell32")] extern "system" { pub fn SHGetFolderPathW(h: H, csidl: i32, token: H, flags: u32, path: *mut u16) -> i32; }
#[link(name = "ole32")] extern "system" {
    pub fn CoInitialize(r: usize) -> i32;
    pub fn CoCreateInstance(class: *const u8, outer: usize, ctx: u32, iid: *const u8, out: *mut H) -> i32;
}
#[link(name = "kernel32")] extern "system" { pub fn GetUserDefaultUILanguage() -> u16; }
#[link(name = "user32")] extern "system" {
    pub fn CreatePopupMenu() -> H;
    pub fn AppendMenuW(m: H, flags: u32, id: usize, text: *const u16) -> i32;
    pub fn TrackPopupMenu(m: H, flags: u32, x: i32, y: i32, r: i32, h: H, rect: usize) -> i32;
    pub fn DestroyMenu(m: H) -> i32;
}
#[link(name = "kernel32")] extern "system" {
    pub fn GetPrivateProfileStringW(a: *const u16, k: *const u16, d: *const u16, out: *mut u16, n: u32, f: *const u16) -> u32;
    pub fn OpenProcess(access: u32, inherit: i32, pid: u32) -> H;
}
#[link(name = "psapi")] extern "system" { pub fn GetProcessImageFileNameW(p: H, b: *mut u16, n: u32) -> u32; }
#[link(name = "user32")] extern "system" {
    pub fn GetWindowThreadProcessId(h: H, pid: *mut u32) -> u32;
    pub fn EnumDisplayMonitors(dc: H, clip: usize, f: unsafe extern "system" fn(H, H, *const Rect, isize) -> i32, data: isize) -> i32;
}
#[link(name = "kernel32")] extern "system" { pub fn GetTickCount() -> u32; }
