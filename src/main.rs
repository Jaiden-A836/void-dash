mod art;
mod audio;
mod foes;
mod progression;
mod weapons;

use progression::{Build, Upgrade, Upgrade::*};
use weapons::{Arsenal, Weapon, WEAPONS};
#[cfg(test)]
mod tests;
mod vfx;

use art::*;
use audio::*;
use macroquad::prelude::*;
use macroquad::rand;
use vfx::*;

const H: f32 = 720.0;
const ARENA: f32 = 3200.0;
const FLOOR: f32 = 620.0;
const GRAV: f32 = 2200.0;
const PLAT_H: f32 = 14.0;
const PLATS: [(f32, f32, f32); 7] = [
    (380.0, 500.0, 260.0),
    (860.0, 430.0, 260.0),
    (1150.0, 320.0, 200.0),
    (1400.0, 520.0, 300.0),
    (1900.0, 430.0, 260.0),
    (2400.0, 500.0, 260.0),
    (2800.0, 400.0, 240.0),
];
const PW: f32 = 28.0;
const PH: f32 = 44.0;

fn col(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgba(r, g, b, 255)
}

// Keep glyphs in a bounded set of sizes. Growing Macroquad's font atlas
// during a frame deletes the texture referenced by earlier queued text.
const FONT_SIZES: [u16; 5] = [18, 24, 32, 48, 96];

fn text_scale(size: f32) -> (u16, f32) {
    let base = FONT_SIZES
        .into_iter()
        .find(|&n| n as f32 >= size)
        .unwrap_or(FONT_SIZES[FONT_SIZES.len() - 1]);
    (base, size / base as f32)
}

fn label_size(text: &str, size: f32) -> macroquad::text::TextDimensions {
    let (font_size, scale) = text_scale(size);
    measure_text(text, None, font_size, scale)
}

fn label_text(text: impl AsRef<str>, x: f32, y: f32, size: f32, color: Color) {
    let (font_size, font_scale) = text_scale(size);
    draw_text_ex(
        text.as_ref(), x, y,
        TextParams { font_size, font_scale, color, ..Default::default() },
    );
}

// The entire framebuffer is visible. Extra space reveals more of the arena.
fn game_viewport(width: i32, height: i32, dpi: f32) -> Rect {
    let pixels = vec2(width.max(1) as f32, height.max(1) as f32);
    let fit = (pixels.x / W).min(pixels.y / H) / dpi;
    let scale = dpi * fit.min(fit.sqrt());
    let size = pixels / scale;
    let origin = (vec2(W, H) - size) * 0.5;
    Rect::new(origin.x, origin.y, size.x, size.y)
}

fn screen_camera(view: Rect) -> Camera2D {
    Camera2D {
        target: view.center(),
        zoom: vec2(2.0 / view.w, 2.0 / view.h),
        ..Default::default()
    }
}

fn current_view() -> Rect {
    let (width, height, dpi) = framebuffer_size();
    game_viewport(width, height, dpi)
}

fn framebuffer_size() -> (i32, i32, f32) {
    let (width, height) = macroquad::miniquad::window::screen_size();
    #[cfg(not(target_arch = "wasm32"))]
    let dpi = screen_dpi_scale();
    // Miniquad caches the initial browser DPI even when the canvas moves
    // between displays. Read the same live scale used by its resize handler.
    #[cfg(target_arch = "wasm32")]
    let dpi = unsafe { macroquad::miniquad::native::wasm::dpi_scale() };
    (width as i32, height as i32, dpi)
}

fn to_game(point: Vec2, (width, height, dpi): (i32, i32, f32)) -> Vec2 {
    let view = game_viewport(width, height, dpi);
    view.point() + point * (view.w / width.max(1) as f32)
}

fn mouse_v() -> Vec2 {
    to_game(Vec2::from(mouse_position()) * screen_dpi_scale(), framebuffer_size())
}

fn over_game(point: Vec2) -> bool {
    current_view().contains(point)
}

#[cfg(target_os = "macos")]
fn game_cursor() -> Option<Vec2> {
    use macroquad::miniquad::native::apple::frameworks::{
        msg_send, sel, sel_impl, NSPoint, ObjcId, BOOL, YES,
    };

    // AppKit stops sending mouseMoved on exit. Query the live position before
    // hiding the process-wide cursor, including when the window loses focus.
    let view = macroquad::miniquad::window::apple_view();
    // SAFETY: Miniquad owns this view and runs the frame loop on the main thread.
    unsafe {
        let window: ObjcId = msg_send![view, window];
        if window.is_null() {
            return None;
        }
        let active: BOOL = msg_send![window, isKeyWindow];
        if active != YES {
            return None;
        }
        let point: NSPoint = msg_send![window, mouseLocationOutsideOfEventStream];
        let position = vec2(point.x as f32, screen_height() - point.y as f32);
        let cursor = to_game(position * screen_dpi_scale(), framebuffer_size());
        over_game(cursor).then_some(cursor)
    }
}

#[cfg(not(target_os = "macos"))]
fn game_cursor() -> Option<Vec2> {
    let cursor = mouse_v();
    over_game(cursor).then_some(cursor)
}

fn rnd(a: f32, b: f32) -> f32 {
    rand::gen_range(a, b)
}

fn approach(v: f32, target: f32, step: f32) -> f32 {
    if v < target {
        (v + step).min(target)
    } else {
        (v - step).max(target)
    }
}

fn center_text(text: &str, y: f32, size: f32, color: Color) {
    let d = label_size(text, size);
    label_text(text, (W - d.width) / 2.0, y, size, color);
}

/// Lands a body on the floor or a one-way platform. Returns true when grounded.
fn land(pos: &mut Vec2, vel: &mut Vec2, prev_y: f32, drop: bool, half_w: f32) -> bool {
    pos.x = pos.x.clamp(half_w, ARENA - half_w);
    if vel.y < 0.0 {
        return false;
    }
    if pos.y >= FLOOR {
        pos.y = FLOOR;
        vel.y = 0.0;
        return true;
    }
    if !drop {
        for &(px, py, pw) in PLATS.iter() {
            if pos.x + half_w * 0.6 > px && pos.x - half_w * 0.6 < px + pw && prev_y <= py + 1.0 && pos.y >= py {
                pos.y = py;
                vel.y = 0.0;
                return true;
            }
        }
    }
    false
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    Title,
    Play,
    Upgrade,
    GameOver,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Rusher,
    Jumper,
    Flyer,
    Shooter,
    Brute,
    Bomber,
    Guard,
    Phantom,
    Splitter,
    Imp,
    Warden,
    Eye,
}

struct Enemy {
    kind: Kind,
    pos: Vec2, // bottom center
    vel: Vec2,
    kvel: Vec2,
    size: Vec2,
    hp: f32,
    max_hp: f32,
    flash: f32,
    wind: f32,
    cd: f32,
    aux: f32,
    t: f32,
    on_ground: bool,
    elite: bool,
    last_dash: u32,
    dead: bool,
    wmax: f32,
    aux2: f32,
    mode: u8,
    phase: u8,
    n: u32,
    stun: f32,
    marked: f32,
    face: f32,
    tx: f32,
    orb_cd: f32,
}

impl Enemy {
    fn center(&self) -> Vec2 {
        self.pos - vec2(0.0, self.size.y / 2.0)
    }
    fn rect(&self) -> Rect {
        Rect::new(self.pos.x - self.size.x / 2.0, self.pos.y - self.size.y, self.size.x, self.size.y)
    }
}

struct Player {
    pos: Vec2, // bottom center
    vel: Vec2,
    hp: f32,
    max_hp: f32,
    on_ground: bool,
    jumps: u8,
    dash_t: f32,
    dash_dir: Vec2,
    dash_cd: f32,
    dash_id: u32,
    attack_buffer: f32,
    slash_t: f32,
    slash_dir: Vec2,
    invuln: f32,
    drop_t: f32,
    face: f32,
    trail: Vec<(Vec2, f32)>,
    dust_t: f32,
}

impl Player {
    fn center(&self) -> Vec2 {
        self.pos - vec2(0.0, PH / 2.0)
    }
    fn rect(&self) -> Rect {
        Rect::new(self.pos.x - PW / 2.0, self.pos.y - PH, PW, PH)
    }
}

struct Particle {
    pos: Vec2,
    vel: Vec2,
    life: f32,
    max_life: f32,
    size: f32,
    color: Color,
    gib: bool,
    grav: bool,
    kind: u8, // 0 blood, 1 spark, 2 dust, 3 glow
    drag: f32,
}

struct Stain {
    rect: Rect,
    color: Color,
}

struct Popup {
    pos: Vec2,
    text: String,
    life: f32,
    color: Color,
    size: f32,
}

struct Proj {
    pos: Vec2,
    vel: Vec2,
    life: f32,
    friendly: bool,
    dmg: f32,
    shape: u8, // 0 bullet, 1 ground shockwave, 3 rending wave
    r: f32,
    pierce: bool,
    id: u32,
}

struct Chunk {
    pos: Vec2,
    vel: Vec2,
    rot: f32,
    spin: f32,
    life: f32,
    kind: u8, // 0 head, 1 limb, 2 torso
    color: Color,
    len: f32,
    spurt: f32,
}

struct Splat {
    pos: Vec2,
    r: f32,
    life: f32,
    seed: f32,
}

impl Proj {
    fn bullet(pos: Vec2, vel: Vec2, life: f32, friendly: bool) -> Proj {
        Proj { pos, vel, life, friendly, dmg: if friendly { 16.0 } else { 10.0 }, shape: 0, r: 5.0, pierce: false, id: 0 }
    }
}

struct Orb {
    pos: Vec2,
    vel: Vec2,
    life: f32,
}

