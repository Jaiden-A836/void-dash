use macroquad::prelude::*;

pub const W: f32 = 1280.0;
pub const FLOOR: f32 = 620.0;

#[derive(Clone)]
pub struct Pose {
    pub lean: f32,
    pub dy: f32,
    pub arms: [[f32; 2]; 2], // [back, front] x [upper, lower] angle from straight down (deg, + = forward)
    pub legs: [[f32; 2]; 2],
}

fn pose(lean: f32, dy: f32, arms: [[f32; 2]; 2], legs: [[f32; 2]; 2]) -> Pose {
    Pose { lean, dy, arms, legs }
}

pub struct Rig {
    pub leg: f32,
    pub torso: f32,
    pub arm: f32,
    pub head: f32,
    pub thick: f32,
}

pub const RIG_PLAYER: Rig = Rig { leg: 10.0, torso: 15.0, arm: 9.0, head: 6.0, thick: 3.0 };
pub const RIG_RUSHER: Rig = Rig { leg: 10.0, torso: 12.0, arm: 10.0, head: 5.5, thick: 3.0 };
pub const RIG_JUMPER: Rig = Rig { leg: 8.0, torso: 9.0, arm: 8.0, head: 6.0, thick: 3.0 };
pub const RIG_SHOOTER: Rig = Rig { leg: 11.0, torso: 15.0, arm: 9.0, head: 5.5, thick: 3.0 };

pub const RIG_BRUTE: Rig = Rig { leg: 16.0, torso: 20.0, arm: 15.0, head: 9.0, thick: 5.5 };
pub const RIG_BLOB: Rig = Rig { leg: 8.0, torso: 13.0, arm: 10.0, head: 9.0, thick: 4.0 };
pub const RIG_IMP: Rig = Rig { leg: 6.0, torso: 7.0, arm: 6.0, head: 4.5, thick: 2.4 };
pub const RIG_BOSS: Rig = Rig { leg: 34.0, torso: 42.0, arm: 32.0, head: 16.0, thick: 9.0 };

pub struct Fig {
    pub neck: Vec2,
    pub head: Vec2,
    pub hand_front: Vec2,
}

/// 4-step ping-pong over 3 unique frames: 0,1,2,1
pub fn seq(t: f32, rate: f32) -> usize {
    [0, 1, 2, 1][(t * rate).max(0.0) as usize % 4]
}

pub fn run_pose(i: usize) -> Pose {
    match i {
        0 => pose(12.0, 0.0, [[50.0, 100.0], [-40.0, -70.0]], [[-35.0, -70.0], [35.0, 25.0]]),
        1 => pose(10.0, -2.0, [[0.0, 60.0], [0.0, 60.0]], [[20.0, -40.0], [-5.0, 0.0]]),
        _ => pose(12.0, 0.0, [[-40.0, -70.0], [50.0, 100.0]], [[35.0, 25.0], [-35.0, -70.0]]),
    }
}

pub fn idle_pose(i: usize) -> Pose {
    match i {
        1 => pose(4.0, 2.0, [[10.0, 25.0], [28.0, 60.0]], [[-14.0, -4.0], [16.0, 6.0]]),
        2 => pose(1.0, 0.0, [[6.0, 18.0], [22.0, 55.0]], [[-8.0, -8.0], [10.0, 10.0]]),
        _ => pose(2.0, 0.0, [[8.0, 20.0], [25.0, 55.0]], [[-8.0, -8.0], [10.0, 10.0]]),
    }
}

pub fn air_pose(i: usize) -> Pose {
    match i {
        0 => pose(-5.0, 0.0, [[-100.0, -120.0], [60.0, 40.0]], [[-30.0, -90.0], [40.0, 20.0]]),
        1 => pose(0.0, 0.0, [[-70.0, -90.0], [70.0, 90.0]], [[-20.0, -50.0], [30.0, 0.0]]),
        _ => pose(5.0, 0.0, [[-150.0, -170.0], [150.0, 170.0]], [[-15.0, -15.0], [15.0, 15.0]]),
    }
}

pub fn attack_pose(i: usize) -> Pose {
    match i {
        0 => pose(-8.0, 0.0, [[20.0, 40.0], [-120.0, -150.0]], [[-25.0, -25.0], [25.0, 20.0]]),
        1 => pose(18.0, 0.0, [[-30.0, -60.0], [90.0, 90.0]], [[-35.0, -50.0], [40.0, 40.0]]),
        _ => pose(12.0, 0.0, [[-20.0, -50.0], [100.0, 110.0]], [[-30.0, -40.0], [30.0, 30.0]]),
    }
}

