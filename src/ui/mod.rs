#![allow(non_snake_case, dead_code)]
mod canvas;
pub mod img;
mod i18n;
mod picker;
use i18n::tr;
use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::path::{Path, PathBuf};
use std::ptr;
use crate::*;
use canvas::{Canvas, RectF};

#[repr(C)]
struct PAINTSTRUCT { hdc: HDC, fErase: BOOL, rcPaint: RECT, fRestore: BOOL, fIncUpdate: BOOL, rgbReserved: [u8; 32] }

#[repr(C)]
struct OPENFILENAMEW {
    lStructSize: u32, hwndOwner: HWND, hInstance: HWND, lpstrFilter: *const u16,
    lpstrCustomFilter: *mut u16, nMaxCustFilter: u32, nFilterIndex: u32, lpstrFile: *mut u16,
    nMaxFile: u32, lpstrFileTitle: *mut u16, nMaxFileTitle: u32, lpstrInitialDir: *const u16,
    lpstrTitle: *const u16, Flags: u32, nFileOffset: u16, nFileExtension: u16,
    lpstrDefExt: *const u16, lCustData: LPARAM, lpfnHook: *const c_void, lpTemplateName: *const u16,
    pvReserved: *mut c_void, dwReserved: u32, FlagsEx: u32,
}

#[link(name = "user32")]
extern "system" {
    fn DrawTextW(hdc: HDC, text: *const u16, cch: i32, rect: *mut RECT, flags: u32) -> i32;
    fn BeginPaint(hwnd: HWND, ps: *mut PAINTSTRUCT) -> HDC;
    fn EndPaint(hwnd: HWND, ps: *const PAINTSTRUCT) -> BOOL;
    fn SetCapture(hwnd: HWND) -> HWND;
    fn ReleaseCapture() -> BOOL;
    fn SetFocus(hwnd: HWND) -> HWND;
    fn SetWindowRgn(hwnd: HWND, rgn: *mut c_void, redraw: BOOL) -> BOOL;
    fn ScreenToClient(hwnd: HWND, pt: *mut POINT) -> BOOL;
    fn OpenClipboard(hwnd: HWND) -> BOOL;
    fn EmptyClipboard() -> BOOL;
    fn SetClipboardData(format: u32, mem: HANDLE) -> HANDLE;
    fn CloseClipboard() -> BOOL;
}
#[link(name = "kernel32")]
extern "system" {
    fn GlobalAlloc(flags: u32, bytes: usize) -> *mut c_void;
    fn GlobalLock(h: *mut c_void) -> *mut c_void;
    fn GlobalUnlock(h: *mut c_void) -> BOOL;
    fn GlobalFree(h: *mut c_void) -> *mut c_void;
}
#[link(name = "comdlg32")]
extern "system" {
    fn GetOpenFileNameW(ofn: *mut OPENFILENAMEW) -> BOOL;
}
#[link(name = "gdi32")]
extern "system" {
    fn BitBlt(dst: HDC, x: i32, y: i32, w: i32, h: i32, src: HDC, sx: i32, sy: i32, rop: u32) -> BOOL;
    fn CreateRoundRectRgn(x1: i32, y1: i32, x2: i32, y2: i32, w: i32, h: i32) -> *mut c_void;
    fn SetBkMode(hdc: HDC, mode: i32) -> i32;
}
#[link(name = "dwmapi")]
extern "system" {
    fn DwmSetWindowAttribute(hwnd: HWND, attr: u32, val: *const c_void, size: u32) -> i32;
}
#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(hwnd: HWND, op: *const u16, file: *const u16, params: *const u16,
                     dir: *const u16, show: i32) -> HINSTANCE;
}

// Donation page opened by the support button in Settings. Change this constant to your own
// Boosty / DonationAlerts / Patreon / Ko-fi page.
const DONATE_URL: &str = "https://boosty.to/kwenyan";

const WM_PAINT: u32 = 0x000F;
const WM_ERASEBKGND: u32 = 0x0014;
const WM_NCHITTEST: u32 = 0x0084;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_MOUSEWHEEL: u32 = 0x020A;
const WM_ACTIVATE: u32 = 0x0006;
const WM_KEYDOWN: u32 = 0x0100;
const DT_SINGLE: u32 = 0x0020 | 0x0004 | 0x0800; // single line | vcenter | noprefix
const DT_CENTER: u32 = 0x0001;
const DT_RIGHT: u32 = 0x0002;
const DT_ELLIPSIS: u32 = 0x8000;
const SWP_SHOWWINDOW: u32 = 0x0040;

const C_TEXT: (u8, u8, u8) = (236, 240, 247);
const C_TEXT2: (u8, u8, u8) = (142, 154, 172);
const C_MUTED: (u8, u8, u8) = (92, 104, 122);
// The classic Windows "Цвет" dialog 48-swatch palette (6 rows of 8), row-major.
const WIN_DIALOG_COLORS: [u32; 48] = [
    0xFF8080, 0xFFFF80, 0x80FF80, 0x00FF80, 0x80FFFF, 0x0080FF, 0xFF80C0, 0xFF80FF,
    0xFF0000, 0xFFFF00, 0x80FF00, 0x00FF40, 0x00FFFF, 0x0080C0, 0x8080C0, 0xFF00FF,
    0x804040, 0xFF8040, 0x00FF00, 0x008080, 0x004080, 0x8080FF, 0x800040, 0xFF0080,
    0x800000, 0xFF8000, 0x008000, 0x008040, 0x0000FF, 0x0000A0, 0x800080, 0x8000FF,
    0x400000, 0x804000, 0x004000, 0x004040, 0x000080, 0x000040, 0x400040, 0x400080,
    0x000000, 0x808000, 0x808040, 0x808080, 0x408080, 0xC0C0C0, 0x400040, 0xFFFFFF,
];
// Crosshair colour presets in the bottom row of the main tab.
const PRESETS: [u32; 6] = [0x00FF6A, 0x35C8FF, 0xFFFFFF, 0xFFD23F, 0xFF5C7A, 0xB47CFF];
const SEG_LABELS: [&str; 7] = ["Крест", "X", "T", "Без лучей", "Уголки", "Ромб", "Свой"];
const PIX_TOOL_LABELS: [&str; 4] = ["Кисть", "Белый", "Ластик", "Поворот"];
const PIX_TPL_LABELS: [&str; 6] = ["Крест", "X", "T", "Круг", "Ромб", "Уголки"];
const SLIDER_LABELS: [&str; 13] = [
    "Длина лучей X", "Длина лучей Y", "Зазор", "Толщина", "Поворот",
    "Радиус точки", "Радиус круга", "Прозрачность", "Обводка",
    "Смещение X", "Смещение Y", "Свечение", "Тень",
];
const TOGGLE_LABELS: [&str; 3] = ["Точка в центре", "Круг", "Прицел виден"];
const MAIN_PAGE_LABELS: [&str; 3] = ["Форма", "Эффекты", "Пиксели"];
const PIX_SLIDER_IDX: [usize; 2] = [3, 4];
const TAB_LABELS: [&str; 4] = ["Прицел", "Оформление", "Пресеты", "Настройки"];
const PRESET_VISIBLE: usize = 8;
const DISCORD_HANDLE: &str = "kwenyan";
// Window is 632 logical wide: 72 rail + 560 content. The rail is centred: pill/logo axis = 36.
const WIN_W: f32 = 632.0;
const RAIL_W: f32 = 72.0;
const RAIL_PAD_X: f32 = 12.0; // pill x0: 12 + 48/2 = 36 = rail centre, same as the logo axis
const RAIL_TAB_Y: f32 = 76.0;
const RAIL_TAB_STEP: f32 = 58.0;
const RAIL_TAB_H: f32 = 46.0;
const RAIL_TAB_FULL: f32 = 196.0;

fn rail_px(cw: i32) -> i32 { (RAIL_W * cw as f32 / WIN_W).round() as i32 }
fn rail_slot(kk: f32, i: usize) -> RectF {
    let top = RAIL_TAB_Y + i as f32 * RAIL_TAB_STEP;
    RectF::new(RAIL_PAD_X * kk, top * kk, (RAIL_PAD_X + RAIL_TAB_FULL) * kk, (top + RAIL_TAB_H) * kk)
}
fn hit_window(cw: i32, x: f32, y: f32, tab: usize) -> Hit {
    let kk = cw as f32 / WIN_W;
    let rp = rail_px(cw) as f32;
    for i in 0..4 {
        // While a pill is expanded its label sticks out past the rail and stays clickable/hoverable.
        let expanded = UI.with(|u| u.borrow().tab_anim[i] > 0.35 || u.borrow().hover == Hit::Tab(i));
        let mut slot = rail_slot(kk, i);
        if !expanded { slot.x1 = rp; }
        if slot.contains(x, y) { return Hit::Tab(i); }
    }
    if x < rp { return Hit::None; }
    let l = Layout::new((cw - rp as i32).max(100));
    let page = if tab == 0 { UI.with(|u| u.borrow().main_page) } else { 0 };
    l.hit_for(x - rp, y, tab, page)
}

#[derive(Clone, Copy)]
struct Palette {
    bg_top: (u8, u8, u8), bg_bot: (u8, u8, u8),
    glow: (u8, u8, u8),
    accent1: (u8, u8, u8), accent2: (u8, u8, u8), accent_line: (u8, u8, u8),
    card_top: (u8, u8, u8), card_bot: (u8, u8, u8),
    panel: (u8, u8, u8), field: (u8, u8, u8),
    button: (u8, u8, u8), button_hover: (u8, u8, u8),
    dim: (u8, u8, u8),
    scrim: (u8, u8, u8), scrim_k: f32,
}

