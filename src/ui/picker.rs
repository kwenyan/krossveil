// In-app colour picker: shared HSV / HEX / RGB state used both by the modal picker
// (crosshair colour) and by the inline theme palette on the "Оформление" tab.
use super::*;

pub(super) struct PickState {
    pub h: f32, pub s: f32, pub v: f32,
    pub hex: String, pub rgb: [String; 3],
    pub focus: u8,   // 0 none, 1 HEX, 2/3/4 R/G/B
    pub hover: i16,  // modal hover code
    pub drag: u8,    // 0 none, 1 SV square, 2 hue strip
}

impl PickState {
    pub fn new() -> PickState {
        PickState {
            h: 0.0, s: 1.0, v: 1.0, hex: String::new(),
            rgb: [String::new(), String::new(), String::new()],
            focus: 0, hover: -1, drag: 0,
        }
    }
    pub fn current(&self) -> u32 {
        let (r, g, b) = hsv_to_rgb(self.h, self.s, self.v);
        cu((r, g, b))
    }
    pub fn set_from(&mut self, col: u32) {
        let (r, g, b) = rgb(col & 0xFFFFFF);
        let (h, s, v) = rgb_to_hsv(r, g, b);
        self.h = if s < 0.005 || v < 0.005 { self.h } else { h };
        self.s = s;
        self.v = v;
    }
    // Refreshes the text buffers from the current HSV; `keep` protects the field being typed in.
    pub fn sync_buffers(&mut self, keep: u8) {
        let (r, g, b) = hsv_to_rgb(self.h, self.s, self.v);
        if keep != 1 { self.hex = format!("{:06X}", cu((r, g, b))); }
        if keep != 2 { self.rgb[0] = r.to_string(); }
        if keep != 3 { self.rgb[1] = g.to_string(); }
        if keep != 4 { self.rgb[2] = b.to_string(); }
    }
    pub fn reset(&mut self, col: u32) {
        self.set_from(col);
        self.sync_buffers(0);
    }
    // Clicking / tabbing into a field starts a fresh entry (like select-all): the old value is
    // restored from the current colour as soon as the field loses focus.
    pub fn clear_focused(&mut self, focus: u8) {
        match focus {
            1 => self.hex.clear(),
            2 => self.rgb[0].clear(),
            3 => self.rgb[1].clear(),
            4 => self.rgb[2].clear(),
            _ => {}
        }
    }
    pub fn type_char(&mut self, c: u32) {
        let f = self.focus;
        if f == 0 { return; }
        if c == 8 {
            match f {
                1 => { self.hex.pop(); }
                2 => { self.rgb[0].pop(); }
                3 => { self.rgb[1].pop(); }
                4 => { self.rgb[2].pop(); }
                _ => {}
            }
        } else if c == 13 {
            self.sync_buffers(0);
        } else if c >= 32 && c != 127 {
            if let Some(ch) = std::char::from_u32(c) {
                match f {
                    1 => {
                        if (ch.is_ascii_hexdigit() || ch == '#') && self.hex.trim_start_matches('#').len() < 6 {
                            self.hex.push(ch);
                        }
                    }
                    2..=4 => {
                        if ch.is_ascii_digit() {
                            let idx = (f - 2) as usize;
                            if self.rgb[idx].len() < 3 { self.rgb[idx].push(ch); }
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    // Parses the buffers of the focused field; on success updates HSV and returns the new colour.
    pub fn try_apply_text(&mut self, focus: u8) -> Option<u32> {
        match focus {
            1 => {
                let t = self.hex.trim().trim_start_matches('#').to_string();
                if t.len() == 6 && t.chars().all(|c| c.is_ascii_hexdigit()) {
                    if let Ok(v) = u32::from_str_radix(&t, 16) {
                        let col = v & 0xFFFFFF;
                        self.set_from(col);
                        self.sync_buffers(1);
                        return Some(col);
                    }
                }
                None
            }
            2..=4 => {
                let mut vals = [0u32; 3];
                for i in 0..3 {
                    let t = self.rgb[i].trim();
                    if t.is_empty() { return None; }
                    match t.parse::<u32>() {
                        Ok(v) if v <= 255 => vals[i] = v,
                        _ => return None,
                    }
                }
                let col = cu((vals[0] as u8, vals[1] as u8, vals[2] as u8));
                self.set_from(col);
                self.sync_buffers(focus);
                Some(col)
            }
            _ => None,
        }
    }
}

fn drag_in(st: &mut PickState, sv: RectF, hue: RectF, x: f32, y: f32, drag: u8) {
    if drag == 1 {
        st.s = ((x - sv.x0) / sv.w().max(1.0)).clamp(0.0, 1.0);
        st.v = 1.0 - ((y - sv.y0) / sv.h().max(1.0)).clamp(0.0, 1.0);
    } else if drag == 2 {
        st.h = ((y - hue.y0) / hue.h().max(1.0)).clamp(0.0, 1.0) * 359.0;
    }
}

// ---------- shared drawing helpers ----------

fn draw_hsv_area(c: &mut Canvas, svr: RectF, hr: RectF, h: f32, s: f32, v: f32, k: f32) {
    let x0i = (svr.x0.ceil() as i32).max(0);
    let y0i = (svr.y0.ceil() as i32).max(0);
    let x1i = (svr.x1.floor() as i32).min(c.w);
    let y1i = (svr.y1.floor() as i32).min(c.h);
    for py in y0i..y1i {
        let vy = 1.0 - ((py as f32 + 0.5 - svr.y0) / svr.h().max(1.0)).clamp(0.0, 1.0);
        for px in x0i..x1i {
            let sx = ((px as f32 + 0.5 - svr.x0) / svr.w().max(1.0)).clamp(0.0, 1.0);
            let (r, g, b) = hsv_to_rgb(h, sx, vy);
            c.blend(px, py, r as f32, g as f32, b as f32, 1.0);
        }
    }
    c.stroke_rr(svr, 0.0, 1.2 * k, (255, 255, 255), 0.20);

    let hy0 = (hr.y0.ceil() as i32).max(0);
    let hy1 = (hr.y1.floor() as i32).min(c.h);
    for py in hy0..hy1 {
        let th = ((py as f32 + 0.5 - hr.y0) / hr.h().max(1.0)).clamp(0.0, 1.0) * 359.0;
        let col = hsv_to_rgb(th, 1.0, 1.0);
        c.fill_rr(RectF::new(hr.x0, py as f32, hr.x1, py as f32 + 1.0), 0.0, col, 1.0);
    }
    c.stroke_rr(hr, 0.0, 1.0 * k, (255, 255, 255), 0.18);
    let hmy = hr.y0 + (h / 359.0).clamp(0.0, 1.0) * hr.h();
    c.line_cap(hr.x0 - 5.0 * k, hmy, hr.x1 + 5.0 * k, hmy, 3.6 * k, (0, 0, 0), 0.55);
    c.line_cap(hr.x0 - 5.0 * k, hmy, hr.x1 + 5.0 * k, hmy, 2.0 * k, (255, 255, 255), 1.0);

    let smx = svr.x0 + s.clamp(0.0, 1.0) * svr.w();
    let smy = svr.y0 + (1.0 - v.clamp(0.0, 1.0)) * svr.h();
    c.stroke_circle(smx, smy, 6.0 * k, 3.0 * k, (0, 0, 0), 0.55);
    c.stroke_circle(smx, smy, 5.2 * k, 1.9 * k, (255, 255, 255), 1.0);
}

fn draw_cells(c: &mut Canvas, cells: &[RectF; 16], cust: &[u32; 16], hover: i16, k: f32, highlight: u32, p: &Palette) {
    for i in 0..16 {
        let r = cells[i];
        let col = cust[i];
        if col == crate::EMPTY_CUST {
            c.fill_rr(r, 7.0 * k, p.field, 0.92);
            c.stroke_rr(r, 7.0 * k, 1.0 * k, (255, 255, 255), if hover == i as i16 { 0.50 } else { 0.13 });
            let (pcx, pcy) = (r.cx(), r.cy());
            c.line_cap(pcx - 5.0 * k, pcy, pcx + 5.0 * k, pcy, 1.5 * k, (255, 255, 255), 0.28);
            c.line_cap(pcx, pcy - 5.0 * k, pcx, pcy + 5.0 * k, 1.5 * k, (255, 255, 255), 0.28);
        } else {
            c.fill_rr(r, 7.0 * k, rgb(col), 1.0);
            if col == highlight {
                c.stroke_rr(r.inset(0.5 * k), 7.5 * k, 2.2 * k, (255, 255, 255), 1.0);
                c.stroke_rr(r.inset(3.0 * k), 5.0 * k, 1.0 * k, (0, 0, 0), 0.50);
            } else if hover == i as i16 {
                c.stroke_rr(r, 7.0 * k, 1.8 * k, (255, 255, 255), 0.92);
            } else {
                c.stroke_rr(r, 7.0 * k, 1.0 * k, (255, 255, 255), 0.16);
            }
        }
    }
}

fn save_color_cells(hwnd: HWND, col: u32) {
    let col = col & 0xFFFFFF;
    APP.with(|c| if let Ok(mut a) = c.try_borrow_mut() {
        let arr = &mut a.cfg.custom_colors;
        if !arr.iter().any(|x| *x == col) {
            if let Some(empty) = arr.iter().position(|x| *x == crate::EMPTY_CUST) {
                arr[empty] = col;
            } else {
                for i in (1..16).rev() { arr[i] = arr[i - 1]; }
                arr[0] = col;
            }
            save_config(&a);
        }
    });
    invalidate(hwnd);
}

fn clear_color_cell(hwnd: HWND, idx: usize) {
    APP.with(|c| if let Ok(mut a) = c.try_borrow_mut() {
        if a.cfg.custom_colors[idx] != crate::EMPTY_CUST {
            a.cfg.custom_colors[idx] = crate::EMPTY_CUST;
            save_config(&a);
        }
    });
    invalidate(hwnd);
}

// ---------- modal picker (crosshair colour) ----------

// Hit codes: 0..15 saved-colour cells, 20 HEX field, 21/22/23 R/G/B fields,
// 30 SV square, 31 hue strip, 32 save colour, 33 cancel, 34 OK, 35 close.
pub(super) struct PickerLayout {
    k: f32, panel: RectF, close: RectF, cells: [RectF; 16],
    sv: RectF, hue: RectF, old_chip: RectF, new_chip: RectF,
    hex: RectF, rgb: [RectF; 3], save: RectF, cancel: RectF, ok: RectF,
}

impl PickerLayout {
    pub(super) fn new(cw: i32, ch: i32) -> PickerLayout {
        let k = cw as f32 / WIN_W;
        let chl = ch as f32 / k;
        let x0 = (WIN_W - 536.0) * 0.5;
        let y0 = ((chl - 366.0) * 0.5).max(12.0);
        let zero = RectF::new(0.0, 0.0, 0.0, 0.0);
        let r = |x: f32, y: f32, w: f32, h: f32| RectF::new((x0 + x) * k, (y0 + y) * k, (x0 + x + w) * k, (y0 + y + h) * k);
        let mut cells = [zero; 16];
        for row in 0..4 {
            for col in 0..4 {
                cells[row * 4 + col] = r(230.0 + col as f32 * 72.0, 66.0 + row as f32 * 36.0, 66.0, 30.0);
            }
        }
        PickerLayout {
            k, panel: r(0.0, 0.0, 536.0, 366.0), close: r(496.0, 12.0, 28.0, 28.0),
            cells,
            sv: r(22.0, 62.0, 140.0, 140.0), hue: r(172.0, 62.0, 16.0, 140.0),
            old_chip: r(400.0, 228.0, 32.0, 30.0), new_chip: r(438.0, 228.0, 32.0, 30.0),
            hex: r(22.0, 228.0, 144.0, 30.0),
            rgb: [r(178.0, 228.0, 60.0, 30.0), r(248.0, 228.0, 60.0, 30.0), r(318.0, 228.0, 60.0, 30.0)],
            save: r(22.0, 308.0, 168.0, 36.0),
            cancel: r(316.0, 308.0, 92.0, 36.0), ok: r(416.0, 308.0, 98.0, 36.0),
        }
    }
    pub(super) fn hit(&self, x: f32, y: f32) -> i16 {
        if self.close.contains(x, y) { return 35; }
        if self.sv.contains(x, y) { return 30; }
        if self.hue.contains(x, y) { return 31; }
        if self.save.contains(x, y) { return 32; }
        if self.cancel.contains(x, y) { return 33; }
        if self.ok.contains(x, y) { return 34; }
        if self.hex.contains(x, y) { return 20; }
        for i in 0..3 { if self.rgb[i].contains(x, y) { return 21 + i as i16; } }
        for i in 0..16 { if self.cells[i].contains(x, y) { return i as i16; } }
        -1
    }
}

pub(super) fn picker_current() -> u32 {
    UI.with(|u| u.borrow().pick_modal.current())
}

pub(super) fn picker_open(hwnd: HWND) {
    let col = APP.with(|c| c.try_borrow().map(|a| a.cfg.color).unwrap_or(0));
    UI.with(|u| {
        let mut s = u.borrow_mut();
        s.picker_open = true;
        s.hover = Hit::None;
        let st = &mut s.pick_modal;
        st.drag = 0; st.hover = -1; st.focus = 0;
        st.reset(col);
    });
    invalidate(hwnd);
}

pub(super) fn picker_close(hwnd: HWND) {
    UI.with(|u| {
        let mut s = u.borrow_mut();
        s.picker_open = false;
        let st = &mut s.pick_modal;
        st.drag = 0; st.hover = -1; st.focus = 0;
    });
    unsafe { ReleaseCapture(); }
    invalidate(hwnd);
}

fn modal_drag_to(pl: &PickerLayout, x: f32, y: f32, drag: u8, hwnd: HWND) {
    UI.with(|u| {
        let mut s = u.borrow_mut();
        let st = &mut s.pick_modal;
        drag_in(st, pl.sv, pl.hue, x, y, drag);
        st.sync_buffers(0);
    });
    invalidate(hwnd);
}

pub(super) fn picker_mouse_move(hwnd: HWND, x: f32, y: f32, cw: i32, ch: i32) {
    let pl = PickerLayout::new(cw, ch);
    let drag = UI.with(|u| u.borrow().pick_modal.drag);
    if drag != 0 {
        modal_drag_to(&pl, x, y, drag, hwnd);
    } else {
        let nh = pl.hit(x, y);
        let changed = UI.with(|u| {
            let mut s = u.borrow_mut();
            if s.pick_modal.hover != nh { s.pick_modal.hover = nh; true } else { false }
        });
        if changed { invalidate(hwnd); }
    }
}

pub(super) fn picker_lbuttondown(hwnd: HWND, x: f32, y: f32, cw: i32, ch: i32) {
    let pl = PickerLayout::new(cw, ch);
    let hit = pl.hit(x, y);
    // focus change: clicking any field focuses it, anything else blurs
    let new_focus = match hit { 20 => 1, 21 => 2, 22 => 3, 23 => 4, _ => 0 };
    let old_focus = UI.with(|u| u.borrow().pick_modal.focus);
    if old_focus != new_focus {
        UI.with(|u| {
            let mut s = u.borrow_mut();
            let st = &mut s.pick_modal;
            if old_focus != 0 { st.sync_buffers(0); }
            st.focus = new_focus;
            if new_focus != 0 { st.clear_focused(new_focus); }
        });
        invalidate(hwnd);
    }
    match hit {
        35 | 33 => picker_close(hwnd),
        34 => { let col = picker_current(); set_color(col); picker_close(hwnd); }
        30 => {
            UI.with(|u| u.borrow_mut().pick_modal.drag = 1);
            unsafe { SetCapture(hwnd); }
            modal_drag_to(&pl, x, y, 1, hwnd);
        }
        31 => {
            UI.with(|u| u.borrow_mut().pick_modal.drag = 2);
            unsafe { SetCapture(hwnd); }
            modal_drag_to(&pl, x, y, 2, hwnd);
        }
        32 => { let col = picker_current(); save_color_cells(hwnd, col); }
        0..=15 => {
            let idx = hit as usize;
            let col = APP.with(|c| c.try_borrow().map(|a| a.cfg.custom_colors[idx]).unwrap_or(crate::EMPTY_CUST));
            if col != crate::EMPTY_CUST {
                UI.with(|u| { u.borrow_mut().pick_modal.reset(col); });
                invalidate(hwnd);
            }
        }
        _ => {}
    }
}

pub(super) fn picker_rbuttondown(hwnd: HWND, x: f32, y: f32, cw: i32, ch: i32) {
    let pl = PickerLayout::new(cw, ch);
    let hit = pl.hit(x, y);
    if (0..=15).contains(&hit) { clear_color_cell(hwnd, hit as usize); }
}

// Returns true when the character was consumed by the modal picker.
pub(super) fn picker_char(hwnd: HWND, c: u32) -> bool {
    let (open, focus) = UI.with(|u| { let s = u.borrow(); (s.picker_open, s.pick_modal.focus) });
    if !open || focus == 0 { return false; }
    if c == 13 {
        let col = UI.with(|u| { let mut s = u.borrow_mut(); s.pick_modal.sync_buffers(0); s.pick_modal.current() });
        set_color(col);
        picker_close(hwnd);
        return true;
    }
    UI.with(|u| {
        let mut s = u.borrow_mut();
        let st = &mut s.pick_modal;
        st.type_char(c);
        let f = st.focus;
        let _ = st.try_apply_text(f);
    });
    invalidate(hwnd);
    true
}

// Returns true when the key was handled by the modal picker.
pub(super) fn picker_keydown(hwnd: HWND, vk: u32) -> bool {
    let open = UI.with(|u| u.borrow().picker_open);
    if !open { return false; }
    match vk {
        0x1B => picker_close(hwnd), // Esc
        0x0D => { // Enter: apply and close
            let col = picker_current();
            set_color(col);
            picker_close(hwnd);
        }
        0x09 => { // Tab cycles HEX -> R -> G -> B
            UI.with(|u| {
                let mut s = u.borrow_mut();
                let st = &mut s.pick_modal;
                st.sync_buffers(0);
                let f = st.focus;
                let nf = if (1..=4).contains(&f) { f % 4 + 1 } else { 1 };
                st.focus = nf;
                st.clear_focused(nf);
            });
            invalidate(hwnd);
        }
        _ => {}
    }
    true
}

pub(super) fn picker_draw(c: &mut Canvas, cw: i32, ch: i32, cust: &[u32; 16], old_col: u32) {
    let open = UI.with(|u| u.borrow().picker_open);
    if !open { return; }
    let p = cur_pal();
    let pl = PickerLayout::new(cw, ch);
    let k = pl.k;
    let panel = pl.panel;
    let (h, s, v, hov, focus, hex_text, rgb_text) = UI.with(|u| {
        let b = u.borrow();
        let st = &b.pick_modal;
        (st.h, st.s, st.v, st.hover, st.focus, st.hex.clone(), st.rgb.clone())
    });
    // dim everything behind the modal
    c.fill_rr(RectF::new(0.0, 0.0, cw as f32, ch as f32), 0.0, (0, 0, 0), 0.46);
    // soft shadow + panel
    c.fill_rr(RectF::new(panel.x0 - 6.0 * k, panel.y0 - 2.0 * k, panel.x1 + 6.0 * k, panel.y1 + 10.0 * k), 24.0 * k, (0, 0, 0), 0.34);
    vgrad_rr(c, panel, 18.0 * k, p.card_top, p.panel, 0.985, 0.985);
    c.stroke_rr(panel, 18.0 * k, 1.2 * k, (255, 255, 255), 0.14);
    // heading
    accent_bar(c, panel.x0 + 22.0 * k, panel.y0 + 20.0 * k, 15.0 * k, k);
    draw_text(c, RectF::new(panel.x0 + 34.0 * k, panel.y0 + 13.0 * k, panel.x0 + 320.0 * k, panel.y0 + 37.0 * k),
              tr("ЦВЕТ ПРИЦЕЛА"), font(3), 0xFFFFFF, 1.0, DT_SINGLE);
    // close button
    let cl = pl.close;
    let cl_hov = hov == 35;
    c.fill_circle(cl.cx(), cl.cy(), 14.0 * k, if cl_hov { (168, 58, 62) } else { (255, 255, 255) }, if cl_hov { 0.95 } else { 0.07 });
    c.stroke_circle(cl.cx(), cl.cy(), 14.0 * k, 1.0 * k, (255, 255, 255), if cl_hov { 0.7 } else { 0.18 });
    let d = 4.0 * k;
    c.line_cap(cl.cx() - d, cl.cy() - d, cl.cx() + d, cl.cy() + d, 1.6 * k, (255, 255, 255), 1.0);
    c.line_cap(cl.cx() - d, cl.cy() + d, cl.cx() + d, cl.cy() - d, 1.6 * k, (255, 255, 255), 1.0);

    // section captions
    draw_text(c, RectF::new(panel.x0 + 22.0 * k, panel.y0 + 42.0 * k, panel.x0 + 170.0 * k, panel.y0 + 60.0 * k),
              tr("ЦВЕТ"), font(1), 0xFFFFFF, 0.62, DT_SINGLE);
    draw_text(c, RectF::new(panel.x0 + 230.0 * k, panel.y0 + 42.0 * k, panel.x0 + 370.0 * k, panel.y0 + 60.0 * k),
              tr("МОИ ЦВЕТА"), font(1), 0xFFFFFF, 0.62, DT_SINGLE);
    draw_text(c, RectF::new(panel.x0 + 370.0 * k, panel.y0 + 42.0 * k, panel.x0 + 514.0 * k, panel.y0 + 60.0 * k),
              tr("ПКМ — очистить"), font(1), 0xFFFFFF, 0.42, DT_SINGLE | DT_RIGHT);

    let (cr, cg, cb) = hsv_to_rgb(h, s, v);
    let cur = cu((cr, cg, cb));

    // saved-colour cells (4 x 4), right side
    draw_cells(c, &pl.cells, cust, hov, k, cur, &p);

    // saturation / value square + hue strip
    draw_hsv_area(c, pl.sv, pl.hue, h, s, v, k);

    // field captions
    for (txt, x, x1) in [("HEX", 22.0, 166.0), ("R", 178.0, 238.0), ("G", 248.0, 308.0), ("B", 318.0, 378.0),
                          (tr("БЫЛО"), 400.0, 432.0), (tr("СТАЛО"), 438.0, 470.0)] {
        draw_text(c, RectF::new(panel.x0 + x * k, panel.y0 + 208.0 * k, panel.x0 + x1 * k, panel.y0 + 226.0 * k),
                  txt, font(1), 0xFFFFFF, 0.55, DT_SINGLE);
    }

    // text fields
    let draw_field = |c: &mut Canvas, r: RectF, text: &str, focused: bool, hovd: bool, upper: bool| {
        c.fill_rr(r, 8.0 * k, p.panel, 1.0);
        c.stroke_rr(r, 8.0 * k, if focused { 1.6 * k } else { 1.0 * k },
                    if focused { p.accent_line } else { (255, 255, 255) },
                    if focused { 0.90 } else if hovd { 0.45 } else { 0.14 });
        let shown = if upper { format!("{}{}", text.to_uppercase(), if focused { "|" } else { "" }) }
                    else { format!("{}{}", text, if focused { "|" } else { "" }) };
        draw_text(c, RectF::new(r.x0 + 10.0 * k, r.y0, r.x1 - 6.0 * k, r.y1), &shown, font(2), 0xFFFFFF, 1.0,
                  DT_SINGLE | DT_ELLIPSIS);
    };
    draw_field(c, pl.hex, &hex_text, focus == 1, hov == 20, true);
    for i in 0..3 {
        draw_field(c, pl.rgb[i], &rgb_text[i], focus == 2 + i as u8, hov == 21 + i as i16, false);
    }

    // before / after chips
    c.fill_rr(pl.old_chip, 7.0 * k, rgb(old_col & 0xFFFFFF), 1.0);
    c.stroke_rr(pl.old_chip, 7.0 * k, 1.0 * k, (255, 255, 255), 0.20);
    c.fill_rr(pl.new_chip, 7.0 * k, rgb(cur), 1.0);
    c.stroke_rr(pl.new_chip, 7.0 * k, 1.2 * k, (255, 255, 255), 0.45);

    // buttons
    draw_button(c, pl.save, tr("СОХРАНИТЬ ЦВЕТ"), hov == 32, k);
    draw_button(c, pl.cancel, tr("ОТМЕНА"), hov == 33, k);
    let okr = pl.ok;
    if hov == 34 {
        vgrad_rr(c, okr, 11.0 * k, p.accent_line, p.accent1, 1.0, 1.0);
        c.stroke_rr(okr, 11.0 * k, 1.6 * k, (255, 255, 255), 0.92);
    } else {
        vgrad_rr(c, okr, 11.0 * k, p.accent1, p.accent2, 1.0, 1.0);
        c.stroke_rr(okr, 11.0 * k, 1.2 * k, (255, 255, 255), 0.38);
    }
    draw_text(c, okr, tr("ОК"), font(3), 0xFFFFFF, 1.0, DT_SINGLE | DT_CENTER);
}

// ---------- inline theme palette (appearance tab, card C) ----------

// Hit codes mirror the modal: 0..15 saved cells, 20 HEX, 21/22/23 R/G/B, 30 SV, 31 hue, 32 save.
pub(super) struct ThemeLayout {
    pub sv: RectF, pub hue: RectF, pub hex: RectF, pub rgb: [RectF; 3],
    pub cells: [RectF; 16], pub save: RectF,
}
impl ThemeLayout {
    pub(super) fn new(k: f32) -> ThemeLayout {
        let r = |x: f32, y: f32, x1: f32, y1: f32| RectF::new(x * k, y * k, x1 * k, y1 * k);
        let zero = RectF::new(0.0, 0.0, 0.0, 0.0);
        let mut cells = [zero; 16];
        for row in 0..2 {
            for col in 0..8 {
                let x = 170.0 + col as f32 * 43.5;
                let y = 776.0 + row as f32 * 34.0;
                cells[row * 8 + col] = r(x, y, x + 40.0, y + 30.0);
            }
        }
        ThemeLayout {
            sv: r(42.0, 714.0, 142.0, 814.0), hue: r(149.0, 714.0, 163.0, 814.0),
            hex: r(42.0, 824.0, 163.0, 858.0),
            rgb: [r(170.0, 714.0, 280.0, 750.0), r(289.0, 714.0, 399.0, 750.0), r(408.0, 714.0, 518.0, 750.0)],
            cells,
            save: r(170.0, 846.0, 518.0, 876.0),
        }
    }
    pub(super) fn hit(&self, x: f32, y: f32) -> i16 {
        if self.sv.contains(x, y) { return 30; }
        if self.hue.contains(x, y) { return 31; }
        if self.save.contains(x, y) { return 32; }
        if self.hex.contains(x, y) { return 20; }
        for i in 0..3 { if self.rgb[i].contains(x, y) { return 21 + i as i16; } }
        for i in 0..16 { if self.cells[i].contains(x, y) { return i as i16; } }
        -1
    }
}

pub(super) fn theme_blur(hwnd: HWND) {
    let changed = UI.with(|u| {
        let mut s = u.borrow_mut();
        let st = &mut s.pick_theme;
        if st.focus != 0 { st.sync_buffers(0); st.focus = 0; true } else { false }
    });
    if changed { invalidate(hwnd); }
}

fn theme_drag_to(hwnd: HWND, tl: &ThemeLayout, x: f32, y: f32, drag: u8) {
    let col = UI.with(|u| {
        let mut s = u.borrow_mut();
        let st = &mut s.pick_theme;
        drag_in(st, tl.sv, tl.hue, x, y, drag);
        st.sync_buffers(0);
        st.current()
    });
    preview_theme_color(col);
    invalidate(hwnd);
}

pub(super) fn theme_drag_move(hwnd: HWND, cx: f32, y: f32, k: f32) {
    let drag = UI.with(|u| u.borrow().pick_theme.drag);
    if drag == 0 { return; }
    let tl = ThemeLayout::new(k);
    theme_drag_to(hwnd, &tl, cx, y, drag);
}

pub(super) fn theme_drag_end(hwnd: HWND) -> bool {
    let had = UI.with(|u| {
        let mut s = u.borrow_mut();
        let d = s.pick_theme.drag != 0;
        s.pick_theme.drag = 0;
        d
    });
    if had {
        APP.with(|c| if let Ok(a) = c.try_borrow() { save_config(&a); });
        invalidate(hwnd);
    }
    had
}

pub(super) fn theme_pick_hit(hwnd: HWND, code: i16, x: f32, y: f32, k: f32) {
    let tl = ThemeLayout::new(k);
    let new_focus = match code { 20 => 1, 21 => 2, 22 => 3, 23 => 4, _ => 0 };
    let changed = UI.with(|u| {
        let mut s = u.borrow_mut();
        let st = &mut s.pick_theme;
        let old = st.focus;
        if old == new_focus { return false; }
        if old != 0 { st.sync_buffers(0); }
        st.focus = new_focus;
        if new_focus != 0 { st.clear_focused(new_focus); }
        true
    });
    if changed { invalidate(hwnd); }
    match code {
        30 => {
            UI.with(|u| u.borrow_mut().pick_theme.drag = 1);
            unsafe { SetCapture(hwnd); }
            theme_drag_to(hwnd, &tl, x, y, 1);
        }
        31 => {
            UI.with(|u| u.borrow_mut().pick_theme.drag = 2);
            unsafe { SetCapture(hwnd); }
            theme_drag_to(hwnd, &tl, x, y, 2);
        }
        32 => {
            let col = UI.with(|u| u.borrow().pick_theme.current());
            save_color_cells(hwnd, col);
        }
        0..=15 => {
            let idx = code as usize;
            let col = APP.with(|c| c.try_borrow().map(|a| a.cfg.custom_colors[idx]).unwrap_or(crate::EMPTY_CUST));
            if col != crate::EMPTY_CUST {
                UI.with(|u| u.borrow_mut().pick_theme.reset(col));
                set_theme_color(col);
                invalidate(hwnd);
            }
        }
        _ => {}
    }
}

pub(super) fn theme_rbuttondown(hwnd: HWND, code: i16) {
    if (0..=15).contains(&code) { clear_color_cell(hwnd, code as usize); }
}

// Returns true when the character was consumed by the theme palette text field.
pub(super) fn theme_char(hwnd: HWND, c: u32) -> bool {
    let (open, focus) = UI.with(|u| { let s = u.borrow(); (s.picker_open, s.pick_theme.focus) });
    if open || focus == 0 { return false; }
    if c == 13 {
        UI.with(|u| { let mut s = u.borrow_mut(); let st = &mut s.pick_theme; st.sync_buffers(0); st.focus = 0; });
        invalidate(hwnd);
        return true;
    }
    let applied = UI.with(|u| {
        let mut s = u.borrow_mut();
        let st = &mut s.pick_theme;
        st.type_char(c);
        let f = st.focus;
        st.try_apply_text(f)
    });
    if let Some(col) = applied { set_theme_color(col); }
    invalidate(hwnd);
    true
}

// Returns true when the key was handled by the inline theme palette.
pub(super) fn theme_keydown(hwnd: HWND, vk: u32) -> bool {
    let (open, focus) = UI.with(|u| { let s = u.borrow(); (s.picker_open, s.pick_theme.focus) });
    if open || focus == 0 { return false; }
    match vk {
        0x1B | 0x0D => {
            UI.with(|u| { let mut s = u.borrow_mut(); let st = &mut s.pick_theme; st.focus = 0; st.sync_buffers(0); });
            invalidate(hwnd);
        }
        0x09 => {
            UI.with(|u| {
                let mut s = u.borrow_mut();
                let st = &mut s.pick_theme;
                st.sync_buffers(0);
                let f = st.focus;
                let nf = if (1..=4).contains(&f) { f % 4 + 1 } else { 1 };
                st.focus = nf;
                st.clear_focused(nf);
            });
            invalidate(hwnd);
        }
        _ => {}
    }
    true
}

fn draw_inline_field(c: &mut Canvas, r: RectF, prefix: &str, text: &str, focused: bool, hovd: bool,
                     k: f32, p: &Palette, upper: bool) {
    c.fill_rr(r, 8.0 * k, p.panel, 1.0);
    c.stroke_rr(r, 8.0 * k, if focused { 1.5 * k } else { 1.0 * k },
                if focused { p.accent_line } else { (255, 255, 255) },
                if focused { 0.90 } else if hovd { 0.42 } else { 0.14 });
    draw_text(c, RectF::new(r.x0 + 9.0 * k, r.y0, r.x0 + 38.0 * k, r.y1), prefix, font(1), 0xFFFFFF, 0.55, DT_SINGLE);
    let shown = if upper { format!("{}{}", text.to_uppercase(), if focused { "|" } else { "" }) }
                else { format!("{}{}", text, if focused { "|" } else { "" }) };
    let vx = r.x0 + if prefix.len() > 1 { 38.0 * k } else { 24.0 * k };
    draw_text(c, RectF::new(vx, r.y0, r.x1 - 5.0 * k, r.y1), &shown, font(2), 0xFFFFFF, 1.0,
              DT_SINGLE | DT_ELLIPSIS);
}

pub(super) fn draw_theme_picker(c: &mut Canvas, k: f32, cfg: &Config, hov: Hit) {
    let base = cfg.theme_color & 0xFFFFFF;
    let (h, s, v, focus, hex, rgb) = UI.with(|u| {
        let mut sut = u.borrow_mut();
        {
            let st = &mut sut.pick_theme;
            if st.drag == 0 && st.current() != base {
                st.reset(base);
                st.focus = 0;
            }
        }
        let st = &sut.pick_theme;
        (st.h, st.s, st.v, st.focus, st.hex.clone(), st.rgb.clone())
    });
    let p = cur_pal();
    let tl = ThemeLayout::new(k);
    let hover = match hov { Hit::ThemePick(code) => code, _ => -1 };

    draw_hsv_area(c, tl.sv, tl.hue, h, s, v, k);

    draw_inline_field(c, tl.hex, "HEX", &hex, focus == 1, hover == 20, k, &p, true);
    let pref = ["R", "G", "B"];
    for i in 0..3 {
        draw_inline_field(c, tl.rgb[i], pref[i], &rgb[i], focus == 2 + i as u8, hover == 21 + i as i16, k, &p, false);
    }

    draw_text(c, RectF::new(170.0 * k, 754.0 * k, 320.0 * k, 772.0 * k), tr("МОИ ЦВЕТА"), font(1), 0xFFFFFF, 0.62, DT_SINGLE);
    draw_text(c, RectF::new(330.0 * k, 754.0 * k, 518.0 * k, 772.0 * k), tr("ПКМ — очистить"), font(1), 0xFFFFFF, 0.42, DT_SINGLE | DT_RIGHT);

    draw_cells(c, &tl.cells, &cfg.custom_colors, hover, k, base, &p);
    draw_button(c, tl.save, tr("СОХРАНИТЬ ЦВЕТ"), hover == 32, k);
}