struct Game {
    state: State,
    paused: bool,
    quit: bool,
    p: Player,
    enemies: Vec<Enemy>,
    particles: Vec<Particle>,
    stains: Vec<Stain>,
    popups: Vec<Popup>,
    projs: Vec<Proj>,
    fxs: Vec<Fx>,
    orbs: Vec<Orb>,
    chunks: Vec<Chunk>,
    splats: Vec<Splat>,
    slow_t: f32,
    gore_lvl: u8,
    wave_id: u32,
    burst: f32,
    punch: f32,
    swing: f32,
    wave: u32,
    to_spawn: u32,
    spawn_t: f32,
    score: u64,
    combo: u32,
    combo_t: f32,
    best_combo: u32,
    multi_t: f32,
    multi_n: u32,
    hitstop: f32,
    shake: f32,
    flash: Color,
    view_shift: Vec2,
    build: Build,
    arsenal: Arsenal,
    choices: [Upgrade; 3],
    view: Rect,
    cam_x: f32,
    time: f32,
    audio: Audio,
}

fn new_player() -> Player {
    Player {
        pos: vec2(ARENA / 2.0, FLOOR),
        vel: Vec2::ZERO,
        hp: 100.0,
        max_hp: 100.0,
        on_ground: true,
        jumps: 2,
        dash_t: 0.0,
        dash_dir: vec2(1.0, 0.0),
        dash_cd: 0.0,
        dash_id: 0,
        attack_buffer: 0.0,
        slash_t: 0.0,
        slash_dir: vec2(1.0, 0.0),
        invuln: 0.0,
        drop_t: 0.0,
        face: 1.0,
        trail: Vec::new(),
        dust_t: 0.0,
    }
}

impl Game {
    fn new(audio: Audio) -> Game {
        Game {
            state: State::Title,
            paused: false,
            quit: false,
            p: new_player(),
            enemies: vec![],
            particles: vec![],
            stains: vec![],
            popups: vec![],
            projs: vec![],
            fxs: vec![],
            orbs: vec![],
            chunks: vec![],
            splats: vec![],
            slow_t: 0.0,
            gore_lvl: 0,
            wave_id: 0,
            burst: 0.0,
            punch: 0.0,
            swing: 1.0,
            wave: 0,
            to_spawn: 0,
            spawn_t: 0.0,
            score: 0,
            combo: 0,
            combo_t: 0.0,
            best_combo: 0,
            multi_t: 0.0,
            multi_n: 0,
            hitstop: 0.0,
            shake: 0.0,
            view_shift: Vec2::ZERO,
            flash: Color::new(1.0, 1.0, 1.0, 0.0),
            build: Build::default(),
            arsenal: Arsenal::default(),
            choices: [LongDash, QuickDash, Shrapnel],
            view: Rect::new(0.0, 0.0, W, H),
            cam_x: ARENA / 2.0 - W / 2.0,
            time: 0.0,
            audio,
        }
    }

    fn reset(&mut self) {
        self.clear_run();
        self.state = State::Play;
        self.start_wave();
    }

    fn clear_run(&mut self) {
        let audio = std::mem::take(&mut self.audio);
        let view = self.view;
        *self = Game::new(audio);
        self.resize(view);
    }

    fn popup(&mut self, pos: Vec2, text: String, color: Color, size: f32) {
        self.popups.push(Popup { pos, text, life: 1.0, color, size });
    }

    fn mult(&self) -> u32 {
        1 + self.combo / 5
    }

    fn frenzy(&self) -> bool {
        self.combo >= 12
    }

    fn resize(&mut self, view: Rect) {
        self.view = view;
        self.clamp_camera();
    }

    fn clamp_camera(&mut self) {
        let margin = ((ARENA - self.view.w) * 0.5).max(0.0);
        let center = (ARENA - W) * 0.5;
        self.cam_x = self.cam_x.clamp(center - margin, center + margin);
    }

    // Keep the floor near the bottom as taller windows reveal more sky.
    fn camera_y(&self) -> f32 {
        self.view.y * 0.72
    }

    fn screen_to_world(&self, screen: Vec2) -> Vec2 {
        let center = vec2(W, H) * 0.5;
        center + (screen - center) / (1.0 + self.punch)
            + vec2(self.cam_x, self.camera_y()) - self.view_shift
    }

    fn aim(&self) -> (Vec2, Vec2) {
        let world = self.screen_to_world(mouse_v());
        (world, (world - self.p.center()).normalize_or_zero())
    }

    // ---------- effects ----------

    fn gore(&mut self, pos: Vec2, dir: Vec2, count: usize, spread: f32, speed: f32, gibs: usize) {
        let base = if dir == Vec2::ZERO { 0.0 } else { dir.y.atan2(dir.x) };
        for _ in 0..count {
            let a = if dir == Vec2::ZERO { rnd(0.0, std::f32::consts::TAU) } else { base + rnd(-spread, spread) };
            let s = rnd(speed * 0.3, speed);
            let life = rnd(0.6, 1.6);
            self.particles.push(Particle {
                pos,
                vel: vec2(a.cos(), a.sin()) * s,
                life,
                max_life: life,
                size: rnd(2.0, 5.0),
                color: col(rand::gen_range(150, 230), rand::gen_range(0, 25), rand::gen_range(10, 30)),
                gib: false,
                grav: true,
                kind: 0,
                drag: 0.0,
            });
        }
        for _ in 0..gibs {
            let a = if dir == Vec2::ZERO { rnd(0.0, std::f32::consts::TAU) } else { base + rnd(-spread, spread) };
            let s = rnd(speed * 0.2, speed * 0.7);
            let life = rnd(1.5, 3.0);
            self.particles.push(Particle {
                pos,
                vel: vec2(a.cos(), a.sin() * 1.0 - 0.3) * s,
                life,
                max_life: life,
                size: rnd(5.0, 11.0),
                color: col(rand::gen_range(110, 170), 10, 20),
                gib: true,
                grav: true,
                kind: 0,
                drag: 0.0,
            });
        }
    }

    fn part(&mut self, pos: Vec2, vel: Vec2, life: f32, size: f32, color: Color, kind: u8, grav: bool, drag: f32) {
        if self.particles.len() > 2600 {
            return;
        }
        self.particles.push(Particle { pos, vel, life, max_life: life, size, color, gib: false, grav, kind, drag });
    }

    /// Hot streak sparks in a cone (dir == ZERO means all directions).
    fn streaks(&mut self, pos: Vec2, dir: Vec2, spread: f32, n: usize, speed: f32, color: Color) {
        let base = if dir == Vec2::ZERO { 0.0 } else { dir.y.atan2(dir.x) };
        for _ in 0..n {
            let a = if dir == Vec2::ZERO { rnd(0.0, std::f32::consts::TAU) } else { base + rnd(-spread, spread) };
            let s = rnd(speed * 0.35, speed);
            let life = rnd(0.18, 0.42);
            self.part(pos, vec2(a.cos(), a.sin()) * s, life, rnd(1.5, 3.0), color, 1, false, 3.5);
        }
    }

    fn dust(&mut self, pos: Vec2, n: usize, spread: f32) {
        for _ in 0..n {
            let v = vec2(rnd(-1.0, 1.0) * 140.0 * spread, rnd(-70.0, -8.0));
            let sh = rand::gen_range(150, 200) as u8;
            let c = Color::from_rgba(sh, sh - 20, sh + 40, 150);
            self.part(pos + vec2(rnd(-8.0, 8.0), -2.0), v, rnd(0.3, 0.6), rnd(3.0, 7.0), c, 2, false, 3.5);
        }
    }

    fn embers(&mut self, pos: Vec2, color: Color, n: usize) {
        for _ in 0..n {
            let a = rnd(0.0, std::f32::consts::TAU);
            let v = vec2(a.cos(), a.sin()) * rnd(30.0, 220.0) + vec2(0.0, -60.0);
            self.part(pos, v, rnd(0.5, 1.3), rnd(1.8, 3.6), color, 3, false, 1.8);
        }
    }

    fn fx_color(kind: Kind) -> Color {
        kind.color().0
    }

    fn dash_fx(&mut self) {
        let d = self.p.dash_dir;
        let ang = d.y.atan2(d.x);
        let n = vec2(-d.y, d.x);
        let c = self.p.center();
        for _ in 0..3 {
            let pos = c - d * rnd(10.0, 60.0) + n * rnd(-28.0, 28.0);
            let col_ = if rnd(0.0, 1.0) < 0.5 { col(120, 235, 255) } else { WHITE };
            self.fxs.push(Fx::streak(pos, ang, rnd(70.0, 170.0), rnd(1.5, 3.0), 0.16, col_));
        }
        self.part(c, vec2(rnd(-30.0, 30.0), rnd(-30.0, 30.0)), 0.3, rnd(3.0, 6.0), col(90, 220, 255), 3, false, 2.0);
    }

    fn add_stain(&mut self, rect: Rect, color: Color) {
        if self.stains.len() > 2800 {
            self.stains.drain(0..200);
        }
        self.stains.push(Stain { rect, color });
    }

    fn add_shake(&mut self, v: f32) {
        self.shake = (self.shake + v).min(30.0);
    }

    // ---------- combat ----------

    fn hurt_player(&mut self, dmg: f32, from_x: f32) {
        if self.p.invuln > 0.0 || self.p.dash_t > 0.0 || self.p.hp <= 0.0 {
            return;
        }
        self.p.hp -= dmg * (1.0 - 0.08 * self.rank(Plating) as f32);
        self.p.invuln = 0.9;
        let d = if self.p.pos.x >= from_x { 1.0 } else { -1.0 };
        self.p.vel = vec2(d * 380.0, -320.0);
        self.p.on_ground = false;
        self.combo = 0;
        self.combo_t = 0.0;
        self.hitstop = 0.07;
        self.add_shake(14.0);
        self.flash = Color::new(1.0, 0.0, 0.0, 0.45);
        let c = self.p.center();
        self.gore(c, vec2(d, -0.3), 18, 0.8, 350.0, 2);
        self.streaks(c, Vec2::ZERO, 0.0, 16, 520.0, col(255, 120, 90));
        self.fxs.push(Fx::ring(c, 8.0, 95.0, 6.0, 0.35, col(255, 50, 60)));
        self.fxs.push(Fx::glow(c, 10.0, 60.0, 0.2, col(255, 60, 60)));
        self.punch = self.punch.max(0.02);
        self.audio.play(S_HURT, 0.8);
        if self.p.hp <= 0.0 {
            self.p.hp = 0.0;
            self.gore(c, Vec2::ZERO, 90, std::f32::consts::PI, 700.0, 14);
            self.add_shake(30.0);
            self.hitstop = 0.25;
            self.audio.play(S_OVER, 1.0);
            self.state = State::GameOver;
        }
    }