pub fn dash_pose(i: usize) -> Pose {
    match i {
        0 => pose(80.0, 0.0, [[-160.0, -170.0], [-150.0, -165.0]], [[-60.0, -85.0], [-45.0, -75.0]]),
        1 => pose(82.0, 0.0, [[-165.0, -175.0], [-155.0, -170.0]], [[-70.0, -80.0], [-35.0, -70.0]]),
        _ => pose(80.0, 0.0, [[-155.0, -170.0], [-160.0, -175.0]], [[-40.0, -80.0], [-60.0, -85.0]]),
    }
}

pub fn crouch_pose(i: usize) -> Pose {
    match i {
        0 => pose(20.0, 5.0, [[40.0, 80.0], [60.0, 90.0]], [[50.0, -30.0], [55.0, -35.0]]),
        1 => pose(30.0, 6.0, [[50.0, 90.0], [70.0, 95.0]], [[50.0, -40.0], [55.0, -45.0]]),
        _ => pose(40.0, 8.6, [[70.0, 90.0], [80.0, 100.0]], [[60.0, -50.0], [60.0, -50.0]]),
    }
}

fn bone(a: Vec2, b: Vec2, th: f32, c: Color, glow: Color) {
    let mut g = glow;
    g.a *= 0.28;
    draw_line(a.x, a.y, b.x, b.y, th * 2.8, g);
    draw_line(a.x, a.y, b.x, b.y, th, c);
}

/// Draws a stick figure. `feet` is bottom-center, `face` is +1/-1, `rot` tilts it about the hip.
pub fn draw_figure(feet: Vec2, face: f32, rot: f32, p: &Pose, r: &Rig, c: Color, glow: Color) -> Fig {
    let hip = feet + vec2(0.0, -2.0 * r.leg + p.dy);
    let (sr, cr) = rot.sin_cos();
    let tf = |l: Vec2| -> Vec2 {
        let q = vec2(l.x * face, l.y);
        hip + vec2(q.x * cr - q.y * sr, q.x * sr + q.y * cr)
    };
    let dir = |a: f32| -> Vec2 {
        let a = a.to_radians();
        vec2(a.sin(), a.cos())
    };
    let lean = p.lean.to_radians();
    let up = vec2(lean.sin(), -lean.cos());
    let neck_l = up * r.torso;
    let head_l = neck_l + up * (r.head * 1.25);
    let limb = |origin: Vec2, a: [f32; 2], len: f32| -> (Vec2, Vec2) {
        let mid = origin + dir(a[0]) * len;
        (mid, mid + dir(a[1]) * len)
    };
    let (kb, fb) = limb(Vec2::ZERO, p.legs[0], r.leg);
    let (kf, ff) = limb(Vec2::ZERO, p.legs[1], r.leg);
    let (eb, hb) = limb(neck_l, p.arms[0], r.arm);
    let (ef, hf) = limb(neck_l, p.arms[1], r.arm);
    let th = r.thick;
    let hip_w = tf(Vec2::ZERO);
    let neck = tf(neck_l);
    // back limbs
    bone(neck, tf(eb), th, c, glow);
    bone(tf(eb), tf(hb), th, c, glow);
    bone(hip_w, tf(kb), th, c, glow);
    bone(tf(kb), tf(fb), th, c, glow);
    // torso
    bone(hip_w, neck, th * 1.15, c, glow);
    // front limbs
    bone(hip_w, tf(kf), th, c, glow);
    bone(tf(kf), tf(ff), th, c, glow);
    bone(neck, tf(ef), th, c, glow);
    bone(tf(ef), tf(hf), th, c, glow);
    // head
    let head = tf(head_l);
    let mut g = glow;
    g.a *= 0.28;
    draw_circle(head.x, head.y, r.head + 3.0, g);
    draw_circle(head.x, head.y, r.head + 1.0, Color::new(0.03, 0.02, 0.06, 1.0));
    draw_circle_lines(head.x, head.y, r.head, 2.2, c);
    Fig { neck, head, hand_front: tf(hf) }
}