fn rgb_to_hsv(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let (rf, gf, bf) = (r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
    let mx = rf.max(gf).max(bf);
    let mn = rf.min(gf).min(bf);
    let c = mx - mn;
    let h = if c <= 1e-6 { 0.0 }
        else if mx == rf { 60.0 * (((gf - bf) / c) % 6.0) }
        else if mx == gf { 60.0 * ((bf - rf) / c + 2.0) }
        else { 60.0 * ((rf - gf) / c + 4.0) };
    (if h < 0.0 { h + 360.0 } else { h }, if mx <= 1e-6 { 0.0 } else { c / mx }, mx)
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (u8, u8, u8) {
    let h = ((h % 360.0) + 360.0) % 360.0;
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match (h / 60.0) as u32 {
        0 => (c, x, 0.0), 1 => (x, c, 0.0), 2 => (0.0, c, x),
        3 => (0.0, x, c), 4 => (x, 0.0, c), _ => (c, 0.0, x),
    };
    (((r + m) * 255.0).round().clamp(0.0, 255.0) as u8,
     ((g + m) * 255.0).round().clamp(0.0, 255.0) as u8,
     ((b + m) * 255.0).round().clamp(0.0, 255.0) as u8)
}

// Builds the whole dark UI palette from one base swatch, keeping the hue family of the
// choice. The constants are fitted so the emerald base (0x00FF80) reproduces the original
// "Изумруд" look exactly.
fn theme_palette(base: u32) -> Palette {
    let (r, g, b) = rgb(base & 0xFFFFFF);
    let (h, s, v) = rgb_to_hsv(r, g, b);
    let f = 0.45 + 0.55 * v;
    let sf = if s < 0.18 { 0.85 } else { 1.0 };
    let p = |dh: f32, ss: f32, vv: f32| hsv_to_rgb(h + dh, (s * ss).min(1.0), (vv * f * sf).min(1.0));
    let mut accent1 = p(10.0, 0.85, 0.63);
    // Bright fills sit behind white labels; cap their luma so contrast holds on every hue.
    let luma = 0.299 * accent1.0 as f32 + 0.587 * accent1.1 as f32 + 0.114 * accent1.2 as f32;
    if luma > 118.0 {
        let k = 118.0 / luma;
        accent1 = ((accent1.0 as f32 * k).round() as u8, (accent1.1 as f32 * k).round() as u8,
                   (accent1.2 as f32 * k).round() as u8);
    }
    Palette {
        bg_top: p(10.0, 0.545, 0.086), bg_bot: p(10.0, 0.60, 0.040), glow: p(7.5, 0.80, 0.784),
        accent1, accent2: p(20.0, 0.88, 0.385), accent_line: p(3.0, 0.49, 0.922),
        card_top: p(4.0, 0.467, 0.118), card_bot: p(6.0, 0.476, 0.082),
        panel: p(7.5, 0.533, 0.059), field: p(5.0, 0.50, 0.094),
        button: p(6.5, 0.474, 0.149), button_hover: p(7.0, 0.473, 0.216),
        dim: p(5.0, 0.19, 0.722), scrim: p(4.0, 0.70, 0.040), scrim_k: 0.60,
    }
}

thread_local! {
    static PAL_IDX: Cell<u32> = Cell::new(crate::DEFAULT_THEME);
}

fn pal_index(cfg: &Config) -> u32 { cfg.theme_color & 0xFFFFFF }

fn cur_pal() -> Palette { theme_palette(PAL_IDX.with(|c| c.get())) }

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hit {
    None, Close, Minimize, Refresh, ProcField, Segment(usize), Slider(usize), Toggle(usize),
    MainPage(usize), PixTool(usize), PixCell(usize), PixTpl(usize), PixMirror, PixColor,
    Reset, Preset(usize), Custom, Tab(usize), PickBg, ClearBg, PickIcon, ClearIcon, ResetLook, MakeShortcut,
    Palette(usize), ThemePick(i16), Preview, PresetInput, PresetSave, PresetApply(usize), PresetDelete(usize),
    Autostart, StartMinimized, CopyDiscord, Lang(usize), Donate,
}

// Public helpers so the tray menu / title in main.rs can follow the chosen language too.
pub fn set_lang_code(code: &str) -> usize {
    let i = i18n::LANGS.iter().position(|l| l.code.eq_ignore_ascii_case(code)).unwrap_or(0);
    i18n::set_lang(i);
    i
}
pub fn t(key: &'static str) -> &'static str { tr(key) }

#[derive(Clone, Copy)]
struct Fonts { title: HFONT, small: HFONT, body: HFONT, bold: HFONT }

struct BgCache { key: String, w: i32, h: i32, px: Vec<u32> }
struct ContentCache { key: String, w: i32, h: i32, px: Vec<u32> }
struct ImgCache { key: String, w: i32, h: i32, px: Vec<u32> }

struct UiState {
    fonts: Option<Fonts>,
    hover: Hit,
    drag: Option<usize>,
    procs: Vec<ProcEntry>,
    popup: HWND,
    popup_hover: i32,
    popup_scroll: usize,
    popup_open: bool,
    tab: usize,
    main_page: usize,
    pix_tool: usize,   // 0 brush (main colour), 1 accent (white), 2 eraser
    pix_drag: u8,      // 0 none, 1 painting, 2 erasing
    pix_mirror: bool,  // mirror strokes horizontally
    pix_last: (i32, i32),
    bg_cache: Option<BgCache>,
    bg_thumb: Option<ImgCache>,
    icon_thumb: Option<ImgCache>,
    preset_name: String,
    preset_focus: bool,
    preset_scroll: usize,
    discord_copied: bool,
    tab_anim: [f32; 4],
    anim_last: Option<std::time::Instant>,
    content_cache: Option<ContentCache>,
    rail_bg: Option<BgCache>,
    picker_open: bool,
    pick_modal: picker::PickState,
    pick_theme: picker::PickState,
}
thread_local! {
    static UI: RefCell<UiState> = RefCell::new(UiState {
        fonts: None, hover: Hit::None, drag: None, procs: Vec::new(),
        popup: ptr::null_mut(), popup_hover: -1, popup_scroll: 0, popup_open: false,
        tab: 0, main_page: 0, pix_tool: 0, pix_drag: 0, pix_mirror: false, pix_last: (-1, -1),
        bg_cache: None, bg_thumb: None, icon_thumb: None,
        preset_name: String::new(), preset_focus: false, preset_scroll: 0, discord_copied: false,
        tab_anim: [0.0; 4], anim_last: None, content_cache: None, rail_bg: None,
        picker_open: false, pick_modal: picker::PickState::new(), pick_theme: picker::PickState::new(),
    });
}

fn file_key(path: &str) -> String {
    match std::fs::metadata(path) {
        Ok(m) => {
            let mt = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_millis()).unwrap_or(0);
            format!("{}|{}|{}", path, mt, m.len())
        }
        Err(_) => format!("{}|missing", path),
    }
}

fn file_name(p: &str) -> String {
    p.rsplit(|c| c == '\\' || c == '/').next().unwrap_or(p).to_string()
}

// Bilinear cover-scaled RGBA draw clipped to a rounded rect (straight 0xAARRGGBB source).
fn draw_round_image(c: &mut Canvas, dst: RectF, rad: f32, px: &[u32], sw: i32, sh: i32, alpha: f32) {
    if sw <= 0 || sh <= 0 || px.len() < (sw * sh) as usize { return; }
    let bx0 = (dst.x0.floor() as i32).max(0);
    let by0 = (dst.y0.floor() as i32).max(0);
    let bx1 = (dst.x1.ceil() as i32).min(c.w);
    let by1 = (dst.y1.ceil() as i32).min(c.h);
    let (cx, cy, hx, hy) = (dst.cx(), dst.cy(), dst.w() * 0.5, dst.h() * 0.5);
    if hx <= 0.0 || hy <= 0.0 { return; }
    let rad = rad.min(hx).min(hy).max(0.0);
    let sc = (dst.w() / sw as f32).max(dst.h() / sh as f32);
    let offx = (sw as f32 - dst.w() / sc) * 0.5;
    let offy = (sh as f32 - dst.h() / sc) * 0.5;
    let inv = 1.0 / sc;
    for y in by0..by1 {
        let py = y as f32 + 0.5;
        let qy_abs = (py - cy).abs() - (hy - rad);
        let sy = offy + (py - dst.y0) * inv - 0.5;
        let y0 = sy.floor() as i32; let fy = (sy - y0 as f32).clamp(0.0, 1.0);
        let y0c = y0.clamp(0, sh - 1); let y1c = (y0 + 1).clamp(0, sh - 1);
        for x in bx0..bx1 {
            let pxf = x as f32 + 0.5;
            let qx_abs = (pxf - cx).abs() - (hx - rad);
            let ox = qx_abs.max(0.0); let oy = qy_abs.max(0.0);
            let sd = (ox * ox + oy * oy).sqrt() + qx_abs.max(qy_abs).min(0.0) - rad;
            let cov = (0.5 - sd).clamp(0.0, 1.0);
            if cov <= 0.0 { continue; }
            let sx = offx + (pxf - dst.x0) * inv - 0.5;
            let x0 = sx.floor() as i32; let fx = (sx - x0 as f32).clamp(0.0, 1.0);
            let x0c = x0.clamp(0, sw - 1); let x1c = (x0 + 1).clamp(0, sw - 1);
            let p00 = px[(y0c * sw + x0c) as usize];
            let p10 = px[(y0c * sw + x1c) as usize];
            let p01 = px[(y1c * sw + x0c) as usize];
            let p11 = px[(y1c * sw + x1c) as usize];
            let mut ch = [0u32; 4];
            for k in 0..4 {
                let shf = k * 8;
                let a = ((p00 >> shf) & 255) as f32;
                let b = ((p10 >> shf) & 255) as f32;
                let d = ((p01 >> shf) & 255) as f32;
                let e = ((p11 >> shf) & 255) as f32;
                let v = (a * (1.0 - fx) + b * fx) * (1.0 - fy) + (d * (1.0 - fx) + e * fx) * fy;
                ch[k] = v.round().clamp(0.0, 255.0) as u32;
            }
            let sa = ch[3] as f32 / 255.0;
            if sa <= 0.0 { continue; }
            // u32 pixels are 0xAARRGGBB: ch[0] = blue, ch[1] = green, ch[2] = red.
            c.blend(x, y, ch[2] as f32, ch[1] as f32, ch[0] as f32, cov * alpha * sa);
        }
    }
}

// Decodes + cover-fits the background to the canvas in its ORIGINAL colors (no tint/scrim).
fn build_bg_cover(path: &str, cw: i32, ch: i32) -> Option<Vec<u32>> {
    let (sw, sh, src) = img::load_image_rgba(Path::new(path), 1920, 1440)?;
    if sw <= 0 || sh <= 0 { return None; }
    let mut out = vec![0u32; (cw * ch) as usize];
    let sc = (cw as f32 / sw as f32).max(ch as f32 / sh as f32);
    let offx = (sw as f32 - cw as f32 / sc) * 0.5;
    let offy = (sh as f32 - ch as f32 / sc) * 0.5;
    let inv = 1.0 / sc;
    let pal_fallback = (10.0f32, 12.0f32, 18.0f32);
    for y in 0..ch {
        let sy = offy + (y as f32 + 0.5) * inv - 0.5;
        let y0 = sy.floor() as i32; let fy = (sy - y0 as f32).clamp(0.0, 1.0);
        let y0c = y0.clamp(0, sh - 1); let y1c = (y0 + 1).clamp(0, sh - 1);
        for x in 0..cw {
            let sx = offx + (x as f32 + 0.5) * inv - 0.5;
            let x0 = sx.floor() as i32; let fx = (sx - x0 as f32).clamp(0.0, 1.0);
            let x0c = x0.clamp(0, sw - 1); let x1c = (x0 + 1).clamp(0, sw - 1);
            let p00 = src[(y0c * sw + x0c) as usize];
            let p10 = src[(y0c * sw + x1c) as usize];
            let p01 = src[(y1c * sw + x0c) as usize];
            let p11 = src[(y1c * sw + x1c) as usize];
            let mut ch3 = [0.0f32; 3];
            for k in 0..3 {
                let shf = 16 - k * 8;
                let a = ((p00 >> shf) & 255) as f32;
                let b = ((p10 >> shf) & 255) as f32;
                let d = ((p01 >> shf) & 255) as f32;
                let e = ((p11 >> shf) & 255) as f32;
                ch3[k] = (a * (1.0 - fx) + b * fx) * (1.0 - fy) + (d * (1.0 - fx) + e * fx) * fy;
            }
            // original artwork colors, untouched
            let a00 = ((p00 >> 24) & 255) as f32; let a10 = ((p10 >> 24) & 255) as f32;
            let a01 = ((p01 >> 24) & 255) as f32; let a11 = ((p11 >> 24) & 255) as f32;
            let sa = ((a00 * (1.0 - fx) + a10 * fx) * (1.0 - fy) + (a01 * (1.0 - fx) + a11 * fx) * fy) / 255.0;
            // transparent source pixels fall back to the window's dark gradient color, not a tint over the art
            let fb = (pal_fallback.0, pal_fallback.1, pal_fallback.2);
            let r = ch3[0] * sa + fb.0 * (1.0 - sa);
            let g = ch3[1] * sa + fb.1 * (1.0 - sa);
            let b = ch3[2] * sa + fb.2 * (1.0 - sa);
            out[(y * cw + x) as usize] = 0xFF000000 | ((r.round().clamp(0.0, 255.0) as u32) << 16)
                | ((g.round().clamp(0.0, 255.0) as u32) << 8) | (b.round().clamp(0.0, 255.0) as u32);
        }
    }
    Some(out)
}

fn paint_background(c: &mut Canvas, path: &str) -> bool {
    if path.is_empty() { return false; }
    let key = format!("{}|{}x{}", file_key(path), c.w, c.h);
    let need = UI.with(|u| u.borrow().bg_cache.as_ref().map(|b| b.key != key).unwrap_or(true));
    if need {
        let built = build_bg_cover(path, c.w, c.h).map(|px| BgCache { key: key.clone(), w: c.w, h: c.h, px });
        UI.with(|u| { u.borrow_mut().bg_cache = built; });
    }
    UI.with(|u| {
        let s = u.borrow();
        if let Some(b) = &s.bg_cache {
            if b.w == c.w && b.h == c.h && b.px.len() == c.px.len() {
                c.px.copy_from_slice(&b.px);
                return true;
            }
        }
        false
    })
}

fn bg_thumb_draw(c: &mut Canvas, dst: RectF, rad: f32, path: &str, alpha: f32) {
    let key = file_key(path);
    let need = UI.with(|u| u.borrow().bg_thumb.as_ref().map(|b| b.key != key).unwrap_or(true));
    if need {
        let got = img::load_image_rgba(Path::new(path), 640, 480)
            .map(|(w, h, px)| ImgCache { key: key.clone(), w, h, px });
        UI.with(|u| { u.borrow_mut().bg_thumb = got; });
    }
    let (px, w, h) = UI.with(|u| {
        let s = u.borrow();
        match &s.bg_thumb { Some(b) if b.key == key => (Some(b.px.clone()), b.w, b.h), _ => (None, 0, 0) }
    });
    if let Some(px) = px { draw_round_image(c, dst, rad, &px, w, h, alpha); }
}

fn icon_thumb_draw(c: &mut Canvas, dst: RectF, rad: f32, path: &str) {
    let key = file_key(path);
    let need = UI.with(|u| u.borrow().icon_thumb.as_ref().map(|b| b.key != key).unwrap_or(true));
    if need {
        let got = img::load_square(Path::new(path), 192)
            .map(|(side, px)| ImgCache { key: key.clone(), w: side, h: side, px });
        UI.with(|u| { u.borrow_mut().icon_thumb = got; });
    }
    let (px, w, h) = UI.with(|u| {
        let s = u.borrow();
        match &s.icon_thumb { Some(b) if b.key == key => (Some(b.px.clone()), b.w, b.h), _ => (None, 0, 0) }
    });
    if let Some(px) = px { draw_round_image(c, dst, rad, &px, w, h, 1.0); }
}

fn rgb(c: u32) -> (u8, u8, u8) { (((c >> 16) & 255) as u8, ((c >> 8) & 255) as u8, (c & 255) as u8) }
fn cu(c: (u8, u8, u8)) -> u32 { ((c.0 as u32) << 16) | ((c.1 as u32) << 8) | c.2 as u32 }
fn sc() -> f32 { dpx(100) as f32 / 100.0 }

fn ensure_fonts() {
    UI.with(|u| {
        let mut s = u.borrow_mut();
        if s.fonts.is_some() { return; }
        let face = w("Segoe UI");
        let mk = |h: i32, weight: i32| unsafe {
            CreateFontW(-dpx(h), 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr())
        };
        s.fonts = Some(Fonts { title: mk(19, 700), small: mk(11, 400), body: mk(13, 400), bold: mk(13, 600) });
    });
}

fn invalidate(hwnd: HWND) {
    if !hwnd.is_null() { unsafe { InvalidateRect(hwnd, ptr::null(), 0); } }
}
pub fn invalidate_settings() {
    let h = APP.with(|c| match c.try_borrow() {
        Ok(a) => { crate::preview_sync(&a.cfg); a.settings }
        Err(_) => ptr::null_mut(),
    });
    invalidate(h);
    crate::refresh_screen_preview();
}

fn slider_range(i: usize) -> (i32, i32) {
    match i {
        0 => (0, 150), 1 => (0, 150), 2 => (0, 100), 3 => (1, 20), 4 => (0, 180),
        5 => (1, 24), 6 => (4, 200), 7 => (10, 100), 8 => (0, 6),
        9 => (-200, 200), 10 => (-200, 200), 11 => (0, 20), _ => (0, 12),
    }
}
fn slider_val(c: &Config, i: usize) -> i32 {
    match i {
        0 => c.arm_len, 1 => c.arm_len_v, 2 => c.gap, 3 => c.thickness, 4 => c.rotation,
        5 => c.dot_radius, 6 => c.circle_radius, 7 => c.opacity, 8 => c.outline,
        9 => c.offset_x, 10 => c.offset_y, 11 => c.glow, _ => c.shadow,
    }
}
fn set_slider_val(c: &mut Config, i: usize, v: i32) {
    match i {
        0 => c.arm_len = v, 1 => c.arm_len_v = v, 2 => c.gap = v, 3 => c.thickness = v,
        4 => c.rotation = v, 5 => c.dot_radius = v, 6 => c.circle_radius = v, 7 => c.opacity = v,
        8 => c.outline = v, 9 => c.offset_x = v, 10 => c.offset_y = v, 11 => c.glow = v,
        _ => c.shadow = v,
    }
    clamp_cfg(c);
}
fn slider_text(i: usize, v: i32) -> String {
    match i {
        4 => format!("{}°", v),
        7 => format!("{}%", v),
        9 | 10 => if v == 0 { "0 px".to_string() } else { format!("{:+} px", v) },
        _ => format!("{} px", v),
    }
}
fn toggle_val(c: &Config, i: usize) -> bool {
    match i { 0 => c.dot, 1 => c.circle, _ => c.visible }
}

struct Layout {
    k: f32,
    close: RectF, min: RectF, tabbar: RectF, tabs: [RectF; 4],
    card1: RectF, field: RectF, refresh: RectF, preview_btn: RectF,
    p_field: RectF, p_save: RectF,
    s_auto: RectF, s_min: RectF, s_copy: RectF, s_langs: [RectF; 18], s_donate: RectF,
    card2: RectF, seg: RectF, page_tabs: [RectF; 3], slider_y: [f32; 13], slider_x: (f32, f32), value_x1: f32,
    card3: RectF, toggle: [RectF; 3], reset: RectF, color_row: RectF,
    pix_grid: RectF, pix_tools: [RectF; 4], pix_tpl: [RectF; 6], pix_mirror: RectF, pix_color: RectF,
    pix_slider_y: [f32; 2],
    c_card1: RectF, c_bg_prev: RectF, c_pick_bg: RectF, c_clear_bg: RectF,
    c_card2: RectF, c_icon_prev: RectF, c_pick_icon: RectF, c_clear_icon: RectF,
    c_reset_look: RectF, c_shortcut: RectF, c_card3: RectF,
}
impl Layout {
    fn new(cw: i32) -> Layout {
        let k = cw as f32 / 560.0;
        let r = |x0: f32, y0: f32, x1: f32, y1: f32| RectF::new(x0 * k, y0 * k, x1 * k, y1 * k);
        // content sits 44 px lower than the original single-page layout to make room for the tab bar
        let dy = 44.0;
        let mut slider_y = [0f32; 13];
        // page 0 (shape): 7 sliders; page 1 (effects): 6 sliders
        for i in 0..7 { slider_y[i] = (390.0 + i as f32 * 35.0) * k; }
        for i in 0..6 { slider_y[7 + i] = (392.0 + i as f32 * 37.0) * k; }
        let zero = RectF::new(0.0, 0.0, 0.0, 0.0);
        let mut toggle = [zero; 3];
        toggle[0] = r(42.0, 808.0, 274.0, 842.0);
        toggle[1] = r(286.0, 808.0, 518.0, 842.0);
        toggle[2] = r(42.0, 848.0, 518.0, 882.0);
        let tabs = [r(30.0, 66.0, 152.0, 96.0), r(156.0, 66.0, 278.0, 96.0),
                    r(282.0, 66.0, 404.0, 96.0), r(408.0, 66.0, 530.0, 96.0)];
        let mut s_langs = [zero; 18];
        for row in 0..6 {
            for col in 0..3 {
                let x = 42.0 + col as f32 * 160.67;
                let y = 606.0 + row as f32 * 25.0;
                s_langs[row * 3 + col] = r(x, y, x + 154.67, y + 22.0);
            }
        }
        Layout {
            k, close: r(500.0, 12.0, 536.0, 48.0), min: r(458.0, 12.0, 494.0, 48.0),
            tabbar: r(24.0, 62.0, 536.0, 100.0), tabs,
            card1: r(24.0, 66.0 + dy, 536.0, 168.0 + dy), field: r(42.0, 108.0 + dy, 416.0, 154.0 + dy),
            refresh: r(426.0, 108.0 + dy, 518.0, 154.0 + dy),
            // control strip above the geometry card: three sub-pages + reset
            page_tabs: [r(42.0, 266.0, 148.0, 302.0), r(154.0, 266.0, 260.0, 302.0), r(266.0, 266.0, 372.0, 302.0)],
            pix_grid: r(42.0, 316.0, 312.0, 586.0),
            pix_tools: [r(326.0, 316.0, 419.0, 348.0), r(425.0, 316.0, 518.0, 348.0),
                        r(326.0, 354.0, 419.0, 386.0), r(425.0, 354.0, 518.0, 386.0)],
            pix_mirror: r(326.0, 396.0, 518.0, 430.0),
            pix_tpl: [r(326.0, 510.0, 386.0, 538.0), r(392.0, 510.0, 452.0, 538.0), r(458.0, 510.0, 518.0, 538.0),
                      r(326.0, 544.0, 386.0, 572.0), r(392.0, 544.0, 452.0, 572.0), r(458.0, 544.0, 518.0, 572.0)],
            pix_color: r(326.0, 578.0, 518.0, 608.0),
            pix_slider_y: [640.0 * k, 706.0 * k],
            // "ПРЕДПРОСМОТР" button inside the preview box (pv = 42..170 x 360..628)
            preview_btn: r(50.0, 590.0, 162.0, 620.0),
            p_field: r(42.0, 158.0, 388.0, 204.0), p_save: r(398.0, 158.0, 518.0, 204.0),
            s_auto: r(42.0, 166.0, 518.0, 218.0), s_min: r(42.0, 320.0, 518.0, 372.0),
            s_copy: r(396.0, 468.0, 518.0, 514.0),
            s_langs, s_donate: r(392.0, 800.0, 518.0, 840.0),
            card2: r(24.0, 224.0, 536.0, 756.0), seg: r(42.0, 310.0, 518.0, 352.0),
            slider_y, slider_x: (196.0 * k, 462.0 * k), value_x1: 516.0 * k,
            card3: r(24.0, 768.0, 536.0, 884.0), toggle,
            reset: r(378.0, 266.0, 518.0, 302.0),
            color_row: r(42.0, 634.0, 518.0, 678.0),
            c_card1: r(24.0, 110.0, 536.0, 372.0), c_bg_prev: r(42.0, 154.0, 518.0, 300.0),
            c_pick_bg: r(42.0, 322.0, 282.0, 360.0), c_clear_bg: r(296.0, 322.0, 518.0, 360.0),
            c_card2: r(24.0, 384.0, 536.0, 656.0), c_icon_prev: r(42.0, 428.0, 138.0, 524.0),
            c_pick_icon: r(42.0, 550.0, 282.0, 588.0), c_clear_icon: r(296.0, 550.0, 518.0, 588.0),
            c_reset_look: r(42.0, 600.0, 266.0, 640.0), c_shortcut: r(280.0, 600.0, 518.0, 640.0),
            c_card3: r(24.0, 666.0, 536.0, 884.0),
        }
    }
    fn hit_chrome(&self, x: f32, y: f32) -> Option<Hit> {
        if self.close.contains(x, y) { return Some(Hit::Close); }
        if self.min.contains(x, y) { return Some(Hit::Minimize); }
        for i in 0..4 { if self.tabs[i].contains(x, y) { return Some(Hit::Tab(i)); } }
        None
    }
    fn hit_settings(&self, x: f32, y: f32) -> Hit {
        if let Some(h) = self.hit_chrome(x, y) { return h; }
        if self.s_auto.contains(x, y) { return Hit::Autostart; }
        if self.s_min.contains(x, y) { return Hit::StartMinimized; }
        if self.s_copy.contains(x, y) { return Hit::CopyDiscord; }
        for i in 0..18 { if self.s_langs[i].contains(x, y) { return Hit::Lang(i); } }
        if self.s_donate.contains(x, y) { return Hit::Donate; }
        Hit::None
    }
    fn preset_row(&self, i: usize) -> RectF {
        let top = 304.0 + i as f32 * 68.0;
        RectF::new(36.0 * self.k, top * self.k, 524.0 * self.k, (top + 60.0) * self.k)
    }
    fn preset_apply_rect(&self, i: usize) -> RectF {
        let top = 304.0 + i as f32 * 68.0 + 12.0;
        RectF::new(388.0 * self.k, top * self.k, 464.0 * self.k, (top + 36.0) * self.k)
    }
    fn preset_del_rect(&self, i: usize) -> RectF {
        let top = 304.0 + i as f32 * 68.0 + 10.0;
        RectF::new(474.0 * self.k, top * self.k, 514.0 * self.k, (top + 40.0) * self.k)
    }
    fn hit_presets(&self, x: f32, y: f32) -> Hit {
        if let Some(h) = self.hit_chrome(x, y) { return h; }
        if self.p_field.contains(x, y) { return Hit::PresetInput; }
        if self.p_save.contains(x, y) { return Hit::PresetSave; }
        let scroll = UI.with(|u| u.borrow().preset_scroll);
        let cnt = crate::presets_count();
        for i in 0..PRESET_VISIBLE {
            if scroll + i >= cnt { break; }
            if self.preset_row(i).contains(x, y) {
                if self.preset_del_rect(i).contains(x, y) { return Hit::PresetDelete(scroll + i); }
                if self.preset_apply_rect(i).contains(x, y) { return Hit::PresetApply(scroll + i); }
            }
        }
        Hit::None
    }
    fn hit(&self, x: f32, y: f32, page: usize) -> Hit {
        if let Some(h) = self.hit_chrome(x, y) { return h; }
        if page != 2 && self.preview_btn.contains(x, y) { return Hit::Preview; }
        if self.field.contains(x, y) { return Hit::ProcField; }
        if self.refresh.contains(x, y) { return Hit::Refresh; }
        for i in 0..3 { if self.page_tabs[i].contains(x, y) { return Hit::MainPage(i); } }
        if self.reset.contains(x, y) { return Hit::Reset; }
        if page == 0 {
            let seg = self.seg.inset(4.0 * self.k);
            if seg.contains(x, y) {
                let idx = ((x - seg.x0) / seg.w() * 7.0) as usize;
                return Hit::Segment(idx.min(6));
            }
            let pad = 12.0 * self.k; let hy = 15.0 * self.k;
            for i in 0..7 {
                if x >= self.slider_x.0 - pad && x <= self.slider_x.1 + pad
                    && y >= self.slider_y[i] - hy && y <= self.slider_y[i] + hy { return Hit::Slider(i); }
            }
            if self.color_row.contains(x, y) { return Hit::Custom; }
        } else if page == 1 {
            let pad = 12.0 * self.k; let hy = 15.0 * self.k;
            for j in 0..6 {
                let i = 7 + j;
                if x >= self.slider_x.0 - pad && x <= self.slider_x.1 + pad
                    && y >= self.slider_y[i] - hy && y <= self.slider_y[i] + hy { return Hit::Slider(i); }
            }
        } else {
            if self.pix_grid.contains(x, y) {
                let cell = (self.pix_grid.w()) / crate::PIX_N as f32;
                let col = ((x - self.pix_grid.x0) / cell).floor() as i32;
                let row = ((y - self.pix_grid.y0) / cell).floor() as i32;
                if col >= 0 && row >= 0 && col < crate::PIX_N as i32 && row < crate::PIX_N as i32 {
                    return Hit::PixCell(row as usize * crate::PIX_N + col as usize);
                }
            }
            for i in 0..4 { if self.pix_tools[i].contains(x, y) { return Hit::PixTool(i); } }
            if self.pix_mirror.contains(x, y) { return Hit::PixMirror; }
            if self.pix_color.contains(x, y) { return Hit::PixColor; }
            for i in 0..6 { if self.pix_tpl[i].contains(x, y) { return Hit::PixTpl(i); } }
            let pad = 12.0 * self.k; let hy = 15.0 * self.k;
            for j in 0..2 {
                if x >= self.slider_x.0 - pad && x <= self.slider_x.1 + pad
                    && y >= self.pix_slider_y[j] - hy && y <= self.pix_slider_y[j] + hy { return Hit::Slider(PIX_SLIDER_IDX[j]); }
            }
        }
        // the bottom toggle card is shared by all pages; on the Pixels page only visibility matters there,
        // but keeping all three toggles clickable is harmless and consistent with the other pages
        for i in 0..3 { if self.toggle[i].contains(x, y) { return Hit::Toggle(i); } }
        Hit::None
    }
    fn hit_custom(&self, x: f32, y: f32) -> Hit {
        if let Some(h) = self.hit_chrome(x, y) { return h; }
        if self.c_pick_bg.contains(x, y) { return Hit::PickBg; }
        if self.c_clear_bg.contains(x, y) { return Hit::ClearBg; }
        if self.c_pick_icon.contains(x, y) { return Hit::PickIcon; }
        if self.c_clear_icon.contains(x, y) { return Hit::ClearIcon; }
        if self.c_reset_look.contains(x, y) { return Hit::ResetLook; }
        if self.c_shortcut.contains(x, y) { return Hit::MakeShortcut; }
        let code = picker::ThemeLayout::new(self.k).hit(x, y);
        if code >= 0 { return Hit::ThemePick(code); }
        Hit::None
    }
    fn hit_for(&self, x: f32, y: f32, tab: usize, page: usize) -> Hit {
        if tab == 1 { self.hit_custom(x, y) } else if tab == 2 { self.hit_presets(x, y) }
        else if tab == 3 { self.hit_settings(x, y) } else { self.hit(x, y, page) }
    }
}

pub fn sync_from_app(_app: &App) { invalidate_settings(); }

pub fn refresh_processes(app: &mut App) {
    let mut list = enum_windows();
    let target = app.cfg.target_process.clone();
    if target.is_empty() {
        app.target_pid = 0;
        app.target_hwnd = ptr::null_mut();
    } else {
        if !list.iter().any(|e| proc_matches(e, &target)) {
            list.push(ProcEntry { pid: 0, exe: target.clone(),
                                  title: tr("не запущен").to_string(), hwnd: ptr::null_mut() });
        }
        let want_pid = app.target_pid;
        let chosen = list.iter().find(|e| e.pid != 0 && proc_matches(e, &target)
                                          && (want_pid == 0 || e.pid == want_pid))
            .or_else(|| list.iter().find(|e| e.pid != 0 && proc_matches(e, &target)));
        if let Some(e) = chosen {
            app.target_pid = e.pid;
            app.target_hwnd = e.hwnd;
            if !app.cfg.target_process.eq_ignore_ascii_case(&e.exe) {
                app.cfg.target_process = e.exe.clone();
                save_config(app);
            }
        }
    }
    let popup = UI.with(|u| { let mut s = u.borrow_mut(); s.procs = list; s.popup });
    invalidate(app.settings);
    invalidate(popup);
}

fn exe_name(e: &ProcEntry) -> &str {
    e.exe.rsplit('\\').next().unwrap_or(&e.exe)
}

fn process_display(cfg: &Config, procs: &[ProcEntry]) -> String {
    if cfg.target_process.is_empty() { return tr("Процесс не выбран — нажмите, чтобы выбрать").to_string(); }
    let target = &cfg.target_process;
    match procs.iter().find(|e| e.pid != 0 && proc_matches(e, target)) {
        Some(e) => format!("{}   ·   PID {}   ·   {}", exe_name(e), e.pid, e.title),
        None => match procs.iter().find(|e| proc_matches(e, target)) {
            Some(e) => format!("{}   ·   {}", exe_name(e), e.title),
            None => target.rsplit('\\').next().unwrap_or(target).to_string(),
        },
    }
}

fn selected_index() -> usize {
    let (tp, pid) = APP.with(|c| match c.try_borrow() {
        Ok(a) => (a.cfg.target_process.clone(), a.target_pid),
        Err(_) => (String::new(), 0),
    });
    if tp.is_empty() { return usize::MAX; }
    UI.with(|u| {
        let s = u.borrow();
        if let Some(p) = s.procs.iter().position(|e| e.pid != 0 && e.pid == pid && proc_matches(e, &tp)) { return p; }
        if let Some(p) = s.procs.iter().position(|e| e.pid != 0 && proc_matches(e, &tp)) { return p; }
        if let Some(p) = s.procs.iter().position(|e| proc_matches(e, &tp)) { return p; }
        usize::MAX
    })
}

fn apply_slider(i: usize, val: i32) {
    APP.with(|c| {
        if let Ok(mut a) = c.try_borrow_mut() {
            set_slider_val(&mut a.cfg, i, val);
            schedule_save(&a);
            update_overlay(&mut a);
        }
    });
    invalidate_settings();
}

fn slider_from_x(l: &Layout, i: usize, x: f32) -> i32 {
    let (min, max) = slider_range(i);
    let t = ((x - l.slider_x.0) / (l.slider_x.1 - l.slider_x.0)).clamp(0.0, 1.0);
    min + (t * (max - min) as f32).round() as i32
}

fn set_style(i: usize) {
    APP.with(|c| if let Ok(mut a) = c.try_borrow_mut() {
        a.cfg.style = i % 7;
        save_config(&a);
        update_overlay(&mut a);
    });
    invalidate_settings();
}

// ---------- pixel-art crosshair editor helpers ----------
fn pixel_template(kind: usize) -> [u8; crate::PIX_CELLS] {
    use crate::PIX_N;
    let mut p = [0u8; crate::PIX_CELLS];
    let c = (PIX_N / 2) as i32;
    let mut set = |x: i32, y: i32, v: u8| {
        if x >= 0 && y >= 0 && (x as usize) < PIX_N && (y as usize) < PIX_N {
            p[y as usize * PIX_N + x as usize] = v;
        }
    };
    match kind {
        0 => { // classic cross
            for d in 2..=6 { set(c + d, c, 1); set(c - d, c, 1); set(c, c + d, 1); set(c, c - d, 1); }
            set(c, c, 2);
        }
        1 => { // diagonal X
            for d in 2..=6 {
                set(c + d, c + d, 1); set(c + d, c - d, 1);
                set(c - d, c + d, 1); set(c - d, c - d, 1);
            }
            set(c, c, 2);
        }
        2 => { // T-shape
            for d in 0..=6 { set(c - d, c - 6, 1); set(c + d, c - 6, 1); }
            for d in 1..=6 { set(c, c - 6 + d, 1); }
        }
        3 => { // circle outline
            for y in 0..PIX_N as i32 {
                for x in 0..PIX_N as i32 {
                    let dx = (x - c) as f32; let dy = (y - c) as f32;
                    if ((dx * dx + dy * dy).sqrt() - 5.2).abs() < 0.55 { set(x, y, 1); }
                }
            }
        }
        4 => { // diamond outline
            for y in 0..PIX_N as i32 {
                for x in 0..PIX_N as i32 {
                    if (x - c).abs() + (y - c).abs() == 5 { set(x, y, 1); }
                }
            }
        }
        _ => { // corner brackets
            for d in 2..=6 {
                set(c + d, c + 6, 1); set(c - d, c + 6, 1);
                set(c + d, c - 6, 1); set(c - d, c - 6, 1);
                set(c + 6, c + d, 1); set(c - 6, c + d, 1);
                set(c + 6, c - d, 1); set(c - 6, c - d, 1);
            }
        }
    }
    p
}

fn pixel_apply(f: impl FnOnce(&mut [u8; crate::PIX_CELLS])) {
    APP.with(|c| if let Ok(mut a) = c.try_borrow_mut() {
        f(&mut a.cfg.pixel_data);
        if a.cfg.style != 6 { a.cfg.style = 6; }
        save_config(&a);
        update_overlay(&mut a);
    });
    invalidate_settings();
}

fn pixel_set_cell(col: i32, row: i32, val: u8) {
    use crate::PIX_N;
    let n = PIX_N as i32;
    if col < 0 || row < 0 || col >= n || row >= n { return; }
    let idx = row as usize * PIX_N + col as usize;
    let mut changed = false;
    APP.with(|c| if let Ok(mut a) = c.try_borrow_mut() {
        if a.cfg.style != 6 {
            a.cfg.style = 6;
            changed = true;
        }
        if a.cfg.pixel_data[idx] != val {
            a.cfg.pixel_data[idx] = val;
            changed = true;
        }
        if changed {
            schedule_save(&a);
            update_overlay(&mut a);
        }
    });
    if changed { invalidate_settings(); }
}

fn pixel_paint(col: i32, row: i32, val: u8) {
    use crate::PIX_N;
    let mirror = UI.with(|u| u.borrow().pix_mirror);
    pixel_set_cell(col, row, val);
    if mirror {
        let n = PIX_N as i32;
        pixel_set_cell(n - 1 - col, row, val);
    }
}

// Paints every cell along the segment between two grid cells so fast strokes leave no gaps.
fn pixel_paint_line(c0: i32, r0: i32, c1: i32, r1: i32, val: u8) {
    if c0 < 0 || r0 < 0 { pixel_paint(c1, r1, val); return; }
    let steps = (c1 - c0).abs().max((r1 - r0).abs());
    if steps <= 0 { pixel_paint(c1, r1, val); return; }
    for i in 1..=steps {
        let t = i as f32 / steps as f32;
        let c = c0 + ((c1 - c0) as f32 * t).round() as i32;
        let r = r0 + ((r1 - r0) as f32 * t).round() as i32;
        pixel_paint(c, r, val);
    }
}

fn pixel_grid_cell(l: &Layout, x: f32, y: f32) -> (i32, i32) {
    let cell = l.pix_grid.w() / crate::PIX_N as f32;
    (((x - l.pix_grid.x0) / cell).floor() as i32, ((y - l.pix_grid.y0) / cell).floor() as i32)
}

fn pixel_rotate() {
    use crate::PIX_N;
    pixel_apply(|p| {
        let old = *p;
        for r in 0..PIX_N {
            for c in 0..PIX_N {
                p[r * PIX_N + c] = old[(PIX_N - 1 - c) * PIX_N + r];
            }
        }
    });
}

fn pixel_apply_template(kind: usize) {
    if kind >= 6 { return; }
    let tpl = pixel_template(kind);
    pixel_apply(|p| { *p = tpl; });
}

fn toggle_field(i: usize) {
    APP.with(|c| if let Ok(mut a) = c.try_borrow_mut() {
        match i {
            0 => a.cfg.dot = !a.cfg.dot,
            1 => a.cfg.circle = !a.cfg.circle,
            _ => a.cfg.visible = !a.cfg.visible,
        }
        save_config(&a);
        update_overlay(&mut a);
    });
    invalidate_settings();
}

fn set_color(col: u32) {
    APP.with(|c| if let Ok(mut a) = c.try_borrow_mut() {
        a.cfg.color = col & 0xFFFFFF;
        save_config(&a);
        update_overlay(&mut a);
    });
    invalidate_settings();
}

fn reset_all() {
    APP.with(|c| if let Ok(mut a) = c.try_borrow_mut() {
        let had_look = !a.cfg.bg_image.is_empty() || !a.cfg.icon_image.is_empty();
        a.cfg = Config::default();
        refresh_processes(&mut a);
        save_config(&a);
        update_overlay(&mut a);
        if had_look { apply_icon_choice(&mut a, ""); relaunch_for_icon(&a); }
    });
    UI.with(|u| { let mut s = u.borrow_mut(); s.bg_cache = None; s.bg_thumb = None; s.icon_thumb = None; s.main_page = 0; });
    invalidate_settings();
}

fn choose_color(owner: HWND) {
    let data = APP.with(|c| match c.try_borrow_mut() {
        Ok(mut a) => Some((bgr_swap(a.cfg.color), a.cfg.custom_colors.as_mut_ptr())),
        Err(_) => None,
    });
    let (init, colors) = match data { Some(v) => v, None => return };
    let mut cc: CHOOSECOLORW = unsafe { zeroed() };
    cc.lStructSize = size_of::<CHOOSECOLORW>() as u32;
    cc.hwndOwner = owner;
    cc.rgbResult = init;
    cc.lpCustColors = colors;
    cc.Flags = CC_FULLOPEN | CC_RGBINIT | CC_ANYCOLOR;
    if unsafe { ChooseColorW(&mut cc) } != 0 {
        set_color(bgr_swap(cc.rgbResult));
    }
}

// ---------- appearance: background image + application icon ----------
fn pick_image_file(owner: HWND, title: &str) -> Option<String> {
    let mut buf = vec![0u16; 32768];
    let filter: Vec<u16> = "Изображения\0*.png;*.jpg;*.jpeg;*.bmp;*.gif;*.webp;*.ico\0Все файлы\0*.*\0\0"
        .encode_utf16().collect();
    let t = w(title);
    let mut ofn: OPENFILENAMEW = unsafe { zeroed() };
    ofn.lStructSize = size_of::<OPENFILENAMEW>() as u32;
    ofn.hwndOwner = owner;
    ofn.lpstrFilter = filter.as_ptr();
    ofn.nFilterIndex = 1;
    ofn.lpstrFile = buf.as_mut_ptr();
    ofn.nMaxFile = buf.len() as u32;
    ofn.lpstrTitle = t.as_ptr();
    // EXPLORER | FILEMUSTEXIST | PATHMUSTEXIST | NOCHANGEDIR | HIDEREADONLY
    ofn.Flags = 0x00080000 | 0x00001000 | 0x00000800 | 0x00000008 | 0x00000004;
    if unsafe { GetOpenFileNameW(&mut ofn) } == 0 { return None; }
    let n = buf.iter().position(|c| *c == 0).unwrap_or(0);
    if n == 0 { return None; }
    Some(String::from_utf16_lossy(&buf[..n]))
}

fn set_bg(path: String) {
    if img::load_image_rgba(Path::new(&path), 32, 32).is_none() { return; }
    APP.with(|c| if let Ok(mut a) = c.try_borrow_mut() {
        a.cfg.bg_image = path;
        save_config(&a);
    });
    UI.with(|u| { let mut s = u.borrow_mut(); s.bg_cache = None; s.bg_thumb = None; });
    invalidate_settings();
}

fn clear_bg() {
    APP.with(|c| if let Ok(mut a) = c.try_borrow_mut() {
        a.cfg.bg_image.clear();
        save_config(&a);
    });
    UI.with(|u| { let mut s = u.borrow_mut(); s.bg_cache = None; s.bg_thumb = None; });
    invalidate_settings();
}

fn ico_out_path(app: &App) -> PathBuf {
    match app.path.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir.join("icon.ico"),
        _ => PathBuf::from("icon.ico"),
    }
}

fn tray_set_icon(hwnd: HWND, hicon: HICON) {
    if hwnd.is_null() || hicon.is_null() { return; }
    unsafe {
        let mut nid: NOTIFYICONDATAW = zeroed();
        nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = hwnd;
        nid.uID = 1;
        nid.uFlags = NIF_ICON;
        nid.hIcon = hicon;
        Shell_NotifyIconW(1, &nid); // NIM_MODIFY
    }
}

fn apply_window_icons(app: &App, big: HICON, small: HICON) {
    let popup = UI.with(|u| u.borrow().popup);
    for h in [app.overlay, app.settings, popup] {
        if h.is_null() { continue; }
        unsafe {
            SendMessageW(h, 0x0080, 1, big as isize);  // WM_SETICON, ICON_BIG
            SendMessageW(h, 0x0080, 0, small as isize); // WM_SETICON, ICON_SMALL
        }
    }
    tray_set_icon(app.overlay, small);
}

// Builds the cached multi-size .ico, pushes the icon to every window/tray and rebinds the desktop shortcut.
fn apply_icon_choice(app: &mut App, path: &str) {
    let out = ico_out_path(app);
    if path.is_empty() || !Path::new(path).exists() {
        let _ = std::fs::remove_file(&out);
        let big = app_icon(false);
        let small = app_icon(true);
        apply_window_icons(app, big, small);
        let exe = img::launcher_exe();
        img::update_shortcut(&exe, None);
        return;
    }
    let decoded = img::load_square(Path::new(path), 512);
    let mut ok = false;
    if let Some((side, px)) = decoded {
        let (bw, bh) = unsafe { (GetSystemMetrics(11), GetSystemMetrics(12)) };
        let (sw, sh) = unsafe { (GetSystemMetrics(49), GetSystemMetrics(50)) };
        let big = img::hicon_from_square(side, &px, bw.max(16), bh.max(16)).unwrap_or_else(|| app_icon(false));
        let small = img::hicon_from_square(side, &px, sw.max(12), sh.max(12)).unwrap_or_else(|| app_icon(true));
        apply_window_icons(app, big, small);
        ok = img::write_ico_from_file(Path::new(path), &out, &[16, 24, 32, 48, 64, 128, 256]);
    } else {
        apply_window_icons(app, app_icon(false), app_icon(true));
    }
    // SHCNE_ASSOCCHANGED: tell Explorer to drop cached icons for our .ico and shortcut.
    unsafe { SHChangeNotify(0x08000000, 0, ptr::null(), ptr::null()); }
    let exe = img::launcher_exe();
    if ok { img::update_shortcut(&exe, Some(&out)); } else { img::update_shortcut(&exe, None); }
    unsafe { SHChangeNotify(0x08000000, 0, ptr::null(), ptr::null()); }
}

// Restarts the app from a freshly copied exe whose embedded icon matches the choice, so the
// taskbar (which reads the exe file's icon and caches it per path) picks the new picture up.
fn relaunch_for_icon(app: &App) {
    if app.overlay.is_null() { return; }
    let Ok(cur) = std::env::current_exe() else { return; };
    if let Some(new_exe) = img::spawn_self_copy(&cur, &app.cfg.icon_image) {
        let out = ico_out_path(app);
        if !app.cfg.icon_image.is_empty() && out.exists() { img::update_shortcut(&new_exe, Some(&out)); }
        else { img::update_shortcut(&new_exe, None); }
        unsafe { PostMessageW(app.overlay, WM_CLOSE, 0, 0); }
    }
}

// Called once at startup from a launch outside the bin dir: hand off to the local copy.
pub fn relocate_on_startup(app: &App) -> bool {
    let Ok(cur) = std::env::current_exe() else { return false; };
    let bin = img::local_bin_dir();
    if cur.parent() == Some(bin.as_path()) { return false; }
    match img::spawn_self_copy(&cur, &app.cfg.icon_image) {
        Some(new_exe) => {
            if img::shortcut_exists() {
                let out = ico_out_path(app);
                if !app.cfg.icon_image.is_empty() && out.exists() { img::update_shortcut(&new_exe, Some(&out)); }
                else { img::update_shortcut(&new_exe, None); }
            }
            true
        }
        None => false,
    }
}

pub fn apply_saved_look(app: &mut App) {
    let icon = app.cfg.icon_image.clone();
    if icon.is_empty() { return; }
    if Path::new(&icon).exists() {
        apply_icon_choice(app, &icon);
    } else {
        app.cfg.icon_image.clear();
        save_config(app);
        apply_icon_choice(app, "");
    }
}

fn pick_bg(owner: HWND) {
    if let Some(p) = pick_image_file(owner, "Выберите фон приложения") { set_bg(p); }
}

fn pick_icon(owner: HWND) {
    let Some(p) = pick_image_file(owner, "Выберите иконку приложения") else { return; };
    if img::load_square(Path::new(&p), 64).is_none() { return; }
    APP.with(|c| if let Ok(mut a) = c.try_borrow_mut() {
        a.cfg.icon_image = p.clone();
        save_config(&a);
        apply_icon_choice(&mut a, &p);
        relaunch_for_icon(&a);
    });
    UI.with(|u| u.borrow_mut().icon_thumb = None);
    invalidate_settings();
}

fn clear_icon() {
    APP.with(|c| if let Ok(mut a) = c.try_borrow_mut() {
        a.cfg.icon_image.clear();
        save_config(&a);
        apply_icon_choice(&mut a, "");
        relaunch_for_icon(&a);
    });
    UI.with(|u| u.borrow_mut().icon_thumb = None);
    invalidate_settings();
}

fn reset_look() {
    APP.with(|c| if let Ok(mut a) = c.try_borrow_mut() {
        a.cfg.bg_image.clear();
        a.cfg.icon_image.clear();
        save_config(&a);
        apply_icon_choice(&mut a, "");
        relaunch_for_icon(&a);
    });
    UI.with(|u| { let mut s = u.borrow_mut(); s.bg_cache = None; s.bg_thumb = None; s.icon_thumb = None; });
    invalidate_settings();
}

fn set_theme_color(col: u32) {
    let col = col & 0xFFFFFF;
    APP.with(|c| if let Ok(mut a) = c.try_borrow_mut() {
        if a.cfg.theme_color != col {
            a.cfg.theme_color = col;
            save_config(&a);
        }
    });
    PAL_IDX.with(|c| c.set(col));
    UI.with(|u| { let mut s = u.borrow_mut(); s.bg_cache = None; s.rail_bg = None; s.content_cache = None; });
    invalidate_settings();
}

// Live theme preview while dragging the inline colour square / hue strip: re-themes the UI
// immediately without writing the config on every mouse move.
pub(super) fn preview_theme_color(col: u32) {
    let col = col & 0xFFFFFF;
    APP.with(|c| if let Ok(mut a) = c.try_borrow_mut() { a.cfg.theme_color = col; });
    PAL_IDX.with(|c| c.set(col));
    UI.with(|u| { let mut s = u.borrow_mut(); s.bg_cache = None; s.rail_bg = None; s.content_cache = None; });
    invalidate_settings();
}

fn make_shortcut() {
    APP.with(|c| if let Ok(a) = c.try_borrow() {
        let exe = img::launcher_exe();
        if a.cfg.icon_image.is_empty() || !Path::new(&a.cfg.icon_image).exists() {
            img::update_shortcut(&exe, None);
            return;
        }
        let out = ico_out_path(&a);
        let ok = out.exists() || img::write_ico_from_file(Path::new(&a.cfg.icon_image), &out, &[16, 24, 32, 48, 64, 128, 256]);
        if ok { img::update_shortcut(&exe, Some(&out)); } else { img::update_shortcut(&exe, None); }
    });
}

fn draw_button_dim(c: &mut Canvas, r: RectF, label: &str, k: f32) {
    let p = cur_pal();
    c.fill_rr(r, 11.0 * k, p.button, 0.55);
    c.stroke_rr(r, 11.0 * k, 1.0 * k, (255, 255, 255), 0.05);
    draw_text(c, r, label, font(3), 0xFFFFFF, 0.35, DT_SINGLE | DT_CENTER);
}

fn font(kind: usize) -> HFONT {
    UI.with(|u| {
        let s = u.borrow();
        match (&s.fonts, kind) {
            (Some(f), 0) => f.title, (Some(f), 1) => f.small, (Some(f), 2) => f.body,
            (Some(f), _) => f.bold, _ => ptr::null_mut(),
        }
    })
}

// Reusable DIB for GDI text. Building a full-window DIB per label cost ~80 ms/frame.
struct TextScratch { dc: HDC, bmp: HBITMAP, bits: *mut u32, w: i32, h: i32, oldb: HGDIOBJ }
impl Drop for TextScratch {
    fn drop(&mut self) {
        unsafe {
            if !self.oldb.is_null() { SelectObject(self.dc, self.oldb); }
            if !self.bmp.is_null() { DeleteObject(self.bmp); }
            if !self.dc.is_null() { DeleteDC(self.dc); }
        }
    }
}
thread_local! {
    static TEXT_SCRATCH: RefCell<Option<TextScratch>> = RefCell::new(None);
}

fn with_text_scratch<R>(w_px: i32, h_px: i32, f: impl FnOnce(HDC, *mut u32) -> R) -> Option<R> {
    TEXT_SCRATCH.with(|cell| {
        let mut slot = cell.borrow_mut();
        let need_new = match slot.as_ref() { Some(t) => t.w != w_px || t.h != h_px, None => true };
        if need_new { *slot = None; }
        if slot.is_none() {
            unsafe {
                let mut bmi: BITMAPINFO = zeroed();
                bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
                bmi.bmiHeader.biWidth = w_px; bmi.bmiHeader.biHeight = -h_px; bmi.bmiHeader.biPlanes = 1;
                bmi.bmiHeader.biBitCount = 32; bmi.bmiHeader.biCompression = 0;
                let dc = CreateCompatibleDC(ptr::null_mut());
                if dc.is_null() { return None; }
                let mut bits: *mut c_void = ptr::null_mut();
                let bmp = CreateDIBSection(dc, &bmi, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0);
                if bmp.is_null() || bits.is_null() { DeleteDC(dc); return None; }
                let oldb = SelectObject(dc, bmp);
                *slot = Some(TextScratch { dc, bmp, bits: bits as *mut u32, w: w_px, h: h_px, oldb });
            }
        }
        let t = slot.as_ref()?;
        Some(f(t.dc, t.bits))
    })
}

fn draw_text(c: &mut Canvas, r: RectF, s: &str, f: HFONT, fg: u32, alpha: f32, flags: u32) {
    if s.is_empty() || r.w() < 2.0 || r.h() < 2.0 { return; }
    let mut rc = r.rect();
    rc.left = rc.left.max(0); rc.top = rc.top.max(0);
    rc.right = rc.right.min(c.w); rc.bottom = rc.bottom.min(c.h);
    if rc.right <= rc.left || rc.bottom <= rc.top { return; }
    let cw = c.w;
    unsafe {
        let d = if alpha < 1.0 {
            let sr = ((fg >> 16) & 255) as f32; let sg = ((fg >> 8) & 255) as f32; let sb = (fg & 255) as f32;
            let bgc = 20.0f32; // blend toward the dark panel instead of white
            let a = alpha.clamp(0.0, 1.0);
            let bl = (sr * a + bgc * (1.0 - a)).round() as u32;
            let bg = (sg * a + bgc * (1.0 - a)).round() as u32;
            let bb = (sb * a + bgc * (1.0 - a)).round() as u32;
            (bl << 16) | (bg << 8) | bb
        } else { fg & 0xFFFFFF };
        let ws = w(s);
        let (x0, y0, x1, y1) = (rc.left as usize, rc.top as usize, rc.right as usize, rc.bottom as usize);
        let ok = with_text_scratch(c.w, c.h, |dc, bits| {
            // Only the label's rectangle is mirrored into the scratch DIB and back.
            for y in y0..y1 {
                let off = y * cw as usize;
                ptr::copy_nonoverlapping(c.px.as_ptr().add(off + x0), bits.add(off + x0), x1 - x0);
            }
            let oldf = SelectObject(dc, f as HGDIOBJ);
            SetBkMode(dc, 1);
            SetTextColor(dc, d);
            let mut trc = rc;
            DrawTextW(dc, ws.as_ptr(), -1, &mut trc, flags);
            SelectObject(dc, oldf);
            for y in y0..y1 {
                let off = y * cw as usize;
                ptr::copy_nonoverlapping(bits.add(off + x0), c.px.as_mut_ptr().add(off + x0), x1 - x0);
            }
        });
        let _ = ok;
    }
}

fn vgrad_rr(c: &mut Canvas, r: RectF, rad: f32, top: (u8, u8, u8), bot: (u8, u8, u8), a_top: f32, a_bot: f32) {
    let rad = rad.min(r.w() * 0.5).min(r.h() * 0.5).max(0.0);
    let (bx0, by0, bx1, by1) = ((r.x0.floor() as i32 - 1).max(0), (r.y0.floor() as i32 - 1).max(0),
                                (r.x1.ceil() as i32 + 1).min(c.w), (r.y1.ceil() as i32 + 1).min(c.h));
    let (cx, cy, hx, hy) = (r.cx(), r.cy(), r.w() * 0.5, r.h() * 0.5);
    let den = (r.h() - 1.0).max(1.0);
    for y in by0..by1 {
        let t = ((y as f32 + 0.5 - r.y0) / den).clamp(0.0, 1.0);
        let cr = top.0 as f32 + (bot.0 as f32 - top.0 as f32) * t;
        let cg = top.1 as f32 + (bot.1 as f32 - top.1 as f32) * t;
        let cb = top.2 as f32 + (bot.2 as f32 - top.2 as f32) * t;
        let a = a_top + (a_bot - a_top) * t;
        for x in bx0..bx1 {
            let px = x as f32 + 0.5; let py = y as f32 + 0.5;
            let qx = (px - cx).abs() - (hx - rad); let qy = (py - cy).abs() - (hy - rad);
            let ox = qx.max(0.0); let oy = qy.max(0.0);
            let sd = (ox * ox + oy * oy).sqrt() + qx.max(qy).min(0.0) - rad;
            let cov = (0.5 - sd).clamp(0.0, 1.0);
            if cov > 0.0 { c.fill_rr(RectF::new(x as f32, y as f32, x as f32 + 1.0, y as f32 + 1.0), 0.0, (cr as u8, cg as u8, cb as u8), cov * a); }
        }
    }
}

fn card(c: &mut Canvas, r: RectF, k: f32) {
    let p = cur_pal();
    vgrad_rr(c, r, 16.0 * k, p.card_top, p.card_bot, 0.94, 0.94);
    c.stroke_rr(r, 16.0 * k, 1.0 * k, (255, 255, 255), 0.08);
}

fn accent_bar(c: &mut Canvas, x: f32, y: f32, h: f32, k: f32) {
    let p = cur_pal();
    let r = RectF::new(x, y, x + 3.0 * k, y + h);
    vgrad_rr(c, r, 1.5 * k, p.accent_line, p.accent1, 1.0, 1.0);
}

fn draw_toggle(c: &mut Canvas, r: RectF, label: &str, on: bool, hover: bool, k: f32) {
    let p = cur_pal();
    vgrad_rr(c, r, 12.0 * k, if hover { p.button_hover } else { p.card_top },
             if hover { p.card_top } else { p.card_bot }, 0.95, 0.95);
    c.stroke_rr(r, 12.0 * k, 1.0 * k, if on { p.accent_line } else { (255, 255, 255) },
                if on { 0.62 } else if hover { 0.14 } else { 0.07 });
    let pw = 38.0 * k; let ph = 22.0 * k;
    let pill = RectF::new(r.x0 + 12.0 * k, r.cy() - ph * 0.5, r.x0 + 12.0 * k + pw, r.cy() + ph * 0.5);
    if on { vgrad_rr(c, pill, ph * 0.5, p.accent1, p.accent2, 1.0, 1.0); }
    else { c.fill_rr(pill, ph * 0.5, p.button_hover, 1.0); }
    let kx = if on { pill.x1 - ph * 0.5 } else { pill.x0 + ph * 0.5 };
    c.fill_circle(kx, pill.cy() + 1.0 * k, ph * 0.5 - 2.0 * k, p.scrim, 0.35);
    c.fill_circle(kx, pill.cy(), ph * 0.5 - 2.5 * k, (255, 255, 255), 1.0);
    draw_text(c, RectF::new(pill.x1 + 10.0 * k, r.y0, r.x1 - 8.0 * k, r.y1), label, font(2),
              0xFFFFFF, 1.0, DT_SINGLE);
}

fn draw_button(c: &mut Canvas, r: RectF, label: &str, hover: bool, k: f32) {
    let p = cur_pal();
    let bg = if hover { p.button_hover } else { p.button };
    c.fill_rr(r, 11.0 * k, bg, 1.0);
    c.stroke_rr(r, 11.0 * k, 1.0 * k, if hover { p.accent_line } else { (255, 255, 255) },
                if hover { 0.60 } else { 0.14 });
    draw_text(c, r.inset(5.0 * k), label, font(3), 0xFFFFFF, 1.0, DT_SINGLE | DT_CENTER | DT_ELLIPSIS);
}

fn draw_slider_at(c: &mut Canvas, l: &Layout, y: f32, i: usize, val: i32, accent: (u8, u8, u8),
                  hovered: bool, label: &'static str) {
    let p = cur_pal();
    let k = l.k;
    let (min, max) = slider_range(i);
    let t = ((val - min) as f32 / (max - min) as f32).clamp(0.0, 1.0);
    let th = 6.0 * k;
    let track = RectF::new(l.slider_x.0, y - th * 0.5, l.slider_x.1, y + th * 0.5);
    c.fill_rr(track, th * 0.5, p.panel, 1.0);
    c.stroke_rr(track, th * 0.5, 1.0 * k, (255, 255, 255), 0.06);
    let fx = (l.slider_x.0 + (l.slider_x.1 - l.slider_x.0) * t).max(l.slider_x.0 + th);
    let fill = RectF::new(l.slider_x.0, y - th * 0.5, fx, y + th * 0.5);
    vgrad_rr(c, fill, th * 0.5, p.accent1, p.accent2, 1.0, 1.0);
    let kr = if hovered { 9.0 * k } else { 8.0 * k };
    c.fill_circle(fx, y + 1.5 * k, kr + 1.0 * k, p.scrim, 0.45);
    c.fill_circle(fx, y, kr, p.panel, 1.0);
    c.stroke_circle(fx, y, kr - 1.0 * k, 2.0 * k, accent, 1.0);
    c.fill_circle(fx, y, if hovered { 3.2 * k } else { 2.6 * k }, (255, 255, 255), 1.0);
    let lab = RectF::new(l.slider_x.0, y - 25.0 * k, l.slider_x.0 + 180.0 * k, y - 7.0 * k);
    draw_text(c, lab, tr(label), font(2), 0xFFFFFF, 1.0, DT_SINGLE);
    let vr = RectF::new(l.slider_x.1 + 4.0 * k, y - 11.0 * k, l.value_x1, y + 11.0 * k);
    draw_text(c, vr, &slider_text(i, val), font(3), 0xFFFFFF, 1.0, DT_SINGLE | DT_RIGHT);
}

fn draw_slider(c: &mut Canvas, l: &Layout, i: usize, val: i32, accent: (u8, u8, u8), hovered: bool) {
    draw_slider_at(c, l, l.slider_y[i], i, val, accent, hovered, SLIDER_LABELS[i]);
}

// Shared renderer for the in-window preview box AND the floating preview on the real screen:
// 1:1 real pixels while it fits, otherwise the geometry is scaled down to the box half-size.
// Both previews therefore always show the crosshair with exactly the same pixel proportions.
pub fn render_preview_bitmap(cfg: &Config) -> (i32, Vec<u32>) {
    let maxhalf = ((dpx(132) as f32) * 0.5 - dpx(14) as f32).max(8.0);
    let (mut sz, mut pix) = render_crosshair(cfg);
    let half = sz as f32 * 0.5;
    if half > maxhalf {
        let s = maxhalf / half;
        let mut q = cfg.clone();
        q.arm_len = ((q.arm_len as f32) * s).round() as i32;
        q.arm_len_v = ((q.arm_len_v as f32) * s).round() as i32;
        q.gap = ((q.gap as f32) * s).round() as i32;
        q.thickness = ((q.thickness as f32) * s).round().max(1.0) as i32;
        q.dot_radius = ((q.dot_radius as f32) * s).round().max(1.0) as i32;
        q.circle_radius = ((q.circle_radius as f32) * s).round().max(2.0) as i32;
        q.outline = ((q.outline as f32) * s).round().clamp(0.0, 2.0) as i32;
        q.offset_x = ((q.offset_x as f32) * s).round() as i32;
        q.offset_y = ((q.offset_y as f32) * s).round() as i32;
        q.glow = ((q.glow as f32) * s).round() as i32;
        q.shadow = ((q.shadow as f32) * s).round() as i32;
        let r2 = render_crosshair(&q);
        sz = r2.0; pix = r2.1;
    }
    (sz, pix)
}

fn blit_premul(c: &mut Canvas, ox: i32, oy: i32, size: i32, px: &[u32]) {
    for y in 0..size { for x in 0..size {
        let s = px[(y * size + x) as usize];
        let a8 = ((s >> 24) & 255) as f32;
        if a8 <= 0.0 { continue; }
        let dx = ox + x; let dy = oy + y;
        if dx < 0 || dy < 0 || dx >= c.w || dy >= c.h { continue; }
        // Source pixels are premultiplied by alpha; Canvas::blend expects straight colour + alpha.
        let inv = 255.0 / a8;
        let r = (((s >> 16) & 255) as f32 * inv).clamp(0.0, 255.0);
        let g = (((s >> 8) & 255) as f32 * inv).clamp(0.0, 255.0);
        let b = ((s & 255) as f32 * inv).clamp(0.0, 255.0);
        c.blend(dx, dy, r, g, b, a8 / 255.0);
    }}
}

fn draw_preview(c: &mut Canvas, pv: RectF, cfg: &Config, k: f32, hov: Hit) {
    let p = cur_pal();
    vgrad_rr(c, pv, 12.0 * k, p.panel, p.bg_bot, 1.0, 1.0);
    c.stroke_rr(pv, 12.0 * k, 1.0 * k, (255, 255, 255), 0.06);
    let step = 22.0 * k;
    let mut gy = pv.y0 + step;
    while gy < pv.y1 - 8.0 * k {
        let mut gx = pv.x0 + step;
        while gx < pv.x1 - 8.0 * k {
            c.fill_circle(gx, gy, 1.0 * k, p.accent_line, 0.20);
            gx += step;
        }
        gy += step;
    }
    // subtle glow in the crosshair color behind the preview
    let gcol = rgb(cfg.color);
    c.fill_circle(pv.cx(), pv.cy(), 64.0 * k, gcol, 0.035);
    c.fill_circle(pv.cx(), pv.cy(), 40.0 * k, gcol, 0.04);
    let (sz, pix) = render_preview_bitmap(cfg);
    let ox = (pv.cx() - sz as f32 * 0.5).round() as i32;
    let oy = (pv.cy() - sz as f32 * 0.5).round() as i32;
    blit_premul(c, ox, oy, sz, &pix);
    // "ПРЕДПРОСМОТР" is a button: it opens/closes the attached scene-preview window.
    let pb = RectF::new(pv.x0 + 8.0 * k, pv.y1 - 38.0 * k, pv.x1 - 8.0 * k, pv.y1 - 8.0 * k);
    let open = crate::preview_is_open();
    let hp = hov == Hit::Preview;
    if open {
        vgrad_rr(c, pb, 9.0 * k, p.accent1, p.accent2, 1.0, 1.0);
        c.stroke_rr(pb, 9.0 * k, 1.4 * k, (255, 255, 255), 0.95);
    } else {
        c.fill_rr(pb, 9.0 * k, if hp { p.button_hover } else { p.button }, 0.96);
        c.stroke_rr(pb, 9.0 * k, if hp { 1.5 * k } else { 1.0 * k },
                    if hp { p.accent_line } else { (255, 255, 255) }, if hp { 0.85 } else { 0.22 });
    }
    draw_text(c, pb, tr("ПРЕДПРОСМОТР"), font(1), 0xFFFFFF, 1.0, DT_SINGLE | DT_CENTER);
}

// ---------- attached on-screen preview window ----------
// A separate window attached to the settings window (it is shown/hidden together with it and
// follows it on screen). It shows the very same preview bitmap as the in-window preview box,
// but over a set of test backgrounds (meadow, forest, desert, night, UI, custom picture) so
// the crosshair can be checked in different conditions without launching a game.
const PREV_LOGICAL_W: i32 = 300;
const PREV_LOGICAL_H: i32 = 512;
const SCENE_NAMES: [&str; 6] = ["Луг", "Лес", "Пустыня", "Ночь", "Интерфейс", "Свой фон"];

struct SceneCache { key: String, w: i32, h: i32, px: Vec<u32> }

thread_local! {
    static PREV_BG: Cell<i32> = Cell::new(0);
    static PREV_HOVER: Cell<i32> = Cell::new(-1);
    static PREV_SCENE: RefCell<Option<SceneCache>> = RefCell::new(None);
}

fn preview_hwnd() -> HWND {
    crate::PREVIEW.with(|p| p.borrow().hwnd)
}

fn preview_click_x(idx: i32) {
    if idx < 0 || idx >= 6 { return; }
    PREV_BG.with(|c| c.set(idx));
    invalidate(preview_hwnd());
}

// six chips in a 3 x 2 grid so even "Интерфейс" fits without clipping
fn scene_chip_rect(ww: f32, hh: f32, k: f32, i: usize) -> RectF {
    let gap = 6.0 * k;
    let x0 = 14.0 * k;
    let cw = (ww - 28.0 * k - gap * 2.0) / 3.0;
    let col = (i % 3) as f32;
    let row = (i / 3) as f32;
    let cx0 = x0 + col * (cw + gap);
    let y0 = hh - 70.0 * k + row * 30.0 * k;
    RectF::new(cx0, y0, cx0 + cw, y0 + 24.0 * k)
}

fn prev_close_rect(ww: f32, k: f32) -> RectF {
    RectF::new(ww - 31.0 * k, 9.0 * k, ww - 9.0 * k, 31.0 * k)
}

// Returns: >= 0 scene chip index, -2 the panel's close button, -1 empty space.
fn scene_hit(x: f32, y: f32, ww: i32, hh: i32) -> i32 {
    let k = ww as f32 / PREV_LOGICAL_W as f32;
    if prev_close_rect(ww as f32, k).contains(x, y) { return -2; }
    if y < hh as f32 - 76.0 * k || y > hh as f32 - 12.0 * k { return -1; }
    for i in 0..6 {
        if scene_chip_rect(ww as f32, hh as f32, k, i).contains(x, y) { return i as i32; }
    }
    -1
}

fn mixc(a: (u8, u8, u8), b: (u8, u8, u8), t: f32) -> (u8, u8, u8) {
    let t = t.clamp(0.0, 1.0);
    ((a.0 as f32 + (b.0 as f32 - a.0 as f32) * t).round() as u8,
     (a.1 as f32 + (b.1 as f32 - a.1 as f32) * t).round() as u8,
     (a.2 as f32 + (b.2 as f32 - a.2 as f32) * t).round() as u8)
}

fn put_px(c: &mut Canvas, x: i32, y: i32, col: (u8, u8, u8)) {
    if x >= 0 && y >= 0 && x < c.w && y < c.h {
        c.px[(y * c.w + x) as usize] = 0xFF000000 | ((col.0 as u32) << 16) | ((col.1 as u32) << 8) | col.2 as u32;
    }
}

// vertical gradient of plain pixels between y0..y1 across the full width
fn grad_rows(c: &mut Canvas, y0: i32, y1: i32, top: (u8, u8, u8), bot: (u8, u8, u8)) {
    let y0 = y0.clamp(0, c.h);
    let y1 = y1.clamp(0, c.h);
    let den = (y1 - y0 - 1).max(1) as f32;
    for y in y0..y1 {
        let col = mixc(top, bot, (y - y0) as f32 / den);
        for x in 0..c.w { put_px(c, x, y, col); }
    }
}

fn hgrad_rows(c: &mut Canvas, x0: i32, x1: i32, y0: i32, y1: i32, left: (u8, u8, u8), right: (u8, u8, u8)) {
    let x0 = x0.clamp(0, c.w);
    let x1 = x1.clamp(0, c.w);
    let den = (x1 - x0 - 1).max(1) as f32;
    for x in x0..x1 {
        let col = mixc(left, right, (x - x0) as f32 / den);
        for y in y0..y1 { put_px(c, x, y, col); }
    }
}

// deterministic pseudo-random 0..1 for scene details (no external crates)
fn hash01(i: u32) -> f32 {
    let mut x = i.wrapping_mul(747796405).wrapping_add(2891336453);
    x = ((x >> ((x >> 28) + 4)) ^ x).wrapping_mul(277803737);
    x = (x >> 22) ^ x;
    (x & 0xFFFF) as f32 / 65535.0
}

fn scene_meadow(c: &mut Canvas, w: i32, h: i32) {
    let wf = w as f32; let hf = h as f32;
    let horizon = (hf * 0.56) as i32;
    grad_rows(c, 0, horizon, (78, 134, 226), (206, 229, 246));
    grad_rows(c, horizon, h, (104, 164, 86), (32, 82, 42));
    // sun with a soft halo
    c.fill_circle(wf * 0.78, hf * 0.19, wf * 0.16, (255, 244, 196), 0.22);
    c.fill_circle(wf * 0.78, hf * 0.19, wf * 0.085, (255, 248, 214), 1.0);
    c.fill_circle(wf * 0.78, hf * 0.19, wf * 0.05, (255, 255, 246), 1.0);
    // clouds: overlapping soft puffs
    let clouds = [(0.20f32, 0.17f32, 0.085f32), (0.30, 0.20, 0.065), (0.10, 0.21, 0.06),
                  (0.62, 0.30, 0.07), (0.72, 0.27, 0.055)];
    for (cx, cy, r) in clouds.iter() {
        c.fill_circle(wf * cx, hf * cy, wf * r, (248, 250, 255), 0.72);
    }
    c.fill_circle(wf * 0.22, hf * 0.14, wf * 0.055, (252, 253, 255), 0.85);
    c.fill_circle(wf * 0.30, hf * 0.16, wf * 0.045, (250, 251, 255), 0.85);
    // far hills
    c.fill_circle(wf * 0.06, hf * 0.70, wf * 0.46, (86, 140, 100), 1.0);
    c.fill_circle(wf * 0.92, hf * 0.74, wf * 0.52, (76, 130, 92), 1.0);
    // horizon haze
    c.fill_rr(RectF::new(0.0, horizon as f32 - 5.0, wf, horizon as f32 + 6.0), 0.0, (226, 238, 228), 0.28);
    // mid bushes
    c.fill_circle(wf * 0.16, hf * 0.80, wf * 0.15, (44, 104, 58), 1.0);
    c.fill_circle(wf * 0.30, hf * 0.86, wf * 0.17, (52, 116, 64), 1.0);
    c.fill_circle(wf * 0.84, hf * 0.86, wf * 0.19, (38, 94, 54), 1.0);
    // grass blades in the foreground
    for i in 0..70u32 {
        let gx = hash01(i * 3 + 1) * wf;
        let gy = hf * (0.78 + 0.2 * hash01(i * 3 + 2));
        let gl = hf * (0.02 + 0.05 * hash01(i * 3 + 3));
        let col = if i % 3 == 0 { (128, 188, 104) } else { (72, 140, 82) };
        c.line_cap(gx, gy, gx + (hash01(i + 77) - 0.5) * wf * 0.04, gy - gl, 1.2, col, 0.8);
    }
    // flowers as bright dots for extra noise
    for i in 0..26u32 {
        let fx = hash01(i * 5 + 11) * wf;
        let fy = hf * (0.68 + 0.28 * hash01(i * 5 + 12));
        let col = if i % 3 == 0 { (255, 236, 130) } else if i % 3 == 1 { (255, 255, 255) } else { (250, 170, 196) };
        c.fill_circle(fx, fy, 1.6, col, 0.95);
    }
}

fn scene_forest(c: &mut Canvas, w: i32, h: i32) {
    let wf = w as f32; let hf = h as f32;
    grad_rows(c, 0, h, (30, 62, 48), (12, 30, 24));
    // light shafts
    c.line_cap(wf * 0.30, 0.0, wf * 0.52, hf * 0.72, wf * 0.22, (150, 196, 160), 0.10);
    c.line_cap(wf * 0.72, 0.0, wf * 0.60, hf * 0.62, wf * 0.15, (150, 196, 160), 0.08);
    // distant trunks
    let trunks = [0.07f32, 0.42, 0.56, 0.95];
    for (i, tx) in trunks.iter().enumerate() {
        let tw = wf * 0.05;
        c.fill_rr(RectF::new(wf * tx - tw * 0.5, 0.0, wf * tx + tw * 0.5, hf), 0.0,
                  if i % 2 == 0 { (42, 52, 42) } else { (52, 60, 48) }, 1.0);
        // bark stripes
        for j in 0..6 {
            let yy = hf * (j as f32 + 0.3) / 6.0;
            c.line_cap(wf * tx + (hash01(i as u32 * 9 + j) - 0.5) * tw * 0.5, yy,
                       wf * tx + (hash01(i as u32 * 9 + j + 4) - 0.5) * tw * 0.5, yy + hf * 0.06,
                       1.0, (24, 32, 26), 0.6);
        }
    }
    // near trunks
    let near = [0.22f32, 0.80];
    for (i, tx) in near.iter().enumerate() {
        let tw = wf * 0.085;
        c.fill_rr(RectF::new(wf * tx - tw * 0.5, 0.0, wf * tx + tw * 0.5, hf), 0.0, (34, 30, 24), 1.0);
        c.fill_rr(RectF::new(wf * tx - tw * 0.5, 0.0, wf * tx - tw * 0.28, hf), 0.0, (58, 50, 38), 0.8);
        for j in 0..8 {
            let yy = hf * (j as f32 + 0.4) / 8.0;
            let xx = wf * tx + (hash01(i as u32 * 13 + j) - 0.5) * tw * 0.6;
            c.line_cap(xx, yy, xx + 2.0, yy + hf * 0.045, 1.1, (18, 16, 14), 0.7);
        }
    }
    // foliage masses
    let blobs: [(f32, f32, f32, (u8, u8, u8), f32); 14] = [
        (0.10, 0.10, 0.20, (24, 58, 36), 1.0), (0.36, 0.06, 0.22, (30, 70, 42), 1.0),
        (0.68, 0.10, 0.24, (26, 62, 38), 1.0), (0.92, 0.16, 0.20, (22, 54, 34), 1.0),
        (0.20, 0.32, 0.18, (36, 80, 46), 0.95), (0.50, 0.28, 0.16, (42, 88, 50), 0.9),
        (0.84, 0.38, 0.17, (34, 76, 44), 0.95), (0.04, 0.48, 0.14, (28, 66, 40), 0.9),
        (0.44, 0.48, 0.12, (46, 94, 54), 0.75), (0.70, 0.56, 0.13, (36, 82, 46), 0.8),
        (0.94, 0.60, 0.15, (26, 62, 38), 0.9), (0.16, 0.64, 0.13, (30, 72, 42), 0.85),
        (0.58, 0.70, 0.10, (40, 86, 48), 0.7), (0.87, 0.78, 0.13, (22, 54, 34), 0.85),
    ];
    for (cx, cy, r, col, a) in blobs.iter() { c.fill_circle(wf * cx, hf * cy, wf * r, *col, *a); }
    // bright leaves catching the light
    for i in 0..60u32 {
        let lx = hash01(i * 7 + 3) * wf;
        let ly = hf * (0.05 + 0.55 * hash01(i * 7 + 5));
        let r = 1.0 + 2.2 * hash01(i * 7 + 9);
        c.fill_circle(lx, ly, r, (112, 168, 96), 0.35 + 0.4 * hash01(i + 200));
    }
    // forest floor
    grad_rows(c, (hf * 0.86) as i32, h, (26, 44, 30), (10, 22, 16));
    // mist
    c.fill_rr(RectF::new(0.0, hf * 0.50, wf, hf * 0.58), 0.0, (190, 220, 200), 0.10);
    c.fill_rr(RectF::new(0.0, hf * 0.66, wf, hf * 0.72), 0.0, (190, 220, 200), 0.07);
    // ferns
    for i in 0..26u32 {
        let fx = hash01(i * 11 + 1) * wf;
        let fy = hf * (0.90 + 0.08 * hash01(i * 11 + 2));
        c.line_cap(fx, fy, fx + (hash01(i * 11 + 3) - 0.5) * wf * 0.12, fy - hf * (0.05 + 0.07 * hash01(i + 400)), 1.6,
                   if i % 2 == 0 { (54, 108, 62) } else { (80, 140, 78) }, 0.85);
    }
}

fn scene_desert(c: &mut Canvas, w: i32, h: i32) {
    let wf = w as f32; let hf = h as f32;
    grad_rows(c, 0, h, (236, 208, 156), (204, 160, 104));
    // low sun disc
    c.fill_circle(wf * 0.72, hf * 0.22, wf * 0.20, (255, 236, 190), 0.35);
    c.fill_circle(wf * 0.72, hf * 0.22, wf * 0.095, (255, 248, 224), 1.0);
    // dunes: big circles rising from below
    c.fill_circle(wf * 0.02, hf * 1.16, wf * 0.78, (222, 180, 118), 1.0);
    c.fill_circle(wf * 0.98, hf * 1.08, wf * 0.74, (212, 166, 104), 1.0);
    c.fill_circle(wf * 0.46, hf * 1.34, wf * 0.74, (196, 146, 88), 1.0);
    c.fill_circle(wf * 0.16, hf * 1.22, wf * 0.60, (214, 168, 106), 0.9);
    // dune crest highlights
    c.fill_circle(wf * 0.04, hf * 1.15, wf * 0.775, (244, 210, 152), 0.35);
    c.fill_circle(wf * 0.99, hf * 1.07, wf * 0.735, (240, 202, 144), 0.30);
    // ripples on the sand
    for i in 0..26u32 {
        let rx = hash01(i * 17 + 1) * wf;
        let ry = hf * (0.68 + 0.28 * hash01(i * 17 + 2));
        let rl = wf * (0.06 + 0.12 * hash01(i * 17 + 3));
        c.line_cap(rx - rl * 0.5, ry, rx + rl * 0.5, ry + 2.0, 1.1, (150, 104, 62), 0.35);
    }
    // rocks
    c.fill_circle(wf * 0.21, hf * 0.86, wf * 0.055, (122, 92, 62), 1.0);
    c.fill_circle(wf * 0.25, hf * 0.885, wf * 0.035, (140, 108, 74), 1.0);
    c.fill_circle(wf * 0.84, hf * 0.90, wf * 0.045, (112, 84, 58), 1.0);
    // cactus
    let cx = wf * 0.60; let base = hf * 0.92;
    c.fill_rr(RectF::new(cx - wf * 0.018, base - hf * 0.30, cx + wf * 0.018, base), wf * 0.018, (58, 100, 62), 1.0);
    c.fill_rr(RectF::new(cx - wf * 0.018, base - hf * 0.30, cx - wf * 0.006, base), wf * 0.006, (92, 138, 82), 0.8);
    c.fill_rr(RectF::new(cx - wf * 0.085, base - hf * 0.20, cx - wf * 0.018, base - hf * 0.175), wf * 0.012, (58, 100, 62), 1.0);
    c.fill_rr(RectF::new(cx - wf * 0.085, base - hf * 0.24, cx - wf * 0.06, base - hf * 0.18), wf * 0.012, (66, 110, 68), 1.0);
    c.fill_rr(RectF::new(cx + wf * 0.018, base - hf * 0.24, cx + wf * 0.075, base - hf * 0.215), wf * 0.012, (58, 100, 62), 1.0);
    c.fill_rr(RectF::new(cx + wf * 0.05, base - hf * 0.29, cx + wf * 0.075, base - hf * 0.21), wf * 0.012, (70, 114, 70), 1.0);
    // sparkles in the sand
    for i in 0..40u32 {
        let sx = (hash01(i * 19 + 1) * wf) as i32;
        let sy = (hf * (0.70 + 0.28 * hash01(i * 19 + 2))) as i32;
        put_px(c, sx, sy, (248, 232, 196));
    }
}

fn scene_night(c: &mut Canvas, w: i32, h: i32) {
    let wf = w as f32; let hf = h as f32;
    grad_rows(c, 0, h, (4, 6, 15), (24, 30, 52));
    // stars
    for i in 0..90u32 {
        let sx = hash01(i * 23 + 1) * wf;
        let sy = hash01(i * 23 + 2) * hf * 0.72;
        let r = 0.5 + 1.1 * hash01(i * 23 + 3);
        let br = 0.35 + 0.6 * hash01(i * 23 + 5);
        c.fill_circle(sx, sy, r, (236, 240, 255), br);
    }
    // a few brighter stars
    for (sx, sy, r) in [(0.18f32, 0.30f32, 1.8f32), (0.56, 0.12, 2.0), (0.86, 0.34, 1.7), (0.42, 0.22, 1.5), (0.66, 0.42, 1.6)] {
        c.fill_circle(wf * sx, hf * sy, r, (255, 255, 250), 0.95);
    }
    // moon: bright disc with a dark cut-out to make a crescent
    let mx = wf * 0.22; let my = hf * 0.18; let mr = wf * 0.085;
    c.fill_circle(mx, my, mr * 2.1, (170, 186, 228), 0.10);
    c.fill_circle(mx, my, mr * 1.45, (170, 186, 228), 0.14);
    c.fill_circle(mx, my, mr, (244, 242, 226), 1.0);
    c.fill_circle(mx + mr * 0.42, my - mr * 0.16, mr * 0.86, (8, 11, 24), 1.0);
    // city skyline (silhouettes with lit windows)
    let base = (hf * 0.88) as i32;
    grad_rows(c, base, h, (8, 10, 18), (3, 4, 8));
    let blocks = [(0.00f32, 0.12f32, 0.22f32), (0.10, 0.10, 0.34), (0.19, 0.13, 0.17), (0.31, 0.09, 0.42),
                  (0.39, 0.12, 0.27), (0.50, 0.10, 0.36), (0.59, 0.08, 0.20), (0.66, 0.14, 0.30),
                  (0.79, 0.09, 0.44), (0.87, 0.13, 0.25)];
    for (i, (bx, bw, bh)) in blocks.iter().enumerate() {
        let x0 = (wf * bx * 1.02) as i32;
        let x1 = (wf * (bx + bw) * 1.02) as i32;
        let y0 = base - (hf * bh) as i32;
        c.fill_rr(RectF::new(x0 as f32, y0 as f32, x1 as f32, h as f32), 0.0, (12, 15, 28), 1.0);
        // roof edge highlight
        c.line_cap(x0 as f32, y0 as f32 + 0.5, x1 as f32, y0 as f32 + 0.5, 1.2, (52, 60, 92), 0.8);
        // windows
        let cols = ((x1 - x0) / 11).max(1);
        let rows = ((base - y0) / 14).max(1);
        for r in 0..rows {
            for col in 0..cols {
                let hsh = hash01(i as u32 * 131 + r as u32 * 17 + col as u32);
                if hsh > 0.58 {
                    let wx = x0 + 4 + col * 11;
                    let wy = y0 + 5 + r * 14;
                    let lit = if hsh > 0.86 { (255, 240, 190) } else if hsh > 0.72 { (255, 206, 110) } else { (150, 190, 240) };
                    c.fill_rr(RectF::new(wx as f32, wy as f32, (wx + 5) as f32, (wy + 7) as f32), 1.0, lit, 0.82);
                }
            }
        }
    }
    // street glow line
    c.fill_rr(RectF::new(0.0, base as f32 - 1.0, wf, base as f32 + 2.0), 0.0, (255, 196, 110), 0.22);
}

fn scene_interface(c: &mut Canvas, w: i32, h: i32) {
    let wf = w as f32; let hf = h as f32;
    c.fill_rr(RectF::new(0.0, 0.0, wf, hf), 0.0, (30, 33, 40), 1.0);
    // top bar
    c.fill_rr(RectF::new(0.0, 0.0, wf, hf * 0.11), 0.0, (19, 22, 28), 1.0);
    c.fill_circle(wf * 0.06, hf * 0.055, 4.5, (236, 88, 82), 1.0);
    c.fill_circle(wf * 0.12, hf * 0.055, 4.5, (240, 190, 70), 1.0);
    c.fill_circle(wf * 0.18, hf * 0.055, 4.5, (90, 190, 110), 1.0);
    c.fill_rr(RectF::new(wf * 0.30, hf * 0.032, wf * 0.70, hf * 0.078), 4.0, (44, 49, 60), 1.0);
    // left sidebar
    c.fill_rr(RectF::new(0.0, hf * 0.11, wf * 0.26, hf * 0.93), 0.0, (23, 26, 33), 1.0);
    for i in 0..7 {
        let y = hf * (0.15 + 0.055 * i as f32);
        let sel = i == 2;
        if sel { c.fill_rr(RectF::new(wf * 0.035, y - 4.0, wf * 0.225, y + 12.0), 5.0, (46, 124, 94), 1.0); }
        c.fill_rr(RectF::new(wf * 0.06, y, wf * (0.12 + 0.05 * hash01(i + 3)), y + 6.0), 3.0, (150, 162, 182), if sel { 0.95 } else { 0.45 });
    }
    // dark cards in the middle
    c.fill_rr(RectF::new(wf * 0.30, hf * 0.15, wf * 0.62, hf * 0.40), 8.0, (42, 47, 58), 1.0);
    c.stroke_rr(RectF::new(wf * 0.30, hf * 0.15, wf * 0.62, hf * 0.40), 8.0, 1.0, (255, 255, 255), 0.08);
    for i in 0..4 {
        let y = hf * (0.185 + 0.045 * i as f32);
        c.fill_rr(RectF::new(wf * 0.33, y, wf * (0.42 + 0.14 * hash01(i + 9)), y + 6.0), 3.0, (176, 186, 202), 0.7);
    }
    c.fill_rr(RectF::new(wf * 0.33, hf * 0.34, wf * 0.47, hf * 0.372), 5.0, (54, 132, 100), 1.0);
    c.fill_rr(RectF::new(wf * 0.49, hf * 0.34, wf * 0.60, hf * 0.372), 5.0, (64, 70, 86), 1.0);
    // sliders panel
    c.fill_rr(RectF::new(wf * 0.30, hf * 0.43, wf * 0.62, hf * 0.62), 8.0, (38, 43, 53), 1.0);
    for i in 0..3 {
        let y = hf * (0.47 + 0.05 * i as f32);
        c.fill_rr(RectF::new(wf * 0.33, y, wf * 0.59, y + 5.0), 2.5, (68, 75, 90), 1.0);
        let fx = wf * (0.37 + 0.06 * i as f32);
        c.fill_rr(RectF::new(wf * 0.33, y, fx, y + 5.0), 2.5, (88, 158, 128), 1.0);
        c.fill_circle(fx, y + 2.5, 5.5, (228, 234, 242), 1.0);
    }
    // light dialog window (bright area for contrast check)
    let dx0 = wf * 0.655; let dx1 = wf * 0.965; let dy0 = hf * 0.22; let dy1 = hf * 0.62;
    c.fill_rr(RectF::new(dx0, dy0, dx1, dy1), 8.0, (232, 236, 242), 0.96);
    c.fill_rr(RectF::new(dx0, dy0, dx1, dy0 + 22.0), 8.0, (210, 216, 226), 1.0);
    for i in 0..6 {
        let y = dy0 + 34.0 + i as f32 * 20.0;
        let wl = (dx1 - dx0 - 24.0) * (0.5 + 0.45 * hash01(i + 31));
        c.fill_rr(RectF::new(dx0 + 12.0, y, dx0 + 12.0 + wl, y + 8.0), 3.0, (102, 112, 128), 0.75);
    }
    c.fill_rr(RectF::new(dx1 - 76.0, dy1 - 34.0, dx1 - 12.0, dy1 - 10.0), 6.0, (52, 130, 98), 1.0);
    // a rare bright spot area below
    c.fill_rr(RectF::new(wf * 0.30, hf * 0.66, wf * 0.96, hf * 0.74), 6.0, (208, 212, 220), 0.92);
    c.fill_rr(RectF::new(wf * 0.33, hf * 0.685, wf * 0.62, hf * 0.715), 3.0, (86, 96, 114), 0.85);
    // bottom taskbar
    c.fill_rr(RectF::new(0.0, hf * 0.93, wf, hf), 0.0, (16, 18, 24), 1.0);
    for i in 0..9 {
        let cx = wf * (0.08 + 0.105 * i as f32);
        let col = match i % 4 { 0 => (80, 140, 230), 1 => (232, 150, 70), 2 => (90, 186, 124), _ => (196, 110, 170) };
        c.fill_rr(RectF::new(cx - 9.0, hf * 0.945, cx + 9.0, hf * 0.985), 4.0, col, 0.92);
    }
    // window borders
    c.stroke_rr(RectF::new(3.0, 3.0, wf - 4.0, hf - 4.0), 8.0, 1.5, (150, 160, 178), 0.5);
}

fn scene_custom(cfg: &Config, w: i32, h: i32) -> Option<Vec<u32>> {
    if cfg.bg_image.is_empty() { return None; }
    let (sw, sh, src) = img::load_image_rgba(Path::new(&cfg.bg_image), w * 2, h * 2)?;
    if sw <= 0 || sh <= 0 { return None; }
    let mut out = vec![0u32; (w * h) as usize];
    let sc = (w as f32 / sw as f32).max(h as f32 / sh as f32);
    let offx = (sw as f32 - w as f32 / sc) * 0.5;
    let offy = (sh as f32 - h as f32 / sc) * 0.5;
    for y in 0..h {
        for x in 0..w {
            let sx = (((x as f32 + 0.5) / sc + offx).floor() as i32).clamp(0, sw - 1);
            let sy = (((y as f32 + 0.5) / sc + offy).floor() as i32).clamp(0, sh - 1);
            let p = src[(sy * sw + sx) as usize];
            let a = ((p >> 24) & 255) as f32 / 255.0;
            let r = (((p >> 16) & 255) as f32 * a + 10.0 * (1.0 - a)).round() as u32;
            let g = (((p >> 8) & 255) as f32 * a + 12.0 * (1.0 - a)).round() as u32;
            let b = ((p & 255) as f32 * a + 18.0 * (1.0 - a)).round() as u32;
            out[(y * w + x) as usize] = 0xFF000000 | (r << 16) | (g << 8) | b;
        }
    }
    Some(out)
}

fn build_scene(idx: usize, cfg: &Config, w: i32, h: i32, key: String) -> Option<SceneCache> {
    let px = if idx == 5 {
        match scene_custom(cfg, w, h) {
            Some(p) => p,
            None => {
                // no picture chosen yet: fall back to the neutral UI test scene
                let mut c = Canvas::new(w, h);
                scene_interface(&mut c, w, h);
                c.px
            }
        }
    } else {
        let mut c = Canvas::new(w, h);
        match idx {
            0 => scene_meadow(&mut c, w, h),
            1 => scene_forest(&mut c, w, h),
            2 => scene_desert(&mut c, w, h),
            3 => scene_night(&mut c, w, h),
            _ => scene_interface(&mut c, w, h),
        }
        c.px
    };
    Some(SceneCache { key, w, h, px })
}

fn draw_screen_preview(hwnd: HWND) {
    ensure_fonts();
    let mut rc: RECT = unsafe { zeroed() };
    unsafe { GetClientRect(hwnd, &mut rc); }
    let ww = rc.right - rc.left; let hh = rc.bottom - rc.top;
    if ww < 60 || hh < 120 { return; }
    let k = ww as f32 / PREV_LOGICAL_W as f32;
    let cfg = crate::PREVIEW.with(|p| p.borrow().cfg.clone());
    let idx = PREV_BG.with(|c| c.get()).clamp(0, 5) as usize;
    let hover = PREV_HOVER.with(|c| c.get());
    PAL_IDX.with(|c| c.set(pal_index(&cfg)));
    let pal = cur_pal();

    let mut c = Canvas::new(ww, hh);
    // background scene (0xAARRGGBB opaque pixels)
    let fkey = if idx == 5 { format!("{}|{}", file_key(&cfg.bg_image), cfg.bg_image) } else { String::new() };
    let key = format!("{}|{}x{}|{}", idx, ww, hh, fkey);
    let scene_px = PREV_SCENE.with(|s| {
        let mut s = s.borrow_mut();
        let same = s.as_ref().map(|b| b.key == key && b.px.len() == (ww * hh) as usize).unwrap_or(false);
        if !same { *s = build_scene(idx, &cfg, ww, hh, key); }
        s.as_ref().map(|b| b.px.clone())
    });
    if let Some(px) = scene_px {
        if px.len() == c.px.len() { c.px.copy_from_slice(&px); }
    }

    // subtle vignette so foreground UI stays legible over bright scenes
    let vg = RectF::new(0.0, 0.0, ww as f32, hh as f32);
    let _ = vg;

    // top header band (fades out) with title and active scene name
    vgrad_rr(&mut c, RectF::new(0.0, 0.0, ww as f32, 64.0 * k), 0.0, (6, 8, 12), (6, 8, 12), 0.86, 0.0);
    draw_text(&mut c, RectF::new(14.0 * k, 10.0 * k, 180.0 * k, 34.0 * k), tr("ПРОВЕРКА ПРИЦЕЛА"),
              font(1), 0xFFFFFF, 1.0, DT_SINGLE);
    // pill behind the active scene name for readability over bright backgrounds
    let scene_label = tr(SCENE_NAMES[idx]);
    let pill_w = (18.0 + scene_label.chars().count() as f32 * 7.2) * k;
    let pill = RectF::new(ww as f32 - 40.0 * k - pill_w, 10.0 * k, ww as f32 - 40.0 * k, 34.0 * k);
    c.fill_rr(pill, 12.0 * k, (8, 10, 16), 0.72);
    c.stroke_rr(pill, 12.0 * k, 1.0 * k, (255, 255, 255), 0.16);
    draw_text(&mut c, pill, scene_label, font(2), 0xFFFFFF, 1.0, DT_SINGLE | DT_CENTER);
    // close button: hides the scene-preview panel (it can be reopened from the preview box)
    let cb = prev_close_rect(ww as f32, k);
    let cb_hov = hover == -2;
    c.fill_circle(cb.cx(), cb.cy(), 11.0 * k, if cb_hov { (168, 58, 62) } else { (8, 10, 16) }, if cb_hov { 0.95 } else { 0.72 });
    c.stroke_circle(cb.cx(), cb.cy(), 11.0 * k, 1.0 * k, (255, 255, 255), if cb_hov { 0.9 } else { 0.25 });
    let d = 4.2 * k;
    c.line_cap(cb.cx() - d, cb.cy() - d, cb.cx() + d, cb.cy() + d, 1.8 * k, (255, 255, 255), 1.0);
    c.line_cap(cb.cx() - d, cb.cy() + d, cb.cx() + d, cb.cy() - d, 1.8 * k, (255, 255, 255), 1.0);

    // the crosshair bitmap: exactly the same one the in-window preview box uses
    let (sz, pix) = render_preview_bitmap(&cfg);
    let cx = ww as f32 * 0.5;
    let cy = (64.0 * k + (hh as f32 - 116.0 * k)) * 0.5;
    let ox = (cx - sz as f32 * 0.5).round() as i32;
    let oy = (cy - sz as f32 * 0.5).round() as i32;
    blit_premul(&mut c, ox, oy, sz, &pix);

    // bottom panel with scene chips (3 x 2): soft fade-in, then an even dark plate
    vgrad_rr(&mut c, RectF::new(0.0, hh as f32 - 148.0 * k, ww as f32, hh as f32 - 86.0 * k), 0.0, (6, 8, 12), (6, 8, 12), 0.0, 0.88);
    c.fill_rr(RectF::new(0.0, hh as f32 - 86.0 * k, ww as f32, hh as f32), 0.0, (6, 8, 12), 0.88);
    draw_text(&mut c, RectF::new(6.0 * k, hh as f32 - 104.0 * k, ww as f32 - 6.0 * k, hh as f32 - 86.0 * k),
              tr("Кликните по фону, чтобы сменить сцену"), font(1), 0xFFFFFF, 1.0, DT_SINGLE | DT_CENTER);
    for i in 0..6 {
        let r = scene_chip_rect(ww as f32, hh as f32, k, i);
        let sel = idx == i;
        let hv = hover == i as i32;
        if sel {
            vgrad_rr(&mut c, r, 8.0 * k, pal.accent1, pal.accent2, 1.0, 1.0);
            c.stroke_rr(r, 8.0 * k, 1.4 * k, (255, 255, 255), 0.95);
        } else {
            c.fill_rr(r, 8.0 * k, (18, 21, 29), 0.84);
            c.stroke_rr(r, 8.0 * k, if hv { 1.4 * k } else { 1.0 * k }, (255, 255, 255), if hv { 0.60 } else { 0.16 });
        }
        draw_text(&mut c, r, tr(SCENE_NAMES[i]), font(if sel { 3 } else { 2 }), 0xFFFFFF, 1.0, DT_SINGLE | DT_CENTER);
    }

    // blit to the window
    unsafe {
        let mut ps: PAINTSTRUCT = zeroed();
        let dc = BeginPaint(hwnd, &mut ps);
        if dc.is_null() { return; }
        let mut bmi: BITMAPINFO = zeroed();
        bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = c.w; bmi.bmiHeader.biHeight = -c.h; bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32; bmi.bmiHeader.biCompression = 0;
        let mem = CreateCompatibleDC(ptr::null_mut());
        if !mem.is_null() {
            let mut bits: *mut c_void = ptr::null_mut();
            let dib = CreateDIBSection(mem, &bmi, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0);
            if !dib.is_null() && !bits.is_null() {
                let n = c.px.len();
                ptr::copy_nonoverlapping(c.px.as_ptr(), bits as *mut u32, n);
                let old = SelectObject(mem, dib);
                BitBlt(dc, 0, 0, c.w, c.h, mem, 0, 0, 0x00CC0020);
                SelectObject(mem, old);
                DeleteObject(dib);
            }
            DeleteDC(mem);
        }
        EndPaint(hwnd, &ps);
    }
}

pub unsafe extern "system" fn screen_preview_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => { draw_screen_preview(hwnd); 0 }
        WM_ERASEBKGND => 1,
        WM_SIZE => { invalidate(hwnd); 0 }
        0x0200 => { // WM_MOUSEMOVE: hover highlight on scene chips
            let (x, y) = lp_xy(lp);
            let mut rc: RECT = zeroed();
            GetClientRect(hwnd, &mut rc);
            let h = scene_hit(x, y, rc.right - rc.left, rc.bottom - rc.top);
            let changed = PREV_HOVER.with(|c| { let old = c.get(); if old != h { c.set(h); true } else { false } });
            if changed { invalidate(hwnd); }
            let mut tme = crate::TRACKMOUSEEVENT { cbSize: size_of::<crate::TRACKMOUSEEVENT>() as u32, dwFlags: 2, hwndTrack: hwnd, dwHoverTime: 0 };
            crate::TrackMouseEvent(&mut tme);
            0
        }
        0x02A3 => { // WM_MOUSELEAVE
            let changed = PREV_HOVER.with(|c| { if c.get() != -1 { c.set(-1); true } else { false } });
            if changed { invalidate(hwnd); }
            0
        }
        0x0201 => { // WM_LBUTTONDOWN: pick a test background
            let (x, y) = lp_xy(lp);
            let mut rc: RECT = zeroed();
            GetClientRect(hwnd, &mut rc);
            let h = scene_hit(x, y, rc.right - rc.left, rc.bottom - rc.top);
            if h >= 0 { preview_click_x(h); }
            else if h == -2 { crate::set_screen_preview_open(false); crate::refresh_screen_preview(); invalidate_settings(); }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

fn draw_custom_tab(c: &mut Canvas, l: &Layout, cfg: &Config, hov: Hit, k: f32) {
    // card A: application background
    card(c, l.c_card1, k);
    accent_bar(c, 42.0 * k, 128.0 * k, 16.0 * k, k);
    draw_text(c, RectF::new(54.0 * k, 122.0 * k, 500.0 * k, 146.0 * k), tr("ФОН ПРИЛОЖЕНИЯ"), font(3), 0xFFFFFF, 1.0, DT_SINGLE);
    let pal = cur_pal();
    let pv = l.c_bg_prev;
    vgrad_rr(c, pv, 14.0 * k, pal.panel, pal.bg_bot, 1.0, 1.0);
    c.stroke_rr(pv, 14.0 * k, 1.0 * k, (255, 255, 255), 0.07);
    if cfg.bg_image.is_empty() {
        draw_text(c, pv, tr("Фон не выбран"), font(2), 0xFFFFFF, 0.7, DT_SINGLE | DT_CENTER);
    } else {
        bg_thumb_draw(c, pv.inset(2.0 * k), 13.0 * k, &cfg.bg_image, 1.0);
    }
    let bg_caption = if cfg.bg_image.is_empty() {
        tr("Картинка растянется на всё окно настроек").to_string()
    } else { file_name(&cfg.bg_image) };
    draw_text(c, RectF::new(42.0 * k, 302.0 * k, 518.0 * k, 318.0 * k), &bg_caption, font(1),
              0xFFFFFF, 0.85, DT_SINGLE | DT_ELLIPSIS);
    draw_button(c, l.c_pick_bg, tr("Выбрать фон"), hov == Hit::PickBg, k);
    if cfg.bg_image.is_empty() { draw_button_dim(c, l.c_clear_bg, tr("Убрать фон"), k); }
    else { draw_button(c, l.c_clear_bg, tr("Убрать фон"), hov == Hit::ClearBg, k); }

    // card B: application icon
    card(c, l.c_card2, k);
    accent_bar(c, 42.0 * k, 400.0 * k, 16.0 * k, k);
    draw_text(c, RectF::new(54.0 * k, 394.0 * k, 500.0 * k, 418.0 * k), tr("ИКОНКА ПРИЛОЖЕНИЯ"), font(3), 0xFFFFFF, 1.0, DT_SINGLE);
    let ip = l.c_icon_prev;
    vgrad_rr(c, ip, 22.0 * k, pal.button_hover, pal.panel, 1.0, 1.0);
    c.stroke_rr(ip, 22.0 * k, 1.0 * k, (255, 255, 255), 0.09);
    if cfg.icon_image.is_empty() {
        let m = ip.inset(26.0 * k);
        c.stroke_rr(m, 8.0 * k, 1.7 * k, pal.dim, 0.85);
        c.fill_circle(m.x0 + m.w() * 0.30, m.y0 + m.h() * 0.30, 4.2 * k, pal.dim, 0.85);
        let p1 = (m.x0 + m.w() * 0.16, m.y1 - m.h() * 0.16);
        let p2 = (m.x0 + m.w() * 0.46, m.y0 + m.h() * 0.52);
        let p3 = (m.x0 + m.w() * 0.66, m.y0 + m.h() * 0.70);
        let p4 = (m.x1 - m.w() * 0.12, m.y0 + m.h() * 0.44);
        c.line_cap(p1.0, p1.1, p2.0, p2.1, 1.7 * k, pal.dim, 0.85);
        c.line_cap(p2.0, p2.1, p3.0, p3.1, 1.7 * k, pal.dim, 0.85);
        c.line_cap(p3.0, p3.1, p4.0, p4.1, 1.7 * k, pal.dim, 0.85);
    } else {
        icon_thumb_draw(c, ip.inset(6.0 * k), 17.0 * k, &cfg.icon_image);
    }
    draw_text(c, RectF::new(154.0 * k, 432.0 * k, 518.0 * k, 454.0 * k), tr("Своя картинка для окна,"), font(2), 0xFFFFFF, 1.0, DT_SINGLE);
    draw_text(c, RectF::new(154.0 * k, 454.0 * k, 518.0 * k, 476.0 * k), tr("панели задач и ярлыка"), font(2), 0xFFFFFF, 1.0, DT_SINGLE);
    draw_text(c, RectF::new(154.0 * k, 486.0 * k, 518.0 * k, 504.0 * k), "PNG, JPG, BMP, WEBP, GIF, ICO", font(1), 0xFFFFFF, 0.85, DT_SINGLE);
    draw_text(c, RectF::new(154.0 * k, 504.0 * k, 518.0 * k, 522.0 * k), tr("Иконка пересобирается в .ico 16–256 px"), font(1), 0xFFFFFF, 0.75, DT_SINGLE);
    let ic_caption = if cfg.icon_image.is_empty() {
        tr("Стандартная иконка приложения").to_string()
    } else { file_name(&cfg.icon_image) };
    draw_text(c, RectF::new(42.0 * k, 528.0 * k, 518.0 * k, 544.0 * k), &ic_caption, font(1),
              0xFFFFFF, 0.85, DT_SINGLE | DT_ELLIPSIS);
    draw_button(c, l.c_pick_icon, tr("Выбрать иконку"), hov == Hit::PickIcon, k);
    if cfg.icon_image.is_empty() { draw_button_dim(c, l.c_clear_icon, tr("Сбросить иконку"), k); }
    else { draw_button(c, l.c_clear_icon, tr("Сбросить иконку"), hov == Hit::ClearIcon, k); }
    draw_button(c, l.c_reset_look, tr("Сбросить оформление"), hov == Hit::ResetLook, k);
    draw_button(c, l.c_shortcut, tr("Создать ярлык"), hov == Hit::MakeShortcut, k);

    // card C: theme colour, same picker as "Цвет прицела" (HSV area, HEX / RGB fields, own colours)
    card(c, l.c_card3, k);
    accent_bar(c, 42.0 * k, 682.0 * k, 16.0 * k, k);
    draw_text(c, RectF::new(54.0 * k, 676.0 * k, 360.0 * k, 702.0 * k), tr("ЦВЕТОВАЯ ПАЛИТРА"), font(3), 0xFFFFFF, 1.0, DT_SINGLE);
    let base = cfg.theme_color & 0xFFFFFF;
    draw_text(c, RectF::new(320.0 * k, 678.0 * k, 518.0 * k, 700.0 * k),
              &format!("{}  #{:06X}", tr("База"), base), font(1), 0xFFFFFF, 0.62, DT_SINGLE | DT_RIGHT);
    picker::draw_theme_picker(c, k, cfg, hov);
}

fn preset_thumb(c: &mut Canvas, box_: RectF, p: &crate::Preset, k: f32) {
    c.fill_rr(box_, 10.0 * k, (11, 12, 18), 0.92);
    c.stroke_rr(box_, 10.0 * k, 1.0 * k, (255, 255, 255), 0.10);
    let mut pc = Config::default();
    p.apply_to(&mut pc);
    let (sz, pix) = render_preview_bitmap(&pc);
    if sz <= 0 { return; }
    let inner = box_.inset(7.0 * k);
    let fit = (inner.w() / sz as f32).min(inner.h() / sz as f32).max(0.05);
    let dw = (sz as f32 * fit).round().max(1.0) as i32;
    let dh = dw;
    let ox = (box_.cx() - dw as f32 * 0.5).round() as i32;
    let oy = (box_.cy() - dh as f32 * 0.5).round() as i32;
    for y in 0..dh {
        for x in 0..dw {
            let sx = ((x as f32 + 0.5) / fit) as i32;
            let sy = ((y as f32 + 0.5) / fit) as i32;
            if sx < 0 || sy < 0 || sx >= sz || sy >= sz { continue; }
            let s = pix[(sy * sz + sx) as usize];
            let a8 = ((s >> 24) & 255) as f32;
            if a8 <= 0.0 { continue; }
            let inv = 255.0 / a8;
            let r = (((s >> 16) & 255) as f32 * inv).clamp(0.0, 255.0);
            let g = (((s >> 8) & 255) as f32 * inv).clamp(0.0, 255.0);
            let b = ((s & 255) as f32 * inv).clamp(0.0, 255.0);
            c.blend(ox + x, oy + y, r, g, b, a8 / 255.0);
        }
    }
}

fn draw_presets_tab(c: &mut Canvas, l: &Layout, _cfg: &Config, hov: Hit, k: f32) {
    let p = cur_pal();
    let list = crate::presets_list();
    let (name, focus, scroll) = UI.with(|u| { let s = u.borrow(); (s.preset_name.clone(), s.preset_focus, s.preset_scroll) });

    // card 1 : save the current crosshair as a named preset
    card(c, l.card1, k);
    accent_bar(c, 42.0 * k, 126.0 * k, 16.0 * k, k);
    draw_text(c, RectF::new(54.0 * k, 124.0 * k, 500.0 * k, 144.0 * k),
              tr("СОХРАНИТЬ ТЕКУЩИЙ ПРИЦЕЛ"), font(3), 0xFFFFFF, 1.0, DT_SINGLE);

    let fhov = hov == Hit::PresetInput;
    let active = focus || fhov;
    c.fill_rr(l.p_field, 12.0 * k, if active { p.panel } else { p.field }, 1.0);
    c.stroke_rr(l.p_field, 12.0 * k, if active { 1.6 * k } else { 1.0 * k },
                if active { p.accent_line } else { (255, 255, 255) }, if active { 0.85 } else { 0.09 });
    let caret = if focus { "|" } else { "" };
    if name.is_empty() && !focus {
        draw_text(c, RectF::new(l.p_field.x0 + 14.0 * k, l.p_field.y0, l.p_field.x1 - 14.0 * k, l.p_field.y1),
                  tr("Название пресета…"), font(2), 0xFFFFFF, 0.45, DT_SINGLE | DT_ELLIPSIS);
    } else {
        let shown = if name.is_empty() { tr("Название пресета").to_string() } else { format!("{}{}", name, caret) };
        draw_text(c, RectF::new(l.p_field.x0 + 14.0 * k, l.p_field.y0, l.p_field.x1 - 14.0 * k, l.p_field.y1),
                  &shown, font(2), 0xFFFFFF, if name.is_empty() { 0.6 } else { 1.0 }, DT_SINGLE | DT_ELLIPSIS);
    }
    let shov = hov == Hit::PresetSave;
    let sb = l.p_save;
    vgrad_rr(c, sb, 12.0 * k, p.accent1, p.accent2, if shov { 1.0 } else { 0.88 }, if shov { 1.0 } else { 0.88 });
    c.stroke_rr(sb, 12.0 * k, if shov { 1.6 * k } else { 1.0 * k }, (255, 255, 255), if shov { 0.85 } else { 0.20 });
    draw_text(c, sb, tr("Сохранить"), font(3), 0xFFFFFF, 1.0, DT_SINGLE | DT_CENTER);

    // card 2 : saved presets
    let card2 = RectF::new(24.0 * k, 250.0 * k, 536.0 * k, 884.0 * k);
    card(c, card2, k);
    accent_bar(c, 42.0 * k, 264.0 * k, 16.0 * k, k);
    draw_text(c, RectF::new(54.0 * k, 262.0 * k, 500.0 * k, 282.0 * k),
              &format!("{} ({})", tr("МОИ ПРЕСЕТЫ"), list.len()), font(3), 0xFFFFFF, 1.0, DT_SINGLE);

    if list.is_empty() {
        draw_text(c, RectF::new(48.0 * k, 520.0 * k, 512.0 * k, 548.0 * k),
                  tr("Пока нет сохранённых пресетов"), font(2), 0xFFFFFF, 0.60, DT_SINGLE | DT_CENTER);
        draw_text(c, RectF::new(48.0 * k, 554.0 * k, 512.0 * k, 576.0 * k),
                  tr("Настрой прицел и нажми «Сохранить»"), font(1), 0xFFFFFF, 0.42, DT_SINGLE | DT_CENTER);
    }

    let visible = list.len().saturating_sub(scroll).min(PRESET_VISIBLE);
    for i in 0..visible {
        let idx = scroll + i;
        let pr = &list[idx];
        let row = l.preset_row(i);
        let tog = match hov { Hit::PresetApply(x) | Hit::PresetDelete(x) if x == idx => true, _ => false };
        c.fill_rr(row, 14.0 * k, if tog { p.panel } else { p.field }, 0.96);
        c.stroke_rr(row, 14.0 * k, 1.0 * k, (255, 255, 255), if tog { 0.16 } else { 0.07 });

        let thumb = RectF::new(row.x0 + 8.0 * k, row.y0 + 6.0 * k, row.x0 + 66.0 * k, row.y0 + 54.0 * k);
        preset_thumb(c, thumb, pr, k);

        let name_r = RectF::new(row.x0 + 78.0 * k, row.y0 + 7.0 * k, l.preset_apply_rect(i).x0 - 8.0 * k, row.y0 + 31.0 * k);
        draw_text(c, name_r, &pr.name, font(3), 0xFFFFFF, 1.0, DT_SINGLE | DT_ELLIPSIS);
        let style_name = crate::STYLES.get(pr.style).copied().map(|s| tr(s)).unwrap_or("—");
        let desc = format!("{} · {} px · {}° · 0x{:06X}", style_name, pr.arm_len, pr.rotation, pr.color & 0xFFFFFF);
        let desc_r = RectF::new(row.x0 + 78.0 * k, row.y0 + 31.0 * k, l.preset_apply_rect(i).x0 - 8.0 * k, row.y0 + 53.0 * k);
        draw_text(c, desc_r, &desc, font(1), 0xFFFFFF, 0.62, DT_SINGLE | DT_ELLIPSIS);

        // apply button
        let ab = l.preset_apply_rect(i);
        let ah = hov == Hit::PresetApply(idx);
        if ah { vgrad_rr(c, ab, 10.0 * k, p.accent1, p.accent2, 1.0, 1.0); }
        else { c.fill_rr(ab, 10.0 * k, (255, 255, 255), 0.06); }
        c.stroke_rr(ab, 10.0 * k, 1.0 * k, (255, 255, 255), if ah { 0.75 } else { 0.20 });
        draw_text(c, ab, tr("Взять"), font(3), 0xFFFFFF, 1.0, DT_SINGLE | DT_CENTER);

        // delete button
        let db = l.preset_del_rect(i);
        let dh = hov == Hit::PresetDelete(idx);
        c.fill_rr(db, 10.0 * k, if dh { (178, 62, 70) } else { (255, 255, 255) }, if dh { 0.92 } else { 0.05 });
        c.stroke_rr(db, 10.0 * k, 1.0 * k, (255, 255, 255), if dh { 0.70 } else { 0.16 });
        let dcx = db.cx(); let dcy = db.cy(); let dd = 4.6 * k;
        c.line_cap(dcx - dd, dcy - dd, dcx + dd, dcy + dd, 1.8 * k, (255, 255, 255), 1.0);
        c.line_cap(dcx - dd, dcy + dd, dcx + dd, dcy - dd, 1.8 * k, (255, 255, 255), 1.0);
    }

    // footer hint / scroll indicator
    let hint = if list.len() > PRESET_VISIBLE {
        format!("{} ({}/{}) · {}", tr("Колесо мыши — прокрутка"), scroll + visible, list.len(), tr("«Взять» применяет пресет к текущему прицелу"))
    } else {
        tr("«Взять» применяет пресет к текущему прицелу").to_string()
    };
    draw_text(c, RectF::new(36.0 * k, 848.0 * k, 524.0 * k, 874.0 * k),
              &hint, font(1), 0xFFFFFF, 0.50, DT_SINGLE | DT_CENTER);
}

fn toggle_autostart() {
    let want = APP.with(|c| c.try_borrow().map(|a| !a.cfg.autostart).unwrap_or(false));
    let ok = crate::apply_autostart(want);
    APP.with(|c| if let Ok(mut a) = c.try_borrow_mut() {
        a.cfg.autostart = if want { ok } else { !ok };
        save_config(&a);
    });
    invalidate_settings();
}

fn toggle_start_minimized() {
    APP.with(|c| if let Ok(mut a) = c.try_borrow_mut() {
        a.cfg.start_minimized = !a.cfg.start_minimized;
        save_config(&a);
    });
    invalidate_settings();
}

fn set_language(idx: usize) {
    let code = i18n::lang_code(idx).to_string();
    i18n::set_lang(idx);
    APP.with(|c| if let Ok(mut a) = c.try_borrow_mut() {
        if a.cfg.lang != code {
            a.cfg.lang = code;
            save_config(&a);
        }
        refresh_processes(&mut a); // process rows store localized status text
    });
    UI.with(|u| {
        let mut s = u.borrow_mut();
        s.bg_cache = None; s.rail_bg = None; s.content_cache = None;
        s.discord_copied = false;
    });
    invalidate_settings();
    invalidate(preview_hwnd());
    crate::refresh_screen_preview();
}

fn open_donate() {
    unsafe {
        let op = w("open");
        let url = w(DONATE_URL);
        ShellExecuteW(ptr::null_mut(), op.as_ptr(), url.as_ptr(), ptr::null(), ptr::null(), 1);
    }
}

fn copy_discord(hwnd: HWND) {
    unsafe {
        if OpenClipboard(hwnd) == 0 { return; }
        EmptyClipboard();
        let data = w(DISCORD_HANDLE);
        let bytes = data.len() * 2;
        let h = GlobalAlloc(0x0002, bytes); // GMEM_MOVEABLE
        if !h.is_null() {
            let p = GlobalLock(h) as *mut u16;
            if !p.is_null() {
                ptr::copy_nonoverlapping(data.as_ptr(), p, data.len());
                GlobalUnlock(h);
            }
            if SetClipboardData(13, h as HANDLE).is_null() { GlobalFree(h); } // CF_UNICODETEXT
        }
        CloseClipboard();
    }
    UI.with(|u| u.borrow_mut().discord_copied = true);
    invalidate_settings();
}

fn draw_settings_tab(c: &mut Canvas, l: &Layout, cfg: &Config, hov: Hit, k: f32) {
    let p = cur_pal();
    let copied = UI.with(|u| u.borrow().discord_copied);

    // card 1 : autostart with Windows
    let c1 = RectF::new(24.0 * k, 112.0 * k, 536.0 * k, 252.0 * k);
    card(c, c1, k);
    accent_bar(c, 42.0 * k, 128.0 * k, 16.0 * k, k);
    draw_text(c, RectF::new(54.0 * k, 126.0 * k, 500.0 * k, 146.0 * k),
              tr("АВТОЗАПУСК С WINDOWS"), font(3), 0xFFFFFF, 1.0, DT_SINGLE);
    draw_toggle(c, l.s_auto, tr("Запускать вместе с Windows"), cfg.autostart, hov == Hit::Autostart, k);
    draw_text(c, RectF::new(42.0 * k, 224.0 * k, 518.0 * k, 244.0 * k),
              tr("Добавляет приложение в автозагрузку текущего пользователя (HKCU\\…\\Run)"),
              font(1), 0xFFFFFF, 0.60, DT_SINGLE | DT_ELLIPSIS);

    // card 2 : start minimized to tray
    let c2 = RectF::new(24.0 * k, 268.0 * k, 536.0 * k, 408.0 * k);
    card(c, c2, k);
    accent_bar(c, 42.0 * k, 284.0 * k, 16.0 * k, k);
    draw_text(c, RectF::new(54.0 * k, 282.0 * k, 500.0 * k, 302.0 * k),
              tr("ТРЕЙ"), font(3), 0xFFFFFF, 1.0, DT_SINGLE);
    draw_toggle(c, l.s_min, tr("Сворачивать в трей при запуске"), cfg.start_minimized,
                hov == Hit::StartMinimized, k);
    draw_text(c, RectF::new(42.0 * k, 380.0 * k, 518.0 * k, 400.0 * k),
              tr("Запуск без окна — приложение ждёт в трее (F8 и F9 работают)"),
              font(1), 0xFFFFFF, 0.60, DT_SINGLE | DT_ELLIPSIS);

    // card 3 : discord contact
    let c3 = RectF::new(24.0 * k, 424.0 * k, 536.0 * k, 548.0 * k);
    card(c, c3, k);
    accent_bar(c, 42.0 * k, 440.0 * k, 16.0 * k, k);
    draw_text(c, RectF::new(54.0 * k, 438.0 * k, 500.0 * k, 458.0 * k),
              "DISCORD", font(3), 0xFFFFFF, 1.0, DT_SINGLE);
    draw_text(c, RectF::new(42.0 * k, 476.0 * k, 384.0 * k, 508.0 * k),
              DISCORD_HANDLE, font(0), 0xFFFFFF, 1.0, DT_SINGLE | DT_ELLIPSIS);
    let label = if copied { tr("Скопировано") } else { tr("Копировать") };
    draw_button(c, l.s_copy, label, hov == Hit::CopyDiscord, k);

    // card 4 : interface language, all popular world languages in a 3 x 6 grid
    let c4 = RectF::new(24.0 * k, 562.0 * k, 536.0 * k, 772.0 * k);
    card(c, c4, k);
    accent_bar(c, 42.0 * k, 578.0 * k, 16.0 * k, k);
    draw_text(c, RectF::new(54.0 * k, 572.0 * k, 518.0 * k, 596.0 * k),
              tr("ЯЗЫК ИНТЕРФЕЙСА"), font(3), 0xFFFFFF, 1.0, DT_SINGLE | DT_ELLIPSIS);
    let cur_lang = i18n::cur_lang();
    let nlang = i18n::LANGS.len().min(18);
    for i in 0..nlang {
        let r = l.s_langs[i];
        let sel = i == cur_lang;
        let hv = hov == Hit::Lang(i);
        if sel {
            vgrad_rr(c, r, 9.0 * k, p.accent1, p.accent2, 1.0, 1.0);
            c.stroke_rr(r, 9.0 * k, 1.2 * k, (255, 255, 255), 0.55);
        } else if hv {
            c.fill_rr(r, 9.0 * k, (255, 255, 255), 0.10);
            c.stroke_rr(r, 9.0 * k, 1.1 * k, (255, 255, 255), 0.45);
        } else {
            c.fill_rr(r, 9.0 * k, p.field, 0.92);
            c.stroke_rr(r, 9.0 * k, 1.0 * k, (255, 255, 255), 0.10);
        }
        draw_text(c, r, i18n::lang_name(i), font(if sel { 3 } else { 2 }), 0xFFFFFF, 1.0,
                  DT_SINGLE | DT_CENTER | DT_ELLIPSIS);
    }

    // card 5 : support the developer (opens the donation page in the browser)
    let c5 = RectF::new(24.0 * k, 782.0 * k, 536.0 * k, 858.0 * k);
    card(c, c5, k);
    accent_bar(c, 42.0 * k, 797.0 * k, 16.0 * k, k);
    draw_text(c, RectF::new(54.0 * k, 791.0 * k, 384.0 * k, 815.0 * k),
              tr("ПОДДЕРЖАТЬ РАЗРАБОТЧИКА"), font(3), 0xFFFFFF, 1.0, DT_SINGLE | DT_ELLIPSIS);
    draw_text(c, RectF::new(42.0 * k, 819.0 * k, 384.0 * k, 841.0 * k),
              tr("Проект бесплатный — буду рад любой поддержке"), font(1), 0xFFFFFF, 0.60,
              DT_SINGLE | DT_ELLIPSIS);
    let dr = l.s_donate;
    let dh = hov == Hit::Donate;
    vgrad_rr(c, dr, 11.0 * k, p.accent1, p.accent2, if dh { 1.0 } else { 0.90 }, if dh { 1.0 } else { 0.90 });
    c.stroke_rr(dr, 11.0 * k, if dh { 1.6 * k } else { 1.0 * k }, (255, 255, 255), if dh { 0.90 } else { 0.25 });
    draw_text(c, dr, tr("Поддержать"), font(3), 0xFFFFFF, 1.0, DT_SINGLE | DT_CENTER);

    draw_text(c, RectF::new(36.0 * k, 866.0 * k, 524.0 * k, 886.0 * k),
              tr("Настройки сохраняются автоматически"), font(1), 0xFFFFFF, 0.45, DT_SINGLE | DT_CENTER);
}

fn draw_settings(app: &App, hwnd: HWND) {
    ensure_fonts();
    let mut rc: RECT = unsafe { zeroed() };
    unsafe { GetClientRect(hwnd, &mut rc); }
    let cw = rc.right - rc.left; let ch = rc.bottom - rc.top;
    if cw < 100 || ch < 100 { return; }
    let kk = cw as f32 / WIN_W;
    let rp = rail_px(cw);
    let ccw = (cw - rp).max(100);
    let k = ccw as f32 / 560.0;
    let l = Layout::new(ccw);
    let hov_ui = UI.with(|u| u.borrow().hover);
    // Sidebar hover is animated separately; it must not invalidate the cached content layer.
    let hov = if matches!(hov_ui, Hit::Tab(_)) { Hit::None } else { hov_ui };
    let anim = UI.with(|u| u.borrow().tab_anim);
    let cfg = app.cfg.clone();
    let plist = UI.with(|u| { let s = u.borrow(); s.procs.clone() });
    let disp = process_display(&cfg, &plist);
    let tab = UI.with(|u| u.borrow().tab);
    let pi = pal_index(&cfg);
    PAL_IDX.with(|c| c.set(pi));
    let p = theme_palette(pi);
    let ui_key = UI.with(|u| {
        let s = u.borrow();
        let t = &s.pick_theme;
        format!("{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}", s.preset_name, s.preset_focus, s.preset_scroll, s.discord_copied,
                t.focus, t.hex, t.rgb[0], t.rgb[1], t.rgb[2], t.h, t.s, t.v)
    });
    let main_page = UI.with(|u| u.borrow().main_page);
    let content_key = format!("{}x{}|t{}|p{}|pg{}|h{:?}|cfg{:?}|disp{}|ui{}|pr{:?}",
                              ccw, ch, tab, pi, main_page, hov, cfg, disp, ui_key, crate::presets_list());
    let cached = UI.with(|u| {
        let s = u.borrow();
        match &s.content_cache {
            Some(cc) if cc.key == content_key && cc.w == ccw && cc.h == ch => Some(cc.px.clone()),
            _ => None,
        }
    });
    let mut c = Canvas::new(ccw, ch);
    if let Some(px) = cached {
        c.px = px;
    } else {
    let has_bg = paint_background(&mut c, &cfg.bg_image);
    if !has_bg {
        c.bg_gradient((p.bg_top.0 as f32, p.bg_top.1 as f32, p.bg_top.2 as f32),
                      (p.bg_bot.0 as f32, p.bg_bot.1 as f32, p.bg_bot.2 as f32));
    }
    // ambient accent glow
    if !has_bg {
        vgrad_rr(&mut c, RectF::new(0.0, 0.0, ccw as f32, 64.0 * k), 0.0, p.glow, p.bg_top, 0.14, 0.0);
    }
    // header (soft shadow only when the photo shows behind it)
    if has_bg {
        draw_text(&mut c, RectF::new(25.0 * k, 7.0 * k, 461.0 * k, 33.0 * k), "KROSSVEIL", font(0), 0x000000, 0.85, DT_SINGLE);
        draw_text(&mut c, RectF::new(25.0 * k, 35.0 * k, 461.0 * k, 55.0 * k), &format!("Krossveil · {}", tr("настройки оверлея")), font(1), 0x000000, 0.85, DT_SINGLE);
    }
    draw_text(&mut c, RectF::new(24.0 * k, 6.0 * k, 460.0 * k, 32.0 * k), "KROSSVEIL", font(0), 0xFFFFFF, 1.0, DT_SINGLE);
    draw_text(&mut c, RectF::new(24.0 * k, 34.0 * k, 460.0 * k, 54.0 * k), &format!("Krossveil · {}", tr("настройки оверлея")), font(1), 0xFFFFFF, 1.0, DT_SINGLE);
    if hov == Hit::Close { c.fill_circle(l.close.cx(), l.close.cy(), 17.0 * k, (255, 255, 255), 0.09); }
    c.stroke_circle(l.close.cx(), l.close.cy(), 16.0 * k, 1.0 * k, (255, 255, 255), if hov == Hit::Close { 0.20 } else { 0.08 });
    if hov == Hit::Minimize { c.fill_circle(l.min.cx(), l.min.cy(), 17.0 * k, (255, 255, 255), 0.09); }
    c.stroke_circle(l.min.cx(), l.min.cy(), 16.0 * k, 1.0 * k, (255, 255, 255), if hov == Hit::Minimize { 0.20 } else { 0.08 });
    let (mcx, mcy) = (l.min.cx(), l.min.cy());
    let mcl = if hov == Hit::Minimize { (255, 255, 255) } else { (170, 180, 198) };
    c.line_cap(mcx - 5.5 * k, mcy, mcx + 5.5 * k, mcy, 1.8 * k, mcl, 1.0);
    let (ccx, ccy) = (l.close.cx(), l.close.cy());
    let d = 5.5 * k;
    let cl = if hov == Hit::Close { (255, 255, 255) } else { (170, 180, 198) };
    c.line_cap(ccx - d, ccy - d, ccx + d, ccy + d, 1.8 * k, cl, 1.0);
    c.line_cap(ccx - d, ccy + d, ccx + d, ccy - d, 1.8 * k, cl, 1.0);

    if tab == 1 {
        draw_custom_tab(&mut c, &l, &cfg, hov, k);
    } else if tab == 2 {
        draw_presets_tab(&mut c, &l, &cfg, hov, k);
    } else if tab == 3 {
        draw_settings_tab(&mut c, &l, &cfg, hov, k);
    } else {
    // card 1 : process
    card(&mut c, l.card1, k);
    accent_bar(&mut c, 42.0 * k, 124.0 * k, 16.0 * k, k);
    draw_text(&mut c, RectF::new(54.0 * k, 122.0 * k, 400.0 * k, 142.0 * k), tr("ЦЕЛЬ"), font(3), 0xFFFFFF, 1.0, DT_SINGLE);
    let fhov = hov == Hit::ProcField;
    let field_bg = if fhov { p.panel } else { p.field };
    c.fill_rr(l.field, 12.0 * k, field_bg, 1.0);
    c.stroke_rr(l.field, 12.0 * k, if fhov { 1.5 * k } else { 1.0 * k },
                if fhov { p.accent_line } else { (255, 255, 255) }, if fhov { 0.80 } else { 0.09 });
    let dot_col = if cfg.target_process.is_empty() { p.dim } else { p.accent_line };
    c.fill_circle(l.field.x0 + 18.0 * k, l.field.cy(), 4.0 * k, dot_col, 1.0);
    draw_text(&mut c, RectF::new(l.field.x0 + 32.0 * k, l.field.y0, l.field.x1 - 36.0 * k, l.field.y1),
              &disp, font(2), 0xFFFFFF, 1.0, DT_SINGLE | DT_ELLIPSIS);
    let chx = l.field.x1 - 20.0 * k; let chy = l.field.cy();
    let ccol = if fhov { (255, 255, 255) } else { p.dim };
    c.line_cap(chx - 5.0 * k, chy - 2.5 * k, chx, chy + 2.5 * k, 1.7 * k, ccol, 1.0);
    c.line_cap(chx + 5.0 * k, chy - 2.5 * k, chx, chy + 2.5 * k, 1.7 * k, ccol, 1.0);
    draw_button(&mut c, l.refresh, tr("Обновить"), hov == Hit::Refresh, k);

    // card 2 : geometry, colour and effects (two sub-pages)
    card(&mut c, l.card2, k);
    accent_bar(&mut c, 42.0 * k, 238.0 * k, 16.0 * k, k);
    draw_text(&mut c, RectF::new(54.0 * k, 236.0 * k, 400.0 * k, 256.0 * k), tr("ГЕОМЕТРИЯ И ЦВЕТ"), font(3), 0xFFFFFF, 1.0, DT_SINGLE);
    // sub-page switcher + reset button
    for i in 0..3 {
        let r = l.page_tabs[i];
        let sel = main_page == i;
        let hovt = hov == Hit::MainPage(i);
        if sel { vgrad_rr(&mut c, r, 10.0 * k, p.accent1, p.accent2, 1.0, 1.0); }
        else {
            c.fill_rr(r, 10.0 * k, if hovt { p.button_hover } else { p.panel }, 1.0);
            c.stroke_rr(r, 10.0 * k, 1.0 * k, (255, 255, 255), if hovt { 0.35 } else { 0.08 });
        }
        draw_text(&mut c, r, tr(MAIN_PAGE_LABELS[i]), font(if sel { 3 } else { 2 }),
                  0xFFFFFF, 1.0, DT_SINGLE | DT_CENTER);
    }
    draw_button(&mut c, l.reset, tr("Сброс настроек"), hov == Hit::Reset, k);
    let pv = RectF::new(42.0 * k, 360.0 * k, 170.0 * k, 628.0 * k);
    if main_page != 2 { draw_preview(&mut c, pv, &cfg, k, hov); }

    if main_page == 0 {
        // segmented control: 7 reticle shapes
        let seg = l.seg;
        c.fill_rr(seg, 12.0 * k, p.panel, 1.0);
        c.stroke_rr(seg, 12.0 * k, 1.0 * k, (255, 255, 255), 0.07);
        let sw = (seg.w() - 8.0 * k) / 7.0;
        for i in 0..7 {
            let r = RectF::new(seg.x0 + 4.0 * k + i as f32 * sw, seg.y0 + 4.0 * k,
                               seg.x0 + 4.0 * k + (i + 1) as f32 * sw, seg.y1 - 4.0 * k);
            let sel = cfg.style == i;
            let hovseg = hov == Hit::Segment(i);
            if sel { vgrad_rr(&mut c, r.inset(1.0 * k), 9.0 * k, p.accent1, p.accent2, 1.0, 1.0); }
            else if hovseg { c.fill_rr(r.inset(1.0 * k), 9.0 * k, (255, 255, 255), 0.06); }
            draw_text(&mut c, r, tr(SEG_LABELS[i]), font(if sel { 3 } else { 2 }),
                      0xFFFFFF, 1.0, DT_SINGLE | DT_CENTER);
        }
        // shape sliders: 0..6 = arm X, arm Y, gap, thickness, rotation, dot radius, circle radius
        for i in 0..7 {
            draw_slider(&mut c, &l, i, slider_val(&cfg, i), p.accent_line, hov == Hit::Slider(i));
        }
        // colour of the crosshair
        c.fill_rr(RectF::new(42.0 * k, 628.0 * k, 518.0 * k, 629.0 * k), 0.0, (255, 255, 255), 0.08);
        let cr = l.color_row;
        let cur = cfg.color & 0xFFFFFF;
        let chov = hov == Hit::Custom;
        c.fill_rr(cr, 11.0 * k, if chov { p.button_hover } else { p.button }, 0.96);
        c.stroke_rr(cr, 11.0 * k, if chov { 1.5 * k } else { 1.0 * k },
                    if chov { p.accent_line } else { (255, 255, 255) }, if chov { 0.70 } else { 0.10 });
        let (ccx, ccy) = (cr.x0 + 26.0 * k, cr.cy());
        let hue: [(u8, u8, u8); 6] = [(110, 150, 255), (150, 108, 255), (236, 110, 200), (255, 150, 110), (255, 220, 110), (120, 230, 160)];
        for a in 0..60 {
            let t = a as f32 / 60.0 * 6.0; let i0 = (t as usize) % 6; let i1 = (i0 + 1) % 6; let f = t - t.floor();
            let col = ((hue[i0].0 as f32 + (hue[i1].0 as f32 - hue[i0].0 as f32) * f) as u8,
                       (hue[i0].1 as f32 + (hue[i1].1 as f32 - hue[i0].1 as f32) * f) as u8,
                       (hue[i0].2 as f32 + (hue[i1].2 as f32 - hue[i0].2 as f32) * f) as u8);
            let ang = a as f32 / 60.0 * std::f32::consts::TAU;
            c.fill_circle(ccx + ang.cos() * 15.0 * k, ccy + ang.sin() * 15.0 * k, 2.1 * k, col, 1.0);
        }
        c.fill_circle(ccx, ccy, 11.5 * k, rgb(cur), 1.0);
        c.stroke_circle(ccx, ccy, 11.5 * k, 1.2 * k, (255, 255, 255), 0.35);
        let (r0, g0, b0) = rgb(cur);
        draw_text(&mut c, RectF::new(cr.x0 + 54.0 * k, cr.y0 + 4.0 * k, cr.x0 + 300.0 * k, cr.y0 + 24.0 * k),
                  tr("ЦВЕТ ПРИЦЕЛА"), font(3), 0xFFFFFF, 1.0, DT_SINGLE);
        draw_text(&mut c, RectF::new(cr.x0 + 54.0 * k, cr.y0 + 22.0 * k, cr.x1 - 100.0 * k, cr.y1 - 3.0 * k),
                  &format!("R {}   G {}   B {}   #{:06X}", r0, g0, b0, cur), font(1), 0xFFFFFF, 0.72, DT_SINGLE);
        let pill = RectF::new(cr.x1 - 96.0 * k, cr.cy() - 14.0 * k, cr.x1 - 10.0 * k, cr.cy() + 14.0 * k);
        if chov { vgrad_rr(&mut c, pill, 8.0 * k, p.accent1, p.accent2, 1.0, 1.0); }
        else { c.fill_rr(pill, 8.0 * k, p.field, 1.0); }
        c.stroke_rr(pill, 8.0 * k, 1.0 * k, (255, 255, 255), if chov { 0.55 } else { 0.18 });
        draw_text(&mut c, pill, tr("ПАЛИТРА"), font(1), 0xFFFFFF, 1.0, DT_SINGLE | DT_CENTER);
    } else if main_page == 1 {
        // effects: opacity, outline, offsets, glow, shadow
        for j in 0..6 {
            let i = 7 + j;
            draw_slider(&mut c, &l, i, slider_val(&cfg, i), p.accent_line, hov == Hit::Slider(i));
        }
        c.fill_rr(RectF::new(42.0 * k, 630.0 * k, 518.0 * k, 631.0 * k), 0.0, (255, 255, 255), 0.08);
        let cur = cfg.color & 0xFFFFFF;
        let (r0, g0, b0) = rgb(cur);
        draw_text(&mut c, RectF::new(42.0 * k, 638.0 * k, 518.0 * k, 660.0 * k),
                  tr("Смещение двигает прицел относительно центра, свечение и тень добавляют объём"),
                  font(1), 0xFFFFFF, 0.55, DT_SINGLE | DT_ELLIPSIS);
        draw_text(&mut c, RectF::new(42.0 * k, 662.0 * k, 518.0 * k, 684.0 * k),
                  &format!("{}: R {}  G {}  B {}  #{:06X}", tr("Цвет"), r0, g0, b0, cur),
                  font(1), 0xFFFFFF, 0.72, DT_SINGLE);
    } else {
        // ---------- pixel-art crosshair editor ----------
        let tool = UI.with(|u| u.borrow().pix_tool);
        let mirror = UI.with(|u| u.borrow().pix_mirror);
        let grid = l.pix_grid;
        c.fill_rr(grid, 10.0 * k, (7, 10, 14), 1.0);
        c.stroke_rr(grid, 10.0 * k, 1.0 * k, (255, 255, 255), 0.10);
        let n = crate::PIX_N;
        let cell = grid.w() / n as f32;
        let main_rgb = rgb(cfg.color & 0xFFFFFF);
        let pad = 1.2 * k;
        for row in 0..n {
            for col in 0..n {
                let idx = row * n + col;
                let v = cfg.pixel_data[idx];
                let x0 = grid.x0 + col as f32 * cell;
                let y0 = grid.y0 + row as f32 * cell;
                let rc = RectF::new(x0 + pad, y0 + pad, x0 + cell - pad, y0 + cell - pad);
                let hovc = hov == Hit::PixCell(idx);
                if v == 1 {
                    c.fill_rr(rc, 2.5 * k, main_rgb, 1.0);
                    if hovc { c.stroke_rr(rc, 2.5 * k, 1.4 * k, (255, 255, 255), 0.80); }
                } else if v == 2 {
                    c.fill_rr(rc, 2.5 * k, (255, 255, 255), 1.0);
                    if hovc { c.stroke_rr(rc, 2.5 * k, 1.4 * k, p.accent_line, 0.95); }
                } else {
                    c.fill_rr(rc, 2.5 * k, (255, 255, 255), if hovc { 0.14 } else { 0.045 });
                    if hovc { c.stroke_rr(rc, 2.5 * k, 1.0 * k, (255, 255, 255), 0.45); }
                    if row == n / 2 && col == n / 2 {
                        c.fill_circle(x0 + cell * 0.5, y0 + cell * 0.5, 1.6 * k, p.accent_line, 0.85);
                    }
                }
            }
        }
        // brush tools 2x2
        for i in 0..4 {
            let r = l.pix_tools[i];
            let sel = i < 3 && tool == i;
            let hovb = hov == Hit::PixTool(i);
            if sel { vgrad_rr(&mut c, r, 9.0 * k, p.accent1, p.accent2, 1.0, 1.0); }
            else {
                c.fill_rr(r, 9.0 * k, if hovb { p.button_hover } else { p.panel }, 1.0);
                c.stroke_rr(r, 9.0 * k, 1.0 * k, (255, 255, 255), if hovb { 0.35 } else { 0.08 });
            }
            let (tw, th) = if i == 3 { (12.0 * k, 12.0 * k) } else { (10.0 * k, 10.0 * k) };
            let (tx, ty) = (r.x0 + 10.0 * k, r.cy() - th * 0.5);
            if i == 0 { c.fill_circle(tx + tw * 0.5, ty + th * 0.5, 4.0 * k, main_rgb, 1.0); }
            else if i == 1 { c.fill_circle(tx + tw * 0.5, ty + th * 0.5, 4.0 * k, (255, 255, 255), 1.0); }
            else if i == 2 {
                c.line_cap(tx, ty + th, tx + tw, ty, 2.2 * k, if sel { (255, 255, 255) } else { (255, 255, 255) }, 0.85);
            } else {
                // circular arrow for "rotate 90°": a ring arc with a small arrowhead
                for a in 0..22 {
                    let ang = (a as f32 / 22.0) * 4.9 - 2.4;
                    c.fill_circle(tx + tw * 0.5 + ang.cos() * 4.2 * k, ty + th * 0.5 + ang.sin() * 4.2 * k, 1.1 * k, (255, 255, 255), 0.9);
                }
                c.fill_circle(tx + tw * 0.5 + 4.2 * k, ty + th * 0.5 - 2.4 * k, 1.8 * k, (255, 255, 255), 0.95);
            }
            draw_text(&mut c, RectF::new(r.x0 + 24.0 * k, r.y0, r.x1 - 4.0 * k, r.y1), tr(PIX_TOOL_LABELS[i]),
                      font(if sel { 3 } else { 2 }), 0xFFFFFF, 1.0, DT_SINGLE | DT_ELLIPSIS);
        }
        // horizontal mirror toggle
        draw_toggle(&mut c, l.pix_mirror, tr("Зеркало X"), mirror, hov == Hit::PixMirror, k);
        draw_text(&mut c, RectF::new(326.0 * k, 440.0 * k, 518.0 * k, 459.0 * k),
                  tr("Кликните или проведите мышью"), font(1), 0xFFFFFF, 0.80, DT_SINGLE | DT_ELLIPSIS);
        draw_text(&mut c, RectF::new(326.0 * k, 462.0 * k, 518.0 * k, 481.0 * k),
                  tr("Кисть — цвет, Белый — акцент"), font(1), 0xFFFFFF, 0.55, DT_SINGLE | DT_ELLIPSIS);
        draw_text(&mut c, RectF::new(326.0 * k, 486.0 * k, 518.0 * k, 504.0 * k),
                  tr("ШАБЛОНЫ"), font(2), 0xFFFFFF, 0.85, DT_SINGLE);
        for i in 0..6 {
            let r = l.pix_tpl[i];
            let hovb = hov == Hit::PixTpl(i);
            c.fill_rr(r, 9.0 * k, if hovb { p.button_hover } else { p.panel }, 1.0);
            c.stroke_rr(r, 9.0 * k, 1.0 * k, (255, 255, 255), if hovb { 0.40 } else { 0.10 });
            draw_text(&mut c, r, tr(PIX_TPL_LABELS[i]), font(2), 0xFFFFFF, 1.0, DT_SINGLE | DT_CENTER);
        }
        // colour button
        let cr = l.pix_color;
        let chov = hov == Hit::PixColor;
        let cur = cfg.color & 0xFFFFFF;
        c.fill_rr(cr, 9.0 * k, if chov { p.button_hover } else { p.button }, 0.96);
        c.stroke_rr(cr, 9.0 * k, if chov { 1.5 * k } else { 1.0 * k },
                    if chov { p.accent_line } else { (255, 255, 255) }, if chov { 0.70 } else { 0.12 });
        c.fill_circle(cr.x0 + 17.0 * k, cr.cy(), 8.0 * k, main_rgb, 1.0);
        c.stroke_circle(cr.x0 + 17.0 * k, cr.cy(), 8.0 * k, 1.0 * k, (255, 255, 255), 0.35);
        draw_text(&mut c, RectF::new(cr.x0 + 32.0 * k, cr.y0, cr.x1 - 8.0 * k, cr.y1),
                  &format!("{} #{:06X}", tr("Цвет"), cur), font(2), 0xFFFFFF, 1.0, DT_SINGLE);
        // cell size + rotation apply to the finished pixel art
        draw_slider_at(&mut c, &l, l.pix_slider_y[0], PIX_SLIDER_IDX[0], slider_val(&cfg, PIX_SLIDER_IDX[0]),
                       p.accent_line, hov == Hit::Slider(PIX_SLIDER_IDX[0]), "Размер клетки");
        draw_slider_at(&mut c, &l, l.pix_slider_y[1], PIX_SLIDER_IDX[1], slider_val(&cfg, PIX_SLIDER_IDX[1]),
                       p.accent_line, hov == Hit::Slider(PIX_SLIDER_IDX[1]), SLIDER_LABELS[PIX_SLIDER_IDX[1]]);
    }

    // card 3 : toggles
    card(&mut c, l.card3, k);
    accent_bar(&mut c, 42.0 * k, 778.0 * k, 16.0 * k, k);
    draw_text(&mut c, RectF::new(54.0 * k, 776.0 * k, 500.0 * k, 796.0 * k), tr("ЭЛЕМЕНТЫ И ПОВЕДЕНИЕ"), font(3), 0xFFFFFF, 1.0, DT_SINGLE);
    if main_page == 2 {
        draw_text(&mut c, RectF::new(42.0 * k, 806.0 * k, 518.0 * k, 838.0 * k),
                  tr("В режиме «Свой» точка и круг отключены — рисуйте прицел по клеткам"),
                  font(1), 0xFFFFFF, 0.55, DT_SINGLE | DT_ELLIPSIS);
        draw_toggle(&mut c, l.toggle[2], tr(TOGGLE_LABELS[2]), toggle_val(&cfg, 2), hov == Hit::Toggle(2), k);
    } else {
        for i in 0..3 {
            draw_toggle(&mut c, l.toggle[i], tr(TOGGLE_LABELS[i]), toggle_val(&cfg, i), hov == Hit::Toggle(i), k);
        }
    }
    }

    UI.with(|u| {
        u.borrow_mut().content_cache = Some(ContentCache { key: content_key, w: ccw, h: ch, px: c.px.clone() });
    });
    }
    // compose: content sits right of the rail, sidebar overlays the rail and expands over the edge
    let mut full = Canvas::new(cw, ch);
    full.bg_gradient((p.bg_top.0 as f32, p.bg_top.1 as f32, p.bg_top.2 as f32),
                     (p.bg_bot.0 as f32, p.bg_bot.1 as f32, p.bg_bot.2 as f32));
    let cw_u = c.w as usize;
    for y in 0..ch.min(c.h) {
        let y = y as usize;
        let src = y * cw_u;
        let dst = y * cw as usize + rp as usize;
        full.px[dst..dst + cw_u].copy_from_slice(&c.px[src..src + cw_u]);
    }
    draw_sidebar(&mut full, &cfg, hov_ui, tab, &anim, kk, rp, ch);
    picker::picker_draw(&mut full, cw, ch, &cfg.custom_colors, cfg.color);

    // blit to window
    unsafe {
        let mut ps: PAINTSTRUCT = zeroed();
        let dc = BeginPaint(hwnd, &mut ps);
        if dc.is_null() { return; }
        let mut bmi: BITMAPINFO = zeroed();
        bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = full.w; bmi.bmiHeader.biHeight = -full.h; bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32; bmi.bmiHeader.biCompression = 0;
        let mem = CreateCompatibleDC(ptr::null_mut());
        if !mem.is_null() {
            let mut bits: *mut c_void = ptr::null_mut();
            let dib = CreateDIBSection(mem, &bmi, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0);
            if !dib.is_null() && !bits.is_null() {
                ptr::copy_nonoverlapping(full.px.as_ptr(), bits as *mut u32, full.px.len());
                SelectObject(mem, dib);
                BitBlt(dc, 0, 0, full.w, full.h, mem, 0, 0, 0x00CC0020);
                DeleteObject(dib);
            }
            DeleteDC(mem);
        }
        EndPaint(hwnd, &ps);
    }
}

fn draw_tab_icon(c: &mut Canvas, i: usize, cx: f32, cy: f32, k: f32, col: (u8, u8, u8), a: f32) {
    let white = (255, 255, 255);
    let _ = col;
    match i {
        0 => {
            c.stroke_circle(cx, cy, 7.5 * k, 1.8 * k, white, a);
            c.line_cap(cx - 12.0 * k, cy, cx - 8.0 * k, cy, 1.8 * k, white, a);
            c.line_cap(cx + 8.0 * k, cy, cx + 12.0 * k, cy, 1.8 * k, white, a);
            c.line_cap(cx, cy - 12.0 * k, cx, cy - 8.0 * k, 1.8 * k, white, a);
            c.line_cap(cx, cy + 8.0 * k, cx, cy + 12.0 * k, 1.8 * k, white, a);
            c.fill_circle(cx, cy, 1.8 * k, white, a);
        }
        1 => {
            for j in 0..3 {
                let yy = cy + (j as f32 - 1.0) * 7.0 * k;
                c.line_cap(cx - 11.0 * k, yy, cx + 11.0 * k, yy, 1.9 * k, white, a);
            }
            c.fill_circle(cx - 5.0 * k, cy - 7.0 * k, 3.0 * k, white, a);
            c.fill_circle(cx + 5.0 * k, cy, 3.0 * k, white, a);
            c.fill_circle(cx - 2.0 * k, cy + 7.0 * k, 3.0 * k, white, a);
        }
        2 => {
            let w = 8.0 * k; let h = 9.5 * k;
            c.line_cap(cx - w, cy - h, cx + w, cy - h, 1.9 * k, white, a);
            c.line_cap(cx - w, cy - h, cx - w, cy + h, 1.9 * k, white, a);
            c.line_cap(cx + w, cy - h, cx + w, cy + h, 1.9 * k, white, a);
            c.line_cap(cx - w, cy + h, cx, cy + 3.0 * k, 1.9 * k, white, a);
            c.line_cap(cx + w, cy + h, cx, cy + 3.0 * k, 1.9 * k, white, a);
            c.line_cap(cx - 4.0 * k, cy - 2.0 * k, cx + 4.0 * k, cy - 2.0 * k, 1.6 * k, white, a * 0.8);
        }
        _ => {
            c.stroke_circle(cx, cy, 6.5 * k, 2.0 * k, white, a);
            c.fill_circle(cx, cy, 2.0 * k, white, a);
            for j in 0..8 {
                let ang = j as f32 * std::f32::consts::TAU / 8.0;
                let (s, co) = ang.sin_cos();
                c.line_cap(cx + co * 8.5 * k, cy + s * 8.5 * k, cx + co * 11.5 * k, cy + s * 11.5 * k, 1.9 * k, white, a);
            }
        }
    }
}

fn draw_sidebar(c: &mut Canvas, cfg: &Config, hov: Hit, tab: usize, anim: &[f32; 4], kk: f32, rp: i32, ch: i32) {
    let p = cur_pal();
    let rpf = rp as f32;
    // Static rail panel (gradient, edge, emblem) is cached; per-frame only the pills and icons are drawn.
    let rkey = format!("{}|{}x{}|{}", PAL_IDX.with(|c| c.get()), rp, ch, kk.to_bits());
    let need = UI.with(|u| u.borrow().rail_bg.as_ref().map(|b| b.key != rkey).unwrap_or(true));
    if need {
        let mut rc = Canvas::new(rp, ch);
        vgrad_rr(&mut rc, RectF::new(0.0, 0.0, rpf, ch as f32), 0.0, p.card_top, p.card_bot, 0.97, 0.97);
        vgrad_rr(&mut rc, RectF::new(0.0, 0.0, rpf, 64.0 * kk), 0.0, p.glow, p.card_top, 0.16, 0.0);
        rc.line_cap(rpf - 1.0 * kk, 0.0, rpf - 1.0 * kk, ch as f32, 1.0 * kk, (255, 255, 255), 0.08);
        let mx = rpf * 0.5; let my = 38.0 * kk;
        rc.fill_circle(mx, my, 15.0 * kk, p.accent1, 0.96);
        rc.stroke_circle(mx, my, 7.0 * kk, 1.7 * kk, (255, 255, 255), 0.95);
        rc.line_cap(mx - 11.0 * kk, my, mx - 7.5 * kk, my, 1.7 * kk, (255, 255, 255), 0.95);
        rc.line_cap(mx + 7.5 * kk, my, mx + 11.0 * kk, my, 1.7 * kk, (255, 255, 255), 0.95);
        rc.line_cap(mx, my - 11.0 * kk, mx, my - 7.5 * kk, 1.7 * kk, (255, 255, 255), 0.95);
        rc.line_cap(mx, my + 7.5 * kk, mx, my + 11.0 * kk, 1.7 * kk, (255, 255, 255), 0.95);
        UI.with(|u| u.borrow_mut().rail_bg = Some(BgCache { key: rkey.clone(), w: rp, h: ch, px: rc.px }));
    }
    UI.with(|u| {
        let s = u.borrow();
        if let Some(b) = &s.rail_bg {
            if b.w == rp && b.h == ch && c.w >= rp && c.h >= ch {
                let cw = c.w as usize;
                let rwu = rp as usize;
                for y in 0..ch as usize {
                    let src = y * rwu;
                    let dst = y * cw;
                    c.px[dst..dst + rwu].copy_from_slice(&b.px[src..src + rwu]);
                }
            }
        }
    });
    let _ = cfg;

    for i in 0..4 {
        let raw = anim[i].clamp(0.0, 1.0);
        let t = raw * raw * (3.0 - 2.0 * raw); // smoothstep for fluid 60 fps open/close
        let top = (RAIL_TAB_Y + i as f32 * RAIL_TAB_STEP) * kk;
        let h = RAIL_TAB_H * kk;
        let x0 = RAIL_PAD_X * kk;
        let w = (48.0 + (RAIL_TAB_FULL - 48.0) * t) * kk;
        let pill = RectF::new(x0, top, x0 + w, top + h);
        let sel = tab == i;
        let hovt = hov == Hit::Tab(i);
        let hover_a = if hovt { 1.0 } else { 0.0 };
        // background: selected gets the accent gradient, hovered gets a lighter panel
        if sel {
            vgrad_rr(c, pill, 14.0 * kk, p.accent1, p.accent2, 0.96, 0.96);
        } else if hovt || t > 0.01 {
            c.fill_rr(pill, 14.0 * kk, p.panel, 0.96);
        } else {
            c.fill_rr(pill, 14.0 * kk, (255, 255, 255), 0.035);
        }
        c.stroke_rr(pill, 14.0 * kk, 1.0 * kk,
                    if sel { (255, 255, 255) } else if hovt { p.accent_line } else { (255, 255, 255) },
                    if sel { 0.55 } else if hovt { 0.55 } else { 0.07 });
        // active indicator bar on the left edge when text is collapsed
        if sel && t < 0.5 {
            let bh = 18.0 * kk;
            c.fill_rr(RectF::new(1.0 * kk, top + (h - bh) * 0.5, 4.0 * kk, top + (h + bh) * 0.5),
                      1.5 * kk, (255, 255, 255), 0.9 * (1.0 - t * 2.0).max(0.0));
        }
        // icon stays on the logo axis (x0 + 24) even while the pill expands
        let ix = x0 + 24.0 * kk;
        let iy = top + h * 0.5;
        let ia = if sel { 1.0 } else { 0.72 + 0.28 * hover_a + 0.1 * t }.min(1.0);
        draw_tab_icon(c, i, ix, iy, kk, (255, 255, 255), ia);
        // label fades in as the pill widens
        let ta = ((t - 0.35) / 0.5).clamp(0.0, 1.0);
        if ta > 0.01 {
            let tr = RectF::new(x0 + 44.0 * kk, top, x0 + w - 8.0 * kk, top + h);
            let col = if ta >= 0.99 { 0xFFFFFF } else {
                // blend toward the panel tint while fading in
                ((255.0 * ta + 20.0 * (1.0 - ta)) as u8) as u32;
                0xFFFFFF
            };
            let _ = col;
            draw_text(c, tr, i18n::tr(TAB_LABELS[i]), font(3), 0xFFFFFF, ta, DT_SINGLE | DT_ELLIPSIS);
        }
    }
}

const POPUP_ROW: f32 = 42.0;
const POPUP_PAD: f32 = 8.0;

fn popup_metrics(h: i32, k: f32, rows: usize) -> (f32, usize, usize) {
    let visible = (((h as f32 - 2.0 * POPUP_PAD * k) / (POPUP_ROW * k)).floor().max(1.0)) as usize;
    let max_scroll = rows.saturating_sub(visible);
    let scroll = UI.with(|u| u.borrow().popup_scroll.min(max_scroll));
    (POPUP_ROW * k, visible, scroll)
}

fn draw_popup(hwnd: HWND) {
    ensure_fonts();
    let mut rc: RECT = unsafe { zeroed() };
    unsafe { GetClientRect(hwnd, &mut rc); }
    let cw = rc.right - rc.left; let ch = rc.bottom - rc.top;
    if cw < 40 || ch < 30 { return; }
    let k = cw as f32 / 374.0;
    let (procs, hover, sel, scroll) = UI.with(|u| {
        let s = u.borrow();
        (s.procs.clone(), s.popup_hover, selected_index(), s.popup_scroll)
    });
    let rows = procs.len();
    let (row_h, visible, scroll) = popup_metrics(ch, k, rows);
    let p = APP.with(|c| match c.try_borrow() {
        Ok(a) => theme_palette(pal_index(&a.cfg)),
        Err(_) => cur_pal(),
    });
    let mut c = Canvas::new(cw, ch);
    c.bg_gradient((p.bg_top.0 as f32, p.bg_top.1 as f32, p.bg_top.2 as f32),
                  (p.bg_bot.0 as f32, p.bg_bot.1 as f32, p.bg_bot.2 as f32));
    vgrad_rr(&mut c, RectF::new(0.0, 0.0, cw as f32, ch as f32), 0.0, p.card_top, p.card_bot, 0.97, 0.97);
    c.stroke_rr(RectF::new(0.5 * k, 0.5 * k, cw as f32 - 0.5 * k, ch as f32 - 0.5 * k), 14.0 * k, 1.0 * k,
                (255, 255, 255), 0.08);
    let y0 = POPUP_PAD * k;
    for vis in 0..visible {
        let i = scroll + vis;
        if i >= rows { break; }
        let ry0 = y0 + vis as f32 * row_h;
        let r = RectF::new(POPUP_PAD * k, ry0, cw as f32 - POPUP_PAD * k, ry0 + row_h - 2.0 * k);
        let is_sel = i == sel; let is_hov = i as i32 == hover;
        if is_sel { vgrad_rr(&mut c, r, 10.0 * k, p.accent1, p.accent2, 1.0, 1.0); }
        else if is_hov { c.fill_rr(r, 10.0 * k, p.button_hover, 0.90); }
        if is_sel { draw_ring(&mut c, r.x0 + 20.0 * k, r.cy(), 4.5 * k, 2.0 * k, (255, 255, 255), 1.0); }
        else { c.fill_circle(r.x0 + 20.0 * k, r.cy(), 2.2 * k, p.dim, 0.9); }
        let tx0 = r.x0 + 36.0 * k; let tx1 = r.x1 - 10.0 * k;
        if let Some(e) = procs.get(i) {
            draw_text(&mut c, RectF::new(tx0, r.y0 + 3.0 * k, tx1, r.y0 + 21.0 * k),
                      &format!("{}   PID {}", exe_name(e), e.pid), font(3), 0xFFFFFF, 1.0, DT_SINGLE | DT_ELLIPSIS);
            draw_text(&mut c, RectF::new(tx0, r.y0 + 20.0 * k, tx1, r.y1 - 2.0 * k), &e.title, font(1),
                      0xFFFFFF, 0.55, DT_SINGLE | DT_ELLIPSIS);
        }
    }
    if rows > visible {
        // slim scroll indicator
        let track = ch as f32 - 2.0 * y0;
        let th = track * visible as f32 / rows as f32;
        let ty = y0 + (track - th) * scroll as f32 / (rows - visible) as f32;
        c.fill_rr(RectF::new(cw as f32 - 4.0 * k, ty, cw as f32 - 2.0 * k, ty + th), 1.0 * k, p.dim, 0.5);
    }
    unsafe {
        let mut ps: PAINTSTRUCT = zeroed();
        let dc = BeginPaint(hwnd, &mut ps);
        if dc.is_null() { return; }
        let mut bmi: BITMAPINFO = zeroed();
        bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = c.w; bmi.bmiHeader.biHeight = -c.h; bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32; bmi.bmiHeader.biCompression = 0;
        let mem = CreateCompatibleDC(ptr::null_mut());
        if !mem.is_null() {
            let mut bits: *mut c_void = ptr::null_mut();
            let dib = CreateDIBSection(mem, &bmi, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0);
            if !dib.is_null() && !bits.is_null() {
                ptr::copy_nonoverlapping(c.px.as_ptr(), bits as *mut u32, c.px.len());
                SelectObject(mem, dib);
                BitBlt(dc, 0, 0, c.w, c.h, mem, 0, 0, 0x00CC0020);
                DeleteObject(dib);
            }
            DeleteDC(mem);
        }
        EndPaint(hwnd, &ps);
    }
}

fn draw_ring(c: &mut Canvas, cx: f32, cy: f32, rad: f32, width: f32, col: (u8, u8, u8), alpha: f32) {
    c.stroke_circle(cx, cy, rad, width, col, alpha);
}

fn popup_k(hwnd: HWND) -> f32 {
    let mut rc: RECT = unsafe { zeroed() };
    unsafe { GetClientRect(hwnd, &mut rc); }
    ((rc.right - rc.left) as f32 / 374.0).max(0.01)
}

fn popup_index_at(hwnd: HWND, x: f32, y: f32) -> i32 {
    let mut rc: RECT = unsafe { zeroed() };
    unsafe { GetClientRect(hwnd, &mut rc); }
    let k = ((rc.right - rc.left) as f32 / 374.0).max(0.01);
    let rows = UI.with(|u| u.borrow().procs.len());
    let (row_h, visible, scroll) = popup_metrics(rc.bottom - rc.top, k, rows);
    let pad = POPUP_PAD * k;
    if y < pad || x < 0.0 || x > (rc.right - rc.left) as f32 { return -1; }
    let vis = ((y - pad) / row_h).floor() as usize;
    if vis >= visible { return -1; }
    let idx = scroll + vis;
    if idx >= rows { return -1; }
    idx as i32
}

pub fn close_popup() {
    let h = UI.with(|u| { let mut s = u.borrow_mut(); s.popup_open = false; s.popup_hover = -1; s.popup });
    if !h.is_null() { unsafe { ShowWindow(h, SW_HIDE); } }
}

fn choose_proc(idx: usize) {
    let e = UI.with(|u| u.borrow().procs.get(idx).cloned());
    APP.with(|c| {
        if let Ok(mut a) = c.try_borrow_mut() {
            if let Some(e) = e {
                // full image path is the permanent binding key: survives reboot and PID changes
                a.cfg.target_process = e.exe.clone();
                a.target_pid = e.pid;
                a.target_hwnd = e.hwnd;
                save_config(&a);
                update_overlay(&mut a);
            }
        }
    });
    close_popup();
    invalidate_settings();
}

unsafe extern "system" fn popup_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => { draw_popup(hwnd); 0 }
        WM_ERASEBKGND => 1,
        WM_MOUSEMOVE => {
            let x = (lp & 0xFFFF) as u16 as i16 as f32;
            let y = ((lp >> 16) & 0xFFFF) as u16 as i16 as f32;
            let idx = popup_index_at(hwnd, x, y);
            let changed = UI.with(|u| { let mut s = u.borrow_mut(); if s.popup_hover != idx { s.popup_hover = idx; true } else { false } });
            if changed { invalidate(hwnd); }
            0
        }
        WM_LBUTTONDOWN => {
            let x = (lp & 0xFFFF) as u16 as i16 as f32;
            let y = ((lp >> 16) & 0xFFFF) as u16 as i16 as f32;
            let idx = popup_index_at(hwnd, x, y);
            if idx >= 0 { choose_proc(idx as usize); }
            0
        }
        WM_MOUSEWHEEL => {
            let delta = (((wp >> 16) & 0xFFFF) as u16 as i16 as i32) / 120;
            let mut rc: RECT = unsafe { zeroed() };
            unsafe { GetClientRect(hwnd, &mut rc); }
            let k = ((rc.right - rc.left) as f32 / 374.0).max(0.01);
            let rows = UI.with(|u| u.borrow().procs.len());
            let (_row_h, visible, scroll) = popup_metrics(rc.bottom - rc.top, k, rows);
            let max_scroll = rows.saturating_sub(visible);
            let ns = (scroll as i32 - delta).clamp(0, max_scroll as i32) as usize;
            UI.with(|u| u.borrow_mut().popup_scroll = ns);
            invalidate(hwnd);
            0
        }
        WM_KEYDOWN => {
            if wp == 0x1B { close_popup(); }
            0
        }
        WM_ACTIVATE => {
            if (wp & 0xFFFF) == 0 { close_popup(); }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

pub fn toggle_popup(owner: HWND) {
    let open = UI.with(|u| u.borrow().popup_open);
    if open { close_popup(); return; }
    APP.with(|c| { if let Ok(mut a) = c.try_borrow_mut() { refresh_processes(&mut a); } });
    let hinst = unsafe { GetModuleHandleW(ptr::null()) };
    let mut popup = UI.with(|u| u.borrow().popup);
    if popup.is_null() || unsafe { IsWindow(popup) } == 0 {
        let cls = w("KrossveilProcPopup");
        let wc = WNDCLASSW {
            style: 0, lpfnWndProc: Some(popup_proc), cbClsExtra: 0, cbWndExtra: 0, hInstance: hinst,
            hIcon: app_icon(false), hCursor: unsafe { LoadCursorW(ptr::null_mut(), 32512 as usize as *const u16) },
            hbrBackground: ptr::null_mut(), lpszMenuName: ptr::null(), lpszClassName: cls.as_ptr(),
            hIconSm: app_icon(true),
        };
        unsafe { RegisterClassW(&wc); }
        let title = w("Processes");
        popup = unsafe {
            CreateWindowExW(0x00000008, cls.as_ptr(), title.as_ptr(), WS_POPUP, 0, 0, 10, 10,
                            owner, ptr::null_mut(), hinst, ptr::null_mut())
        };
        UI.with(|u| { let mut s = u.borrow_mut(); s.popup = popup; s.popup_scroll = 0; });
    }
    if popup.is_null() { return; }
    let mut rc: RECT = unsafe { zeroed() };
    unsafe { GetClientRect(owner, &mut rc); }
    let cw = (rc.right - rc.left) as f32;
    let k = cw / 560.0;
    let mut pt = POINT { x: (24.0 * k).round() as i32, y: (204.0 * k).round() as i32 };
    unsafe { ClientToScreen(owner, &mut pt); }
    let rows = UI.with(|u| u.borrow().procs.len());
    let row_h = POPUP_ROW * k; let pad = POPUP_PAD * k;
    let ww = (374.0 * k).round() as i32;
    let screen_h = unsafe { GetSystemMetrics(1) };
    let max_h = (screen_h as f32 - pt.y as f32 - 24.0 * k).max(180.0 * k);
    let mut want_h = (rows as f32 * row_h + 2.0 * pad).min(430.0 * k).min(max_h);
    if rows == 0 { want_h = 84.0 * k; }
    let wh = want_h.ceil() as i32;
    UI.with(|u| { let mut s = u.borrow_mut(); s.popup_open = true; s.popup_hover = -1; });
    unsafe {
        // rounded popup matching the card geometry of the main window
        let round = (28.0 * k).round().max(2.0) as i32;
        let rgn = CreateRoundRectRgn(0, 0, ww + 1, wh + 1, round, round);
        if !rgn.is_null() { SetWindowRgn(popup, rgn, 1); }
        let pref: i32 = 2;
        DwmSetWindowAttribute(popup, 33, &pref as *const i32 as *const c_void, 4);
        SetWindowPos(popup, HWND_TOPMOST, pt.x, pt.y, ww, wh, SWP_SHOWWINDOW);
        InvalidateRect(popup, ptr::null(), 0);
    }
}

const WM_SIZE: u32 = 0x0005;
const WM_GETMINMAXINFO: u32 = 0x0024;
const WM_KEYUP: u32 = 0x0101;
const SW_RESTORE: i32 = 9;

#[repr(C)]
struct MINMAXINFO { ptReserved: POINT, ptMaxSize: POINT, ptMaxPosition: POINT, ptMinTrackSize: POINT, ptMaxTrackSize: POINT }

fn lp_xy(lp: LPARAM) -> (f32, f32) {
    ((lp & 0xFFFF) as u16 as i16 as f32, ((lp >> 16) & 0xFFFF) as u16 as i16 as f32)
}

fn set_hover(hit: Hit, hwnd: HWND) {
    let changed = UI.with(|u| { let mut s = u.borrow_mut(); if s.hover != hit { s.hover = hit; true } else { false } });
    if changed { invalidate(hwnd); }
}

const ANIM_FRAME_MS: u32 = 11;
const TAB_ANIM_SECS: f32 = 0.18;

fn start_frame_timer(hwnd: HWND) {
    if hwnd.is_null() { return; }
    unsafe { SetTimer(hwnd, crate::TIMER_ANIM, ANIM_FRAME_MS, ptr::null()); }
}
fn stop_frame_timer(hwnd: HWND) {
    if hwnd.is_null() { return; }
    unsafe { KillTimer(hwnd, crate::TIMER_ANIM); }
}

// Time-based animation step, called from the 16 ms timer. Returns true when anything moved.
fn anim_tick() -> bool {
    let now = std::time::Instant::now();
    let dt = UI.with(|u| {
        let mut s = u.borrow_mut();
        let dt = match s.anim_last {
            Some(prev) => (now - prev).as_secs_f32().clamp(0.0, 0.05),
            None => ANIM_FRAME_MS as f32 / 1000.0,
        };
        s.anim_last = Some(now);
        dt
    });
    let hover = UI.with(|u| u.borrow().hover);
    UI.with(|u| {
        let mut s = u.borrow_mut();
        let mut moved = false;
        let step = dt / TAB_ANIM_SECS;
        for i in 0..4 {
            let target = if hover == Hit::Tab(i) { 1.0 } else { 0.0 };
            let a = s.tab_anim[i];
            if a == target { continue; }
            let na = if a < target { (a + step).min(target) } else { (a - step).max(target) };
            if (na - a).abs() > 1e-4 { moved = true; }
            s.tab_anim[i] = na;
        }
        moved
    })
}

fn preset_do_save() {
    let name = UI.with(|u| { let s = u.borrow(); s.preset_name.trim().to_string() });
    let name = if name.is_empty() { format!("{} {}", tr("Прицел"), crate::presets_count() + 1) } else { name };
    crate::preset_add(&name);
    let cnt = crate::presets_count();
    UI.with(|u| {
        let mut s = u.borrow_mut();
        s.preset_name.clear();
        s.preset_focus = false;
        s.preset_scroll = cnt.saturating_sub(PRESET_VISIBLE);
    });
    invalidate_settings();
}

pub unsafe extern "system" fn settings_proc2(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            let ok = APP.with(|c| match c.try_borrow() {
                Ok(a) => { draw_settings(&a, hwnd); true }
                Err(_) => false,
            });
            if !ok { let mut ps: PAINTSTRUCT = zeroed(); BeginPaint(hwnd, &mut ps); EndPaint(hwnd, &ps); }
            0
        }
        WM_ERASEBKGND => 1,
        WM_TIMER => {
            // debounce timer from schedule_save(): persist slider drags after it settles
            if wp == TIMER_SAVE {
                KillTimer(hwnd, TIMER_SAVE);
                APP.with(|c| { if let Ok(a) = c.try_borrow() { save_config(&a); } });
            } else if wp == crate::TIMER_ANIM {
                if anim_tick() { invalidate(hwnd); }
            }
            0
        }
        WM_SIZE => {
            if wp == 1 { close_popup(); stop_frame_timer(hwnd); UI.with(|u| u.borrow_mut().anim_last = None); } // SIZE_MINIMIZED
            else { start_frame_timer(hwnd); }
            invalidate(hwnd);
            crate::refresh_screen_preview();
            0
        }
        0x0003 => { // WM_MOVE: keep the on-screen preview glued beside the window while dragging
            crate::refresh_screen_preview();
            0
        }
        WM_GETMINMAXINFO => {
            let mmi = &mut *(lp as *mut MINMAXINFO);
            mmi.ptMinTrackSize = POINT { x: dpx(430), y: dpx(700) };
            0
        }
        WM_MOUSEMOVE => {
            let (x, y) = lp_xy(lp);
            let mut rc: RECT = zeroed();
            GetClientRect(hwnd, &mut rc);
            let cw = rc.right - rc.left;
            if UI.with(|u| u.borrow().picker_open) {
                picker::picker_mouse_move(hwnd, x, y, cw, rc.bottom - rc.top);
                return 0;
            }
            let rp = rail_px(cw);
            let l = Layout::new((cw - rp).max(100));
            let (dragging, tab, tdrag) = UI.with(|u| { let s = u.borrow(); (s.drag, s.tab, s.pick_theme.drag) });
            if tdrag != 0 && tab == 1 {
                picker::theme_drag_move(hwnd, x - rp as f32, y, l.k);
                return 0;
            }
            let (pix_drag, main_page, pix_tool) = UI.with(|u| {
                let s = u.borrow(); (s.pix_drag, s.main_page, s.pix_tool)
            });
            if pix_drag != 0 && tab == 0 && main_page == 2 {
                let (col, row) = pixel_grid_cell(&l, x - rp as f32, y);
                let last = UI.with(|u| u.borrow().pix_last);
                if (col, row) != last {
                    UI.with(|u| u.borrow_mut().pix_last = (col, row));
                    let val = if pix_drag == 2 { 0 } else { match pix_tool { 0 => 1, 1 => 2, _ => 0 } };
                    pixel_paint_line(last.0, last.1, col, row, val);
                }
                return 0;
            }
            if let Some(i) = dragging {
                if tab == 0 { apply_slider(i, slider_from_x(&l, i, x - rp as f32)); }
            } else {
                set_hover(hit_window(cw, x, y, tab), hwnd);
            }
            0
        }
        WM_LBUTTONDOWN => {
            let (x, y) = lp_xy(lp);
            let mut rc: RECT = zeroed();
            GetClientRect(hwnd, &mut rc);
            let cw = rc.right - rc.left;
            SetFocus(hwnd);
            if UI.with(|u| u.borrow().picker_open) {
                picker::picker_lbuttondown(hwnd, x, y, cw, rc.bottom - rc.top);
                return 0;
            }
            let rp = rail_px(cw);
            let l = Layout::new((cw - rp).max(100));
            let tab = UI.with(|u| u.borrow().tab);
            let hit = hit_window(cw, x, y, tab);
            let cx = x - rp as f32;
            if !matches!(hit, Hit::ThemePick(_)) { picker::theme_blur(hwnd); }
            let was_open = UI.with(|u| u.borrow().popup_open);
            if was_open { close_popup(); }
            if !matches!(hit, Hit::PresetInput) {
                UI.with(|u| { let mut s = u.borrow_mut(); if s.preset_focus { s.preset_focus = false; s.hover = Hit::None; } });
            }
            if !matches!(hit, Hit::CopyDiscord) { UI.with(|u| u.borrow_mut().discord_copied = false); }
            SetFocus(hwnd);
            match hit {
                Hit::Close => { stop_frame_timer(hwnd); UI.with(|u| u.borrow_mut().anim_last = None); ShowWindow(hwnd, SW_HIDE); crate::refresh_screen_preview(); }
                Hit::Minimize => { ShowWindow(hwnd, 6); } // SW_MINIMIZE
                Hit::Tab(i) => {
                    UI.with(|u| { let mut s = u.borrow_mut(); s.tab = i.min(3); s.hover = Hit::Tab(i); s.drag = None; s.preset_focus = false; s.discord_copied = false; });
                    invalidate(hwnd);
                    crate::refresh_screen_preview();
                }
                Hit::PresetInput => {
                    UI.with(|u| { let mut s = u.borrow_mut(); s.preset_focus = true; s.hover = Hit::PresetInput; });
                    invalidate(hwnd);
                }
                Hit::PresetSave => { preset_do_save(); }
                Hit::PresetApply(i) => { crate::preset_apply(i); }
                Hit::PresetDelete(i) => {
                    crate::preset_delete(i);
                    let cnt = crate::presets_count();
                    UI.with(|u| { let mut s = u.borrow_mut(); let maxs = cnt.saturating_sub(PRESET_VISIBLE); if s.preset_scroll > maxs { s.preset_scroll = maxs; } });
                    invalidate(hwnd);
                }
                Hit::Autostart => { toggle_autostart(); }
                Hit::StartMinimized => { toggle_start_minimized(); }
                Hit::CopyDiscord => { copy_discord(hwnd); }
                Hit::Lang(i) => set_language(i),
                Hit::Donate => open_donate(),
                Hit::PickBg => pick_bg(hwnd),
                Hit::ClearBg => { let has = APP.with(|c| c.try_borrow().map(|a| !a.cfg.bg_image.is_empty()).unwrap_or(false)); if has { clear_bg(); } }
                Hit::PickIcon => pick_icon(hwnd),
                Hit::ClearIcon => { let has = APP.with(|c| c.try_borrow().map(|a| !a.cfg.icon_image.is_empty()).unwrap_or(false)); if has { clear_icon(); } }
                Hit::ResetLook => reset_look(),
                Hit::MakeShortcut => make_shortcut(),
                Hit::ThemePick(code) => picker::theme_pick_hit(hwnd, code, cx, y, l.k),
                Hit::Palette(_) => {}
                Hit::Preview => {
                    crate::set_screen_preview_open(!crate::preview_is_open());
                    invalidate_settings();
                }
                Hit::ProcField => { toggle_popup(hwnd); }
                Hit::Refresh => { APP.with(|c| if let Ok(mut a) = c.try_borrow_mut() { refresh_processes(&mut a); }); }
                Hit::MainPage(i) => {
                    let page = i.min(2);
                    UI.with(|u| { let mut s = u.borrow_mut(); s.main_page = page; s.drag = None; s.pix_drag = 0; s.hover = Hit::None; });
                    if page == 2 {
                        // entering the pixel editor always switches the reticle to the custom pixel mode
                        APP.with(|c| if let Ok(mut a) = c.try_borrow_mut() {
                            if a.cfg.style != 6 { a.cfg.style = 6; save_config(&a); update_overlay(&mut a); }
                        });
                    }
                    invalidate(hwnd);
                }
                Hit::PixTool(i) => {
                    if i == 3 { pixel_rotate(); }
                    else {
                        UI.with(|u| u.borrow_mut().pix_tool = i.min(2));
                        invalidate(hwnd);
                    }
                }
                Hit::PixCell(idx) => {
                    let col = (idx % crate::PIX_N) as i32;
                    let row = (idx / crate::PIX_N) as i32;
                    let tool = UI.with(|u| u.borrow().pix_tool);
                    let val = match tool { 0 => 1, 1 => 2, _ => 0 };
                    UI.with(|u| { let mut s = u.borrow_mut(); s.pix_drag = 1; s.pix_last = (col, row); });
                    SetCapture(hwnd);
                    pixel_paint(col, row, val);
                }
                Hit::PixMirror => {
                    UI.with(|u| { let mut s = u.borrow_mut(); s.pix_mirror = !s.pix_mirror; });
                    invalidate(hwnd);
                }
                Hit::PixTpl(i) => pixel_apply_template(i),
                Hit::PixColor => picker::picker_open(hwnd),
                Hit::Segment(i) => {
                    set_style(i);
                    if i == 6 {
                        UI.with(|u| { let mut s = u.borrow_mut(); s.main_page = 2; s.hover = Hit::None; });
                        invalidate(hwnd);
                    }
                }
                Hit::Slider(i) => {
                    UI.with(|u| u.borrow_mut().drag = Some(i));
                    SetCapture(hwnd);
                    apply_slider(i, slider_from_x(&l, i, cx));
                }
                Hit::Toggle(i) => toggle_field(i),
                Hit::Reset => reset_all(),
                Hit::Preset(i) => set_color(PRESETS[i]),
                Hit::Custom => picker::picker_open(hwnd),
                Hit::None => {
                    // empty header/card area: hand the press to the system move loop
                    ReleaseCapture();
                    SendMessageW(hwnd, 0x00A1, 2, 0); // WM_NCLBUTTONDOWN, HTCAPTION
                }
            }
            0
        }
        WM_LBUTTONUP => {
            let (had, had_modal, had_theme, had_pix) = UI.with(|u| {
                let mut s = u.borrow_mut();
                let h = s.drag.is_some(); s.drag = None;
                let m = s.pick_modal.drag != 0; s.pick_modal.drag = 0;
                let t = s.pick_theme.drag != 0; // theme_drag_end() clears it and persists the colour
                let p = s.pix_drag != 0; s.pix_drag = 0; s.pix_last = (-1, -1);
                (h, m, t, p)
            });
            if had || had_modal || had_pix { ReleaseCapture(); }
            if had_theme { picker::theme_drag_end(hwnd); ReleaseCapture(); }
            if had_pix { APP.with(|c| { if let Ok(a) = c.try_borrow() { save_config(&a); } }); }
            0
        }
        WM_MOUSEWHEEL => {
            let tab = UI.with(|u| u.borrow().tab);
            if tab == 2 {
                let delta = ((wp >> 16) & 0xFFFF) as u16 as i16;
                let cnt = crate::presets_count();
                let maxs = cnt.saturating_sub(PRESET_VISIBLE);
                let old = UI.with(|u| u.borrow().preset_scroll);
                let ns = if delta < 0 { (old + 1).min(maxs) } else if delta > 0 { old.saturating_sub(1) } else { old };
                if ns != old { UI.with(|u| u.borrow_mut().preset_scroll = ns); invalidate(hwnd); }
            }
            0
        }
        0x0204 => { // WM_RBUTTONDOWN: right click clears a saved colour cell, or erases pixels on the Pixels page
            let (x, y) = lp_xy(lp);
            let mut rc: RECT = zeroed();
            GetClientRect(hwnd, &mut rc);
            let cw = rc.right - rc.left;
            if UI.with(|u| u.borrow().picker_open) {
                picker::picker_rbuttondown(hwnd, x, y, cw, rc.bottom - rc.top);
            } else {
                let (tab, page) = UI.with(|u| { let s = u.borrow(); (s.tab, s.main_page) });
                if tab == 1 {
                    let rp = rail_px(cw);
                    let l = Layout::new((cw - rp).max(100));
                    let code = picker::ThemeLayout::new(l.k).hit(x - rp as f32, y);
                    if code >= 0 { picker::theme_rbuttondown(hwnd, code); }
                } else if tab == 0 && page == 2 {
                    // right mouse button drag erases cells
                    let rp = rail_px(cw);
                    let l = Layout::new((cw - rp).max(100));
                    if l.pix_grid.contains(x - rp as f32, y) {
                        let (col, row) = pixel_grid_cell(&l, x - rp as f32, y);
                        UI.with(|u| { let mut s = u.borrow_mut(); s.pix_drag = 2; s.pix_last = (col, row); });
                        SetCapture(hwnd);
                        pixel_paint(col, row, 0);
                    }
                }
            }
            0
        }
        0x0205 => { // WM_RBUTTONUP: finish erasing pixels
            let had = UI.with(|u| {
                let mut s = u.borrow_mut();
                let p = s.pix_drag != 0; s.pix_drag = 0; s.pix_last = (-1, -1); p
            });
            if had {
                ReleaseCapture();
                APP.with(|c| { if let Ok(a) = c.try_borrow() { save_config(&a); } });
            }
            0
        }
        0x0102 => { // WM_CHAR: typing into the preset name field
            if picker::picker_char(hwnd, wp as u32) { return 0; }
            if picker::theme_char(hwnd, wp as u32) { return 0; }
            let focus = UI.with(|u| { let s = u.borrow(); s.tab == 2 && s.preset_focus });
            if focus {
                let c = wp as u32;
                if c == 8 {
                    UI.with(|u| { u.borrow_mut().preset_name.pop(); });
                    invalidate(hwnd);
                } else if c == 13 {
                    preset_do_save();
                } else if c >= 32 && c != 127 {
                    if let Some(ch) = std::char::from_u32(c) {
                        UI.with(|u| {
                            let mut s = u.borrow_mut();
                            if s.preset_name.chars().count() < 24 { s.preset_name.push(ch); }
                        });
                        invalidate(hwnd);
                    }
                }
            }
            0
        }
        WM_KEYDOWN => {
            if picker::picker_keydown(hwnd, wp as u32) { return 0; }
            if picker::theme_keydown(hwnd, wp as u32) { return 0; }
            if wp == 0x1B {
                let (open, focus) = UI.with(|u| { let s = u.borrow(); (s.popup_open, s.preset_focus) });
                if open { close_popup(); }
                else if focus {
                    UI.with(|u| { let mut s = u.borrow_mut(); s.preset_focus = false; s.hover = Hit::None; });
                    invalidate(hwnd);
                }
                else { stop_frame_timer(hwnd); UI.with(|u| u.borrow_mut().anim_last = None); ShowWindow(hwnd, SW_HIDE); crate::refresh_screen_preview(); }
            }
            0
        }
        WM_KEYUP => 0,
        WM_CLOSE => { close_popup(); ShowWindow(hwnd, SW_HIDE); crate::refresh_screen_preview(); 0 }
        WM_DESTROY => { close_popup(); 0 }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

pub fn apply_chrome(hwnd: HWND) {
    unsafe {
        let one: i32 = 1;
        DwmSetWindowAttribute(hwnd, 20, &one as *const i32 as *const c_void, 4);
        let round: i32 = 2;
        DwmSetWindowAttribute(hwnd, 33, &round as *const i32 as *const c_void, 4);
    }
    apply_region(hwnd);
}

fn apply_region(hwnd: HWND) {
    unsafe {
        let mut rc: RECT = zeroed();
        if GetClientRect(hwnd, &mut rc) == 0 { return; }
        if rc.right - rc.left < 20 || rc.bottom - rc.top < 20 { return; }
        let k = (rc.right - rc.left) as f32 / WIN_W;
        let d = (22.0 * k).round().max(1.0) as i32 * 2;
        let rgn = CreateRoundRectRgn(0, 0, rc.right + 1, rc.bottom + 1, d, d);
        if !rgn.is_null() {
            SetWindowRgn(hwnd, rgn, 1);
        }
    }
}

pub fn show_settings_ui(app: &mut App) {
    if app.settings.is_null() { return; }
    refresh_processes(app);
    apply_region(app.settings);
    UI.with(|u| u.borrow_mut().anim_last = None);
    start_frame_timer(app.settings);
    unsafe {
        ShowWindow(app.settings, SW_SHOWNORMAL);
        SetForegroundWindow(app.settings);
    }
    invalidate(app.settings);
    crate::refresh_screen_preview();
}

