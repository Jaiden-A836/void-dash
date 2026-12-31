use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum FxKind {
    Slash,
    Ring,
    Glow,
    Tracer,
    Slice,
    Streak,
    Bolt,
}

/// Short-lived world-space effect. Field meaning depends on `kind`:
/// Slash: a=base angle, b=range, c=half arc, d=sweep sign (follows the player)
/// Ring: a=start radius, b=end radius, c=thickness
/// Glow: a=start radius, b=end radius
/// Slice/Streak: a=angle, b=length, c=thickness
pub struct Fx {
    pub kind: FxKind,
    pub pos: Vec2,
    pub life: f32,
    pub max_life: f32,
    pub color: Color,
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
}

fn alpha(mut c: Color, a: f32) -> Color {
    c.a = a.clamp(0.0, 1.0);
    c
}

impl Fx {
    fn base(kind: FxKind, pos: Vec2, life: f32, color: Color) -> Fx {
        Fx { kind, pos, life, max_life: life, color, a: 0.0, b: 0.0, c: 0.0, d: 1.0 }
    }
    pub fn slash(angle: f32, range: f32, half: f32, sign: f32, color: Color) -> Fx {
        let mut f = Fx::base(FxKind::Slash, Vec2::ZERO, 0.24, color);
        f.a = angle;
        f.b = range;
        f.c = half;
        f.d = sign;
        f
    }
    pub fn ring(pos: Vec2, r0: f32, r1: f32, thick: f32, life: f32, color: Color) -> Fx {
        let mut f = Fx::base(FxKind::Ring, pos, life, color);
        f.a = r0;
        f.b = r1;
        f.c = thick;
        f
    }
    pub fn glow(pos: Vec2, r0: f32, r1: f32, life: f32, color: Color) -> Fx {
        let mut f = Fx::base(FxKind::Glow, pos, life, color);
        f.a = r0;
        f.b = r1;
        f
    }
    pub fn tracer(start: Vec2, end: Vec2, width: f32, color: Color) -> Fx {
        let mut fx = Self::base(FxKind::Tracer, start, 0.16, color);
        fx.a = end.x;
        fx.b = end.y;
        fx.c = width;
        fx
    }

    pub fn slice(pos: Vec2, angle: f32, len: f32, thick: f32, life: f32, color: Color) -> Fx {
        let mut f = Fx::base(FxKind::Slice, pos, life, color);
        f.a = angle;
        f.b = len;
        f.c = thick;
        f
    }
    pub fn bolt(from: Vec2, to: Vec2, thick: f32, life: f32, color: Color) -> Fx {
        let mut f = Fx::base(FxKind::Bolt, from, life, color);
        f.a = to.x;
        f.b = to.y;
        f.c = thick;
        f
    }
    pub fn streak(pos: Vec2, angle: f32, len: f32, thick: f32, life: f32, color: Color) -> Fx {
        let mut f = Fx::base(FxKind::Streak, pos, life, color);
        f.a = angle;
        f.b = len;
        f.c = thick;
        f
    }
}

/// Draws everything except slash crescents. `o` is the screen offset of world origin.
pub fn draw_fx(f: &Fx, o: Vec2) {
    let k = (f.life / f.max_life).clamp(0.0, 1.0); // 1 -> 0
    let t = 1.0 - k;
    let p = f.pos + o;
    match f.kind {
        FxKind::Ring => {
            let e = 1.0 - (1.0 - t).powi(3);
            let r = f.a + (f.b - f.a) * e;
            let th = f.c * k + 0.5;
            draw_circle_lines(p.x, p.y, r, th * 2.2, alpha(f.color, 0.18 * k));
            draw_circle_lines(p.x, p.y, r, th, alpha(f.color, 0.9 * k));
        }
        FxKind::Glow => {
            let e = 1.0 - (1.0 - t).powi(2);
            let r = f.a + (f.b - f.a) * e;
            draw_circle(p.x, p.y, r * 1.5, alpha(f.color, 0.10 * k));
            draw_circle(p.x, p.y, r, alpha(f.color, 0.35 * k));
            draw_circle(p.x, p.y, r * 0.5, alpha(WHITE, 0.8 * k));
        }
        FxKind::Tracer => {
            let tip = vec2(f.a, f.b) + o;
            draw_line(p.x, p.y, tip.x, tip.y, f.c * 1.8, alpha(f.color, 0.3 * k));
            draw_line(p.x, p.y, tip.x, tip.y, f.c * k, alpha(f.color, k));
            draw_line(p.x, p.y, tip.x, tip.y, 1.5, alpha(WHITE, k));
        }
        FxKind::Slice => {
            // sharp diamond that snaps open then thins out
            let grow = (t * 5.0).min(1.0);
            let len = f.b * (0.4 + 0.6 * grow);
            let w = f.c * k;
            let d = vec2(f.a.cos(), f.a.sin());
            let n = vec2(-d.y, d.x);
            let (a, b) = (p - d * len * 0.5, p + d * len * 0.5);
            let (c, e) = (p + n * w * 0.5, p - n * w * 0.5);
            let (c2, e2) = (p + n * w * 1.4, p - n * w * 1.4);
            let (a2, b2) = (p - d * len * 0.62, p + d * len * 0.62);
            draw_triangle(a2, c2, e2, alpha(f.color, 0.18 * k));
            draw_triangle(b2, c2, e2, alpha(f.color, 0.18 * k));
            draw_triangle(a, c, e, alpha(WHITE, k));
            draw_triangle(b, c, e, alpha(WHITE, k));
        }
        FxKind::Streak => {
            let d = vec2(f.a.cos(), f.a.sin());
            let len = f.b * (0.5 + 0.5 * k);
            let a = p - d * len * 0.5;
            let b = p + d * len * 0.5;
            draw_line(a.x, a.y, b.x, b.y, f.c, alpha(f.color, 0.8 * k));
        }
        FxKind::Bolt => {
            let end = vec2(f.a, f.b) + o;
            let d = end - p;
            let n = vec2(-d.y, d.x).normalize_or_zero();
            let mut prev = p;
            const SEG: usize = 9;
            for i in 1..=SEG {
                let u = i as f32 / SEG as f32;
                let jit = if i == SEG { 0.0 } else { macroquad::rand::gen_range(-16.0f32, 16.0) };
                let q = p + d * u + n * jit;
                draw_line(prev.x, prev.y, q.x, q.y, f.c * 3.0, alpha(f.color, 0.22 * k));
                draw_line(prev.x, prev.y, q.x, q.y, f.c, alpha(WHITE, k));
                prev = q;
            }
        }
        FxKind::Slash => {}
    }
}

