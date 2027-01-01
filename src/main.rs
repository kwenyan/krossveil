#![windows_subsystem = "windows"]
#![allow(non_snake_case, dead_code, unused_imports, unused_variables, unused_mut)]

mod ui;

use std::cell::RefCell;
use std::ffi::c_void;
use std::fs;
use std::mem::{size_of, zeroed};
use std::path::{Path, PathBuf};
use std::ptr;
use std::sync::atomic::{AtomicI32, AtomicU32, Ordering};

type HWND = *mut c_void;
type HINSTANCE = *mut c_void;
type HMENU = *mut c_void;
type HICON = *mut c_void;
type HCURSOR = *mut c_void;
type HBRUSH = *mut c_void;
type HFONT = *mut c_void;
type HGDIOBJ = *mut c_void;
type HBITMAP = *mut c_void;
type HDC = *mut c_void;
type HANDLE = *mut c_void;
type HMONITOR = *mut c_void;
type WPARAM = usize;
type LPARAM = isize;
type LRESULT = isize;
type BOOL = i32;
type UINT = u32;
type WNDPROC = Option<unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT>;

#[repr(C)]
struct TRACKMOUSEEVENT { cbSize: u32, dwFlags: u32, hwndTrack: HWND, dwHoverTime: u32 }
#[repr(C)]
struct POINT { x: i32, y: i32 }
#[repr(C)]
struct SIZE { cx: i32, cy: i32 }
#[repr(C)]
struct RECT { left: i32, top: i32, right: i32, bottom: i32 }
#[repr(C)]
struct MSG { hwnd: HWND, message: UINT, wParam: WPARAM, lParam: LPARAM, time: u32, pt: POINT, lPrivate: u32 }
#[repr(C)]
struct WNDCLASSW {
    style: UINT,
    lpfnWndProc: WNDPROC,
    cbClsExtra: i32,
    cbWndExtra: i32,
    hInstance: HINSTANCE,
    hIcon: HICON,
    hCursor: HCURSOR,
    hbrBackground: HBRUSH,
    lpszMenuName: *const u16,
    lpszClassName: *const u16,
    hIconSm: HICON,
}
#[repr(C)]
struct MONITORINFO { cbSize: u32, rcMonitor: RECT, rcWork: RECT, dwFlags: u32 }
#[repr(C)]
struct BITMAPINFOHEADER {
    biSize: u32, biWidth: i32, biHeight: i32, biPlanes: u16, biBitCount: u16,
    biCompression: u32, biSizeImage: u32, biXPelsPerMeter: i32, biYPelsPerMeter: i32,
    biClrUsed: u32, biClrImportant: u32,
}
#[repr(C)]
struct BITMAPINFO { bmiHeader: BITMAPINFOHEADER, bmiColors: [u32; 1] }
#[repr(C)]
struct BLENDFUNCTION { BlendOp: u8, BlendFlags: u8, SourceConstantAlpha: u8, AlphaFormat: u8 }
#[repr(C)]
struct GUID { data1: u32, data2: u16, data3: u16, data4: [u8; 8] }
#[repr(C)]
struct NOTIFYICONDATAW {
    cbSize: u32, hWnd: HWND, uID: u32, uFlags: u32, uCallbackMessage: u32, hIcon: HICON,
    szTip: [u16; 128], dwState: u32, dwStateMask: u32, szInfo: [u16; 256], uVersion: u32,
    szInfoTitle: [u16; 64], dwInfoFlags: u32, guidItem: GUID, hBalloonIcon: HICON,
}
#[repr(C)]
struct CHOOSECOLORW {
    lStructSize: u32, hwndOwner: HWND, hInstance: HWND, rgbResult: u32,
    lpCustColors: *mut u32, Flags: u32, lCustData: LPARAM,
    lpfnHook: *const c_void, lpTemplateName: *const u16,
}
#[repr(C)]
struct INITCOMMONCONTROLSEX { dwSize: u32, dwICC: u32 }

