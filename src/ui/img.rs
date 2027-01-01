#![allow(non_snake_case, dead_code)]
// GDI+ image decoding, ICO assembly and desktop-shortcut icon binding.
use std::ffi::{c_void, OsStr};
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::ptr;
use std::sync::Once;
use crate::{GUID, HICON};

#[repr(C)]
struct GdiplusStartupInput {
    gdiplus_version: u32,
    debug_event_callback: *const c_void,
    suppress_background_thread: i32,
    suppress_external_codecs: i32,
}

#[repr(C)]
struct BitmapData {
    width: u32,
    height: u32,
    stride: i32,
    format: i32,
    scan0: *mut u8,
    reserved: usize,
}

#[link(name = "gdiplus")]
extern "system" {
    fn GdiplusStartup(token: *mut usize, input: *const GdiplusStartupInput, output: *mut c_void) -> i32;
    fn GdipCreateBitmapFromFile(filename: *const u16, bitmap: *mut *mut c_void) -> i32;
    fn GdipDisposeImage(image: *mut c_void) -> i32;
    fn GdipGetImageWidth(image: *mut c_void, w: *mut u32) -> i32;
    fn GdipGetImageHeight(image: *mut c_void, h: *mut u32) -> i32;
    fn GdipCreateBitmapFromScan0(w: i32, h: i32, stride: i32, format: i32, scan0: *mut u8, bitmap: *mut *mut c_void) -> i32;
    fn GdipGetImageGraphicsContext(image: *mut c_void, graphics: *mut *mut c_void) -> i32;
    fn GdipGraphicsClear(graphics: *mut c_void, color: u32) -> i32;
    fn GdipSetInterpolationMode(graphics: *mut c_void, mode: i32) -> i32;
    fn GdipSetPixelOffsetMode(graphics: *mut c_void, mode: i32) -> i32;
    fn GdipSetCompositingMode(graphics: *mut c_void, mode: i32) -> i32;
    fn GdipDrawImageRectI(graphics: *mut c_void, image: *mut c_void, x: i32, y: i32, w: i32, h: i32) -> i32;
    fn GdipDeleteGraphics(graphics: *mut c_void) -> i32;
    fn GdipCreateHICONFromBitmap(bitmap: *mut c_void, hicon: *mut *mut c_void) -> i32;
}
#[link(name = "shell32")]
extern "system" {
    fn SHGetFolderPathW(hwnd: *mut c_void, csidl: i32, token: *mut c_void, flags: u32, path: *mut u16) -> i32;
}
#[link(name = "ole32")]
extern "system" {
    fn CoInitializeEx(reserved: *mut c_void, coinit: u32) -> i32;
    fn CoCreateInstance(rclsid: *const GUID, outer: *mut c_void, ctx: u32, riid: *const GUID, ppv: *mut *mut c_void) -> i32;
}

const CLSID_SHELLLINK: GUID = GUID { data1: 0x00021401, data2: 0, data3: 0, data4: [0xC0, 0, 0, 0, 0, 0, 0, 0x46] };
const IID_ISHELLLINKW: GUID = GUID { data1: 0x000214F9, data2: 0, data3: 0, data4: [0xC0, 0, 0, 0, 0, 0, 0, 0x46] };
const IID_IPERSISTFILE: GUID = GUID { data1: 0x0000010B, data2: 0, data3: 0, data4: [0xC0, 0, 0, 0, 0, 0, 0, 0x46] };
const PIXEL_32BPP_ARGB: i32 = 0x0026200A;
// Premultiplied destination: GDI+ blending into a straight-ARGB buffer corrupts translucent pixels.
const PIXEL_32BPP_PARGB: i32 = 0x000E200B;

static GP_ONCE: Once = Once::new();

fn ensure_gdiplus() {
    GP_ONCE.call_once(|| unsafe {
        let input = GdiplusStartupInput {
            gdiplus_version: 1,
            debug_event_callback: ptr::null(),
            suppress_background_thread: 0,
            suppress_external_codecs: 0,
        };
        let mut token: usize = 0;
        GdiplusStartup(&mut token, &input, ptr::null_mut());
    });
}

