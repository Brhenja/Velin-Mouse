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
    pub fn SendMessageW(h: H, m: u32, w: usize, l: isize) -> isize;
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
#[link(name = "gdi32")] extern "system" { pub fn GetStockObject(i: i32) -> H; }