/// Bat-like flyer with a 3-frame wing flap.
pub fn draw_bat(center: Vec2, t: f32, folded: bool, face: f32, c: Color, glow: Color) {
    let frame = if folded { 3 } else { seq(t, 12.0) };
    let a = match frame {
        0 => -55.0f32,
        1 => 0.0,
        2 => 55.0,
        _ => -80.0,
    };
    for side in [-1.0f32, 1.0] {
        let a1 = a.to_radians();
        let s1 = center + vec2(side * a1.cos(), a1.sin()) * 15.0;
        let a2 = (a * 0.3 + 35.0).to_radians();
        let s2 = s1 + vec2(side * a2.cos(), a2.sin()) * 15.0;
        bone(center, s1, 2.5, c, glow);
        bone(s1, s2, 2.5, c, glow);
        bone(center, s2, 1.5, c, glow);
    }
    bone(center, center + vec2(-face * 6.0, 12.0), 2.5, c, glow); // tail
    let head = center + vec2(face * 3.0, -7.0);
    draw_circle(head.x, head.y, 6.0, Color::new(0.03, 0.02, 0.06, 1.0));
    draw_circle_lines(head.x, head.y, 6.0, 2.2, c);
    draw_circle(head.x + face * 2.0, head.y - 1.0, 1.6, Color::new(1.0, 0.9, 0.2, 1.0));
}

pub fn draw_backdrop(cam_x: f32, time: f32, view: Rect) {
    // sky gradient
    let sky = FLOOR - view.y;
    let bands = 32;
    for i in 0..bands {
        let k = i as f32 / bands as f32;
        let col = Color::new(0.03 + 0.20 * k * k, 0.01 + 0.03 * k, 0.09 + 0.16 * k, 1.0);
        draw_rectangle(view.x, view.y + k * sky, view.w, sky / bands as f32 + 1.0, col);
    }
    // the void: a dark sun with rings
    let vx = view.x + view.w * 0.72 - cam_x * 0.04;
    draw_circle(vx, 230.0 + view.y * 0.5, 130.0, Color::new(0.02, 0.0, 0.05, 1.0));
    for i in 0..4 {
        let r = 130.0 + i as f32 * 16.0 + (time * 0.8 + i as f32).sin() * 3.0;
        draw_circle_lines(vx, 230.0 + view.y * 0.5, r, 2.0, Color::new(0.7, 0.2, 0.9, 0.35 - i as f32 * 0.07));
    }
    // stars
    for i in 0..(70.0 * view.w * sky / (W * FLOOR)) as i32 {
        let x = ((i as f32 * 97.0) - cam_x * 0.08).rem_euclid(view.w) + view.x;
        let y = (i as f32 * 53.0) % (sky - 200.0) + view.y + 12.0;
        let tw = 0.35 + 0.35 * (time * 2.0 + i as f32).sin();
        draw_rectangle(x, y, 2.0, 2.0, Color::new(0.85, 0.8, 1.0, tw));
    }
    // jagged skylines (two parallax layers)
    for (speed, step, hmul, color) in [
        (0.25f32, 110.0f32, 34.0f32, Color::new(0.07, 0.03, 0.14, 1.0)),
        (0.5, 80.0, 26.0, Color::new(0.10, 0.04, 0.18, 1.0)),
    ] {
        let off = cam_x * speed + view.x;
        let k0 = (off / step).floor() as i32;
        let sub = off - k0 as f32 * step;
        for i in -1..(view.w / step) as i32 + 3 {
            let k = k0 + i;
            let h = 50.0 + ((k * 7919).rem_euclid(5)) as f32 * hmul;
            let x = view.x + i as f32 * step - sub;
            let lean = ((k * 31).rem_euclid(3)) as f32 * 14.0 - 14.0;
            draw_triangle(vec2(x, FLOOR), vec2(x + step, FLOOR), vec2(x + step * 0.5 + lean, FLOOR - h), color);
        }
    }
}

pub fn draw_floor_glow(shy: f32, view: Rect) {
    for i in 0..10 {
        draw_rectangle(view.x, FLOOR + shy - i as f32 * 5.0 - 5.0, view.w, 5.0, Color::new(0.6, 0.2, 0.9, 0.1 * (10 - i) as f32 / 10.0));
    }
}

pub fn draw_vignette(view: Rect) {
    for i in 0..12 {
        let a = 0.5 * (1.0 - i as f32 / 12.0).powi(2);
        let t = i as f32 * 14.0;
        draw_rectangle(view.x + t, view.y, 14.0, view.h, Color::new(0.0, 0.0, 0.0, a));
        draw_rectangle(view.right() - t - 14.0, view.y, 14.0, view.h, Color::new(0.0, 0.0, 0.0, a));
    }
}