fn wide_os(s: &OsStr) -> Vec<u16> {
    s.encode_wide().chain(std::iter::once(0)).collect()
}

// Decodes any GDI+-readable file into straight 0xAARRGGBB pixels, scaled to fit within max_w x max_h.
pub fn load_image_rgba(path: &Path, max_w: i32, max_h: i32) -> Option<(i32, i32, Vec<u32>)> {
    if !path.exists() { return None; }
    ensure_gdiplus();
    let wp = wide_os(path.as_os_str());
    unsafe {
        let mut src: *mut c_void = ptr::null_mut();
        if GdipCreateBitmapFromFile(wp.as_ptr(), &mut src) != 0 || src.is_null() { return None; }
        let (mut ow, mut oh): (u32, u32) = (0, 0);
        GdipGetImageWidth(src, &mut ow);
        GdipGetImageHeight(src, &mut oh);
        if ow == 0 || oh == 0 {
            GdipDisposeImage(src);
            return None;
        }
        let (ow, oh) = (ow as i32, oh as i32);
        let scale = (max_w as f32 / ow as f32).min(max_h as f32 / oh as f32).min(1.0);
        let tw = ((ow as f32 * scale).round() as i32).max(1);
        let th = ((oh as f32 * scale).round() as i32).max(1);
        let mut buf = vec![0u32; (tw * th) as usize];
        let mut bmp: *mut c_void = ptr::null_mut();
        if GdipCreateBitmapFromScan0(tw, th, tw * 4, PIXEL_32BPP_PARGB, buf.as_mut_ptr() as *mut u8, &mut bmp) != 0 || bmp.is_null() {
            GdipDisposeImage(src);
            return None;
        }
        let mut g: *mut c_void = ptr::null_mut();
        if GdipGetImageGraphicsContext(bmp, &mut g) == 0 && !g.is_null() {
            GdipGraphicsClear(g, 0x00000000);
            GdipSetInterpolationMode(g, 7); // HighQualityBicubic
            GdipSetPixelOffsetMode(g, 2);   // HighQuality
            GdipSetCompositingMode(g, 0);   // SourceOver
            GdipDrawImageRectI(g, src, 0, 0, tw, th);
            GdipDeleteGraphics(g);
        }
        GdipDisposeImage(bmp);
        GdipDisposeImage(src);
        // GDI+ stores premultiplied values in this format on some drivers; recover straight RGB.
        for p in buf.iter_mut() {
            let a = (*p >> 24) & 255;
            if a == 0 || a == 255 { continue; }
            let r = (((*p >> 16) & 255) * 255 / a).min(255);
            let gg = (((*p >> 8) & 255) * 255 / a).min(255);
            let b = ((*p & 255) * 255 / a).min(255);
            *p = (a << 24) | (r << 16) | (gg << 8) | b;
        }
        Some((tw, th, buf))
    }
}

fn crop_square(px: &[u32], w: i32, h: i32) -> (i32, Vec<u32>) {
    let side = w.min(h);
    let ox = (w - side) / 2;
    let oy = (h - side) / 2;
    let mut out = vec![0u32; (side * side) as usize];
    for y in 0..side {
        let sy = oy + y;
        for x in 0..side {
            out[(y * side + x) as usize] = px[(sy * w + ox + x) as usize];
        }
    }
    (side, out)
}