    fn damage_enemy(&mut self, i: usize, dmg: f32, dir: Vec2, kb: f32, from_dash: bool) {
        self.damage_enemy_ex(i, dmg, dir, kb, from_dash, false);
    }

    fn damage_enemy_ex(&mut self, i: usize, dmg: f32, dir: Vec2, kb: f32, from_dash: bool, quiet: bool) {
        if self.enemies[i].dead {
            return;
        }
        let heavy = 1.0 + 0.3 * self.rank(Heavy) as f32;
        let combo_bonus = 0.04 * self.rank(Overdrive) as f32 * (self.combo.min(25) / 5) as f32;
        let boss_bonus = if self.enemies[i].kind.is_boss() { 0.15 * self.rank(Eclipse) as f32 } else { 0.0 };
        let dmg = dmg * heavy * (1.0 + combo_bonus + boss_bonus);
        let kb = kb * heavy;
        let mut broke = false;
        let (pos, killed, kind) = {
            let e = &mut self.enemies[i];
            e.hp -= dmg;
            e.flash = 0.12;
            e.kvel = dir * kb * e.kind.resist();
            if !matches!(e.kind, Kind::Flyer | Kind::Eye) {
                e.kvel.y = 0.0;
            }
            if !e.kind.is_boss() && !matches!(e.kind, Kind::Brute | Kind::Guard | Kind::Flyer) {
                e.vel.y = -220.0;
                e.on_ground = false;
            }
            if matches!(e.kind, Kind::Jumper | Kind::Shooter | Kind::Flyer) {
                e.wind = 0.0;
            }
            if e.kind == Kind::Guard && from_dash && e.stun <= 0.0 {
                e.stun = 1.6;
                broke = true;
            }
            (e.center(), e.hp <= 0.0, e.kind)
        };
        if broke {
            self.popup(pos - vec2(0.0, 40.0), "GUARD BREAK".to_string(), col(140, 190, 255), 26.0);
            self.fxs.push(Fx::ring(pos, 8.0, 90.0, 6.0, 0.35, col(140, 190, 255)));
        }
        self.gore(pos, dir, 10, 0.6, 450.0, 0);
        let ec = kind.color().0;
        let ang = dir.y.atan2(dir.x);
        let big = from_dash || kind.is_boss();
        if !quiet {
            let cut = if from_dash { ang + std::f32::consts::FRAC_PI_2 } else { ang + rnd(0.7, 1.3) * if rnd(0.0, 1.0) < 0.5 { 1.0 } else { -1.0 } };
            self.fxs.push(Fx::slice(pos, cut, if from_dash { 150.0 } else { 105.0 }, if from_dash { 16.0 } else { 11.0 }, 0.17, WHITE));
        }
        self.fxs.push(Fx::glow(pos, 8.0, if big { 52.0 } else { 36.0 }, 0.14, ec));
        self.fxs.push(Fx::ring(pos, 6.0, if big { 70.0 } else { 46.0 }, 3.5, 0.22, ec));
        self.streaks(pos, dir, 0.75, if quiet { 5 } else if from_dash { 16 } else { 10 }, 640.0, col(255, 240, 200));
        if !quiet {
            self.streaks(pos, dir, 1.1, 6, 420.0, ec);
        }
        self.audio.play(S_HIT, if quiet { 0.35 } else { 0.6 });
        self.add_burst(1.2);
        if quiet {
            self.add_shake(1.5);
        } else if from_dash {
            self.hitstop = self.hitstop.max(0.07);
            self.add_shake(8.0);
        } else {
            self.hitstop = self.hitstop.max(0.035);
            self.add_shake(4.0);
        }
        if killed {
            self.kill_enemy(i, dir, from_dash);
        }
    }

    fn kill_enemy(&mut self, i: usize, dir: Vec2, from_dash: bool) {
        self.enemies[i].dead = true;
        let (pos, kind) = (self.enemies[i].center(), self.enemies[i].kind);
        let foot = self.enemies[i].pos;
        let base = kind.score();
        self.combo += 1;
        self.reward_kill(kind);
        if self.enemies[i].elite {
            self.build.shards += 3;
            self.popup(pos - vec2(0.0, 54.0), "ELITE +3 SHARDS".into(), col(255, 185, 75), 22.0);
        }
        self.combo_t = 3.0;
        self.best_combo = self.best_combo.max(self.combo);
        let pts = base * self.mult() as u64;
        self.score += pts;
        self.popup(pos - vec2(0.0, 20.0), format!("+{}", pts), col(255, 230, 120), 24.0);
        if self.combo % 5 == 0 {
            let at = self.p.pos - vec2(0.0, 90.0);
            self.popup(at, format!("COMBO x{}", self.combo), col(255, 90, 60), 40.0);
        }
        let lvl = self.gore_lvl.max(if from_dash || kind.is_boss() { 1 } else { 0 });
        self.gore(pos, dir, 45 + 30 * lvl as usize, 1.0, 750.0 + 150.0 * lvl as f32, 7 + 5 * lvl as usize);
        let ec = Game::fx_color(kind);
        self.dismember(pos, dir, ec, lvl);
        if lvl >= 1 {
            self.screen_splat(lvl as usize, 1.0);
        }
        if lvl >= 2 {
            self.fxs.push(Fx::slice(pos, dir.y.atan2(dir.x) + 0.5, 320.0, 22.0, 0.3, col(255, 225, 110)));
            self.fxs.push(Fx::slice(pos, dir.y.atan2(dir.x) - 0.5, 260.0, 16.0, 0.3, WHITE));
            self.fxs.push(Fx::ring(pos, 10.0, 260.0, 9.0, 0.5, col(255, 225, 110)));
            self.streaks(pos, Vec2::ZERO, 0.0, 30, 1100.0, col(255, 200, 120));
            self.slow_t = self.slow_t.max(0.3);
            self.punch = self.punch.max(0.06);
            self.hitstop = self.hitstop.max(0.16);
            self.add_shake(14.0);
        }
        self.fxs.push(Fx::glow(pos, 14.0, 95.0, 0.24, ec));
        self.fxs.push(Fx::ring(pos, 10.0, 150.0, 7.0, 0.38, ec));
        self.fxs.push(Fx::ring(pos, 4.0, 95.0, 4.0, 0.26, WHITE));
        self.streaks(pos, Vec2::ZERO, 0.0, 22, 820.0, col(255, 240, 210));
        self.streaks(pos, dir, 0.5, 12, 950.0, ec);
        self.embers(pos, ec, 14);
        self.punch = self.punch.max(if from_dash { 0.035 } else { 0.022 });
        self.flash = Color::new(1.0, 1.0, 1.0, if from_dash { 0.16 } else { 0.08 });
        self.audio.play(S_KILL, 0.9);
        self.audio.play(S_SPLAT, 0.6);
        self.audio.play(S_CHIME + (self.combo.min(6) as usize - 1), 0.5);
        self.hitstop = self.hitstop.max(if from_dash { 0.1 } else { 0.06 });
        self.add_shake(if from_dash { 12.0 } else { 7.0 });
        // multi-kill window
        self.multi_t = 0.3;
        self.multi_n += 1;
        if self.multi_n >= 2 {
            let label = match self.multi_n {
                2 => "DOUBLE KILL",
                3 => "TRIPLE KILL",
                _ => "MASSACRE",
            };
            self.popup(pos - vec2(0.0, 60.0), label.to_string(), col(255, 255, 255), 34.0);
            self.fxs.push(Fx::ring(pos, 20.0, 340.0, 8.0, 0.5, WHITE));
            self.punch = self.punch.max(0.05);
            self.hitstop = self.hitstop.max(0.14);
            self.add_shake(10.0);
            if self.multi_n >= 3 {
                self.slow_t = self.slow_t.max(0.25);
                self.screen_splat(2, 1.2);
            }
        }
        self.add_burst(kind.burst());
        if self.rank(Volatile) > 0 {
            let st = self.rank(Volatile) as f32;
            self.explode(pos, 80.0 + 28.0 * st, 26.0 + 10.0 * st, false);
        }
        match kind {
            Kind::Bomber => self.explode(pos, 120.0, 40.0, true),
            Kind::Splitter => {
                for _ in 0..3 {
                    let mut e = foes::make_enemy(Kind::Imp, foot.x, self.wave);
                    e.pos = vec2(foot.x + rnd(-12.0, 12.0), foot.y - 10.0);
                    e.vel = vec2(rnd(-280.0, 280.0), rnd(-520.0, -340.0));
                    e.on_ground = false;
                    self.enemies.push(e);
                }
                self.fxs.push(Fx::ring(pos, 6.0, 80.0, 5.0, 0.3, kind.color().0));
            }
            Kind::Warden | Kind::Eye => self.boss_down(pos),
            _ => {
                if rnd(0.0, 1.0) < 0.1 {
                    self.orbs.push(Orb { pos, vel: vec2(rnd(-120.0, 120.0), -300.0), life: 12.0 });
                }
            }
        }
        // upgrades
        if from_dash && self.linked(Vampiric, Bloodrush) {
            self.add_burst(12.0);
        }
        if from_dash && self.rank(Vampiric) > 0 {
            self.p.hp = (self.p.hp + 6.0 * self.rank(Vampiric) as f32).min(self.p.max_hp);
        }
        if self.rank(Bloodrush) > 0 {
            self.p.dash_cd = if from_dash { 0.0 } else { (self.p.dash_cd - 0.3 * self.rank(Bloodrush) as f32).max(0.0) };
        }
        if self.frenzy() {
            self.p.dash_cd = 0.0;
        }
        if self.rank(Shrapnel) > 0 {
            let n = 5 + 3 * self.rank(Shrapnel);
            for _ in 0..n {
                let a = rnd(0.0, std::f32::consts::TAU);
                self.projs.push(Proj::bullet(pos, vec2(a.cos(), a.sin()) * 520.0, 0.6, true));
            }
        }
    }