#[link(name = "user32")]
extern "system" {
    fn RegisterClassW(lpWndClass: *const WNDCLASSW) -> u16;
    fn CreateWindowExW(dwExStyle: u32, lpClassName: *const u16, lpWindowName: *const u16, dwStyle: u32,
                       x: i32, y: i32, nWidth: i32, nHeight: i32, hWndParent: HWND, hMenu: HMENU,
                       hInstance: HINSTANCE, lpParam: *mut c_void) -> HWND;
    fn DefWindowProcW(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT;
    fn ShowWindow(hwnd: HWND, nCmdShow: i32) -> BOOL;
    fn GetMessageW(lpMsg: *mut MSG, hwnd: HWND, min: u32, max: u32) -> BOOL;
    fn TranslateMessage(lpMsg: *const MSG) -> BOOL;
    fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
    fn PostQuitMessage(code: i32);
    fn DestroyWindow(hwnd: HWND) -> BOOL;
    fn SetWindowPos(hwnd: HWND, after: HWND, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> BOOL;
    fn GetCursorPos(pt: *mut POINT) -> BOOL;
    fn MonitorFromPoint(pt: POINT, flags: u32) -> HMONITOR;
    fn GetMonitorInfoW(hmon: HMONITOR, mi: *mut MONITORINFO) -> BOOL;
    fn RegisterHotKey(hwnd: HWND, id: i32, mods: u32, vk: u32) -> BOOL;
    fn UnregisterHotKey(hwnd: HWND, id: i32) -> BOOL;
    fn LoadIconW(hinst: HINSTANCE, name: *const u16) -> HICON;
    fn LoadCursorW(hinst: HINSTANCE, name: *const u16) -> HCURSOR;
    fn SendMessageW(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT;
    fn SetWindowTextW(hwnd: HWND, text: *const u16) -> BOOL;
    fn GetDlgItem(hwnd: HWND, id: i32) -> HWND;
    fn GetDlgCtrlID(hwnd: HWND) -> i32;
    fn SetForegroundWindow(hwnd: HWND) -> BOOL;
    fn PostMessageW(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> BOOL;
    fn CreatePopupMenu() -> HMENU;
    fn AppendMenuW(menu: HMENU, flags: u32, id: usize, text: *const u16) -> BOOL;
    fn DestroyMenu(menu: HMENU) -> BOOL;
    fn TrackPopupMenu(menu: HMENU, flags: u32, x: i32, y: i32, reserved: i32, hwnd: HWND, rect: *const c_void) -> i32;
    fn SetTimer(hwnd: HWND, id: usize, elapse: u32, func: *const c_void) -> usize;
    fn KillTimer(hwnd: HWND, id: usize) -> BOOL;
    fn InvalidateRect(hwnd: HWND, rect: *const RECT, erase: BOOL) -> BOOL;
    fn AdjustWindowRectEx(rect: *mut RECT, style: u32, menu: BOOL, exstyle: u32) -> BOOL;
    fn UpdateLayeredWindow(hwnd: HWND, hdcDst: HDC, pptDst: *const POINT, psize: *const SIZE,
                           hdcSrc: HDC, pptSrc: *const POINT, crKey: u32, pblend: *const BLENDFUNCTION, flags: u32) -> BOOL;
    fn GetSystemMetrics(index: i32) -> i32;
    fn GetWindowRect(hwnd: HWND, rect: *mut RECT) -> BOOL;
    fn TrackMouseEvent(lpEventTrack: *mut TRACKMOUSEEVENT) -> BOOL;
    fn RegisterWindowMessageW(name: *const u16) -> u32;
    fn SetProcessDPIAware() -> BOOL;
    fn GetDpiForSystem() -> u32;
    fn GetSysColorBrush(index: i32) -> HBRUSH;
    fn EnumWindows(cb: Option<unsafe extern "system" fn(HWND, LPARAM) -> BOOL>, lparam: LPARAM) -> BOOL;
    fn IsWindowVisible(hwnd: HWND) -> BOOL;
    fn IsWindow(hwnd: HWND) -> BOOL;
    fn IsIconic(hwnd: HWND) -> BOOL;
    fn GetWindowTextW(hwnd: HWND, buf: *mut u16, max: i32) -> i32;
    fn GetWindowTextLengthW(hwnd: HWND) -> i32;
    fn GetWindowThreadProcessId(hwnd: HWND, pid: *mut u32) -> u32;
    fn GetWindowLongW(hwnd: HWND, index: i32) -> i32;
    fn GetForegroundWindow() -> HWND;
    fn GetClientRect(hwnd: HWND, rect: *mut RECT) -> BOOL;
    fn ClientToScreen(hwnd: HWND, pt: *mut POINT) -> BOOL;
    fn LoadImageW(hinst: HINSTANCE, name: *const u16, kind: u32, cx: i32, cy: i32, flags: u32) -> HANDLE;
}
#[link(name = "gdi32")]
extern "system" {
    fn CreateCompatibleDC(hdc: HDC) -> HDC;
    fn DeleteDC(hdc: HDC) -> BOOL;
    fn CreateDIBSection(hdc: HDC, bmi: *const BITMAPINFO, usage: u32, bits: *mut *mut c_void, section: *mut c_void, offset: u32) -> HBITMAP;
    fn SelectObject(hdc: HDC, obj: HGDIOBJ) -> HGDIOBJ;
    fn DeleteObject(obj: HGDIOBJ) -> BOOL;
    fn CreateFontW(h: i32, w: i32, esc: i32, orient: i32, weight: i32, italic: u32, underline: u32, strike: u32,
                   charset: u32, outprec: u32, clipprec: u32, quality: u32, pitch: u32, face: *const u16) -> HFONT;
    fn CreateSolidBrush(color: u32) -> HBRUSH;
    fn SetBkColor(hdc: HDC, color: u32) -> u32;
    fn SetTextColor(hdc: HDC, color: u32) -> u32;
}
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> HINSTANCE;
    fn OpenProcess(access: u32, inherit: BOOL, pid: u32) -> HANDLE;
    fn QueryFullProcessImageNameW(h: HANDLE, flags: u32, buf: *mut u16, size: *mut u32) -> BOOL;
    fn CloseHandle(h: HANDLE) -> BOOL;
    fn GetCurrentProcessId() -> u32;
}
#[link(name = "comctl32")]
extern "system" {
    fn InitCommonControlsEx(icce: *const INITCOMMONCONTROLSEX) -> BOOL;
}
#[link(name = "comdlg32")]
extern "system" {
    fn ChooseColorW(cc: *mut CHOOSECOLORW) -> BOOL;
}
#[link(name = "winmm")]
extern "system" {
    fn timeBeginPeriod(period: u32) -> u32;
    fn timeEndPeriod(period: u32) -> u32;
}
#[link(name = "advapi32")]
extern "system" {
    fn RegOpenKeyExW(hkey: isize, sub: *const u16, opt: u32, sam: u32, out: *mut isize) -> i32;
    fn RegSetValueExW(hkey: isize, name: *const u16, rsv: u32, ty: u32, data: *const u8, cb: u32) -> i32;
    fn RegDeleteValueW(hkey: isize, name: *const u16) -> i32;
    fn RegCloseKey(hkey: isize) -> i32;
}
#[link(name = "shell32")]
extern "system" {
    fn Shell_NotifyIconW(msg: u32, nid: *const NOTIFYICONDATAW) -> BOOL;
    fn SetCurrentProcessExplicitAppUserModelID(app_id: *const u16) -> i32;
    fn SHChangeNotify(event: i32, flags: u32, item1: *const c_void, item2: *const c_void);
}

// ---------- constants ----------
const WM_CREATE: u32 = 0x0001;
const WM_DESTROY: u32 = 0x0002;
const WM_CLOSE: u32 = 0x0010;
const WM_TIMER: u32 = 0x0113;
const WM_COMMAND: u32 = 0x0111;
const WM_HSCROLL: u32 = 0x0114;
const WM_CTLCOLORSTATIC: u32 = 0x0138;
const WM_HOTKEY: u32 = 0x0312;
const WM_NULL: u32 = 0x0000;
const WM_DISPLAYCHANGE: u32 = 0x007E;
const WM_APP: u32 = 0x8000;
const WM_TRAY: u32 = WM_APP + 1;

const WS_OVERLAPPED: u32 = 0;
const WS_POPUP: u32 = 0x80000000;
const WS_CHILD: u32 = 0x40000000;
const WS_VISIBLE: u32 = 0x10000000;
const WS_CAPTION: u32 = 0x00C00000;
const WS_SYSMENU: u32 = 0x00080000;
const WS_VSCROLL: u32 = 0x00200000;
const WS_TABSTOP: u32 = 0x00010000;
const WS_EX_TRANSPARENT: u32 = 0x00000020;
const WS_EX_TOPMOST: u32 = 0x00000008;
const WS_EX_TOOLWINDOW: u32 = 0x00000080;
const WS_EX_LAYERED: u32 = 0x00080000;
const WS_EX_NOACTIVATE: u32 = 0x08000000;
const SW_HIDE: i32 = 0;
const SW_SHOWNORMAL: i32 = 1;
const SW_SHOWNOACTIVATE: i32 = 4;
const HWND_TOPMOST: HWND = -1isize as HWND;
const SWP_NOSIZE: u32 = 0x0001;
const SWP_NOMOVE: u32 = 0x0002;
const SWP_NOACTIVATE: u32 = 0x0010;
const SWP_SHOWWINDOW: u32 = 0x0040;
const ULW_ALPHA: u32 = 2;
const DIB_RGB_COLORS: u32 = 0;
const TBM_GETPOS: u32 = 0x0400;
const TBM_SETRANGEMIN: u32 = 0x0401;
const TBM_SETRANGEMAX: u32 = 0x0402;
const TBM_SETPOS: u32 = 0x0405;
const BM_GETCHECK: u32 = 0x00F0;
const BM_SETCHECK: u32 = 0x00F1;
const CB_ADDSTRING: u32 = 0x0143;
const CB_SETCURSEL: u32 = 0x014E;
const CB_GETCURSEL: u32 = 0x0147;
const CB_RESETCONTENT: u32 = 0x014B;
const CB_SETDROPPEDWIDTH: u32 = 0x0161;
const WM_SETFONT: u32 = 0x0030;
const TBS_HORZ: u32 = 0;
const CBS_DROPDOWNLIST: u32 = 0x0003;
const BS_AUTOCHECKBOX: u32 = 0x0003;
const SS_SUNKEN: u32 = 0x00001000;
const NIM_ADD: u32 = 0;
const NIM_DELETE: u32 = 2;
const NIF_MESSAGE: u32 = 1;
const NIF_ICON: u32 = 2;
const NIF_TIP: u32 = 4;
const MOD_NOREPEAT: u32 = 0x4000;
const VK_F8: u32 = 0x77;
const VK_F9: u32 = 0x78;
const CC_RGBINIT: u32 = 0x1;
const CC_FULLOPEN: u32 = 0x2;
const CC_ANYCOLOR: u32 = 0x100;
const MF_STRING: u32 = 0x0;
const MF_CHECKED: u32 = 0x8;
const MF_SEPARATOR: u32 = 0x800;
const TPM_RIGHTBUTTON: u32 = 0x0002;
const TPM_RETURNCMD: u32 = 0x0100;
const CMD_SETTINGS: i32 = 2001;
const CMD_TOGGLE_VIS: i32 = 2002;
const CMD_TOGGLE_CURSOR: i32 = 2003;
const CMD_EXIT: i32 = 2004;
const TIMER_SAVE: usize = 1;
const TIMER_ANIM: usize = 2;
const TIMER_MONITOR: usize = 2;

const IDC_STYLE: i32 = 101;
const IDC_ARM: i32 = 102;
const IDC_GAP: i32 = 103;
const IDC_THICK: i32 = 104;
const IDC_DOTR: i32 = 105;
const IDC_CIRCR: i32 = 106;
const IDC_ROT: i32 = 107;
const IDC_OPAC: i32 = 108;
const IDC_OUTLINE: i32 = 109;
const IDC_CHK_DOT: i32 = 110;
const IDC_CHK_CIRCLE: i32 = 111;
const IDC_CHK_VISIBLE: i32 = 112;
const IDC_CHK_CURSOR: i32 = 113;
const IDC_BTN_COLOR: i32 = 114;
const IDC_BTN_RESET: i32 = 115;
const IDC_BTN_CLOSE: i32 = 116;
const IDC_SWATCH: i32 = 117;
const IDC_PROC: i32 = 118;
const IDC_BTN_REFRESH: i32 = 119;
const VAL_OFFSET: i32 = 100;

const STYLES: [&str; 7] = ["Крест", "Косой крест (X)", "Т-образный", "Без лучей", "Уголки", "Ромб", "Свой"];

// ---------- custom pixel crosshair ----------
pub const PIX_N: usize = 15;
pub const PIX_CELLS: usize = PIX_N * PIX_N;

// Empty cell = 0, main colour = 1, white accent = 2.
pub fn default_pixels() -> [u8; PIX_CELLS] {
    let mut p = [0u8; PIX_CELLS];
    let c = PIX_N / 2;
    for d in 2..=6usize {
        p[c * PIX_N + (c + d)] = 1;
        p[c * PIX_N + (c - d)] = 1;
        p[(c + d) * PIX_N + c] = 1;
        p[(c - d) * PIX_N + c] = 1;
    }
    p[c * PIX_N + c] = 1;
    p
}

pub fn pixels_to_string(p: &[u8; PIX_CELLS]) -> String {
    p.iter().map(|&v| (b'0' + v.min(2)) as char).collect()
}

pub fn pixels_from_str(s: &str) -> Option<[u8; PIX_CELLS]> {
    let b = s.as_bytes();
    if b.len() != PIX_CELLS { return None; }
    let mut p = [0u8; PIX_CELLS];
    for i in 0..PIX_CELLS {
        if !(b'0'..=b'2').contains(&b[i]) { return None; }
        p[i] = b[i] - b'0';
    }
    Some(p)
}

static DPI: AtomicI32 = AtomicI32::new(96);
static TASKBAR_MSG: AtomicU32 = AtomicU32::new(0);

fn dpx(v: i32) -> i32 { v * DPI.load(Ordering::Relaxed) / 96 }
fn w(s: &str) -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() }
fn bgr_swap(c: u32) -> u32 { ((c & 0xFF) << 16) | (c & 0xFF00) | ((c >> 16) & 0xFF) }

// ---------- config ----------
#[derive(Clone, Debug)]
struct Config {
    style: usize,
    arm_len: i32,
    arm_len_v: i32, // vertical arms length (0..150)
    gap: i32,
    thickness: i32,
    dot: bool,
    dot_radius: i32,
    circle: bool,
    circle_radius: i32,
    rotation: i32,
    color: u32, // 0xRRGGBB
    opacity: i32,
    outline: i32,
    offset_x: i32, // crosshair position offset in pixels
    offset_y: i32,
    glow: i32,     // soft outer glow radius in pixels (0 = off)
    shadow: i32,   // drop shadow offset in pixels (0 = off)
    pixel_data: [u8; PIX_CELLS], // custom pixel crosshair (15x15), 0 empty / 1 main / 2 accent
    visible: bool,
    cursor_monitor: bool,
    target_process: String,
    bg_image: String,
    icon_image: String,
    palette: i32, // legacy theme index; superseded by theme_color
    theme_color: u32,
    custom_colors: [u32; 16],
    autostart: bool,
    start_minimized: bool,
    lang: String, // interface language code, e.g. "ru", "en", "zh"
}

impl Default for Config {
    fn default() -> Self {
        Config {
            style: 0, arm_len: 10, arm_len_v: 10, gap: 4, thickness: 2, dot: false, dot_radius: 3,
            circle: false, circle_radius: 30, rotation: 0, color: 0x00FFC0, opacity: 100,
            outline: 1, offset_x: 0, offset_y: 0, glow: 0, shadow: 0,
            pixel_data: default_pixels(),
            visible: true, cursor_monitor: false, target_process: String::new(),
            bg_image: String::new(), icon_image: String::new(), palette: 0, theme_color: DEFAULT_THEME,
            custom_colors: [EMPTY_CUST; 16],
            autostart: false, start_minimized: false, lang: "ru".to_string(),
        }
    }
}

fn clamp_cfg(c: &mut Config) {
    c.style = c.style.min(6);
    for v in c.pixel_data.iter_mut() { if *v > 2 { *v = 0; } }
    c.arm_len = c.arm_len.clamp(0, 150);
    c.arm_len_v = c.arm_len_v.clamp(0, 150);
    c.gap = c.gap.clamp(0, 100);
    c.thickness = c.thickness.clamp(1, 20);
    c.dot_radius = c.dot_radius.clamp(1, 24);
    c.circle_radius = c.circle_radius.clamp(4, 200);
    c.rotation = c.rotation.clamp(0, 180);
    c.opacity = c.opacity.clamp(10, 100);
    c.outline = c.outline.clamp(0, 6);
    c.offset_x = c.offset_x.clamp(-200, 200);
    c.offset_y = c.offset_y.clamp(-200, 200);
    c.glow = c.glow.clamp(0, 20);
    c.shadow = c.shadow.clamp(0, 12);
    c.color &= 0xFFFFFF;
    c.theme_color &= 0xFFFFFF;
}

const CFG_KEYS: [&str; 28] = [
    "style", "arm_len", "gap", "thickness", "dot", "dot_radius", "circle", "circle_radius",
    "rotation", "color", "opacity", "outline", "visible", "cursor_monitor", "target_process",
    "bg_image", "icon_image", "theme_color", "custom_colors", "autostart", "start_minimized", "lang",
    "arm_len_v", "offset_x", "offset_y", "glow", "shadow", "pixel_data",
];

// Sentinel for an empty slot in the user's saved colour cells (colours are 24-bit).
pub const EMPTY_CUST: u32 = 0x01000000;

// Base swatch matching the mint-teal ring of the app icon; its derived palette builds the default look.
pub const DEFAULT_THEME: u32 = 0x00FFC0;
// Old named themes mapped to the nearest swatch of the classic 48-colour palette.
const OLD_PALETTE_COLORS: [u32; 6] = [0x00FF80, 0x8080FF, 0xFF8040, 0xFF80C0, 0x0080FF, 0xFF8000];

fn config_path() -> PathBuf {
    match std::env::var("APPDATA") {
        Ok(appdata) if !appdata.is_empty() => PathBuf::from(appdata).join("Krossveil").join("config.ini"),
        _ => PathBuf::from("krossveil.ini"),
    }
}

fn load_config(path: &Path) -> Config {
    let mut c = Config::default();
    let mut old_pal: Option<i32> = None;
    let mut theme_seen = false;
    if let Ok(text) = fs::read_to_string(path) {
        for line in text.lines() {
            if let Some((k, v)) = line.split_once('=') {
                let k = k.trim();
                let v = v.trim();
                let b = v == "1" || v.eq_ignore_ascii_case("true");
                match k {
                    "style" => c.style = v.parse().unwrap_or(c.style),
                    "arm_len" => c.arm_len = v.parse().unwrap_or(c.arm_len),
                    "arm_len_v" => c.arm_len_v = v.parse().unwrap_or(c.arm_len_v),
                    "offset_x" => c.offset_x = v.parse().unwrap_or(c.offset_x),
                    "offset_y" => c.offset_y = v.parse().unwrap_or(c.offset_y),
                    "glow" => c.glow = v.parse().unwrap_or(c.glow),
                    "shadow" => c.shadow = v.parse().unwrap_or(c.shadow),
                    "pixel_data" => { if let Some(p) = pixels_from_str(v) { c.pixel_data = p; } }
                    "gap" => c.gap = v.parse().unwrap_or(c.gap),
                    "thickness" => c.thickness = v.parse().unwrap_or(c.thickness),
                    "dot" => c.dot = b,
                    "dot_radius" => c.dot_radius = v.parse().unwrap_or(c.dot_radius),
                    "circle" => c.circle = b,
                    "circle_radius" => c.circle_radius = v.parse().unwrap_or(c.circle_radius),
                    "rotation" => c.rotation = v.parse().unwrap_or(c.rotation),
                    "color" => c.color = v.trim_start_matches("0x").parse::<u32>().map(|x| x & 0xFFFFFF).unwrap_or(c.color),
                    "opacity" => c.opacity = v.parse().unwrap_or(c.opacity),
                    "outline" => c.outline = v.parse().unwrap_or(c.outline),
                    "visible" => c.visible = b,
                    "cursor_monitor" => c.cursor_monitor = b,
                    "target_process" => c.target_process = v.chars().filter(|ch| *ch != '\r' && *ch != '\n').collect(),
                    "bg_image" => c.bg_image = v.chars().filter(|ch| *ch != '\r' && *ch != '\n').collect(),
                    "icon_image" => c.icon_image = v.chars().filter(|ch| *ch != '\r' && *ch != '\n').collect(),
                    "theme_color" => {
                        if let Ok(x) = v.trim_start_matches("0x").trim_start_matches("0X").parse::<u32>() { c.theme_color = x & 0xFFFFFF; theme_seen = true; }
                    }
                    "custom_colors" => {
                        for (i, part) in v.split(',').take(16).enumerate() {
                            let p = part.trim();
                            if p.is_empty() || p == "-" { continue; }
                            if let Ok(x) = u32::from_str_radix(p.trim_start_matches("0x").trim_start_matches("0X"), 16) {
                                c.custom_colors[i] = x & 0xFFFFFF;
                            }
                        }
                    }
                    "palette" => old_pal = v.parse::<i32>().ok(),
                    "autostart" => c.autostart = b,
                    "start_minimized" => c.start_minimized = b,
                    "lang" => c.lang = v.chars().filter(|ch| ch.is_ascii_alphanumeric() || *ch == '-').take(8).collect(),
                    _ => {}
                }
            }
        }
    }
    if !theme_seen {
        if let Some(p) = old_pal { c.theme_color = OLD_PALETTE_COLORS[p.clamp(0, 5) as usize]; }
    }
    clamp_cfg(&mut c);
    c
}

fn save_config(app: &App) {
    let c = &app.cfg;
    let cust: Vec<String> = c.custom_colors.iter().map(|&x| {
        if x == EMPTY_CUST { "-".to_string() } else { format!("0x{:06X}", x & 0xFFFFFF) }
    }).collect();
    let vals = [
        format!("{}", c.style), format!("{}", c.arm_len), format!("{}", c.gap), format!("{}", c.thickness),
        format!("{}", c.dot as i32), format!("{}", c.dot_radius), format!("{}", c.circle as i32),
        format!("{}", c.circle_radius), format!("{}", c.rotation), format!("0x{:06X}", c.color),
        format!("{}", c.opacity), format!("{}", c.outline), format!("{}", c.visible as i32),
        format!("{}", c.cursor_monitor as i32), c.target_process.clone(),
        c.bg_image.clone(), c.icon_image.clone(), format!("0x{:06X}", c.theme_color), cust.join(","),
        format!("{}", c.autostart as i32), format!("{}", c.start_minimized as i32), c.lang.clone(),
        format!("{}", c.arm_len_v), format!("{}", c.offset_x), format!("{}", c.offset_y),
        format!("{}", c.glow), format!("{}", c.shadow), pixels_to_string(&c.pixel_data),
    ];
    let mut text = String::new();
    for i in 0..CFG_KEYS.len() {
        text.push_str(CFG_KEYS[i]);
        text.push('=');
        text.push_str(&vals[i]);
        text.push('\n');
    }
    if let Some(dir) = app.path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let _ = fs::write(&app.path, text);
}

// ---------- presets: named snapshots of the crosshair settings ----------
#[derive(Clone, Debug)]
pub struct Preset {
    pub name: String,
    pub style: usize, pub arm_len: i32, pub arm_len_v: i32, pub gap: i32, pub thickness: i32,
    pub dot: bool, pub dot_radius: i32, pub circle: bool, pub circle_radius: i32,
    pub rotation: i32, pub color: u32, pub opacity: i32, pub outline: i32,
    pub offset_x: i32, pub offset_y: i32, pub glow: i32, pub shadow: i32,
    pub pixel_data: [u8; PIX_CELLS],
}
impl Preset {
    fn from_cfg(name: &str, c: &Config) -> Preset {
        Preset { name: name.to_string(), style: c.style, arm_len: c.arm_len, arm_len_v: c.arm_len_v,
                 gap: c.gap, thickness: c.thickness, dot: c.dot, dot_radius: c.dot_radius,
                 circle: c.circle, circle_radius: c.circle_radius, rotation: c.rotation,
                 color: c.color, opacity: c.opacity, outline: c.outline,
                 offset_x: c.offset_x, offset_y: c.offset_y, glow: c.glow, shadow: c.shadow,
                 pixel_data: c.pixel_data }
    }
    fn apply_to(&self, c: &mut Config) {
        c.style = self.style; c.arm_len = self.arm_len; c.arm_len_v = self.arm_len_v; c.gap = self.gap;
        c.thickness = self.thickness; c.dot = self.dot; c.dot_radius = self.dot_radius;
        c.circle = self.circle; c.circle_radius = self.circle_radius; c.rotation = self.rotation;
        c.color = self.color; c.opacity = self.opacity; c.outline = self.outline;
        c.offset_x = self.offset_x; c.offset_y = self.offset_y; c.glow = self.glow; c.shadow = self.shadow;
        c.pixel_data = self.pixel_data;
    }
}

fn presets_path() -> PathBuf {
    config_path().with_file_name("presets.ini")
}

fn clean_preset_name(s: &str) -> String {
    let out: String = s.chars().filter(|ch| *ch != '|' && *ch != '\r' && *ch != '\n')
        .take(24).collect();
    out.trim().to_string()
}

fn load_presets() -> Vec<Preset> {
    let mut out = Vec::new();
    let text = match fs::read_to_string(presets_path()) { Ok(t) => t, Err(_) => return out };
    for line in text.lines() {
        let f: Vec<&str> = line.split('|').collect();
        if f.len() < 13 { continue; }
        let name = clean_preset_name(f[0]);
        if name.is_empty() { continue; }
        let num = |i: usize, d: i32| f[i].trim().parse::<i32>().unwrap_or(d);
        let flag = |i: usize| f[i].trim() == "1" || f[i].trim().eq_ignore_ascii_case("true");
        let hex = f[10].trim().trim_start_matches("0x").trim_start_matches("0X");
        let color = u32::from_str_radix(hex, 16).map(|x| x & 0xFFFFFF).unwrap_or(0x00FFC0);
        let arm_len = num(2, 10);
        out.push(Preset {
            name, style: num(1, 0).clamp(0, 6) as usize, arm_len, gap: num(3, 4),
            arm_len_v: if f.len() > 13 { num(13, arm_len) } else { arm_len },
            thickness: num(4, 2), dot: flag(5), dot_radius: num(6, 3), circle: flag(7),
            circle_radius: num(8, 30), rotation: num(9, 0), color, opacity: num(11, 100),
            outline: num(12, 1),
            offset_x: if f.len() > 14 { num(14, 0) } else { 0 },
            offset_y: if f.len() > 15 { num(15, 0) } else { 0 },
            glow: if f.len() > 16 { num(16, 0) } else { 0 },
            shadow: if f.len() > 17 { num(17, 0) } else { 0 },
            pixel_data: if f.len() > 18 { pixels_from_str(f[18].trim()).unwrap_or_else(default_pixels) } else { default_pixels() },
        });
    }
    out
}

fn save_presets(list: &[Preset]) {
    let mut text = String::new();
    for p in list {
        text.push_str(&format!("{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|0x{:06X}|{}|{}|{}|{}|{}|{}|{}|{}\n",
            clean_preset_name(&p.name), p.style, p.arm_len, p.gap, p.thickness,
            p.dot as i32, p.dot_radius, p.circle as i32, p.circle_radius, p.rotation,
            p.color & 0xFFFFFF, p.opacity, p.outline,
            p.arm_len_v, p.offset_x, p.offset_y, p.glow, p.shadow, pixels_to_string(&p.pixel_data)));
    }
    let path = presets_path();
    if let Some(dir) = path.parent() { let _ = fs::create_dir_all(dir); }
    let _ = fs::write(path, text);
}

thread_local! {
    static PRESETS: RefCell<Vec<Preset>> = RefCell::new(load_presets());
}

pub fn presets_list() -> Vec<Preset> {
    PRESETS.with(|p| p.borrow().clone())
}

pub fn presets_count() -> usize {
    PRESETS.with(|p| p.borrow().len())
}

// Saving under an existing name overwrites that preset instead of duplicating it.
pub fn preset_add(name: &str) {
    let name = clean_preset_name(name);
    if name.is_empty() { return; }
    let cfg = APP.with(|c| c.try_borrow().ok().map(|a| a.cfg.clone()));
    let cfg = match cfg { Some(c) => c, None => return };
    let p = Preset::from_cfg(&name, &cfg);
    PRESETS.with(|ps| {
        let mut v = ps.borrow_mut();
        if let Some(pos) = v.iter().position(|x| x.name.eq_ignore_ascii_case(&name)) {
            v[pos] = p;
        } else {
            v.push(p);
        }
        save_presets(&v);
    });
    ui::invalidate_settings();
}

pub fn preset_apply(i: usize) {
    let p = PRESETS.with(|ps| ps.borrow().get(i).cloned());
    if let Some(p) = p {
        APP.with(|c| if let Ok(mut a) = c.try_borrow_mut() {
            p.apply_to(&mut a.cfg);
            clamp_cfg(&mut a.cfg);
            save_config(&a);
            update_overlay(&mut a);
        });
        ui::invalidate_settings();
    }
}

pub fn preset_delete(i: usize) {
    PRESETS.with(|ps| {
        let mut v = ps.borrow_mut();
        if i < v.len() { v.remove(i); save_presets(&v); }
    });
    ui::invalidate_settings();
}

// ---------- app state ----------
#[derive(Clone)]
struct ProcEntry {
    pid: u32,
    exe: String,
    title: String,
    hwnd: HWND,
}

struct App {
    cfg: Config,
    path: PathBuf,
    overlay: HWND,
    settings: HWND,
    preview: HWND,
    font: HFONT,
    swatch_brush: HBRUSH,
    last_center: (i32, i32),
    shown: bool,
    procs: Vec<ProcEntry>,
    target_pid: u32,
    target_hwnd: HWND,
}

impl App {
    fn new() -> App {
        let path = config_path();
        let cfg = load_config(&path);
        ui::set_lang_code(&cfg.lang);
        let face = w("Segoe UI");
        unsafe {
            let font = CreateFontW(-dpx(12), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr());
            let swatch_brush = CreateSolidBrush(bgr_swap(cfg.color));
            App {
                cfg, path, overlay: ptr::null_mut(), settings: ptr::null_mut(), preview: ptr::null_mut(), font,
                swatch_brush, last_center: (i32::MIN, i32::MIN),
                shown: false, procs: Vec::new(), target_pid: 0, target_hwnd: ptr::null_mut(),
            }
        }
    }
}

thread_local! {
    static APP: RefCell<App> = RefCell::new(App::new());
}

// ---------- crosshair rendering ----------
#[inline]
fn sd_box(px: f32, py: f32, cx: f32, cy: f32, hx: f32, hy: f32) -> f32 {
    let dx = (px - cx).abs() - hx;
    let dy = (py - cy).abs() - hy;
    let ox = dx.max(0.0);
    let oy = dy.max(0.0);
    (ox * ox + oy * oy).sqrt() + dx.max(dy).min(0.0)
}

fn render_crosshair(cfg: &Config) -> (i32, Vec<u32>) { render_crosshair_ex(cfg, 1.0) }

// zf > 1 renders the same crosshair magnified by an integer factor (for the on-screen preview).
fn render_crosshair_ex(cfg: &Config, zf: f32) -> (i32, Vec<u32>) {
    // style: 0 cross, 1 diagonal cross (X), 2 T-shape, 3 no arms, 4 corner brackets, 5 diamond, 6 custom pixels
    let style = cfg.style.min(6) as i32;
    let pixel_mode = style == 6;
    let has_arm_x = cfg.arm_len > 0;
    let has_arm_y = cfg.arm_len_v > 0;
    let arms_on = (style <= 2) && (has_arm_x || has_arm_y);
    let corners_on = (style == 4) && (has_arm_x || has_arm_y);
    let diamond_on = (style == 5) && (has_arm_x || has_arm_y);
    let dot_on = !pixel_mode && cfg.dot && cfg.dot_radius > 0;
    let circle_on = !pixel_mode && cfg.circle && cfg.circle_radius > 0;
    let t = cfg.thickness.max(1) as f32 * zf;
    let ht = t * 0.5;
    let outline = if pixel_mode { 0.0 } else { cfg.outline.clamp(0, 6) as f32 * zf };
    let op = cfg.opacity.clamp(10, 100) as f32 / 100.0;
    let arm_x = cfg.arm_len.max(0) as f32 * zf;
    let arm_y = cfg.arm_len_v.max(0) as f32 * zf;
    let gap = cfg.gap.max(0) as f32 * zf;
    let dot_r = cfg.dot_radius.max(0) as f32 * zf;
    let circ_r = cfg.circle_radius.max(0) as f32 * zf;
    let offx = cfg.offset_x.clamp(-200, 200) as f32 * zf;
    let offy = cfg.offset_y.clamp(-200, 200) as f32 * zf;
    let glow = cfg.glow.clamp(0, 20) as f32 * zf;
    let shadow = cfg.shadow.clamp(0, 12) as f32 * zf;
    let rot = cfg.rotation as f32 + if style == 1 { 45.0 } else { 0.0 };
    let (sin_a, cos_a) = rot.to_radians().sin_cos();
    let cr = ((cfg.color >> 16) & 0xFF) as f32;
    let cg = ((cfg.color >> 8) & 0xFF) as f32;
    let cb = (cfg.color & 0xFF) as f32;
    let cell = t;
    let half_cells = PIX_N as f32 * 0.5;

    let mut ext0 = 0.0f32;
    if arms_on {
        ext0 = ext0.max(gap + arm_x).max(gap + arm_y);
    }
    if corners_on {
        ext0 = ext0.max((gap + arm_x).hypot(gap + arm_y));
    }
    if diamond_on {
        ext0 = ext0.max(gap + arm_x).max(gap + arm_y);
    }
    if pixel_mode {
        // the grid always keeps the same size, so the preview does not jump when painting
        ext0 = half_cells * cell;
    }
    if circle_on { ext0 = ext0.max(circ_r + ht); }
    if dot_on { ext0 = ext0.max(dot_r); }
    let ext = ext0 + (if pixel_mode { 0.0 } else { ht }) + outline + glow + shadow + 2.0 + offx.abs().max(offy.abs());
    let ext_i = (ext.ceil() as i32).clamp(8, 760);
    let size = ext_i * 2;
    let half = size as f32 * 0.5;

    // Which body colour the last shape_sd() call hit: 1 = main colour, 2 = white accent (pixel mode).
    let cur_tone = std::cell::Cell::<u8>::new(1);

    // Signed distance to the reticle at shape-space coordinates (origin = reticle centre).
    let shape_sd = |sx: f32, sy: f32| -> f32 {
        let mut sd = f32::INFINITY;
        let mut tone = 1u8;
        if pixel_mode {
            if sx > -half_cells * cell && sx < half_cells * cell
                && sy > -half_cells * cell && sy < half_cells * cell {
                let qx = (sx / cell + half_cells).floor() as i32;
                let qy = (sy / cell + half_cells).floor() as i32;
                if qx >= 0 && qy >= 0 && (qx as usize) < PIX_N && (qy as usize) < PIX_N {
                    let v = cfg.pixel_data[qy as usize * PIX_N + qx as usize];
                    if v != 0 {
                        tone = v;
                        let ccx = (qx as f32 + 0.5 - half_cells) * cell;
                        let ccy = (qy as f32 + 0.5 - half_cells) * cell;
                        sd = sd_box(sx, sy, ccx, ccy, cell * 0.5, cell * 0.5);
                    }
                }
            }
            cur_tone.set(tone);
            return sd;
        }
        cur_tone.set(1);
        let rotate = arms_on || corners_on || diamond_on;
        let (rx, ry) = if rotate {
            (sx * cos_a + sy * sin_a, -sx * sin_a + sy * cos_a)
        } else { (sx, sy) };
        if arms_on {
            if arm_x > 0.0 {
                let c_arm = gap + arm_x * 0.5;
                let h_arm = arm_x * 0.5;
                sd = sd.min(sd_box(rx, ry, c_arm, 0.0, h_arm, ht));
                sd = sd.min(sd_box(rx, ry, -c_arm, 0.0, h_arm, ht));
            }
            if arm_y > 0.0 {
                let c_arm = gap + arm_y * 0.5;
                let h_arm = arm_y * 0.5;
                sd = sd.min(sd_box(rx, ry, 0.0, c_arm, ht, h_arm));
                if style != 2 { sd = sd.min(sd_box(rx, ry, 0.0, -c_arm, ht, h_arm)); }
            }
        } else if corners_on {
            // four L-shaped corner brackets reaching inward from the corners of the bounds
            let hx = gap + arm_x;
            let hy = gap + arm_y;
            if arm_x > 0.0 {
                let cx = (gap + hx) * 0.5;
                let hw = arm_x * 0.5;
                let yy = if arm_y > 0.0 { hy } else { gap };
                sd = sd.min(sd_box(rx, ry, cx, yy, hw, ht));
                sd = sd.min(sd_box(rx, ry, -cx, yy, hw, ht));
                sd = sd.min(sd_box(rx, ry, cx, -yy, hw, ht));
                sd = sd.min(sd_box(rx, ry, -cx, -yy, hw, ht));
            }
            if arm_y > 0.0 {
                let cy = (gap + hy) * 0.5;
                let hh = arm_y * 0.5;
                let xx = if arm_x > 0.0 { hx } else { gap };
                sd = sd.min(sd_box(rx, ry, xx, cy, ht, hh));
                sd = sd.min(sd_box(rx, ry, -xx, cy, ht, hh));
                sd = sd.min(sd_box(rx, ry, xx, -cy, ht, hh));
                sd = sd.min(sd_box(rx, ry, -xx, -cy, ht, hh));
            }
        } else if diamond_on {
            // rhombus outline with half-diagonals (gap + arm_x, gap + arm_y)
            let a = (gap + arm_x).max(1.0);
            let b = (gap + arm_y).max(1.0);
            let f = rx.abs() / a + ry.abs() / b - 1.0;
            let g = (1.0 / (a * a) + 1.0 / (b * b)).sqrt();
            sd = sd.min(f / g - ht);
        }
        let len = (sx * sx + sy * sy).sqrt();
        if dot_on { sd = sd.min(len - dot_r); }
        if circle_on { sd = sd.min((len - circ_r).abs() - ht); }
        sd
    };

    let mut data = vec![0u32; (size * size) as usize];
    let cut = outline + glow + 2.0;
    let sh_max = shadow * 1.5 + cut;
    for y in 0..size {
        for x in 0..size {
            let px = x as f32 + 0.5 - half - offx;
            let py = y as f32 + 0.5 - half - offy;
            let sd = shape_sd(px, py);
            let tone = cur_tone.get();
            if !sd.is_finite() || sd > cut + shadow * 2.0 { continue; }
            let (br, bg, bb) = if tone == 2 { (255.0, 255.0, 255.0) } else { (cr, cg, cb) };
            let mut pr = 0.0f32; let mut pg = 0.0f32; let mut pb = 0.0f32; let mut pa = 0.0f32;

            // 1) drop shadow (black silhouette shifted down-right)
            if shadow > 0.0 {
                let ssd = shape_sd(px - shadow, py - shadow);
                if ssd <= sh_max + 1.0 && ssd.is_finite() {
                    let cov = (0.5 - (ssd - outline)).clamp(0.0, 1.0);
                    let a = cov * op * 0.55;
                    if a > 0.0 { pa = a; } // black: premultiplied colour stays 0
                }
                // restore the tone of the unshifted sample for the layers below
                cur_tone.set(tone);
            }
            // 2) soft outer glow in the main crosshair colour
            if glow > 0.0 {
                let d = sd - outline;
                if d < glow {
                    let g = (1.0 - d.max(0.0) / glow).powi(2) * op * 0.65;
                    if g > 0.0 {
                        let a = g.clamp(0.0, 1.0);
                        let inv = 1.0 - a;
                        pr = cr * a + pr * inv;
                        pg = cg * a + pg * inv;
                        pb = cb * a + pb * inv;
                        pa = a + pa * inv;
                    }
                }
            }
            // 3) black outline around the shape (classic shapes only)
            if outline > 0.0 {
                let cov = (0.5 - (sd - outline)).clamp(0.0, 1.0);
                let a = cov * op;
                if a > 0.0 {
                    let inv = 1.0 - a;
                    pr *= inv; pg *= inv; pb *= inv;
                    pa = a + pa * inv;
                }
            }
            // 4) crosshair body (for pixel art: main colour for 1, white for 2)
            let cov = (0.5 - sd).clamp(0.0, 1.0);
            if cov > 0.0 {
                let a = cov * op;
                let inv = 1.0 - a;
                pr = br * a + pr * inv;
                pg = bg * a + pg * inv;
                pb = bb * a + pb * inv;
                pa = a + pa * inv;
            }
            if pa <= 0.001 { continue; }
            let r8 = pr.round().clamp(0.0, 255.0) as u32;
            let g8 = pg.round().clamp(0.0, 255.0) as u32;
            let b8 = pb.round().clamp(0.0, 255.0) as u32;
            let al = (pa * 255.0).round().clamp(0.0, 255.0) as u32;
            // premultiplied BGRA, little-endian u32: A R G B
            data[(y * size + x) as usize] = (al << 24) | (r8 << 16) | (g8 << 8) | b8;
        }
    }
    (size, data)
}

fn monitor_center(cursor: bool) -> (i32, i32) {
    unsafe {
        let hmon = if cursor {
            let mut p = POINT { x: 0, y: 0 };
            GetCursorPos(&mut p);
            MonitorFromPoint(p, 2) // MONITOR_DEFAULTTONEAREST
        } else {
            MonitorFromPoint(POINT { x: 0, y: 0 }, 1) // MONITOR_DEFAULTTOPRIMARY
        };
        let mut mi: MONITORINFO = zeroed();
        mi.cbSize = size_of::<MONITORINFO>() as u32;
        if !hmon.is_null() && GetMonitorInfoW(hmon, &mut mi) != 0 {
            ((mi.rcMonitor.left + mi.rcMonitor.right) / 2, (mi.rcMonitor.top + mi.rcMonitor.bottom) / 2)
        } else {
            (GetSystemMetrics(0) / 2, GetSystemMetrics(1) / 2)
        }
    }
}

fn process_exe(pid: u32) -> Option<String> {
    unsafe {
        let h = OpenProcess(0x1000, 0, pid); // PROCESS_QUERY_LIMITED_INFORMATION
        if h.is_null() { return None; }
        let mut buf = vec![0u16; 1024];
        let mut sz = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut sz);
        CloseHandle(h);
        if ok == 0 || sz == 0 { return None; }
        let path = String::from_utf16_lossy(&buf[..sz as usize]);
        if path.is_empty() { None } else { Some(path) }
    }
}

fn proc_matches(e: &ProcEntry, target: &str) -> bool {
    if target.is_empty() { return false; }
    if e.exe.eq_ignore_ascii_case(target) { return true; }
    if !target.contains('\\') {
        let name = e.exe.rsplit('\\').next().unwrap_or("");
        return !name.is_empty() && name.eq_ignore_ascii_case(target);
    }
    false
}

unsafe extern "system" fn enum_proc(hwnd: HWND, lp: LPARAM) -> BOOL {
    let list = &mut *(lp as *mut Vec<ProcEntry>);
    if IsWindowVisible(hwnd) == 0 { return 1; }
    if IsIconic(hwnd) != 0 { return 1; }
    let ex = GetWindowLongW(hwnd, -20); // GWL_EXSTYLE
    if ex & 0x80 != 0 { return 1; } // WS_EX_TOOLWINDOW
    let mut pid: u32 = 0;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if pid == 0 || pid == GetCurrentProcessId() { return 1; }
    if list.iter().any(|e| e.pid == pid) { return 1; }
    let len = GetWindowTextLengthW(hwnd);
    if len <= 0 { return 1; }
    let mut buf = vec![0u16; (len + 1) as usize];
    let n = GetWindowTextW(hwnd, buf.as_mut_ptr(), len + 1);
    if n <= 0 { return 1; }
    let title = String::from_utf16_lossy(&buf[..n as usize]);
    let exe = process_exe(pid).unwrap_or_else(|| "unknown".to_string());
    list.push(ProcEntry { pid, exe, title, hwnd });
    1
}

fn enum_windows() -> Vec<ProcEntry> {
    let mut list: Vec<ProcEntry> = Vec::new();
    unsafe {
        EnumWindows(Some(enum_proc), &mut list as *mut Vec<ProcEntry> as isize);
    }
    list
}

fn resolve_target(app: &mut App) -> Option<(i32, i32)> {
    // empty target => no crosshair at all: the overlay lives only on the selected process
    if app.cfg.target_process.is_empty() {
        app.target_pid = 0;
        app.target_hwnd = ptr::null_mut();
        return None;
    }
    let mut hwnd = app.target_hwnd;
    let mut valid = false;
    unsafe {
        if !hwnd.is_null() && IsWindow(hwnd) != 0 && IsWindowVisible(hwnd) != 0 && IsIconic(hwnd) == 0 {
            let mut pid: u32 = 0;
            GetWindowThreadProcessId(hwnd, &mut pid);
            valid = pid != 0 && pid == app.target_pid;
        }
    }
    if !valid {
        let list = enum_windows();
        let mut found: Option<ProcEntry> = None;
        if app.target_pid != 0 {
            found = list.iter().find(|e| e.pid == app.target_pid && proc_matches(e, &app.cfg.target_process)).cloned();
        }
        if found.is_none() {
            found = list.iter().find(|e| proc_matches(e, &app.cfg.target_process)).cloned();
        }
        match found {
            Some(e) => {
                // migrate legacy exe-name binding to the full image path so the binding survives reboots and PID changes
                if !app.cfg.target_process.eq_ignore_ascii_case(&e.exe) {
                    app.cfg.target_process = e.exe.clone();
                    save_config(app);
                }
                app.target_hwnd = e.hwnd;
                app.target_pid = e.pid;
                hwnd = e.hwnd;
            }
            None => {
                app.target_pid = 0;
                app.target_hwnd = ptr::null_mut();
                return None;
            }
        }
    }
    unsafe {
        if IsIconic(hwnd) != 0 { return None; }
        let fg = GetForegroundWindow();
        let mut fg_pid: u32 = 0;
        if !fg.is_null() {
            GetWindowThreadProcessId(fg, &mut fg_pid);
        }
        // strict binding: draw only while the foreground window belongs to the selected process
        if fg_pid == 0 || fg_pid != app.target_pid {
            return None;
        }
        let mut rc: RECT = zeroed();
        if GetClientRect(hwnd, &mut rc) == 0 { return None; }
        let cw = rc.right - rc.left;
        let ch = rc.bottom - rc.top;
        if cw <= 0 || ch <= 0 { return None; }
        let mut pt = POINT { x: 0, y: 0 };
        if ClientToScreen(hwnd, &mut pt) == 0 { return None; }
        Some((pt.x + cw / 2, pt.y + ch / 2))
    }
}

fn populate_proc_combo(app: &mut App) {
    if app.settings.is_null() { return; }
    let mut list = enum_windows();
    if app.cfg.target_process.is_empty() {
        app.target_pid = 0;
        app.target_hwnd = ptr::null_mut();
    } else {
        if !list.iter().any(|e| e.exe.eq_ignore_ascii_case(&app.cfg.target_process)) {
            list.push(ProcEntry {
                pid: 0, exe: app.cfg.target_process.clone(),
                title: "не запущен".to_string(), hwnd: ptr::null_mut(),
            });
        }
        // re-bind pid/hwnd if we only know the exe name
        let want_pid = app.target_pid;
        let chosen = list.iter().find(|e| {
            e.pid != 0 && e.exe.eq_ignore_ascii_case(&app.cfg.target_process)
                && (want_pid == 0 || e.pid == want_pid)
        }).or_else(|| list.iter().find(|e| e.pid != 0 && e.exe.eq_ignore_ascii_case(&app.cfg.target_process)));
        if let Some(e) = chosen {
            app.target_pid = e.pid;
            app.target_hwnd = e.hwnd;
        }
    }
    let mut sel: usize = 0;
    if !app.cfg.target_process.is_empty() {
        if let Some(pos) = app.procs.iter().position(|e| e.pid == app.target_pid && e.pid != 0
            && e.exe.eq_ignore_ascii_case(&app.cfg.target_process)) {
            sel = pos + 1;
        }
    }
    app.procs = list;
    if sel == 0 && !app.cfg.target_process.is_empty() {
        if let Some(pos) = app.procs.iter().position(|e| e.exe.eq_ignore_ascii_case(&app.cfg.target_process)) {
            sel = pos + 1;
        }
    }
    let p = app.settings;
    unsafe {
        let cb = GetDlgItem(p, IDC_PROC);
        SendMessageW(cb, CB_RESETCONTENT, 0, 0);
        let s0 = w("Весь экран (центр монитора)");
        SendMessageW(cb, CB_ADDSTRING, 0, s0.as_ptr() as isize);
        for e in app.procs.iter() {
            let s = w(&format!("{} (PID {}) — {}", e.exe, e.pid, e.title));
            SendMessageW(cb, CB_ADDSTRING, 0, s.as_ptr() as isize);
        }
        SendMessageW(cb, CB_SETDROPPEDWIDTH, dpx(640) as usize, 0);
        SendMessageW(cb, CB_SETCURSEL, sel, 0);
    }
}

fn update_overlay(app: &mut App) {
    preview_sync(&app.cfg);
    let hwnd = app.overlay;
    if hwnd.is_null() { return; }
    let cfg = app.cfg.clone();
    if !cfg.visible {
        app.shown = false;
        unsafe { ShowWindow(hwnd, SW_HIDE); }
        return;
    }
    let (cx, cy) = match resolve_target(app) {
        Some(c) => c,
        None => {
            app.shown = false;
            unsafe { ShowWindow(hwnd, SW_HIDE); }
            return;
        }
    };
    app.last_center = (cx, cy);
    let (size, pixels) = render_crosshair(&cfg);
    unsafe {
        let memdc = CreateCompatibleDC(ptr::null_mut());
        if memdc.is_null() { return; }
        let mut bmi: BITMAPINFO = zeroed();
        bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = size;
        bmi.bmiHeader.biHeight = -size;
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = 0;
        let mut bits: *mut c_void = ptr::null_mut();
        let bmp = CreateDIBSection(memdc, &bmi, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0);
        if bmp.is_null() || bits.is_null() {
            DeleteDC(memdc);
            return;
        }
        let old = SelectObject(memdc, bmp);
        ptr::copy_nonoverlapping(pixels.as_ptr(), bits as *mut u32, pixels.len());
        let dst = POINT { x: cx - size / 2, y: cy - size / 2 };
        let sz = SIZE { cx: size, cy: size };
        let src = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION { BlendOp: 0, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: 1 };
        SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        UpdateLayeredWindow(hwnd, ptr::null_mut(), &dst, &sz, memdc, &src, 0, &blend, ULW_ALPHA);
        SelectObject(memdc, old);
        DeleteObject(bmp);
        DeleteDC(memdc);
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        app.shown = true;
    }
}

// ---------- on-screen live crosshair preview ----------
// A click-through layered panel beside the settings window showing the crosshair rendered by
// ui::render_preview_bitmap — the very same bitmap the in-window preview box draws, so the
// pixel proportions (1:1 real pixels, or scaled down to the box half-size) are identical.

struct PreviewState { hwnd: HWND, owner: HWND, cfg: Config, open: bool }
thread_local! {
    static PREVIEW: RefCell<PreviewState> = RefCell::new(PreviewState { hwnd: ptr::null_mut(), owner: ptr::null_mut(), cfg: Config::default(), open: false });
}

pub fn preview_attach(hwnd: HWND, owner: HWND, cfg: &Config) {
    PREVIEW.with(|p| { let mut s = p.borrow_mut(); s.hwnd = hwnd; s.owner = owner; s.cfg = cfg.clone(); });
}
pub fn preview_sync(cfg: &Config) {
    PREVIEW.with(|p| { p.borrow_mut().cfg = cfg.clone(); });
}
// The scene preview panel is opened by the "ПРЕДПРОСМОТР" button in the preview box.
pub fn preview_is_open() -> bool {
    PREVIEW.with(|p| p.borrow().open)
}
pub fn set_screen_preview_open(open: bool) {
    PREVIEW.with(|p| { p.borrow_mut().open = open; });
}

// Attached panel: same lifetime as the settings window (owner), docked right next to it or,
// if there is no room on the right, to its left. It is painted by ui::screen_preview_proc.
pub fn refresh_screen_preview() {
    let (hwnd, settings, open) = PREVIEW.with(|p| { let s = p.borrow(); (s.hwnd, s.owner, s.open) });
    if hwnd.is_null() { return; }
    unsafe {
        if IsWindow(hwnd) == 0 || IsWindow(settings) == 0 { return; }
        let visible = open && IsWindowVisible(settings) != 0 && IsIconic(settings) == 0;
        if !visible {
            ShowWindow(hwnd, SW_HIDE);
            return;
        }
        let w = dpx(300);
        let h = dpx(512);
        let mut sr: RECT = zeroed();
        GetWindowRect(settings, &mut sr);
        let sw = GetSystemMetrics(0);
        let sh = GetSystemMetrics(1);
        let gap = dpx(10);
        let mut px = sr.right + gap;
        if px + w > sw { px = sr.left - gap - w; }
        if px < 0 { px = (sw - w).max(0); }
        let py = (sr.top + dpx(36)).clamp(0, (sh - h).max(0));
        SetWindowPos(hwnd, HWND_TOPMOST, px, py, w, h, SWP_NOACTIVATE | SWP_SHOWWINDOW);
        // owned windows obey their owner's z-order; bring the panel back above it after docking
        InvalidateRect(hwnd, ptr::null(), 0);
    }
}

// ---------- settings controls ----------
unsafe fn make_ctrl(parent: HWND, class: &str, text: &str, style: u32, id: i32,
                    x: i32, y: i32, ww: i32, hh: i32, font: HFONT) -> HWND {
    let cls = w(class);
    let txt = w(text);
    let h = CreateWindowExW(0, cls.as_ptr(), txt.as_ptr(), style, dpx(x), dpx(y), dpx(ww), dpx(hh),
                            parent, id as usize as HMENU, GetModuleHandleW(ptr::null()), ptr::null_mut());
    if !h.is_null() && !font.is_null() {
        SendMessageW(h, WM_SETFONT, font as usize, 1);
    }
    h
}

unsafe fn set_label(parent: HWND, id: i32, text: &str) {
    let h = GetDlgItem(parent, id);
    if !h.is_null() {
        let t = w(text);
        SetWindowTextW(h, t.as_ptr());
    }
}

fn create_controls(app: &mut App) {
    let p = app.settings;
    let f = app.font;
    unsafe {
        // process selector row
        make_ctrl(p, "STATIC", "Процесс:", WS_CHILD | WS_VISIBLE, 0, 16, 18, 130, 20, f);
        make_ctrl(p, "COMBOBOX", "", WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_VSCROLL | CBS_DROPDOWNLIST,
                  IDC_PROC, 150, 14, 220, 320, f);
        make_ctrl(p, "BUTTON", "Обновить", WS_CHILD | WS_VISIBLE | WS_TABSTOP, IDC_BTN_REFRESH, 378, 14, 78, 24, f);

        make_ctrl(p, "STATIC", "Стиль прицела:", WS_CHILD | WS_VISIBLE, 0, 16, 54, 130, 20, f);
        let combo = make_ctrl(p, "COMBOBOX", "", WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_VSCROLL | CBS_DROPDOWNLIST,
                              IDC_STYLE, 150, 50, 250, 220, f);
        for s in STYLES.iter() {
            let sw = w(s);
            SendMessageW(combo, CB_ADDSTRING, 0, sw.as_ptr() as isize);
        }
        let sliders: [(&str, i32, i32, i32, i32); 8] = [
            ("Длина лучей, px", IDC_ARM, 0, 150, 82),
            ("Зазор, px", IDC_GAP, 0, 100, 112),
            ("Толщина, px", IDC_THICK, 1, 20, 142),
            ("Радиус точки, px", IDC_DOTR, 1, 24, 172),
            ("Радиус круга, px", IDC_CIRCR, 4, 200, 202),
            ("Поворот, °", IDC_ROT, 0, 180, 232),
            ("Прозрачность, %", IDC_OPAC, 10, 100, 262),
            ("Обводка, px (0 — нет)", IDC_OUTLINE, 0, 6, 292),
        ];
        for (label, id, min, max, y) in sliders.iter() {
            make_ctrl(p, "STATIC", label, WS_CHILD | WS_VISIBLE, 0, 16, y + 4, 136, 20, f);
            let tb = make_ctrl(p, "msctls_trackbar32", "", WS_CHILD | WS_VISIBLE | WS_TABSTOP | TBS_HORZ,
                               *id, 156, *y, 186, 26, f);
            SendMessageW(tb, TBM_SETRANGEMIN, 0, *min as isize);
            SendMessageW(tb, TBM_SETRANGEMAX, 1, *max as isize);
            make_ctrl(p, "STATIC", "0", WS_CHILD | WS_VISIBLE, *id + VAL_OFFSET, 348, y + 4, 60, 20, f);
        }
        make_ctrl(p, "BUTTON", "Точка в центре", WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX, IDC_CHK_DOT, 16, 326, 130, 22, f);
        make_ctrl(p, "BUTTON", "Круг", WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX, IDC_CHK_CIRCLE, 150, 326, 85, 22, f);
        make_ctrl(p, "BUTTON", "Прицел виден", WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX, IDC_CHK_VISIBLE, 245, 326, 150, 22, f);
        make_ctrl(p, "BUTTON", "Монитор под курсором", WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX, IDC_CHK_CURSOR, 16, 352, 260, 22, f);

        make_ctrl(p, "BUTTON", "Цвет…", WS_CHILD | WS_VISIBLE | WS_TABSTOP, IDC_BTN_COLOR, 16, 386, 96, 28, f);
        make_ctrl(p, "STATIC", "", WS_CHILD | WS_VISIBLE | SS_SUNKEN, IDC_SWATCH, 120, 390, 44, 20, f);
        make_ctrl(p, "BUTTON", "Сброс", WS_CHILD | WS_VISIBLE | WS_TABSTOP, IDC_BTN_RESET, 180, 386, 96, 28, f);
        make_ctrl(p, "BUTTON", "Закрыть", WS_CHILD | WS_VISIBLE | WS_TABSTOP, IDC_BTN_CLOSE, 286, 386, 96, 28, f);
        make_ctrl(p, "STATIC", "F8 — скрыть/показать прицел, F9 — открыть настройки.\r\nПрицел рисуется над окном выбранного процесса, пока оно активно.\r\nИзменения применяются и сохраняются автоматически.",
                  WS_CHILD | WS_VISIBLE, 0, 16, 420, 440, 46, f);
    }
    populate_proc_combo(app);
}

fn set_swatch_brush(app: &mut App) {
    unsafe {
        if !app.swatch_brush.is_null() {
            DeleteObject(app.swatch_brush);
        }
        app.swatch_brush = CreateSolidBrush(bgr_swap(app.cfg.color));
        if !app.settings.is_null() {
            InvalidateRect(GetDlgItem(app.settings, IDC_SWATCH), ptr::null(), 1);
        }
    }
}

fn update_labels(app: &App) {
    let p = app.settings;
    if p.is_null() { return; }
    let c = &app.cfg;
    let items = [
        (IDC_ARM + VAL_OFFSET, c.arm_len), (IDC_GAP + VAL_OFFSET, c.gap),
        (IDC_THICK + VAL_OFFSET, c.thickness), (IDC_DOTR + VAL_OFFSET, c.dot_radius),
        (IDC_CIRCR + VAL_OFFSET, c.circle_radius), (IDC_ROT + VAL_OFFSET, c.rotation),
        (IDC_OPAC + VAL_OFFSET, c.opacity), (IDC_OUTLINE + VAL_OFFSET, c.outline),
    ];
    for (id, val) in items.iter() {
        unsafe { set_label(p, *id, &val.to_string()); }
    }
}

fn sync_controls(app: &mut App) {
    if app.settings.is_null() { return; }
    let p = app.settings;
    let c = app.cfg.clone();
    unsafe {
        SendMessageW(GetDlgItem(p, IDC_STYLE), CB_SETCURSEL, c.style, 0);
        let set_pos = |id: i32, v: i32| unsafe {
            SendMessageW(GetDlgItem(p, id), TBM_SETPOS, 1, v as isize);
        };
        set_pos(IDC_ARM, c.arm_len);
        set_pos(IDC_GAP, c.gap);
        set_pos(IDC_THICK, c.thickness);
        set_pos(IDC_DOTR, c.dot_radius);
        set_pos(IDC_CIRCR, c.circle_radius);
        set_pos(IDC_ROT, c.rotation);
        set_pos(IDC_OPAC, c.opacity);
        set_pos(IDC_OUTLINE, c.outline);
        let set_chk = |id: i32, v: bool| unsafe {
            SendMessageW(GetDlgItem(p, id), BM_SETCHECK, v as usize, 0);
        };
        set_chk(IDC_CHK_DOT, c.dot);
        set_chk(IDC_CHK_CIRCLE, c.circle);
        set_chk(IDC_CHK_VISIBLE, c.visible);
        set_chk(IDC_CHK_CURSOR, c.cursor_monitor);
        update_labels(app);
    }
    set_swatch_brush(app);
}

fn read_controls(app: &mut App) {
    let p = app.settings;
    if p.is_null() { return; }
    unsafe {
        let pos = |id: i32| unsafe { SendMessageW(GetDlgItem(p, id), TBM_GETPOS, 0, 0) as i32 };
        let chk = |id: i32| unsafe { SendMessageW(GetDlgItem(p, id), BM_GETCHECK, 0, 0) == 1 };
        let sel = SendMessageW(GetDlgItem(p, IDC_STYLE), CB_GETCURSEL, 0, 0);
        let c = &mut app.cfg;
        c.style = if sel > 0 && sel < 6 { sel as usize } else { 0 };
        c.arm_len = pos(IDC_ARM);
        c.gap = pos(IDC_GAP);
        c.thickness = pos(IDC_THICK);
        c.dot_radius = pos(IDC_DOTR);
        c.circle_radius = pos(IDC_CIRCR);
        c.rotation = pos(IDC_ROT);
        c.opacity = pos(IDC_OPAC);
        c.outline = pos(IDC_OUTLINE);
        c.dot = chk(IDC_CHK_DOT);
        c.circle = chk(IDC_CHK_CIRCLE);
        c.visible = chk(IDC_CHK_VISIBLE);
        c.cursor_monitor = chk(IDC_CHK_CURSOR);
        clamp_cfg(c);
    }
}

fn schedule_save(app: &App) {
    if !app.settings.is_null() {
        unsafe { SetTimer(app.settings, TIMER_SAVE, 400, ptr::null()); }
    } else {
        save_config(app);
    }
}

fn apply_from_controls() {
    APP.with(|cell| {
        if let Ok(mut app) = cell.try_borrow_mut() {
            if app.settings.is_null() { return; }
            read_controls(&mut app);
            update_labels(&app);
            schedule_save(&app);
            update_overlay(&mut app);
        }
    });
}

fn toggle_visible(app: &mut App) {
    app.cfg.visible = !app.cfg.visible;
    ui::sync_from_app(app);
    save_config(app);
    update_overlay(app);
}

fn show_settings(app: &mut App) {
    if !app.settings.is_null() {
        populate_proc_combo(app);
        unsafe {
            ShowWindow(app.settings, SW_SHOWNORMAL);
            SetForegroundWindow(app.settings);
        }
    }
}

fn app_icon(small: bool) -> HICON {
    unsafe {
        let hinst = GetModuleHandleW(ptr::null());
        let cx = if small { GetSystemMetrics(49) } else { GetSystemMetrics(11) };
        let cy = if small { GetSystemMetrics(50) } else { GetSystemMetrics(12) };
        // embedded icon resource id 1 (assets/app.res), loaded from our own module
        let mut h = LoadImageW(hinst, 1 as usize as *const u16, 1, cx, cy, 0);
        if h.is_null() {
            // fallback: icon.ico lying next to the executable
            if let Ok(exe) = std::env::current_exe() {
                let p = exe.parent().unwrap_or(std::path::Path::new(".")).join("icon.ico");
                let pw = w(&p.to_string_lossy());
                h = LoadImageW(ptr::null_mut(), pw.as_ptr(), 1, cx, cy, 0x10 | 0x8000);
            }
        }
        if h.is_null() {
            h = LoadIconW(ptr::null_mut(), 32512 as usize as *const u16) as HANDLE;
        }
        h as HICON
    }
}

fn add_tray_icon(hwnd: HWND) {
    unsafe {
        let mut nid: NOTIFYICONDATAW = zeroed();
        nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = hwnd;
        nid.uID = 1;
        nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        nid.uCallbackMessage = WM_TRAY;
        nid.hIcon = app_icon(true);
        let tip = w(ui::t("Krossveil — F8 скрыть/показать, F9 настройки"));
        for (i, ch) in tip.iter().take(127).enumerate() {
            nid.szTip[i] = *ch;
        }
        Shell_NotifyIconW(NIM_ADD, &nid);
    }
}

// ---------- autostart (HKCU\Software\Microsoft\Windows\CurrentVersion\Run) ----------
const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_VALUE: &str = "Krossveil";

pub fn apply_autostart(enable: bool) -> bool {
    unsafe {
        let sub = w(RUN_KEY);
        let mut key: isize = 0;
        // KEY_SET_VALUE = 0x0002; HKEY_CURRENT_USER = 0x80000001
        let rc = RegOpenKeyExW(0x80000001u32 as i32 as isize, sub.as_ptr(), 0, 0x0002, &mut key);
        if rc != 0 { return false; }
        let name = w(RUN_VALUE);
        let ok = if enable {
            let exe = match std::env::current_exe() { Ok(p) => p, Err(_) => { RegCloseKey(key); return false; } };
            let cmd = format!("\"{}\"", exe.display());
            let data = w(&cmd);
            // REG_SZ = 1; include the terminating NUL in the byte count.
            RegSetValueExW(key, name.as_ptr(), 0, 1, data.as_ptr() as *const u8,
                           (data.len() * 2) as u32) == 0
        } else {
            // Deleting a value that is not there is not an error for our purposes.
            let r = RegDeleteValueW(key, name.as_ptr());
            r == 0 || r == 2
        };
        RegCloseKey(key);
        ok
    }
}

fn exit_app() {
    APP.with(|cell| {
        if let Ok(app) = cell.try_borrow() {
            save_config(&app);
            unsafe {
                if !app.settings.is_null() { DestroyWindow(app.settings); }
                if !app.overlay.is_null() { DestroyWindow(app.overlay); }
            }
        }
    });
}

fn show_tray_menu(hwnd: HWND) {
    let (visible, cursor) = APP.with(|cell| {
        match cell.try_borrow() {
            Ok(a) => (a.cfg.visible, a.cfg.cursor_monitor),
            Err(_) => (true, false),
        }
    });
    unsafe {
        let menu = CreatePopupMenu();
        let s1 = w(ui::t("Настройки…\tF9"));
        AppendMenuW(menu, MF_STRING, CMD_SETTINGS as usize, s1.as_ptr());
        let s2 = w(ui::t("Прицел виден\tF8"));
        AppendMenuW(menu, MF_STRING | if visible { MF_CHECKED } else { 0 }, CMD_TOGGLE_VIS as usize, s2.as_ptr());
        let s3 = w(ui::t("Монитор под курсором"));
        AppendMenuW(menu, MF_STRING | if cursor { MF_CHECKED } else { 0 }, CMD_TOGGLE_CURSOR as usize, s3.as_ptr());
        AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
        let s4 = w(ui::t("Выход"));
        AppendMenuW(menu, MF_STRING, CMD_EXIT as usize, s4.as_ptr());
        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, pt.x, pt.y, 0, hwnd, ptr::null());
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(menu);
        if cmd == CMD_SETTINGS {
            APP.with(|c| { if let Ok(mut a) = c.try_borrow_mut() { ui::show_settings_ui(&mut a); } });
        } else if cmd == CMD_TOGGLE_VIS {
            APP.with(|c| { if let Ok(mut a) = c.try_borrow_mut() { toggle_visible(&mut a); } });
        } else if cmd == CMD_TOGGLE_CURSOR {
            APP.with(|c| {
                if let Ok(mut a) = c.try_borrow_mut() {
                    a.cfg.cursor_monitor = !a.cfg.cursor_monitor;
                    ui::sync_from_app(&a);
                    save_config(&a);
                    update_overlay(&mut a);
                }
            });
        } else if cmd == CMD_EXIT {
            exit_app();
        }
    }
}