// Bilinear resize of square/rect images (0xAARRGGBB), interpolated premultiplied so
// transparent neighbours don't darken edges and the colour channels never swap.
pub fn scale_rgba(px: &[u32], sw: i32, sh: i32, dw: i32, dh: i32) -> Vec<u32> {
    let mut out = vec![0u32; (dw * dh) as usize];
    if sw <= 0 || sh <= 0 || dw <= 0 || dh <= 0 { return out; }
    for y in 0..dh {
        let fy = (y as f32 + 0.5) * sh as f32 / dh as f32 - 0.5;
        let y0 = fy.floor() as i32;
        let ty = (fy - y0 as f32).clamp(0.0, 1.0);
        let y0c = y0.clamp(0, sh - 1);
        let y1c = (y0 + 1).clamp(0, sh - 1);
        for x in 0..dw {
            let fx = (x as f32 + 0.5) * sw as f32 / dw as f32 - 0.5;
            let x0 = fx.floor() as i32;
            let tx = (fx - x0 as f32).clamp(0.0, 1.0);
            let x0c = x0.clamp(0, sw - 1);
            let x1c = (x0 + 1).clamp(0, sw - 1);
            let p00 = px[(y0c * sw + x0c) as usize];
            let p10 = px[(y0c * sw + x1c) as usize];
            let p01 = px[(y1c * sw + x0c) as usize];
            let p11 = px[(y1c * sw + x1c) as usize];
            let w00 = (1.0 - tx) * (1.0 - ty);
            let w10 = tx * (1.0 - ty);
            let w01 = (1.0 - tx) * ty;
            let w11 = tx * ty;
            let mut sa = 0.0f32; let mut sr = 0.0f32; let mut sg = 0.0f32; let mut sb = 0.0f32;
            for (p, wt) in [(p00, w00), (p10, w10), (p01, w01), (p11, w11)] {
                let a = ((p >> 24) & 255) as f32 / 255.0;
                let aw = a * wt;
                sa += aw;
                sr += ((p >> 16) & 255) as f32 * aw;
                sg += ((p >> 8) & 255) as f32 * aw;
                sb += (p & 255) as f32 * aw;
            }
            if sa <= 0.0001 { continue; }
            let a8 = (sa * 255.0).round().clamp(0.0, 255.0) as u32;
            let r8 = (sr / sa).round().clamp(0.0, 255.0) as u32;
            let g8 = (sg / sa).round().clamp(0.0, 255.0) as u32;
            let b8 = (sb / sa).round().clamp(0.0, 255.0) as u32;
            out[(y * dw + x) as usize] = (a8 << 24) | (r8 << 16) | (g8 << 8) | b8;
        }
    }
    out
}

pub fn load_square(path: &Path, max_side: i32) -> Option<(i32, Vec<u32>)> {
    let (w, h, px) = load_image_rgba(path, max_side, max_side)?;
    Some(crop_square(&px, w, h))
}

fn argb_from_px(p: u32) -> u32 {
    // GDI+ expects 0xAARRGGBB in memory as BGRA bytes, which matches our u32 on little-endian.
    p
}

pub fn hicon_from_square(side: i32, px: &[u32], w: i32, h: i32) -> Option<HICON> {
    ensure_gdiplus();
    let scaled = scale_rgba(px, side, side, w, h);
    let mut buf = scaled;
    unsafe {
        let mut bmp: *mut c_void = ptr::null_mut();
        let st = GdipCreateBitmapFromScan0(w, h, w * 4, PIXEL_32BPP_ARGB, buf.as_mut_ptr() as *mut u8, &mut bmp);
        if st != 0 || bmp.is_null() { return None; }
        let mut icon: *mut c_void = ptr::null_mut();
        let st2 = GdipCreateHICONFromBitmap(bmp, &mut icon);
        GdipDisposeImage(bmp);
        if st2 != 0 || icon.is_null() { None } else { Some(icon as HICON) }
    }
}

pub fn hicon_from_file(path: &Path, w: i32, h: i32) -> Option<HICON> {
    let (side, px) = load_square(path, 512)?;
    hicon_from_square(side, &px, w, h)
}

#[link(name = "kernel32")]
extern "system" {
    fn BeginUpdateResourceW(file: *const u16, delete_existing: i32) -> *mut c_void;
    fn UpdateResourceW(h: *mut c_void, lp_type: *const u16, lp_name: *const u16, lang: u16, data: *const c_void, size: u32) -> i32;
    fn EndUpdateResourceW(h: *mut c_void, discard: i32) -> i32;
}

const RT_ICON: usize = 3;
const RT_GROUP_ICON: usize = 14;