    fn update_chunks(&mut self, dt: f32) {
        let mut spurts: Vec<(Vec2, Vec2)> = vec![];
        let mut stains: Vec<Rect> = vec![];
        for c in self.chunks.iter_mut() {
            c.life -= dt;
            c.vel.y += GRAV * 0.6 * dt;
            c.pos += c.vel * dt;
            c.rot += c.spin * dt;
            if c.spurt > 0.0 {
                c.spurt -= dt;
                spurts.push((c.pos, c.vel));
            }
            if c.pos.y >= FLOOR - 3.0 {
                c.pos.y = FLOOR - 3.0;
                if c.vel.y > 90.0 {
                    c.vel.y *= -0.3;
                    c.vel.x *= 0.6;
                    c.spin *= 0.5;
                    stains.push(Rect::new(c.pos.x - 8.0, FLOOR - 1.0, rnd(14.0, 30.0), 3.0));
                } else {
                    c.vel = Vec2::ZERO;
                    c.spin = 0.0;
                    c.life = c.life.min(5.0);
                }
            }
            if c.pos.x < 0.0 || c.pos.x > ARENA {
                c.pos.x = c.pos.x.clamp(0.0, ARENA);
                c.vel.x *= -0.4;
            }
        }
        self.chunks.retain(|c| c.life > 0.0);
        for (p, v) in spurts {
            for _ in 0..2 {
                let a = rnd(-2.6, -0.5);
                let sp = rnd(60.0, 260.0);
                self.part(p, v * 0.3 + vec2(a.cos(), a.sin()) * sp, rnd(0.4, 0.9), rnd(2.0, 4.0), col(rand::gen_range(170, 235), 5, 15), 0, true, 0.0);
            }
        }
        for r in stains {
            self.add_stain(r, Color::new(0.5, 0.0, 0.02, 0.85));
        }
    }

    fn dismember(&mut self, pos: Vec2, dir: Vec2, color: Color, lvl: u8) {
        let mk = |kind: u8, len: f32, spurt: f32, v: Vec2, g: &mut Game| {
            if g.chunks.len() > 140 {
                return;
            }
            let life = rnd(7.0, 11.0);
            g.chunks.push(Chunk { pos, vel: v, rot: rnd(0.0, std::f32::consts::TAU), spin: rnd(-14.0, 14.0), life, kind, color, len, spurt });
        };
        let base = if dir == Vec2::ZERO { -std::f32::consts::FRAC_PI_2 } else { dir.y.atan2(dir.x) };
        let sp = 300.0 + 160.0 * lvl as f32;
        let dv = |spread: f32, k: f32| {
            let a = base + rnd(-spread, spread);
            vec2(a.cos(), a.sin() * 0.8 - 0.55) * rnd(sp * 0.4, sp) * k
        };
        if lvl >= 1 || rnd(0.0, 1.0) < 0.35 {
            let v = dv(0.9, 1.0) + vec2(0.0, -260.0);
            mk(0, 8.0, 0.9 + 0.3 * lvl as f32, v, self);
        }
        let nl = if lvl == 0 { 2 } else { 3 + lvl as usize };
        for _ in 0..nl {
            let v = dv(1.3, 1.0);
            mk(1, rnd(12.0, 20.0), if lvl >= 1 { rnd(0.0, 0.7) } else { 0.0 }, v, self);
        }
        if lvl >= 1 {
            for k in 0..2 {
                let side = if k == 0 { 0.5 } else { -0.5 };
                let v = dv(0.5, 1.0) + vec2(side * 160.0, -80.0);
                mk(2, rnd(18.0, 26.0), 0.8, v, self);
            }
        }
    }

    fn screen_splat(&mut self, n: usize, big: f32) {
        for _ in 0..n {
            if self.splats.len() > 14 {
                self.splats.remove(0);
            }
            self.splats.push(Splat {
                pos: vec2(rnd(80.0, W - 80.0), rnd(60.0, H - 120.0)),
                r: rnd(30.0, 70.0) * big,
                life: rnd(2.2, 3.2),
                seed: rnd(0.0, std::f32::consts::TAU),
            });
        }
    }

    fn slash(&mut self, aim: Vec2, fin: bool, power: f32) {
        let cleave = self.rank(Cleave) as f32;
        let mut range = 100.0 + 25.0 * cleave;
        let mut half = (65.0 + 20.0 * cleave).min(120.0).to_radians();
        if fin {
            range *= 1.3;
            half = (half * 1.2).min(2.3);
        }
        let c = self.p.center();
        self.p.slash_t = 0.12;
        self.p.slash_dir = aim;
        self.p.face = if aim.x >= 0.0 { 1.0 } else { -1.0 };
        self.swing = -self.swing;
        let scol = if self.frenzy() { col(255, 120, 60) } else if fin { col(255, 225, 110) } else { col(80, 220, 255) };
        let ang = aim.y.atan2(aim.x);
        self.fxs.push(Fx::slash(ang, range, half, self.swing, scol));
        if fin {
            self.fxs.push(Fx::slash(ang, range * 0.82, half * 0.9, -self.swing, WHITE));
            self.fxs.push(Fx::ring(c + aim * 30.0, 10.0, 90.0, 5.0, 0.25, scol));
        }
        for _ in 0..(if fin { 18 } else { 9 }) {
            let u = rnd(0.0, 1.0);
            let a = ang + self.swing * (-half + 2.0 * half * u);
            let (ca, sa) = (a.cos(), a.sin());
            let at = c + vec2(ca, sa) * range * 0.95;
            let tang = vec2(-sa, ca) * self.swing;
            self.part(at, tang * rnd(180.0, 520.0) + vec2(ca, sa) * 60.0, rnd(0.15, 0.3), rnd(1.5, 3.0), if rnd(0.0, 1.0) < 0.5 { WHITE } else { scol }, 1, false, 4.0);
        }
        if fin {
            // rending wave: a piercing crescent that flies out of the finisher
            self.wave_id += 1;
            self.projs.push(Proj {
                pos: c + aim * 50.0,
                vel: aim * 1050.0,
                life: 0.5,
                friendly: true,
                dmg: 30.0 * power,
                shape: 3,
                r: 38.0,
                pierce: true,
                id: 0x8000_0000 + self.wave_id,
            });
            self.add_shake(5.0);
            self.punch = self.punch.max(0.03);
        }
        self.audio.play(S_SLASH, if fin { 0.8 } else { 0.5 });
        let base_dmg = power * if fin { 50.0 } else { 28.0 };
        let kbv = if fin { 720.0 } else { 420.0 };
        let crit_p = (0.12 * self.rank(Executioner) as f32).min(0.6);
        let mut hits: Vec<usize> = vec![];
        for (i, e) in self.enemies.iter().enumerate() {
            if e.dead {
                continue;
            }
            let v = e.center() - c;
            let reach = range + e.size.x.max(e.size.y) / 2.0;
            if v.length() <= reach && (v.length() < 20.0 || v.normalize().dot(aim) >= half.cos()) {
                hits.push(i);
            }
        }
        let mut landed: Vec<usize> = vec![];
        for i in hits {
            let (ecn, kind, stun, face, ex) = {
                let e = &self.enemies[i];
                (e.center(), e.kind, e.stun, e.face, e.pos.x)
            };
            let dir = (ecn - c).normalize_or_zero();
            if kind == Kind::Guard && stun <= 0.0 && (c.x - ex).signum() == face.signum() {
                if fin {
                    self.enemies[i].stun = 1.5;
                    self.popup(ecn - vec2(0.0, 40.0), "GUARD BREAK".to_string(), col(140, 190, 255), 26.0);
                    self.fxs.push(Fx::ring(ecn, 8.0, 90.0, 6.0, 0.35, col(140, 190, 255)));
                } else {
                    let at = ecn + vec2(face * 18.0, -4.0);
                    self.streaks(at, vec2(-face, -0.2), 0.9, 10, 500.0, col(190, 220, 255));
                    self.fxs.push(Fx::glow(at, 6.0, 30.0, 0.12, col(190, 220, 255)));
                    self.enemies[i].kvel = dir * 150.0;
                    self.enemies[i].flash = 0.06;
                    self.audio.play(S_HIT, 0.4);
                    if rnd(0.0, 1.0) < 0.5 {
                        self.popup(ecn - vec2(0.0, 40.0), "BLOCKED".to_string(), col(170, 200, 255), 20.0);
                    }
                    continue;
                }
            }
            let crit = rnd(0.0, 1.0) < crit_p;
            let mut dmg: f32 = base_dmg * if crit { 3.0 } else { 1.0 };
            dmg = self.detonate_mark(i, dmg);
            let weak = self.weak_target(i);
            self.gore_lvl = if fin { 1 } else { 0 };
            if weak {
                dmg = dmg.max(self.enemies[i].hp * 2.0 + 10.0);
                self.gore_lvl = 2;
                self.popup(ecn - vec2(0.0, 60.0), "EXECUTED".to_string(), col(255, 225, 110), 30.0);
            }
            self.damage_enemy(i, dmg, dir, kbv, false);
            self.gore_lvl = 0;
            if crit {
                let gold = col(255, 215, 80);
                self.fxs.push(Fx::slice(ecn, dir.y.atan2(dir.x) + 0.8, 190.0, 18.0, 0.22, gold));
                self.fxs.push(Fx::ring(ecn, 6.0, 100.0, 6.0, 0.3, gold));
                self.popup(ecn - vec2(0.0, 55.0), "CRIT!".to_string(), gold, 30.0);
                self.hitstop = self.hitstop.max(0.08);
                self.add_shake(5.0);
            }
            if fin {
                self.add_shake(4.0);
            }
            landed.push(i);
        }
        self.arc_hits(c, &landed);
        self.parry(c, aim, range, half);
    }