// ---------- window procedures ----------
unsafe extern "system" fn overlay_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let tb = TASKBAR_MSG.load(Ordering::Relaxed);
    if tb != 0 && msg == tb {
        add_tray_icon(hwnd);
        return 0;
    }
    match msg {
        WM_HOTKEY => {
            let id = wp as i32;
            APP.with(|cell| {
                if let Ok(mut app) = cell.try_borrow_mut() {
                    if id == 1 {
                        toggle_visible(&mut app);
                    } else if id == 2 {
                        ui::show_settings_ui(&mut app);
                    }
                }
            });
            0
        }
        WM_TIMER => {
            if wp == TIMER_MONITOR {
                let changed = APP.with(|cell| {
                    match cell.try_borrow_mut() {
                        Ok(mut a) => {
                            if !a.cfg.visible {
                                false
                            } else {
                                let prev_c = a.last_center;
                                let prev_shown = a.shown;
                                match resolve_target(&mut a) {
                                    Some(c) => !prev_shown || c != prev_c,
                                    None => prev_shown,
                                }
                            }
                        }
                        Err(_) => false,
                    }
                });
                if changed {
                    APP.with(|cell| {
                        if let Ok(mut a) = cell.try_borrow_mut() { update_overlay(&mut a); }
                    });
                }
            }
            0
        }
        WM_TRAY => {
            let ev = (lp as u32) & 0xFFFF;
            if ev == 0x0205 || ev == 0x007B {
                show_tray_menu(hwnd);
            } else if ev == 0x0203 {
                APP.with(|cell| { if let Ok(mut a) = cell.try_borrow_mut() { ui::show_settings_ui(&mut a); } });
            }
            0
        }
        WM_DISPLAYCHANGE => {
            APP.with(|cell| {
                if let Ok(mut a) = cell.try_borrow_mut() {
                    if a.cfg.visible { update_overlay(&mut a); }
                }
            });
            0
        }
        WM_DESTROY => {
            let mut nid: NOTIFYICONDATAW = zeroed();
            nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
            nid.hWnd = hwnd;
            nid.uID = 1;
            Shell_NotifyIconW(NIM_DELETE, &nid);
            UnregisterHotKey(hwnd, 1);
            UnregisterHotKey(hwnd, 2);
            KillTimer(hwnd, TIMER_MONITOR);
            APP.with(|cell| { if let Ok(a) = cell.try_borrow() { save_config(&a); } });
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

unsafe extern "system" fn settings_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_CREATE => {
            APP.with(|cell| {
                if let Ok(mut app) = cell.try_borrow_mut() {
                    app.settings = hwnd;
                    create_controls(&mut app);
                    sync_controls(&mut app);
                }
            });
            0
        }
        WM_COMMAND => {
            let id = (wp & 0xFFFF) as i32;
            let code = ((wp >> 16) & 0xFFFF) as i32;
            if id == IDC_STYLE && code == 1 {
                apply_from_controls();
            } else if id == IDC_PROC && code == 1 {
                APP.with(|cell| {
                    if let Ok(mut a) = cell.try_borrow_mut() {
                        if a.settings.is_null() { return; }
                        let sel = unsafe { SendMessageW(GetDlgItem(a.settings, IDC_PROC), CB_GETCURSEL, 0, 0) };
                        if sel <= 0 {
                            a.cfg.target_process.clear();
                            a.target_pid = 0;
                            a.target_hwnd = ptr::null_mut();
                        } else if let Some(e) = a.procs.get(sel as usize - 1).cloned() {
                            a.cfg.target_process = e.exe.clone();
                            a.target_pid = e.pid;
                            a.target_hwnd = e.hwnd;
                        }
                        save_config(&a);
                        update_overlay(&mut a);
                    }
                });
            } else if id == IDC_BTN_REFRESH && code == 0 {
                APP.with(|cell| {
                    if let Ok(mut a) = cell.try_borrow_mut() {
                        populate_proc_combo(&mut a);
                        update_overlay(&mut a);
                        save_config(&a);
                    }
                });
            } else if (id == IDC_CHK_DOT || id == IDC_CHK_CIRCLE || id == IDC_CHK_VISIBLE || id == IDC_CHK_CURSOR) && code == 0 {
                apply_from_controls();
            } else if id == IDC_BTN_COLOR && code == 0 {
                let (init_color, cust_ptr, owner) = APP.with(|cell| {
                    let mut a = cell.borrow_mut();
                    (bgr_swap(a.cfg.color), a.cfg.custom_colors.as_mut_ptr(), a.settings)
                });
                let mut cc: CHOOSECOLORW = zeroed();
                cc.lStructSize = size_of::<CHOOSECOLORW>() as u32;
                cc.hwndOwner = owner;
                cc.rgbResult = init_color;
                cc.lpCustColors = cust_ptr;
                cc.Flags = CC_FULLOPEN | CC_RGBINIT | CC_ANYCOLOR;
                if ChooseColorW(&mut cc) != 0 {
                    let nc = bgr_swap(cc.rgbResult) & 0xFFFFFF;
                    APP.with(|cell| {
                        if let Ok(mut a) = cell.try_borrow_mut() {
                            a.cfg.color = nc;
                            set_swatch_brush(&mut a);
                            save_config(&a);
                            update_overlay(&mut a);
                        }
                    });
                }
            } else if id == IDC_BTN_RESET && code == 0 {
                APP.with(|cell| {
                    if let Ok(mut a) = cell.try_borrow_mut() {
                        a.cfg = Config::default();
                        sync_controls(&mut a);
                        save_config(&a);
                        update_overlay(&mut a);
                    }
                });
            } else if id == IDC_BTN_CLOSE && code == 0 {
                ShowWindow(hwnd, SW_HIDE);
            }
            0
        }
        WM_HSCROLL => {
            apply_from_controls();
            0
        }
        WM_TIMER => {
            if wp == TIMER_SAVE {
                KillTimer(hwnd, TIMER_SAVE);
                APP.with(|cell| { if let Ok(a) = cell.try_borrow() { save_config(&a); } });
            }
            0
        }
        WM_CTLCOLORSTATIC => {
            let hdc = wp as HDC;
            let ctrl = lp as HWND;
            let swapped = APP.with(|cell| {
                match cell.try_borrow() {
                    Ok(a) if !ctrl.is_null() && unsafe { GetDlgCtrlID(ctrl) } == IDC_SWATCH => {
                        Some((bgr_swap(a.cfg.color), a.swatch_brush as isize))
                    }
                    _ => None,
                }
            });
            if let Some((cr, brush)) = swapped {
                SetBkColor(hdc, cr);
                SetTextColor(hdc, cr);
                brush as LRESULT
            } else {
                DefWindowProcW(hwnd, msg, wp, lp)
            }
        }
        WM_CLOSE => {
            ShowWindow(hwnd, SW_HIDE);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

fn main() {
    unsafe {
        // Own taskbar identity: Explorer then keys our button on this AUMID instead of the exe path,
        // so a stale per-path icon cache from an older build can't pin the generic icon over ours.
        let _ = SetCurrentProcessExplicitAppUserModelID(w("Krossveil.Overlay").as_ptr());
        // 1 ms scheduler tick so the 60 Hz UI timer fires every 16 ms instead of the default 15.6 ms bucket.
        timeBeginPeriod(1);
        SetProcessDPIAware();
        let dpi = GetDpiForSystem();
        if dpi >= 48 && dpi <= 960 {
            DPI.store(dpi as i32, Ordering::Relaxed);
        }
        let icc = INITCOMMONCONTROLSEX { dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32, dwICC: 0x00000004 };
        InitCommonControlsEx(&icc);

        TASKBAR_MSG.store(RegisterWindowMessageW(w("TaskbarCreated").as_ptr()), Ordering::Relaxed);

        // Hand off to a copy under %LOCALAPPDATA% so the taskbar button is keyed to a fresh exe
        // path (with the right embedded icon) instead of a stale per-path shell icon cache.
        let mut relocated = false;
        APP.with(|cell| {
            if let Ok(a) = cell.try_borrow() {
                if ui::relocate_on_startup(&a) { relocated = true; }
            }
        });
        if relocated { return; }

        let hinst = GetModuleHandleW(ptr::null());
        let hicon = app_icon(false);
        let hiconsm = app_icon(true);
        let hcursor = LoadCursorW(ptr::null_mut(), 32512 as usize as *const u16);

        let overlay_class = w("KrossveilOverlayWnd");
        let wc = WNDCLASSW {
            style: 0, lpfnWndProc: Some(overlay_proc), cbClsExtra: 0, cbWndExtra: 0,
            hInstance: hinst, hIcon: hicon, hCursor: hcursor, hbrBackground: ptr::null_mut(),
            lpszMenuName: ptr::null(), lpszClassName: overlay_class.as_ptr(), hIconSm: hiconsm,
        };
        RegisterClassW(&wc);

        let settings_class = w("KrossveilSettingsWnd");
        let wc2 = WNDCLASSW {
            style: 0x00020000, lpfnWndProc: Some(ui::settings_proc2), cbClsExtra: 0, cbWndExtra: 0,
            hInstance: hinst, hIcon: hicon, hCursor: hcursor, hbrBackground: ptr::null_mut(),
            lpszMenuName: ptr::null(), lpszClassName: settings_class.as_ptr(), hIconSm: hiconsm,
        };
        RegisterClassW(&wc2);

        let preview_class = w("KrossveilPreviewWnd");
        let wc3 = WNDCLASSW {
            style: 0, lpfnWndProc: Some(ui::screen_preview_proc), cbClsExtra: 0, cbWndExtra: 0,
            hInstance: hinst, hIcon: hicon, hCursor: hcursor, hbrBackground: ptr::null_mut(),
            lpszMenuName: ptr::null(), lpszClassName: preview_class.as_ptr(), hIconSm: hiconsm,
        };
        RegisterClassW(&wc3);

        let title = w("Krossveil");
        let overlay = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            overlay_class.as_ptr(), title.as_ptr(), WS_POPUP, 0, 0, 16, 16,
            ptr::null_mut(), ptr::null_mut(), hinst, ptr::null_mut());
        if overlay.is_null() { return; }

        let ww = dpx(632);
        let wh = dpx(896);
        let sx = (GetSystemMetrics(0) - ww) / 2;
        let sy = (GetSystemMetrics(1) - wh) / 2;
        let stitle = w(ui::t("Krossveil — настройки"));
        // WS_MINIMIZEBOX | WS_SYSMENU: without them a borderless WS_POPUP collapses into a tiny caption bar
        // at the top-left of the desktop when minimized and the taskbar button cannot restore it.
        const WS_MINIMIZEBOX: u32 = 0x00020000;
        let settings = CreateWindowExW(0x00040000, settings_class.as_ptr(), stitle.as_ptr(),
                                       WS_POPUP | WS_MINIMIZEBOX | WS_SYSMENU, sx, sy, ww, wh,
                                       ptr::null_mut(), ptr::null_mut(), hinst, ptr::null_mut());

        let preview = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            preview_class.as_ptr(), title.as_ptr(), WS_POPUP, 0, 0, 16, 16,
            settings, ptr::null_mut(), hinst, ptr::null_mut());

        // Explicit WM_SETICON: the taskbar asks the window for ICON_BIG/ICON_SMALL and ignores the class icon
        // when WM_GETICON returns 0, which left the default generic app icon on the taskbar button.
        for h in [overlay, settings] {
            if !h.is_null() {
                SendMessageW(h, 0x0080, 1, hicon as isize);  // WM_SETICON, ICON_BIG
                SendMessageW(h, 0x0080, 0, hiconsm as isize); // WM_SETICON, ICON_SMALL
            }
        }

        APP.with(|cell| {
            if let Ok(mut a) = cell.try_borrow_mut() {
                a.overlay = overlay;
                a.preview = preview;
                add_tray_icon(overlay);
                unsafe {
                    RegisterHotKey(overlay, 1, MOD_NOREPEAT, VK_F8);
                    RegisterHotKey(overlay, 2, MOD_NOREPEAT, VK_F9);
                    SetTimer(overlay, TIMER_MONITOR, 350, ptr::null());
                }
                update_overlay(&mut a);
                // Keep the Run entry pointing at this exe in case the app was moved.
                if a.cfg.autostart { let _ = apply_autostart(true); }
                if !settings.is_null() {
                    a.settings = settings;
                    preview_attach(preview, settings, &a.cfg);
                    ui::apply_chrome(settings);
                    if !a.cfg.start_minimized { ui::show_settings_ui(&mut a); }
                }
                ui::apply_saved_look(&mut a);
            }
        });

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        APP.with(|cell| { if let Ok(a) = cell.try_borrow() { save_config(&a); } });
        timeEndPeriod(1);
    }
}