// Builds 32bpp DIB frames (BITMAPINFOHEADER + straight BGRA + AND mask) for the requested sizes.
fn build_frames(src: &Path, sizes: &[i32]) -> Option<Vec<(i32, Vec<u8>)>> {
    let (w, h, px) = load_image_rgba(src, 512, 512)?;
    let (side, sq) = crop_square(&px, w, h);
    let mut frames: Vec<(i32, Vec<u8>)> = Vec::new();
    for &s in sizes {
        let s = s.clamp(1, 256);
        let img = scale_rgba(&sq, side, side, s, s);
        let mut f: Vec<u8> = Vec::new();
        let push32 = |f: &mut Vec<u8>, v: u32| f.extend_from_slice(&v.to_le_bytes());
        let mask_row = (((s + 31) / 32) * 4) as usize;
        let mask_size = mask_row * s as usize;
        // BITMAPINFOHEADER
        push32(&mut f, 40);
        push32(&mut f, s as u32);
        push32(&mut f, (s * 2) as u32);
        f.extend_from_slice(&1u16.to_le_bytes());
        f.extend_from_slice(&32u16.to_le_bytes());
        push32(&mut f, 0); // BI_RGB
        push32(&mut f, (s * s * 4) as u32 + mask_size as u32);
        push32(&mut f, 0); push32(&mut f, 0); push32(&mut f, 0); push32(&mut f, 0);
        // XOR bitmap, bottom-up BGRA
        for y in (0..s).rev() {
            for x in 0..s {
                let p = img[(y * s + x) as usize];
                let a = (p >> 24) & 255;
                // store straight alpha; fully transparent pixels zeroed
                if a == 0 { f.extend_from_slice(&[0, 0, 0, 0]); }
                else { f.extend_from_slice(&p.to_le_bytes()); }
            }
        }
        // AND mask, bottom-up, 1 = transparent
        for y in (0..s).rev() {
            let mut row = vec![0u8; mask_row];
            for x in 0..s {
                let p = img[(y * s + x) as usize];
                if ((p >> 24) & 255) == 0 {
                    row[(x / 8) as usize] |= 0x80 >> (x % 8);
                }
            }
            f.extend_from_slice(&row);
        }
        frames.push((s, f));
    }
    Some(frames)
}

// Writes a multi-resolution .ico with 32bpp DIB frames.
pub fn write_ico_from_file(src: &Path, out: &Path, sizes: &[i32]) -> bool {
    let frames = match build_frames(src, sizes) { Some(v) => v, None => return false };
    let mut ico: Vec<u8> = Vec::new();
    ico.extend_from_slice(&0u16.to_le_bytes());
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&(frames.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * frames.len();
    for (s, data) in &frames {
        ico.push(if *s >= 256 { 0 } else { *s as u8 });
        ico.push(if *s >= 255 { 0 } else { *s as u8 });
        ico.push(0); ico.push(0);
        ico.extend_from_slice(&1u16.to_le_bytes());
        ico.extend_from_slice(&32u16.to_le_bytes());
        ico.extend_from_slice(&(data.len() as u32).to_le_bytes());
        ico.extend_from_slice(&(offset as u32).to_le_bytes());
        offset += data.len();
    }
    for (_, data) in &frames { ico.extend_from_slice(data); }
    if let Some(dir) = out.parent() { let _ = std::fs::create_dir_all(dir); }
    std::fs::write(out, ico).is_ok()
}

// Replaces the embedded icon resource (group 1) in an exe copy; None copies the exe untouched.
pub fn patch_exe_icon(base: &Path, icon: Option<&Path>, out: &Path) -> bool {
    if let Some(dir) = out.parent() { let _ = std::fs::create_dir_all(dir); }
    if std::fs::copy(base, out).is_err() { return false; }
    let Some(icon) = icon else { return true };
    let Some(frames) = build_frames(icon, &[16, 24, 32, 48, 64, 128, 256]) else { return false };
    unsafe {
        let wout = wide_os(out.as_os_str());
        // Must be 7 frames: they overwrite the build's existing RT_ICON ids 1..7 and group 1,
        // which rc.exe emitted from assets/icon.ico in the same order.
        if frames.len() != 7 { return false; }
        let h = BeginUpdateResourceW(wout.as_ptr(), 0);
        if h.is_null() { return false; }
        let mut ok = true;
        let mut grp: Vec<u8> = Vec::new();
        grp.extend_from_slice(&0u16.to_le_bytes());
        grp.extend_from_slice(&1u16.to_le_bytes());
        grp.extend_from_slice(&(frames.len() as u16).to_le_bytes());
        for (i, (s, data)) in frames.iter().enumerate() {
            let id = (i + 1) as usize;
            if UpdateResourceW(h, RT_ICON as *const u16, id as *const u16, 0x0409,
                data.as_ptr() as *const c_void, data.len() as u32) == 0 { ok = false; }
            let b = if *s >= 256 { 0u8 } else { *s as u8 };
            grp.push(b); grp.push(b); grp.push(0); grp.push(0);
            grp.extend_from_slice(&1u16.to_le_bytes());
            grp.extend_from_slice(&32u16.to_le_bytes());
            grp.extend_from_slice(&(data.len() as u32).to_le_bytes());
            grp.extend_from_slice(&(id as u16).to_le_bytes());
        }
        if UpdateResourceW(h, RT_GROUP_ICON as *const u16, 1usize as *const u16, 0x0409,
            grp.as_ptr() as *const c_void, grp.len() as u32) == 0 { ok = false; }
        if EndUpdateResourceW(h, if ok { 0 } else { 1 }) == 0 { ok = false; }
        ok
    }
}

fn fnv1a(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.as_bytes() { h ^= *b as u64; h = h.wrapping_mul(0x100000001b3); }
    h
}

fn file_stamp(p: &Path) -> String {
    match std::fs::metadata(p) {
        Ok(m) => {
            let mt = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_millis()).unwrap_or(0);
            format!("{}|{}|{}", p.display(), mt, m.len())
        }
        Err(_) => format!("{}|missing", p.display()),
    }
}