    fn parry(&mut self, c: Vec2, aim: Vec2, range: f32, half: f32) {
        let mut reflect: Vec<usize> = vec![];
        for (i, pr) in self.projs.iter().enumerate() {
            if pr.friendly || pr.shape == 1 {
                continue;
            }
            let v = pr.pos - c;
            if v.length() <= range + pr.r && v.normalize_or_zero().dot(aim) >= half.cos() {
                reflect.push(i);
            }
        }
        let nref = reflect.len();
        for &i in reflect.iter() {
            let at = self.projs[i].pos;
            let mut best: Option<(Vec2, f32)> = None;
            for e in self.enemies.iter() {
                if e.dead {
                    continue;
                }
                let d = (e.center() - at).length();
                if best.map_or(true, |b| d < b.1) {
                    best = Some((e.center(), d));
                }
            }
            let d = best.map(|b| (b.0 - at).normalize_or_zero()).filter(|d| *d != Vec2::ZERO).unwrap_or(aim);
            let pj = &mut self.projs[i];
            pj.vel = d * 800.0;
            pj.friendly = true;
            pj.dmg = 45.0;
            pj.r = 9.0;
            pj.life = 2.5;
            self.fxs.push(Fx::ring(at, 4.0, 44.0, 4.0, 0.22, col(255, 225, 120)));
            self.streaks(at, Vec2::ZERO, 0.0, 7, 380.0, col(255, 235, 150));
        }
        if nref > 0 {
            if self.arsenal.active == Weapon::Blade {
                self.p.dash_cd = 0.0;
            }
            self.popup(c - vec2(0.0, 70.0), "PARRY!".to_string(), col(255, 225, 120), 28.0);
            self.hitstop = self.hitstop.max(0.06);
            self.add_shake(5.0);
            self.add_burst(8.0 * nref as f32);
            self.audio.play(S_CHIME + 3, 0.6);
        }
    }

    fn start_dash(&mut self) {
        let (_, mut dir) = self.aim();
        if dir == Vec2::ZERO {
            dir = vec2(self.p.face, 0.0);
        }
        if self.p.on_ground && dir.y > 0.0 {
            dir = vec2(dir.x.signum(), 0.0);
        }
        self.build.primed = self.rank(Afterburn) > 0;
        self.p.dash_dir = dir;
        self.p.dash_t = 0.17 * (1.0 + 0.25 * self.rank(LongDash) as f32);
        self.p.dash_id += 1;
        self.p.invuln = self.p.invuln.max(self.p.dash_t + 0.12);
        self.p.dash_cd = 0.9 * 0.8f32.powi(self.rank(QuickDash) as i32);
        self.p.face = if dir.x >= 0.0 { 1.0 } else { -1.0 };
        self.p.vel = Vec2::ZERO;
        self.audio.play(S_DASH, 0.6);
        self.add_shake(3.0);
        let c = self.p.center();
        self.fxs.push(Fx::ring(c, 6.0, 80.0, 5.0, 0.28, col(100, 230, 255)));
        self.fxs.push(Fx::glow(c, 10.0, 50.0, 0.18, col(100, 230, 255)));
        self.streaks(c, -dir, 0.5, 10, 600.0, col(150, 240, 255));
        if self.p.on_ground {
            let f = self.p.pos;
            self.dust(f, 10, 1.6);
        }
    }

