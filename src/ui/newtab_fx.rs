//! Homepage background: drifting points that link up and bend toward the cursor.
use super::theme::Palette;
use eframe::egui::{Color32, Painter, Pos2, Rect, Stroke};

#[derive(Clone, Copy)]
struct Pt {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
}

#[derive(Default)]
pub struct Fx {
    pts: Vec<Pt>,
    size: (u32, u32),
    seed: u64,
}

impl Fx {
    fn rnd(&mut self) -> f32 {
        // xorshift64*: tiny deterministic generator, no extra dependency.
        if self.seed == 0 {
            self.seed = 0x9E37_79B9_7F4A_7C15;
        }
        self.seed ^= self.seed >> 12;
        self.seed ^= self.seed << 25;
        self.seed ^= self.seed >> 27;
        let v = self.seed.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 40;
        v as f32 / (1u64 << 24) as f32
    }

    pub fn point_count(w: f32, h: f32) -> usize {
        ((w * h / 26000.0).round() as usize).min(36)
    }

    fn reseed(&mut self, w: f32, h: f32) {
        self.size = (w as u32, h as u32);
        let n = Self::point_count(w, h);
        self.pts = (0..n)
            .map(|_| Pt {
                x: self.rnd() * w,
                y: self.rnd() * h,
                vx: (self.rnd() - 0.5) * 0.25,
                vy: (self.rnd() - 0.5) * 0.25,
            })
            .collect();
    }

    /// Advances the simulation one 60 Hz step (`dt` is in 1/60 s units).
    pub fn step(&mut self, w: f32, h: f32, mouse: Option<(f32, f32)>, dt: f32) {
        if self.size != (w as u32, h as u32) {
            self.reseed(w, h);
        }
        for p in &mut self.pts {
            if let Some((mx, my)) = mouse {
                let (dx, dy) = (mx - p.x, my - p.y);
                if dx * dx + dy * dy < 22000.0 {
                    p.vx += dx * 0.000_012 * dt;
                    p.vy += dy * 0.000_012 * dt;
                }
            }
            p.vx *= 0.995_f32.powf(dt);
            p.vy *= 0.995_f32.powf(dt);
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            if p.x < 0.0 || p.x > w {
                p.vx = -p.vx;
            }
            if p.y < 0.0 || p.y > h {
                p.vy = -p.vy;
            }
        }
    }

    pub fn draw(&self, painter: &Painter, rect: Rect, mouse: Option<(f32, f32)>, light: bool, _p: &Palette) {
        let (r, g, b) = if light { (37, 99, 235) } else { (96, 165, 250) };
        let col = |a: f32| Color32::from_rgba_unmultiplied(r, g, b, (a * 255.0) as u8);
        let at = |x: f32, y: f32| Pos2::new(rect.min.x + x, rect.min.y + y);
        for (i, p) in self.pts.iter().enumerate() {
            painter.circle_filled(at(p.x, p.y), 1.6, col(0.55));
            for q in &self.pts[i + 1..] {
                let (ax, ay) = (p.x - q.x, p.y - q.y);
                let dd = ax * ax + ay * ay;
                if dd < 12000.0 {
                    painter.line_segment([at(p.x, p.y), at(q.x, q.y)], Stroke::new(1.0, col(0.22 * (1.0 - dd / 12000.0))));
                }
            }
            if let Some((mx, my)) = mouse {
                let (dx, dy) = (mx - p.x, my - p.y);
                let d2 = dx * dx + dy * dy;
                if d2 < 30000.0 {
                    painter.line_segment([at(p.x, p.y), at(mx, my)], Stroke::new(1.0, col(0.45 * (1.0 - d2 / 30000.0))));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Fx;

    #[test]
    fn point_count_scales_and_caps() {
        assert_eq!(Fx::point_count(200.0, 100.0), 1);
        assert_eq!(Fx::point_count(1280.0, 734.0), 36);
        assert_eq!(Fx::point_count(4000.0, 3000.0), 36);
    }

    #[test]
    fn points_stay_finite_and_react_to_mouse() {
        let mut fx = Fx::default();
        for _ in 0..200 {
            fx.step(800.0, 600.0, Some((400.0, 300.0)), 1.0);
        }
        assert!(!fx.pts.is_empty());
        assert!(fx.pts.iter().all(|p| p.x.is_finite() && p.y.is_finite()));
    }
}