pub fn local_bin_dir() -> PathBuf {
    let base = std::env::var("LOCALAPPDATA").ok().filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var("APPDATA").ok().filter(|s| !s.is_empty()).map(PathBuf::from))
        .unwrap_or_else(|| std::env::temp_dir());
    base.join("Krossveil").join("bin")
}

// Shortcut target: the running exe itself (inside the bin dir it already carries the chosen icon).
pub fn launcher_exe() -> PathBuf {
    match std::env::current_exe() {
        Ok(cur) => cur,
        Err(_) => local_bin_dir().join("base.exe"),
    }
}

pub fn shortcut_exists() -> bool {
    desktop_shortcut_path().exists()
}

// Copies the freshly built exe into the bin dir (updating the pristine base) and spawns a copy
// whose embedded icon matches the chosen picture — or the pristine base when no picture is chosen.
// Each distinct icon gets its own file name so the shell's per-path icon cache picks it up.
// Returns the spawned exe path.
pub fn spawn_self_copy(current_exe: &Path, icon_image: &str) -> Option<PathBuf> {
    let bin = local_bin_dir();
    if std::fs::create_dir_all(&bin).is_err() { return None; }
    let base = bin.join("base.exe");
    let outside = current_exe.parent() != Some(bin.as_path());
    if outside {
        // Keep the old base until the copy succeeds; ignore failure if an instance locks it.
        let tmp = bin.join("base.new.exe");
        if std::fs::copy(current_exe, &tmp).is_err() { return None; }
        if std::fs::rename(&tmp, &base).is_err() {
            let _ = std::fs::copy(&tmp, &base);
            let _ = std::fs::remove_file(&tmp);
        }
    }
    if !base.exists() { return None; }
    let base_stamp = file_stamp(&base);
    let icon_path = Path::new(icon_image);
    let target = if !icon_image.is_empty() && icon_path.exists() {
        let h = fnv1a(&format!("{}|{}", base_stamp, file_stamp(icon_path)));
        let out = bin.join(format!("krossveil-{:016x}.exe", h));
        if !out.exists() && !patch_exe_icon(&base, Some(icon_path), &out) {
            let _ = std::fs::remove_file(&out);
            let ch = fnv1a(&base_stamp);
            bin.join(format!("clean-{:x}.exe", ch))
        } else { out }
    } else {
        let ch = fnv1a(&base_stamp);
        bin.join(format!("clean-{:x}.exe", ch))
    };
    if !target.exists() {
        if std::fs::copy(&base, &target).is_err() { return None; }
    }
    // Retire old generated copies (running ones refuse deletion; that is fine).
    if let Ok(rd) = std::fs::read_dir(&bin) {
        for e in rd.flatten() {
            let p = e.path();
            if p == target || p == base || p == current_exe { continue; }
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with("clean-") || name.starts_with("krossveil-") || name.starts_with("base.new") {
                let _ = std::fs::remove_file(&p);
            }
        }
    }
    match std::process::Command::new(&target).spawn() {
        Ok(_) => Some(target),
        Err(_) => None,
    }
}