fn band(cc: Vec2, angs: &[f32], rin: &[f32], rout: &[f32], color: Color) {
    for i in 0..angs.len().saturating_sub(1) {
        let (a0, a1) = (angs[i], angs[i + 1]);
        let o0 = cc + vec2(a0.cos(), a0.sin()) * rout[i];
        let o1 = cc + vec2(a1.cos(), a1.sin()) * rout[i + 1];
        let i0 = cc + vec2(a0.cos(), a0.sin()) * rin[i];
        let i1 = cc + vec2(a1.cos(), a1.sin()) * rin[i + 1];
        draw_triangle(o0, o1, i0, color);
        draw_triangle(o1, i1, i0, color);
    }
}

/// Crescent sweep: a bright head races along the arc and a tapered tail follows and melts away.
pub fn draw_slash(f: &Fx, cc: Vec2) {
    let k = (f.life / f.max_life).clamp(0.0, 1.0);
    let t = 1.0 - k;
    let head_p = 1.0 - (1.0 - (t * 2.4).min(1.0)).powi(3);
    let tail_p = (((t - 0.18) / 0.82).clamp(0.0, 1.0).powf(1.5)).min(head_p);
    if head_p - tail_p < 0.01 {
        return;
    }
    const N: usize = 22;
    let mut angs = [0.0f32; N];
    let mut widths = [0.0f32; N];
    let mut ro = [0.0f32; N];
    let fade = (1.0 - ((t - 0.3) / 0.7).max(0.0)).clamp(0.0, 1.0);
    for i in 0..N {
        let u = i as f32 / (N - 1) as f32; // tail 0 -> head 1
        let p = tail_p + (head_p - tail_p) * u;
        angs[i] = f.a + f.d * (-f.c + 2.0 * f.c * p);
        widths[i] = f.b * 0.30 * u.powf(0.85) * (0.55 + 0.45 * k);
        ro[i] = f.b * (0.93 + 0.12 * head_p);
    }
    let mut r_in = [0.0f32; N];
    let mut r_out = [0.0f32; N];
    // outer glow
    for i in 0..N {
        r_out[i] = ro[i] + widths[i] * 0.45;
        r_in[i] = ro[i] - widths[i] * 1.7;
    }
    band(cc, &angs, &r_in, &r_out, alpha(f.color, 0.16 * fade));
    // main body
    for i in 0..N {
        r_out[i] = ro[i];
        r_in[i] = ro[i] - widths[i];
    }
    band(cc, &angs, &r_in, &r_out, alpha(f.color, 0.75 * fade));
    // white-hot core hugging the outer edge
    for i in 0..N {
        r_out[i] = ro[i] + widths[i] * 0.05;
        r_in[i] = ro[i] - widths[i] * 0.42;
    }
    band(cc, &angs, &r_in, &r_out, alpha(WHITE, 0.95 * fade));
    // flare at the head
    let ha = angs[N - 1];
    let hp = cc + vec2(ha.cos(), ha.sin()) * ro[N - 1];
    let hk = (1.0 - t * 1.6).max(0.0);
    if hk > 0.0 {
        draw_circle(hp.x, hp.y, 14.0 * hk, alpha(f.color, 0.3 * hk));
        draw_circle(hp.x, hp.y, 6.0 * hk, alpha(WHITE, 0.9 * hk));
    }
}