    fn update_pause(&mut self) {
        let clicked = |row| is_mouse_button_pressed(MouseButton::Left) && pause_rect(row).contains(mouse_v());
        if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::P) || clicked(0) {
            self.paused = false;
        } else if is_key_pressed(KeyCode::T) || clicked(1) {
            self.clear_run();
        } else if cfg!(not(target_arch = "wasm32")) && (is_key_pressed(KeyCode::Q) || clicked(2)) {
            self.quit = true;
        }
    }

    // ---------- update ----------

    fn update(&mut self, real_dt: f32) {
        if self.paused {
            self.update_pause();
            return;
        }
        self.time += real_dt;
        self.view_shift = if self.shake > 0.0 { vec2(rnd(-self.shake, self.shake), rnd(-self.shake, self.shake)) } else { Vec2::ZERO };
        self.shake = (self.shake - 55.0 * real_dt).max(0.0);
        self.flash.a = (self.flash.a - 1.8 * real_dt).max(0.0);
        self.punch *= (1.0 - 11.0 * real_dt).max(0.0);
        match self.state {
            State::Title => {
                if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space)
                    || (is_mouse_button_pressed(MouseButton::Left) && over_game(mouse_v()))
                {
                    self.reset();
                }
            }
            State::GameOver => {
                self.update_fx(real_dt);
                if is_key_pressed(KeyCode::R) || is_key_pressed(KeyCode::Enter) {
                    self.reset();
                }
            }
            State::Upgrade => {
                self.update_fx(real_dt * 0.3);
                self.update_shop();
            }
            State::Play => {
                if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::P) {
                    self.paused = true;
                    self.p.attack_buffer = 0.0;
                    return;
                }
                // Accept weapon changes even during hitstop.
                let keys = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3];
                if let Some(slot) = keys.into_iter().position(is_key_pressed) {
                    let weapon = WEAPONS[slot];
                    if self.arsenal.levels[slot] == 0 {
                        let key = ["F", "G", "H"][slot];
                        self.popup(
                            self.p.center() - vec2(0.0, 65.0),
                            format!("UNLOCK WITH [{key}] IN SHOP"),
                            weapon.color(),
                            20.0,
                        );
                    } else {
                        self.equip(weapon);
                    }
                } else if is_key_pressed(KeyCode::Tab) {
                    self.cycle_weapon();
                }
                if (is_mouse_button_pressed(MouseButton::Left) && over_game(mouse_v()))
                    || is_key_pressed(KeyCode::J)
                    || is_key_pressed(KeyCode::Z)
                {
                    self.p.attack_buffer = 0.15;
                }
                if self.hitstop > 0.0 {
                    self.hitstop -= real_dt;
                    return;
                }
                let k = if self.slow_t > 0.0 {
                    self.slow_t -= real_dt;
                    0.28
                } else {
                    1.0
                };
                self.update_play(real_dt.min(0.033) * k);
            }
        }
    }

    fn update_fx(&mut self, dt: f32) {
        for p in self.particles.iter_mut() {
            p.life -= dt;
            if p.grav {
                p.vel.y += GRAV * 0.55 * dt;
            }
            if p.drag > 0.0 {
                p.vel *= (1.0 - p.drag * dt).max(0.0);
            }
            p.pos += p.vel * dt;
        }
        for f in self.fxs.iter_mut() {
            f.life -= dt;
        }
        self.fxs.retain(|f| f.life > 0.0);
        let mut new_stains: Vec<Stain> = vec![];
        for p in self.particles.iter_mut() {
            if p.life <= 0.0 {
                continue;
            }
            if p.pos.y >= FLOOR && p.grav {
                if p.gib {
                    p.pos.y = FLOOR;
                    if p.vel.y.abs() > 60.0 {
                        p.vel.y *= -0.35;
                        p.vel.x *= 0.7;
                        new_stains.push(Stain {
                            rect: Rect::new(p.pos.x - p.size, FLOOR - 1.0, p.size * 2.5, 3.0),
                            color: Color::new(p.color.r * 0.7, 0.0, 0.0, 0.8),
                        });
                    } else {
                        p.vel = Vec2::ZERO;
                        p.life = p.life.min(1.5);
                    }
                } else {
                    new_stains.push(Stain {
                        rect: Rect::new(p.pos.x - p.size, FLOOR - 1.0, p.size * 2.0 + rnd(0.0, 4.0), rnd(2.0, 4.0)),
                        color: Color::new(p.color.r * 0.75, 0.0, 0.0, 0.75),
                    });
                    p.life = 0.0;
                }
            } else if (p.pos.x < 0.0 || p.pos.x > ARENA) && p.grav && !p.gib {
                new_stains.push(Stain {
                    rect: Rect::new(p.pos.x.clamp(0.0, ARENA - 4.0), p.pos.y, 4.0, p.size * 2.0 + rnd(0.0, 6.0)),
                    color: Color::new(p.color.r * 0.75, 0.0, 0.0, 0.7),
                });
                p.life = 0.0;
            }
        }
        for s in new_stains {
            self.add_stain(s.rect, s.color);
        }
        let mut drips: Vec<Vec2> = vec![];
        for p in self.particles.iter() {
            if p.gib && p.life > 0.0 && p.vel.length() > 120.0 && rnd(0.0, 1.0) < 0.4 {
                drips.push(p.pos);
            }
        }
        for d in drips {
            self.part(d, vec2(rnd(-30.0, 30.0), rnd(-20.0, 40.0)), rnd(0.4, 0.9), rnd(1.5, 3.0), col(rand::gen_range(150, 210), 5, 15), 0, true, 0.0);
        }
        self.particles.retain(|p| p.life > 0.0);
        self.update_chunks(dt);
        for sp in self.splats.iter_mut() {
            sp.life -= dt;
            sp.pos.y += 7.0 * dt;
        }
        self.splats.retain(|sp| sp.life > 0.0);
        for p in self.popups.iter_mut() {
            p.life -= dt * 1.1;
            p.pos.y -= 40.0 * dt;
        }
        self.popups.retain(|p| p.life > 0.0);
    }

    fn update_play(&mut self, dt: f32) {
        self.update_player(dt);
        if self.state != State::Play {
            return;
        }
        self.spawn(dt);
        self.update_enemies(dt);
        self.update_projs(dt);
        self.update_blades(dt);
        self.update_orbs(dt);
        self.update_fx(dt);
        self.enemies.retain(|e| !e.dead);

        self.multi_t -= dt;
        if self.multi_t <= 0.0 {
            self.multi_n = 0;
        }
        self.combo_t -= dt;
        if self.combo_t <= 0.0 {
            self.combo = 0;
        }
        // camera
        let lead = (mouse_v().x.clamp(self.view.x, self.view.right()) - W / 2.0) * 0.25;
        let target = self.p.pos.x - W / 2.0 + lead;
        self.cam_x += (target - self.cam_x) * (1.0 - (-9.0 * dt).exp());
        self.clamp_camera();

        // wave clear
        if self.to_spawn == 0 && self.enemies.is_empty() && self.state == State::Play {
            self.open_shop();
        }
    }

    fn update_player(&mut self, dt: f32) {
        let left = is_key_down(KeyCode::A) || is_key_down(KeyCode::Left);
        let right = is_key_down(KeyCode::D) || is_key_down(KeyCode::Right);
        let dirx = (right as i32 - left as i32) as f32;
        let jump = is_key_pressed(KeyCode::W) || is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::Space);
        let down = is_key_down(KeyCode::S) || is_key_down(KeyCode::Down);
        let inside = over_game(mouse_v());
        let held = (inside && is_mouse_button_down(MouseButton::Left))
            || is_key_down(KeyCode::J) || is_key_down(KeyCode::Z);
        let dash = (inside && is_mouse_button_pressed(MouseButton::Right))
            || is_key_pressed(KeyCode::LeftShift)
            || is_key_pressed(KeyCode::RightShift)
            || is_key_pressed(KeyCode::K)
            || is_key_pressed(KeyCode::X);

        let p = &mut self.p;
        p.dash_cd = (p.dash_cd - dt).max(0.0);
        self.arsenal.tick(dt);
        p.slash_t -= dt;
        p.invuln = (p.invuln - dt).max(0.0);
        p.drop_t -= dt;
        for t in p.trail.iter_mut() {
            t.1 -= dt;
        }
        p.trail.retain(|t| t.1 > 0.0);

        if dash && p.dash_cd <= 0.0 && p.dash_t <= 0.0 {
            self.start_dash();
        }

        let was_ground = self.p.on_ground;
        let mut jumped = false;
        let mut landed = 0.0f32;
        let mut dash_ended = false;
        let maxj = 2 + self.rank(Wings) as u8;
        if self.p.dash_t > 0.0 {
            self.dash_fx();
            let speed = 1500.0;
            let p = &mut self.p;
            p.dash_t -= dt;
            let prev_y = p.pos.y;
            p.pos += p.dash_dir * speed * dt;
            p.pos.y = p.pos.y.min(FLOOR);
            p.pos.x = p.pos.x.clamp(PW / 2.0, ARENA - PW / 2.0);
            p.trail.push((p.pos, 0.25));
            if p.dash_t <= 0.0 {
                dash_ended = true;
                p.vel = p.dash_dir * 360.0;
                if p.vel.y < 0.0 {
                    p.vel.y *= 0.6;
                }
            }
            let mut v = Vec2::ZERO;
            p.on_ground = land(&mut p.pos, &mut v, prev_y, true, PW / 2.0);
            // dash-strike
            let hitbox = Rect::new(p.pos.x - PW / 2.0 - 14.0, p.pos.y - PH - 12.0, PW + 28.0, PH + 24.0);
            let id = p.dash_id;
            let dd = p.dash_dir;
            let mut hits = vec![];
            for (i, e) in self.enemies.iter().enumerate() {
                if !e.dead && e.last_dash != id && hitbox.overlaps(&e.rect()) {
                    hits.push(i);
                }
            }
            for i in hits {
                self.enemies[i].last_dash = id;
                self.damage_enemy(i, 48.0, dd, 650.0, true);
            }
        } else {
            let max = 340.0 * (1.0 + 0.1 * self.rank(Adrenaline) as f32);
            let p = &mut self.p;
            let accel = if p.on_ground { 3200.0 } else { 2000.0 };
            if dirx != 0.0 {
                p.vel.x = approach(p.vel.x, dirx * max, accel * dt);
            } else {
                p.vel.x = approach(p.vel.x, 0.0, accel * 0.8 * dt);
            }
            if jump && p.jumps > 0 {
                p.vel.y = -780.0;
                jumped = true;
                p.jumps -= 1;
                p.on_ground = false;
                if down {
                    p.drop_t = 0.0;
                }
            } else if down && p.on_ground && p.pos.y < FLOOR - 0.5 && jump == false {
                p.drop_t = 0.22;
                p.pos.y += 2.0;
                p.on_ground = false;
            }
            p.vel.y += GRAV * dt;
            let prev_y = p.pos.y;
            let vy_pre = p.vel.y;
            p.pos += p.vel * dt;
            p.on_ground = land(&mut p.pos, &mut p.vel, prev_y, p.drop_t > 0.0, PW / 2.0);
            if !was_ground && p.on_ground && vy_pre > 250.0 {
                landed = vy_pre;
            }
            if p.on_ground {
                p.jumps = maxj;
            } else if p.jumps == maxj {
                p.jumps = maxj - 1; // walked off a ledge
            }
        }

        if dash_ended && self.rank(Nova) > 0 {
            let st = self.rank(Nova) as f32;
            let c = self.p.center();
            let scale = if self.rank(QuickDash) > 0 { 2.0 } else { 1.0 };
            self.nova(c, 120.0 + 35.0 * st, (28.0 + 10.0 * st) * scale);
        }
        let feet = self.p.pos;
        if jumped {
            self.dust(feet, 8, 1.0);
            if !was_ground {
                let c = self.p.center();
                self.fxs.push(Fx::ring(c + vec2(0.0, 18.0), 4.0, 40.0, 3.0, 0.22, col(170, 150, 255)));
            }
        }
        if landed > 0.0 {
            self.dust(feet, ((landed / 90.0) as usize).clamp(4, 14), 1.3);
            if landed > 800.0 {
                self.add_shake(3.0);
            }
        }
        if self.p.on_ground && self.p.dash_t <= 0.0 && self.p.vel.x.abs() > 200.0 {
            self.p.dust_t -= dt;
            if self.p.dust_t <= 0.0 {
                self.p.dust_t = 0.07;
                self.dust(feet, 1, 0.4);
            }
        }

        let mouse_dir = self.aim().1;
        if mouse_dir.x.abs() > 0.05 {
            self.p.face = mouse_dir.x.signum();
        }

        if self.consume_attack(held, dt) {
            let dir = if mouse_dir == Vec2::ZERO { vec2(self.p.face, 0.0) } else { mouse_dir };
            self.attack(dir);
        }
        if (is_key_pressed(KeyCode::Q) || is_key_pressed(KeyCode::E)) && self.burst >= 100.0 && self.p.dash_t <= 0.0 {
            self.void_burst();
        }

        // contact damage
        let pr = self.p.rect();
        let mut touch: Option<(f32, f32)> = None;
        for e in self.enemies.iter() {
            if !e.dead && e.rect().overlaps(&pr) {
                let dmg = e.kind.contact();
                if dmg <= 0.0 {
                    continue;
                }
                touch = Some((dmg, e.pos.x));
                break;
            }
        }
        if let Some((d, x)) = touch {
            self.hurt_player(d, x);
        }
    }

    // ---------- drawing ----------

    fn draw(&self, cursor: Option<Vec2>) {
        let view = self.view;
        let mut world = view;
        world.y += self.camera_y();
        let mut camera = screen_camera(world);
        camera.zoom *= 1.0 + self.punch;
        set_camera(&camera);
        clear_background(col(8, 6, 14));
        let sh = self.view_shift;
        let cx = self.cam_x - sh.x;
        let off = |p: Vec2| vec2(p.x - cx, p.y + sh.y);

        art::draw_backdrop(self.cam_x, self.time, world);
        // floor
        let fy = FLOOR + sh.y;
        draw_rectangle(world.x, fy, world.w, world.bottom() - FLOOR + 50.0, col(26, 18, 36));
        draw_rectangle(-cx, fy, ARENA, 3.0, col(130, 70, 190));
        draw_rectangle(-cx - 10.0, world.y, 10.0, world.h, col(60, 20, 90));
        draw_rectangle(ARENA - cx, world.y, 10.0, world.h, col(60, 20, 90));
        art::draw_floor_glow(sh.y, world);
        for &(px, py, pw) in PLATS.iter() {
            let p = off(vec2(px, py));
            draw_rectangle(p.x, p.y, pw, PLAT_H, col(50, 34, 74));
            draw_rectangle(p.x, p.y, pw, 3.0, col(150, 90, 220));
        }
        // stains
        for s in self.stains.iter() {
            let r = s.rect;
            if r.x + r.w - cx < world.x || r.x - cx > world.right() {
                continue;
            }
            draw_rectangle(r.x - cx, r.y + sh.y, r.w, r.h, s.color);
        }
        // drifting motes
        for i in 0..40 {
            let f = i as f32;
            let x = ((f * 173.0 + self.time * (6.0 + (i % 5) as f32 * 4.0)) % (W + 80.0)) - 40.0;
            let y = 80.0 + ((f * 97.0 + (self.time * 0.6 + f).sin() * 30.0) % 520.0).abs();
            let a = 0.10 + 0.10 * (self.time * 1.5 + f).sin().abs();
            draw_circle(x, y, 1.5 + (i % 3) as f32 * 0.6, Color::new(0.7, 0.5, 1.0, a));
        }
        // enemies
        for e in self.enemies.iter() {
            self.draw_enemy(e, cx, sh.y);
        }
        // projectiles
        for pj in self.projs.iter() {
            let p = off(pj.pos);
            if pj.shape == 1 {
                let k = (pj.life / 2.4).clamp(0.2, 1.0);
                let tri = |w: f32, h: f32, c: Color| draw_triangle(vec2(p.x - w, p.y), vec2(p.x + w, p.y), vec2(p.x, p.y - h), c);
                tri(26.0, 58.0, Color::new(1.0, 0.5, 0.2, 0.25 * k));
                tri(17.0, 44.0, Color::new(1.0, 0.55, 0.2, 0.9));
                tri(8.0, 30.0, Color::new(1.0, 0.95, 0.7, 1.0));
            } else if pj.shape == 3 {
                let d = pj.vel.normalize_or_zero();
                let a0 = d.y.atan2(d.x);
                let k = (pj.life / 0.5).clamp(0.0, 1.0);
                for (w, c) in [(14.0, Color::new(1.0, 0.85, 0.3, 0.3 * k)), (7.0, Color::new(1.0, 0.92, 0.5, 0.9 * k)), (3.0, Color::new(1.0, 1.0, 1.0, k))] {
                    let mut prev: Option<Vec2> = None;
                    for j in 0..=14 {
                        let t = -1.15 + 2.3 * j as f32 / 14.0;
                        let rr = pj.r * 1.5;
                        let q = p + vec2((a0 + t).cos(), (a0 + t).sin()) * rr - d * rr * 0.9;
                        if let Some(pq) = prev {
                            let taper = 1.0 - (t.abs() / 1.2);
                            draw_line(pq.x, pq.y, q.x, q.y, (w * taper).max(1.0), c);
                        }
                        prev = Some(q);
                    }
                }
            } else if pj.friendly {
                let r = pj.r;
                draw_circle(p.x, p.y, r * 2.2, Color::new(1.0, 0.85, 0.3, 0.25));
                draw_circle(p.x, p.y, r, col(255, 225, 120));
                draw_circle(p.x, p.y, r * 0.5, WHITE);
            } else {
                draw_circle(p.x, p.y, 8.0, Color::new(0.0, 1.0, 1.0, 0.3));
                draw_circle(p.x, p.y, 5.0, col(120, 255, 255));
            }
        }
        // health orbs
        for o in self.orbs.iter() {
            let p = off(o.pos);
            let a = if o.life < 3.0 { 0.4 + 0.6 * (self.time * 14.0).sin().abs() } else { 1.0 };
            draw_circle(p.x, p.y, 14.0, Color::new(0.3, 1.0, 0.5, 0.2 * a));
            draw_circle(p.x, p.y, 7.0, Color::new(0.35, 1.0, 0.55, a));
            draw_circle(p.x, p.y, 3.0, Color::new(1.0, 1.0, 1.0, a));
        }
        // severed pieces
        for c in self.chunks.iter() {
            let q = off(c.pos);
            let (sn, cs) = c.rot.sin_cos();
            let fade = (c.life / 1.5).clamp(0.0, 1.0);
            match c.kind {
                0 => {
                    draw_circle(q.x, q.y, c.len, Color::new(0.1, 0.0, 0.03, fade));
                    let mut cc = c.color;
                    cc.a = fade;
                    draw_circle_lines(q.x, q.y, c.len, 2.5, cc);
                    draw_circle(q.x + cs * c.len * 0.9, q.y + sn * c.len * 0.9, 3.0, Color::new(0.8, 0.0, 0.05, fade));
                }
                _ => {
                    let (hx, hy) = (cs * c.len * 0.5, sn * c.len * 0.5);
                    let mut cc = c.color;
                    cc.a = fade;
                    let th = if c.kind == 2 { 6.0 } else { 3.6 };
                    draw_line(q.x - hx, q.y - hy, q.x + hx, q.y + hy, th, cc);
                    draw_circle(q.x + hx, q.y + hy, th * 0.55, Color::new(0.75, 0.0, 0.05, fade));
                }
            }
        }
        // particles
        for p in self.particles.iter() {
            let a = (p.life / p.max_life).clamp(0.0, 1.0);
            let q = off(p.pos);
            let mut c = p.color;
            let sp = p.vel.length();
            let d = if sp > 1.0 { p.vel / sp } else { Vec2::ZERO };
            match p.kind {
                _ if p.gib => {
                    c.a = a;
                    draw_rectangle(q.x - p.size / 2.0, q.y - p.size / 2.0, p.size, p.size * 0.7, c);
                }
                1 => {
                    let len = (sp * 0.05).clamp(3.0, 30.0);
                    let hot = a > 0.55;
                    let mut core = if hot { WHITE } else { c };
                    core.a = a.sqrt();
                    c.a = a * 0.35;
                    draw_line(q.x, q.y, q.x - d.x * len, q.y - d.y * len, p.size * 2.6, c);
                    draw_line(q.x, q.y, q.x - d.x * len, q.y - d.y * len, p.size, core);
                }
                2 => {
                    let r = p.size * (1.0 + (1.0 - a) * 1.8);
                    c.a = p.color.a * a;
                    draw_circle(q.x, q.y, r, c);
                }
                3 => {
                    let r = p.size * a.sqrt().max(0.2);
                    c.a = 0.18 * a;
                    draw_circle(q.x, q.y, r * 2.6, c);
                    c.a = a;
                    draw_circle(q.x, q.y, r, c);
                    draw_circle(q.x, q.y, r * 0.45, Color::new(1.0, 1.0, 1.0, a));
                }
                _ => {
                    let len = (sp * 0.022).clamp(1.5, 16.0);
                    c.a = a.sqrt();
                    draw_line(q.x, q.y, q.x - d.x * len, q.y - d.y * len, p.size * 0.8, c);
                }
            }
        }
        let fo = vec2(-cx, sh.y);
        for f in self.fxs.iter() {
            draw_fx(f, fo);
        }
        let nb = 2 * self.rank(Orbit) as usize;
        if nb > 0 && self.state != State::GameOver {
            let c0 = self.p.center();
            let rad = 64.0 + if nb > 4 { 12.0 } else { 0.0 };
            for k in 0..nb {
                let a = self.time * 7.0 + k as f32 * std::f32::consts::TAU / nb as f32;
                for s_ in (0..5).rev() {
                    let a2 = a - s_ as f32 * 0.13;
                    let bp = off(c0 + vec2(a2.cos(), a2.sin()) * rad);
                    let al = 1.0 - s_ as f32 * 0.2;
                    draw_circle(bp.x, bp.y, 7.0 - s_ as f32, Color::new(0.4, 0.9, 1.0, 0.25 * al));
                    if s_ == 0 {
                        let tip = bp + vec2(-a2.sin(), a2.cos()) * 12.0;
                        let tail = bp - vec2(-a2.sin(), a2.cos()) * 12.0;
                        draw_line(tail.x, tail.y, tip.x, tip.y, 4.0, WHITE);
                        draw_circle(bp.x, bp.y, 4.0, col(120, 235, 255));
                    }
                }
            }
        }
        self.draw_player(cx, sh.y);
        let pc = vec2(self.p.pos.x - cx, self.p.pos.y - PH / 2.0 + sh.y);
        for f in self.fxs.iter() {
            if f.kind == FxKind::Slash {
                draw_slash(f, pc);
            }
        }
        for p in self.popups.iter() {
            let q = off(p.pos);
            let mut c = p.color;
            c.a = p.life.min(1.0);
            let d = label_size(&p.text, p.size);
            label_text(&p.text, q.x - d.width / 2.0, q.y, p.size, c);
        }
        set_camera(&screen_camera(view));
        if self.flash.a > 0.0 {
            draw_rectangle(view.x, view.y, view.w, view.h, self.flash);
        }
        for sp in self.splats.iter() {
            let a = (sp.life / 1.0).clamp(0.0, 1.0) * 0.55;
            let c = Color::new(0.55, 0.0, 0.03, a);
            draw_circle(sp.pos.x, sp.pos.y, sp.r, c);
            for j in 0..7 {
                let ang = sp.seed + j as f32 * 0.9;
                let dd = sp.r * (1.1 + 0.35 * ((j * 7) % 5) as f32 / 4.0 * 2.0);
                draw_circle(sp.pos.x + ang.cos() * dd, sp.pos.y + ang.sin() * dd, sp.r * (0.14 + 0.05 * (j % 3) as f32), c);
            }
        }
        if self.slow_t > 0.0 {
            draw_rectangle_lines(view.x, view.y, view.w, view.h, 10.0, Color::new(1.0, 0.85, 0.4, 0.25));
        }
        if self.frenzy() && self.state == State::Play {
            let a = 0.25 + 0.15 * (self.time * 12.0).sin();
            draw_rectangle_lines(view.x, view.y, view.w, view.h, 16.0, Color::new(1.0, 0.1, 0.0, a));
        }
        art::draw_vignette(view);
        if self.state != State::Upgrade {
            set_camera(&screen_camera(Rect::new(0.0, 0.0, view.w, view.h)));
            self.draw_hud();
            set_camera(&screen_camera(view));
        }
        self.draw_overlay();
        let Some(m) = cursor else {
            return;
        };
        if self.state != State::Play || self.paused {
            // A fine pointer keeps shop prices and controls visible.
            draw_circle(m.x, m.y, 5.0, BLACK);
            draw_circle(m.x, m.y, 3.0, WHITE);
            return;
        }
        draw_circle_lines(m.x, m.y, 12.0, 4.0, BLACK);
        draw_circle_lines(m.x, m.y, 12.0, 2.0, WHITE);
        let red = col(255, 60, 60);
        draw_line(m.x - 20.0, m.y, m.x - 6.0, m.y, 2.0, red);
        draw_line(m.x + 6.0, m.y, m.x + 20.0, m.y, 2.0, red);
        draw_line(m.x, m.y - 20.0, m.x, m.y - 6.0, 2.0, red);
        draw_line(m.x, m.y + 6.0, m.x, m.y + 20.0, 2.0, red);
    }

    fn draw_player(&self, cx: f32, shy: f32) {
        let p = &self.p;
        if self.state == State::GameOver {
            return;
        }
        let rot_for = |d: Vec2, face: f32| -> f32 {
            let r = d.y.atan2(d.x) - if face < 0.0 { std::f32::consts::PI } else { 0.0 };
            (r + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
        };
        let dface = if p.dash_dir.x >= 0.0 { 1.0 } else { -1.0 };
        let drot = rot_for(p.dash_dir, dface);
        let cyan = col(70, 230, 255);
        // afterimages
        for (pos, life) in p.trail.iter() {
            let mut c = cyan;
            c.a = (life * 1.2).min(1.0) * 0.6;
            let f = vec2(pos.x - cx, pos.y + shy);
            draw_figure(f, dface, drot, &dash_pose(1), &RIG_PLAYER, c, Color::new(0.0, 0.0, 0.0, 0.0));
        }
        draw_ellipse(p.pos.x - cx, p.pos.y + shy, 16.0, 4.0, 0.0, Color::new(0.0, 0.0, 0.0, 0.4));
        let blink = p.invuln > 0.0 && p.dash_t <= 0.0 && ((self.time * 30.0) as i32 % 2 == 0);
        if blink {
            return;
        }
        let feet = vec2(p.pos.x - cx, p.pos.y + shy);
        let (c, g) = if p.dash_t > 0.0 {
            (WHITE, cyan)
        } else if self.frenzy() {
            (col(255, 120, 90), col(255, 40, 0))
        } else {
            (col(235, 245, 255), cyan)
        };
        let slashing = p.slash_t > 0.0;
        let slash_idx = (((1.0 - p.slash_t / 0.12) * 3.0) as usize).min(2);
        let moving = p.vel.x.abs() > 25.0;
        let (pose, rot, face) = if p.dash_t > 0.0 {
            (dash_pose(seq(self.time, 24.0)), drot, dface)
        } else if slashing {
            (attack_pose(slash_idx), 0.0, p.face)
        } else if !p.on_ground {
            let i = if p.vel.y < -150.0 { 0 } else if p.vel.y > 150.0 { 2 } else { 1 };
            (air_pose(i), 0.0, p.face)
        } else if moving {
            (run_pose(seq(self.time, 11.0)), 0.0, p.face)
        } else {
            (idle_pose(seq(self.time, 3.5)), 0.0, p.face)
        };
        let f = draw_figure(feet, face, rot, &pose, &RIG_PLAYER, c, g);
        // eye
        draw_circle(f.head.x + face * 2.5, f.head.y - 1.0, 1.7, cyan);
        // scarf
        let wind = -p.vel.x * 0.03 - face * 9.0;
        let mut prev = f.neck;
        for i in 1..=3 {
            let k = i as f32;
            let nxt = f.neck + vec2(wind * k * 0.9, (self.time * 9.0 + k).sin() * 3.0 + k * 1.5);
            draw_line(prev.x, prev.y, nxt.x, nxt.y, 4.0 - k * 0.8, col(255, 50, 80));
            prev = nxt;
        }
        if self.arsenal.active == Weapon::Blade {
            let bdir = if p.dash_t > 0.0 {
                p.dash_dir
            } else if slashing {
                let ang = [-70.0f32, 0.0, 35.0][slash_idx].to_radians() * face;
                let (s, co) = ang.sin_cos();
                vec2(p.slash_dir.x * co - p.slash_dir.y * s, p.slash_dir.x * s + p.slash_dir.y * co)
            } else {
                vec2(face * 0.82, -0.57)
            };
            let tip = f.hand_front + bdir * 34.0;
            draw_line(f.hand_front.x, f.hand_front.y, tip.x, tip.y, 7.0, Color::new(0.3, 0.9, 1.0, 0.25));
            draw_line(f.hand_front.x, f.hand_front.y, tip.x, tip.y, 2.5, WHITE);
        } else {
            self.draw_gun(f.hand_front);
        }
        if p.dash_cd <= 0.0 && p.dash_t <= 0.0 {
            draw_circle_lines(feet.x, feet.y - PH / 2.0, 30.0, 1.5, Color::new(0.3, 0.9, 1.0, 0.18));
        }
    }

    fn draw_hud(&self) {
        if self.state == State::Title {
            return;
        }
        let p = &self.p;
        // health
        draw_rectangle(20.0, 20.0, 260.0, 20.0, col(50, 0, 0));
        draw_rectangle(20.0, 20.0, 260.0 * (p.hp / p.max_hp).max(0.0), 20.0, col(220, 30, 40));
        draw_rectangle_lines(20.0, 20.0, 260.0, 20.0, 2.0, WHITE);
        label_text(format!("HP {:.0}/{:.0}", p.hp, p.max_hp), 26.0, 36.0, 20.0, WHITE);
        // dash cooldown
        let cd_max = 0.9 * 0.8f32.powi(self.rank(QuickDash) as i32);
        let ready = 1.0 - (p.dash_cd / cd_max).clamp(0.0, 1.0);
        draw_rectangle(20.0, 46.0, 260.0, 10.0, col(10, 30, 40));
        draw_rectangle(20.0, 46.0, 260.0 * ready, 10.0, if ready >= 1.0 { col(40, 230, 255) } else { col(20, 120, 150) });
        label_text(if ready >= 1.0 { "DASH READY" } else { "DASH" }, 286.0, 56.0, 18.0, col(120, 220, 255));
        // score / wave
        label_text(format!("SCORE {}", self.score), 20.0, 90.0, 32.0, WHITE);
        label_text(format!("WAVE {}  TIER {}", self.wave, 1 + self.wave / 3), 20.0, 116.0, 22.0, col(200, 180, 255));
        // combo
        if self.combo > 0 {
            let s = format!("{} COMBO  x{}", self.combo, self.mult());
            let d = label_size(&s, 36.0);
            let c = if self.frenzy() { col(255, 80, 40) } else { col(255, 220, 100) };
            label_text(&s, self.view.w - d.width - 24.0, 50.0, 36.0, c);
            draw_rectangle(self.view.w - 224.0, 60.0, 200.0, 6.0, col(40, 30, 10));
            draw_rectangle(self.view.w - 224.0, 60.0, 200.0 * (self.combo_t / 3.0).clamp(0.0, 1.0), 6.0, c);
            if self.frenzy() {
                label_text("FRENZY", self.view.w - 130.0, 90.0, 28.0, col(255, 80, 40));
            }
        }
        // void burst meter
        let ready = self.burst >= 100.0;
        draw_rectangle(20.0, 60.0, 260.0, 7.0, col(30, 10, 40));
        let pulse = if ready { 0.7 + 0.3 * (self.time * 10.0).sin() } else { 1.0 };
        draw_rectangle(20.0, 60.0, 260.0 * (self.burst / 100.0).clamp(0.0, 1.0), 7.0, Color::new(0.9 * pulse, 0.35 * pulse, 1.0 * pulse, 1.0));
        label_text(if ready { "VOID BURST READY [Q]" } else { "VOID BURST" }, 286.0, 68.0, 18.0, col(235, 140, 255));
        // boss bar
        if let Some(b) = self.enemies.iter().find(|e| e.kind.is_boss() && !e.dead) {
            let bw = 560.0;
            let bx = (self.view.w - bw) / 2.0;
            let (bc, _) = b.kind.color();
            label_text(b.kind.name(), (self.view.w - label_size(b.kind.name(), 24.0).width) / 2.0, 76.0, 24.0, WHITE);
            draw_rectangle(bx, 84.0, bw, 16.0, col(30, 10, 10));
            let k = (b.hp / b.max_hp).clamp(0.0, 1.0);
            let fc = if b.phase > 0 && ((self.time * 8.0) as i32 % 2 == 0) { WHITE } else { bc };
            draw_rectangle(bx, 84.0, bw * k, 16.0, fc);
            draw_rectangle(bx + bw * 0.5 - 1.0, 82.0, 2.0, 20.0, WHITE);
            draw_rectangle_lines(bx, 84.0, bw, 16.0, 2.0, WHITE);
        }
        self.draw_build();
    }

    fn draw_overlay(&self) {
        let view = self.view;
        match self.state {
            State::Title => {
                draw_rectangle(view.x, view.y, view.w, view.h, Color::new(0.0, 0.0, 0.0, 0.6));
                center_text("VOID DASH", 250.0, 120.0, col(230, 40, 60));
                center_text("Press ENTER / SPACE / CLICK to start", 330.0, 30.0, WHITE);
                center_text("A/D move   W/Space jump (x2)   S drop through", 410.0, 24.0, col(200, 200, 220));
                center_text("Left Click / J / Z attack   Right Click / Shift / K / X dash (aim with mouse)", 445.0, 24.0, col(200, 200, 220));
                center_text("Q / E VOID BURST (fills as you fight)   Third attacks break guards and parry", 480.0, 24.0, col(200, 200, 220));
                center_text("Esc / P pause   R / Enter restart on game over", 515.0, 24.0, col(200, 200, 220));
                center_text("1 Blade    2 Rail    3 Scatter    /    Tab cycles weapons    /    Forge between waves", 552.0, 24.0, col(255, 211, 105));
            }
            State::Upgrade => self.draw_shop(),
            State::GameOver => {
                draw_rectangle(view.x, view.y, view.w, view.h, Color::new(0.2, 0.0, 0.0, 0.55));
                center_text("YOU DIED", 280.0, 110.0, col(230, 40, 60));
                center_text(&format!("Score {}   Wave {}   Best combo {}", self.score, self.wave, self.best_combo), 350.0, 34.0, WHITE);
                center_text("Press R or ENTER to retry", 410.0, 30.0, col(255, 220, 100));
            }
            State::Play => {
                if self.paused {
                    draw_rectangle(view.x, view.y, view.w, view.h, Color::new(0.0, 0.0, 0.0, 0.55));
                    center_text("PAUSED", 265.0, 84.0, WHITE);
                    let options = [
                        ("[P / ESC]   RESUME", Weapon::Blade.color()),
                        ("[T]   QUIT TO TITLE", col(255, 218, 116)),
                        #[cfg(not(target_arch = "wasm32"))]
                        ("[Q]   QUIT GAME", col(255, 100, 116)),
                    ];
                    for (row, (label, tint)) in options.into_iter().enumerate() {
                        let rect = pause_rect(row);
                        progression::panel(rect, tint, true);
                        center_text(label, rect.y + 35.0, 25.0, tint);
                    }
                    let tips = [
                        (Weapon::Blade, "Reflect bullets to reset your dash."),
                        (Weapon::Rail, "+50% at range. Marks boost the next Blade or Scatter hit by 50%."),
                        (Weapon::Scatter, "Break guards up close. Swap after two quick blasts."),
                    ];
                    draw_rectangle(155.0, 518.0, W - 310.0, 128.0, col(17, 13, 33));
                    for (weapon, tip) in tips {
                        let y = 554.0 + weapon as usize as f32 * 36.0;
                        let slot = weapon as usize + 1;
                        label_text(format!("[{slot}] {}", weapon.name()), 180.0, y, 21.0, weapon.color());
                        label_text(tip, 375.0, y, 21.0, WHITE);
                    }
                }
            }
        }
    }
}

fn pause_rect(row: usize) -> Rect {
    Rect::new(W / 2.0 - 170.0, 310.0 + row as f32 * 68.0, 340.0, 54.0)
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Void Dash".to_owned(),
        window_width: W as i32,
        window_height: H as i32,
        window_resizable: true,
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    rand::srand(macroquad::miniquad::date::now() as u64);
    let audio = Audio::new().await;
    let mut game = Game::new(audio);
    // Prepare all printable UI glyphs before submitting the first draw call.
    let glyphs: String = (' '..='~').collect();
    for size in FONT_SIZES {
        measure_text(&glyphs, None, size, 1.0);
    }
    let mut cursor_hidden = false;
    loop {
        game.resize(current_view());
        let cursor = game_cursor();
        if cursor.is_some() != cursor_hidden {
            cursor_hidden = cursor.is_some();
            show_mouse(!cursor_hidden);
        }
        let dt = get_frame_time();
        game.update(dt);
        if game.quit {
            break;
        }
        game.draw(cursor);
        next_frame().await;
    }
    show_mouse(true);
}