pub fn desktop_shortcut_path() -> PathBuf {
    let mut buf = [0u16; 260];
    let hr = unsafe { SHGetFolderPathW(ptr::null_mut(), 0x0010, ptr::null_mut(), 0, buf.as_mut_ptr()) };
    if hr != 0 { return PathBuf::from("Krossveil.lnk"); }
    let n = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
    PathBuf::from(String::from_utf16_lossy(&buf[..n])).join("Krossveil.lnk")
}

unsafe fn com_vt(p: *mut c_void) -> *mut *mut c_void {
    *(p as *mut *mut *mut c_void)
}

// Creates/updates the desktop shortcut "Crosshair.lnk": target = exe, icon = icon (or exe when None).
pub fn update_shortcut(exe: &Path, icon: Option<&Path>) -> bool {
    unsafe {
        let _ = CoInitializeEx(ptr::null_mut(), 0x2);
        let mut link: *mut c_void = ptr::null_mut();
        let hr = CoCreateInstance(&CLSID_SHELLLINK, ptr::null_mut(), 1, &IID_ISHELLLINKW, &mut link);
        if hr != 0 || link.is_null() { return false; }
        let vt = com_vt(link);
        let exe_w = wide_os(exe.as_os_str());
        let set_path: extern "system" fn(*mut c_void, *const u16) -> i32 = std::mem::transmute(*vt.add(20));
        let _ = set_path(link, exe_w.as_ptr());
        let dir = exe.parent().map(|p| p.as_os_str()).unwrap_or(OsStr::new(""));
        let dir_w = wide_os(dir);
        let set_dir: extern "system" fn(*mut c_void, *const u16) -> i32 = std::mem::transmute(*vt.add(9));
        let _ = set_dir(link, dir_w.as_ptr());
        let desc: Vec<u16> = "Krossveil \u{2014} crosshair overlay".encode_utf16().chain(std::iter::once(0)).collect();
        let set_desc: extern "system" fn(*mut c_void, *const u16) -> i32 = std::mem::transmute(*vt.add(7));
        let _ = set_desc(link, desc.as_ptr());
        let target_icon = icon.unwrap_or(exe);
        let ico_w = wide_os(target_icon.as_os_str());
        let set_icon: extern "system" fn(*mut c_void, *const u16, i32) -> i32 = std::mem::transmute(*vt.add(17));
        let _ = set_icon(link, ico_w.as_ptr(), 0);
        let mut pf: *mut c_void = ptr::null_mut();
        let qi: extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> i32 = std::mem::transmute(*vt.add(0));
        let hr2 = qi(link, &IID_IPERSISTFILE, &mut pf);
        let mut ok = false;
        if hr2 == 0 && !pf.is_null() {
            let vt2 = com_vt(pf);
            let lnk = desktop_shortcut_path();
            let lnk_w = wide_os(lnk.as_os_str());
            let save: extern "system" fn(*mut c_void, *const u16, i32) -> i32 = std::mem::transmute(*vt2.add(6));
            ok = save(pf, lnk_w.as_ptr(), 1) == 0;
            let rel: extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(*vt2.add(2));
            rel(pf);
        }
        let rel: extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(*vt.add(2));
        rel(link);
        ok
    }
}
