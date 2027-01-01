#![allow(dead_code)]
#[derive(Clone, Copy)]
pub struct RectF { pub x0: f32, pub y0: f32, pub x1: f32, pub y1: f32 }
impl RectF {
    pub fn new(x0: f32, y0: f32, x1: f32, y1: f32) -> RectF { RectF { x0, y0, x1, y1 } }
    pub fn inset(&self, d: f32) -> RectF { RectF::new(self.x0 + d, self.y0 + d, self.x1 - d, self.y1 - d) }
    pub fn contains(&self, x: f32, y: f32) -> bool { x >= self.x0 && x <= self.x1 && y >= self.y0 && y <= self.y1 }
    pub fn cx(&self) -> f32 { (self.x0 + self.x1) * 0.5 }
    pub fn cy(&self) -> f32 { (self.y0 + self.y1) * 0.5 }
    pub fn w(&self) -> f32 { self.x1 - self.x0 }
    pub fn h(&self) -> f32 { self.y1 - self.y0 }
    pub fn rect(&self) -> crate::RECT {
        crate::RECT { left: self.x0.round() as i32, top: self.y0.round() as i32,
                      right: self.x1.round() as i32, bottom: self.y1.round() as i32 }
    }
}
pub struct Canvas { pub w: i32, pub h: i32, pub px: Vec<u32> }
impl Canvas {
    pub fn new(w: i32, h: i32) -> Canvas { Canvas { w, h, px: vec![0xFF000000; (w * h) as usize] } }
    pub fn bg_gradient(&mut self, top: (f32, f32, f32), bottom: (f32, f32, f32)) {
        let denom = (self.h.max(2) - 1) as f32;
        for y in 0..self.h {
            let t = y as f32 / denom;
            let r = (top.0 + (bottom.0 - top.0) * t).round() as u32;
            let g = (top.1 + (bottom.1 - top.1) * t).round() as u32;
            let b = (top.2 + (bottom.2 - top.2) * t).round() as u32;
            let c = 0xFF000000 | (r << 16) | (g << 8) | b;
            for x in 0..self.w { self.px[(y * self.w + x) as usize] = c; }
        }
    }
    #[inline]
    pub fn blend(&mut self, x: i32, y: i32, cr: f32, cg: f32, cb: f32, a: f32) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h || a <= 0.0 { return; }
        let idx = (y * self.w + x) as usize;
        let d = self.px[idx];
        let dr = ((d >> 16) & 255) as f32; let dg = ((d >> 8) & 255) as f32; let db = (d & 255) as f32;
        let a = a.min(1.0);
        let r = (dr + (cr - dr) * a).round() as u32;
        let g = (dg + (cg - dg) * a).round() as u32;
        let b = (db + (cb - db) * a).round() as u32;
        self.px[idx] = 0xFF000000 | (r << 16) | (g << 8) | b;
    }
    fn bounds(&self, r: RectF) -> (i32, i32, i32, i32) {
        ((r.x0.floor() as i32 - 1).max(0), (r.y0.floor() as i32 - 1).max(0),
         (r.x1.ceil() as i32 + 1).min(self.w), (r.y1.ceil() as i32 + 1).min(self.h))
    }
    pub fn fill_rr(&mut self, r: RectF, rad: f32, col: (u8, u8, u8), alpha: f32) {
        let rad = rad.min(r.w() * 0.5).min(r.h() * 0.5).max(0.0);
        let (bx0, by0, bx1, by1) = self.bounds(r);
        let (cx, cy, hx, hy) = (r.cx(), r.cy(), r.w() * 0.5, r.h() * 0.5);
        for y in by0..by1 { for x in bx0..bx1 {
            let px = x as f32 + 0.5; let py = y as f32 + 0.5;
            let qx = (px - cx).abs() - (hx - rad); let qy = (py - cy).abs() - (hy - rad);
            let ox = qx.max(0.0); let oy = qy.max(0.0);
            let sd = (ox * ox + oy * oy).sqrt() + qx.max(qy).min(0.0) - rad;
            let cov = (0.5 - sd).clamp(0.0, 1.0);
            if cov > 0.0 { self.blend(x, y, col.0 as f32, col.1 as f32, col.2 as f32, cov * alpha); }
        }}
    }
    pub fn stroke_rr(&mut self, r: RectF, rad: f32, width: f32, col: (u8, u8, u8), alpha: f32) {
        let rad = rad.min(r.w() * 0.5).min(r.h() * 0.5).max(0.0);
        let (bx0, by0, bx1, by1) = self.bounds(RectF::new(r.x0 - width, r.y0 - width, r.x1 + width, r.y1 + width));
        let (cx, cy, hx, hy) = (r.cx(), r.cy(), r.w() * 0.5, r.h() * 0.5);
        let hw = width * 0.5;
        for y in by0..by1 { for x in bx0..bx1 {
            let px = x as f32 + 0.5; let py = y as f32 + 0.5;
            let qx = (px - cx).abs() - (hx - rad); let qy = (py - cy).abs() - (hy - rad);
            let ox = qx.max(0.0); let oy = qy.max(0.0);
            let sd = (ox * ox + oy * oy).sqrt() + qx.max(qy).min(0.0) - rad;
            let cov = (0.5 - (sd.abs() - hw)).clamp(0.0, 1.0);
            if cov > 0.0 { self.blend(x, y, col.0 as f32, col.1 as f32, col.2 as f32, cov * alpha); }
        }}
    }
    pub fn fill_circle(&mut self, cx: f32, cy: f32, rad: f32, col: (u8, u8, u8), alpha: f32) {
        let (bx0, by0, bx1, by1) = self.bounds(RectF::new(cx - rad - 1.0, cy - rad - 1.0, cx + rad + 1.0, cy + rad + 1.0));
        for y in by0..by1 { for x in bx0..bx1 {
            let dx = x as f32 + 0.5 - cx; let dy = y as f32 + 0.5 - cy;
            let cov = (0.5 - ((dx * dx + dy * dy).sqrt() - rad)).clamp(0.0, 1.0);
            if cov > 0.0 { self.blend(x, y, col.0 as f32, col.1 as f32, col.2 as f32, cov * alpha); }
        }}
    }
    pub fn stroke_circle(&mut self, cx: f32, cy: f32, rad: f32, width: f32, col: (u8, u8, u8), alpha: f32) {
        let rr = rad + width * 0.5 + 1.0;
        let (bx0, by0, bx1, by1) = self.bounds(RectF::new(cx - rr, cy - rr, cx + rr, cy + rr));
        let hw = width * 0.5;
        for y in by0..by1 { for x in bx0..bx1 {
            let dx = x as f32 + 0.5 - cx; let dy = y as f32 + 0.5 - cy;
            let cov = (0.5 - (((dx * dx + dy * dy).sqrt() - rad).abs() - hw)).clamp(0.0, 1.0);
            if cov > 0.0 { self.blend(x, y, col.0 as f32, col.1 as f32, col.2 as f32, cov * alpha); }
        }}
    }
    pub fn line_cap(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, width: f32, col: (u8, u8, u8), alpha: f32) {
        let hw = width * 0.5;
        let (bx0, by0, bx1, by1) = self.bounds(RectF::new(x0.min(x1) - hw - 1.0, y0.min(y1) - hw - 1.0,
                                                         x0.max(x1) + hw + 1.0, y0.max(y1) + hw + 1.0));
        let (dx, dy) = (x1 - x0, y1 - y0);
        let len2 = (dx * dx + dy * dy).max(0.0001);
        for y in by0..by1 { for x in bx0..bx1 {
            let px = x as f32 + 0.5 - x0; let py = y as f32 + 0.5 - y0;
            let t = ((px * dx + py * dy) / len2).clamp(0.0, 1.0);
            let (qx, qy) = (px - dx * t, py - dy * t);
            let cov = (0.5 - ((qx * qx + qy * qy).sqrt() - hw)).clamp(0.0, 1.0);
            if cov > 0.0 { self.blend(x, y, col.0 as f32, col.1 as f32, col.2 as f32, cov * alpha); }
        }}
    }
}
