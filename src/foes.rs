use super::*;

pub enum Ev {
    Shot(Proj),
    Spawn(Kind, Vec2),
    Explode(Vec2, f32),
    Slam(f32),
    Beam(Vec2, f32),
    Strike(Vec2, f32, f32),
    Say(Vec2, String, Color, f32),
    Fx(Fx),
    Shake(f32),
    Dust(Vec2, usize),
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Rusher => "RUSHER",
            Kind::Jumper => "JUMPER",
            Kind::Flyer => "FLYER",
            Kind::Shooter => "SHOOTER",
            Kind::Brute => "BRUTE",
            Kind::Bomber => "BOMBER",
            Kind::Guard => "GUARD",
            Kind::Phantom => "PHANTOM",
            Kind::Splitter => "SPLITTER",
            Kind::Imp => "IMP",
            Kind::Warden => "THE WARDEN",
            Kind::Eye => "THE VOID EYE",
        }
    }
    pub fn color(self) -> (Color, Color) {
        match self {
            Kind::Rusher => (col(255, 70, 80), col(255, 20, 40)),
            Kind::Jumper => (col(255, 170, 40), col(255, 120, 0)),
            Kind::Flyer => (col(200, 100, 255), col(170, 60, 255)),
            Kind::Shooter => (col(60, 230, 240), col(0, 200, 255)),
            Kind::Brute => (col(255, 130, 60), col(255, 70, 0)),
            Kind::Bomber => (col(255, 90, 60), col(255, 40, 0)),
            Kind::Guard => (col(120, 160, 255), col(60, 100, 255)),
            Kind::Phantom => (col(190, 170, 255), col(130, 90, 255)),
            Kind::Splitter => (col(120, 255, 120), col(40, 220, 60)),
            Kind::Imp => (col(170, 255, 110), col(110, 230, 40)),
            Kind::Warden => (col(255, 120, 90), col(255, 50, 30)),
            Kind::Eye => (col(255, 90, 220), col(220, 40, 255)),
        }
    }
    pub fn score(self) -> u64 {
        match self {
            Kind::Rusher => 100,
            Kind::Jumper => 150,
            Kind::Flyer => 175,
            Kind::Shooter => 200,
            Kind::Brute => 450,
            Kind::Bomber => 120,
            Kind::Guard => 300,
            Kind::Phantom => 350,
            Kind::Splitter => 160,
            Kind::Imp => 40,
            Kind::Warden | Kind::Eye => 3000,
        }
    }
    pub fn contact(self) -> f32 {
        match self {
            Kind::Rusher => 12.0,
            Kind::Jumper => 15.0,
            Kind::Flyer => 12.0,
            Kind::Shooter => 8.0,
            Kind::Brute => 24.0,
            Kind::Bomber => 0.0,
            Kind::Guard => 14.0,
            Kind::Phantom => 10.0,
            Kind::Splitter => 12.0,
            Kind::Imp => 6.0,
            Kind::Warden => 26.0,
            Kind::Eye => 20.0,
        }
    }
    pub fn resist(self) -> f32 {
        match self {
            Kind::Brute => 0.3,
            Kind::Guard => 0.6,
            Kind::Warden | Kind::Eye => 0.05,
            Kind::Splitter => 0.8,
            _ => 1.0,
        }
    }
    pub fn burst(self) -> f32 {
        match self {
            Kind::Warden | Kind::Eye => 45.0,
            Kind::Brute | Kind::Guard | Kind::Phantom => 14.0,
            Kind::Imp => 3.0,
            _ => 8.0,
        }
    }
    pub fn is_boss(self) -> bool {
        matches!(self, Kind::Warden | Kind::Eye)
    }
    pub fn flying(self) -> bool {
        matches!(self, Kind::Flyer | Kind::Eye)
    }
    fn windmax(self) -> f32 {
        match self {
            Kind::Jumper => 0.35,
            Kind::Flyer => 0.5,
            Kind::Shooter => 0.7,
            _ => 0.0,
        }
    }
}

pub fn make_enemy(kind: Kind, x: f32, wave: u32) -> Enemy {
    let hpm = 1.0 + 0.12 * wave as f32;
    let w = wave as f32;
    let (size, hp, y) = match kind {
        Kind::Rusher => (vec2(26.0, 40.0), 30.0, FLOOR),
        Kind::Jumper => (vec2(32.0, 30.0), 38.0, FLOOR),
        Kind::Flyer => (vec2(32.0, 22.0), 20.0, 260.0),
        Kind::Shooter => (vec2(28.0, 46.0), 32.0, FLOOR),
        Kind::Brute => (vec2(52.0, 74.0), 150.0, FLOOR),
        Kind::Bomber => (vec2(24.0, 30.0), 14.0, FLOOR),
        Kind::Guard => (vec2(30.0, 50.0), 62.0, FLOOR),
        Kind::Phantom => (vec2(24.0, 46.0), 28.0, FLOOR),
        Kind::Splitter => (vec2(36.0, 44.0), 48.0, FLOOR),
        Kind::Imp => (vec2(16.0, 22.0), 9.0, FLOOR),
        Kind::Warden => (vec2(84.0, 152.0), 620.0 + 55.0 * w, FLOOR),
        Kind::Eye => (vec2(96.0, 96.0), 560.0 + 50.0 * w, 250.0),
    };
    // Grow past the initial linear curve as weapon ranks and linked cards accumulate.
    let late = (w - 10.0).max(0.0);
    let hp = if kind.is_boss() { hp } else { hp * hpm } * (1.0 + 0.012 * late);
    Enemy {
        kind,
        pos: vec2(x, y),
        vel: Vec2::ZERO,
        kvel: Vec2::ZERO,
        size,
        hp,
        max_hp: hp,
        flash: 0.0,
        wind: 0.0,
        wmax: 0.0,
        cd: rnd(0.5, 1.8),
        aux: 0.0,
        aux2: 0.0,
        t: rnd(0.0, 6.0),
        on_ground: !kind.flying(),
        elite: false,
        last_dash: 0,
        dead: false,
        mode: 0,
        phase: 0,
        n: 0,
        stun: 0.0,
        marked: 0.0,
        face: 1.0,
        tx: 0.0,
        orb_cd: 0.0,
    }
}

fn set_wind(e: &mut Enemy, v: f32) {
    e.wind = v;
    e.wmax = v;
}

fn bullet(pos: Vec2, ang: f32, speed: f32, dmg: f32) -> Ev {
    let mut p = Proj::bullet(pos, vec2(ang.cos(), ang.sin()) * speed, 5.0, false);
    p.dmg = dmg;
    Ev::Shot(p)
}

const UNLOCKS: [(Kind, u32); 8] = [
    (Kind::Jumper, 2),
    (Kind::Bomber, 2),
    (Kind::Flyer, 3),
    (Kind::Shooter, 3),
    (Kind::Splitter, 4),
    (Kind::Guard, 4),
    (Kind::Brute, 6),
    (Kind::Phantom, 7),
];

impl Game {
    pub fn start_wave(&mut self) {
        self.wave += 1;
        self.add_burst(15.0 * self.rank(Capacitor) as f32);
        let boss = self.wave % 5 == 0;
        self.to_spawn = if boss { 5 + self.wave } else { 5 + self.wave * 3 };
        self.spawn_t = 1.0;
        self.popup(self.p.pos - vec2(0.0, 120.0), format!("WAVE {}", self.wave), col(255, 255, 255), 44.0);
        let mut y = 90.0;
        for &(k, w) in UNLOCKS.iter() {
            if w == self.wave {
                self.popup(self.p.pos - vec2(0.0, y), format!("NEW: {}", k.name()), k.color().0, 28.0);
                y -= 34.0;
            }
        }
        if boss {
            let kind = if (self.wave / 5) % 2 == 1 { Kind::Warden } else { Kind::Eye };
            let x = if self.p.pos.x < ARENA / 2.0 { ARENA - 420.0 } else { 420.0 };
            let e = make_enemy(kind, x, self.wave);
            let c = e.center();
            self.enemies.push(e);
            self.popup(self.p.pos - vec2(0.0, 175.0), format!("BOSS: {}", kind.name()), kind.color().0, 52.0);
            self.add_shake(22.0);
            self.flash = Color::new(1.0, 0.2, 0.2, 0.4);
            self.fxs.push(Fx::ring(c, 20.0, 500.0, 12.0, 0.8, kind.color().0));
            self.audio.play(S_OVER, 0.7);
        }
    }

    pub fn spawn(&mut self, dt: f32) {
        if self.to_spawn == 0 {
            return;
        }
        let boss_alive = self.enemies.iter().any(|e| e.kind.is_boss());
        self.spawn_t -= dt;
        let cap = if boss_alive { 5 } else { (6 + self.wave as usize * 2).min(22) };
        if self.spawn_t > 0.0 || self.enemies.len() >= cap {
            return;
        }
        self.spawn_t = if boss_alive { 2.6 } else { (1.3 - 0.07 * self.wave as f32).max(0.35) };
        self.to_spawn -= 1;
        let mut kinds = vec![Kind::Rusher, Kind::Rusher];
        for &(k, w) in UNLOCKS.iter() {
            if self.wave >= w {
                kinds.push(k);
                if matches!(k, Kind::Splitter | Kind::Bomber) && self.wave >= w + 3 {
                    kinds.push(k);
                }
            }
        }
        let kind = kinds[rand::gen_range(0, kinds.len())];
        let left = self.cam_x + self.view.x - 60.0;
        let right = self.cam_x + self.view.right() + 60.0;
        let mut x = if rand::gen_range(0, 2) == 0 { left } else { right };
        if x < 30.0 || x > ARENA - 30.0 {
            x = if x < 30.0 { right } else { left };
        }
        let x = x.clamp(30.0, ARENA - 30.0);
        let mut enemy = make_enemy(kind, x, self.wave);
        // Every fifth spawn from wave six is an elite. Keep the attack tells intact.
        if self.wave >= 6 && self.to_spawn.is_multiple_of(5) {
            enemy.max_hp *= 1.5;
            enemy.hp = enemy.max_hp;
            enemy.elite = true;
        }
        self.enemies.push(enemy);
    }

    pub fn update_enemies(&mut self, dt: f32) {
        let pc = self.p.center();
        let pf = self.p.pos;
        let wave = self.wave as f32;
        let mut ev: Vec<Ev> = vec![];
        for e in self.enemies.iter_mut() {
            if e.dead {
                continue;
            }
            e.flash -= dt;
            e.t += dt;
            e.orb_cd -= dt;
            e.marked = (e.marked - dt).max(0.0);
            e.stun = (e.stun - dt).max(0.0);
            let ec = e.center();
            let to_p = pc.x - e.pos.x;
            let dirx = if to_p >= 0.0 { 1.0 } else { -1.0 };
            e.kvel *= (1.0 - 7.0 * dt).max(0.0);
            let stunned = e.kvel.length() > 120.0 && !e.kind.is_boss();
            match e.kind {
                Kind::Rusher => {
                    if !stunned {
                        e.vel.x = dirx * (165.0 + wave * 6.0).min(300.0);
                    }
                }
                Kind::Imp => {
                    if !stunned {
                        e.vel.x = dirx * (250.0 + wave * 4.0).min(340.0);
                        e.cd -= dt;
                        if e.cd <= 0.0 && e.on_ground {
                            e.vel.y = -520.0;
                            e.cd = rnd(0.8, 1.6);
                        }
                    }
                }
                Kind::Splitter => {
                    if !stunned {
                        e.vel.x = dirx * 105.0;
                    }
                }
                Kind::Jumper => {
                    if e.on_ground && !stunned {
                        e.vel.x = 0.0;
                        e.cd -= dt;
                        if e.cd <= 0.0 && e.wind <= 0.0 {
                            set_wind(e, 0.35);
                        }
                        if e.wind > 0.0 {
                            e.wind -= dt;
                            if e.wind <= 0.0 {
                                e.vel = vec2(dirx * 340.0, -720.0);
                                e.on_ground = false;
                                e.cd = rnd(0.9, 1.5);
                            }
                        }
                    }
                }
                Kind::Shooter => {
                    let dist = to_p.abs();
                    if e.wind <= 0.0 && !stunned {
                        e.vel.x = if dist > 480.0 {
                            dirx * 95.0
                        } else if dist < 320.0 {
                            -dirx * 95.0
                        } else {
                            0.0
                        };
                    } else {
                        e.vel.x = 0.0;
                    }
                    e.cd -= dt;
                    if e.cd <= 0.0 && e.wind <= 0.0 && !stunned {
                        set_wind(e, 0.7);
                        e.cd = 2.4;
                    }
                    if e.wind > 0.0 {
                        e.wind -= dt;
                        if e.wind <= 0.0 {
                            let from = ec - vec2(0.0, 6.0);
                            let a = (pc - from).y.atan2((pc - from).x);
                            ev.push(bullet(from, a, 460.0, 10.0));
                        }
                    }
                }
                Kind::Flyer => {
                    if e.aux > 0.0 {
                        e.aux -= dt;
                        e.pos += e.vel * dt;
                        if e.pos.y > FLOOR - 4.0 {
                            e.pos.y = FLOOR - 4.0;
                        }
                    } else if e.wind > 0.0 {
                        e.wind -= dt;
                        if e.wind <= 0.0 {
                            e.vel = (pc - ec).normalize_or_zero() * 620.0;
                            e.aux = 0.7;
                        }
                    } else {
                        let tx = pc.x + (e.t * 1.3).sin() * 220.0;
                        let ty = (pc.y - 190.0).max(120.0) + (e.t * 2.1).sin() * 20.0;
                        e.pos.x += ((tx - e.pos.x) * 1.6).clamp(-220.0, 220.0) * dt;
                        e.pos.y += ((ty - e.pos.y) * 1.6).clamp(-220.0, 220.0) * dt;
                        e.cd -= dt;
                        if e.cd <= 0.0 {
                            set_wind(e, 0.5);
                            e.cd = rnd(2.0, 3.0);
                        }
                    }
                }
                Kind::Bomber => {
                    if e.wind > 0.0 {
                        e.vel.x = 0.0;
                        e.wind -= dt;
                        if e.wind <= 0.0 {
                            e.dead = true;
                            ev.push(Ev::Explode(ec, 120.0));
                        }
                    } else if !stunned {
                        e.vel.x = dirx * (235.0 + wave * 4.0).min(320.0);
                        if (pc - ec).length() < 95.0 {
                            set_wind(e, 0.42);
                        }
                    }
                }
                Kind::Brute => {
                    match e.mode {
                        0 => {
                            e.vel.x = dirx * 72.0;
                            e.cd -= dt;
                            if e.cd <= 0.0 && to_p.abs() < 560.0 {
                                e.mode = 1;
                                set_wind(e, 0.8);
                            }
                        }
                        1 => {
                            e.vel.x = 0.0;
                            e.face = dirx;
                            e.wind -= dt;
                            if e.wind <= 0.0 {
                                e.mode = 2;
                                e.aux = 0.95;
                            }
                        }
                        2 => {
                            e.vel.x = e.face * 580.0;
                            e.aux -= dt;
                            if (e.t * 30.0) as i32 % 3 == 0 {
                                ev.push(Ev::Dust(e.pos, 1));
                            }
                            if e.pos.x < 60.0 || e.pos.x > ARENA - 60.0 {
                                e.aux = 0.0;
                                e.mode = 3;
                                e.aux2 = 1.7; // crashed into the wall: long dizzy
                                e.stun = 1.7;
                                ev.push(Ev::Shake(14.0));
                                ev.push(Ev::Dust(e.pos, 8));
                            } else if e.aux <= 0.0 {
                                e.mode = 3;
                                e.aux2 = 0.9;
                            }
                        }
                        _ => {
                            e.vel.x = 0.0;
                            e.aux2 -= dt;
                            if e.aux2 <= 0.0 {
                                e.mode = 0;
                                e.cd = rnd(1.8, 3.0);
                            }
                        }
                    }
                }
                Kind::Guard => {
                    e.aux2 -= dt;
                    if e.mode == 0 && e.aux2 <= 0.0 && e.stun <= 0.0 {
                        e.face = dirx;
                        e.aux2 = 0.85;
                    }
                    match e.mode {
                        0 => {
                            e.vel.x = if e.stun > 0.0 || stunned { 0.0 } else { dirx * 105.0 };
                            e.cd -= dt;
                            if e.cd <= 0.0 && e.stun <= 0.0 && to_p.abs() < 190.0 {
                                e.mode = 1;
                                set_wind(e, 0.45);
                                e.face = dirx;
                            }
                        }
                        1 => {
                            e.vel.x = 0.0;
                            e.wind -= dt;
                            if e.wind <= 0.0 {
                                e.mode = 2;
                                e.aux = 0.22;
                            }
                        }
                        _ => {
                            e.vel.x = e.face * 500.0;
                            e.aux -= dt;
                            if e.aux <= 0.0 {
                                e.mode = 0;
                                e.cd = rnd(1.5, 2.6);
                                e.aux2 = 0.0;
                            }
                        }
                    }
                }
                Kind::Phantom => {
                    e.face = dirx;
                    match e.mode {
                        0 => {
                            let dist = to_p.abs();
                            e.vel.x = if dist > 280.0 { dirx * 90.0 } else { 0.0 };
                            e.cd -= dt;
                            if e.cd <= 0.0 {
                                e.mode = 1;
                                set_wind(e, 0.65);
                                let side = if rnd(0.0, 1.0) < 0.5 { 1.0 } else { -1.0 };
                                e.tx = (pc.x + side * rnd(70.0, 110.0)).clamp(40.0, ARENA - 40.0);
                            }
                        }
                        1 => {
                            e.vel.x = 0.0;
                            e.wind -= dt;
                            if e.wind <= 0.0 {
                                ev.push(Ev::Fx(Fx::ring(ec, 4.0, 50.0, 4.0, 0.25, e.kind.color().0)));
                                e.pos = vec2(e.tx, pf.y.min(FLOOR));
                                e.vel = Vec2::ZERO;
                                ev.push(Ev::Fx(Fx::ring(e.center(), 4.0, 60.0, 4.0, 0.3, e.kind.color().0)));
                                e.mode = 2;
                                set_wind(e, 0.3);
                            }
                        }
                        _ => {
                            e.vel.x = 0.0;
                            e.wind -= dt;
                            if e.wind <= 0.0 {
                                ev.push(Ev::Strike(e.center(), dirx, 16.0));
                                e.mode = 0;
                                e.cd = rnd(1.8, 2.8);
                            }
                        }
                    }
                }
                Kind::Warden => ai_warden(e, dt, pc, &mut ev),
                Kind::Eye => ai_eye(e, dt, pc, &mut ev),
            }
            // movement
            if e.kind.flying() {
                e.pos += e.kvel * dt;
                e.pos.x = e.pos.x.clamp(20.0, ARENA - 20.0);
            } else {
                e.vel.y += GRAV * dt;
                let prev_y = e.pos.y;
                e.pos.x += (e.vel.x + e.kvel.x) * dt;
                e.pos.y += e.vel.y * dt;
                let mut v = e.vel;
                e.on_ground = land(&mut e.pos, &mut v, prev_y, false, e.size.x / 2.0);
                e.vel.y = v.y;
            }
        }
        let mut shot = false;
        for x in ev {
            match x {
                Ev::Shot(p) => {
                    shot = true;
                    self.projs.push(p);
                }
                Ev::Spawn(k, pos) => {
                    let mut e = make_enemy(k, pos.x, self.wave);
                    e.pos = pos;
                    if k == Kind::Imp {
                        e.vel = vec2(rnd(-240.0, 240.0), -430.0);
                        e.on_ground = false;
                    }
                    self.fxs.push(Fx::ring(e.center(), 4.0, 46.0, 4.0, 0.3, k.color().0));
                    self.fxs.push(Fx::glow(e.center(), 6.0, 38.0, 0.25, k.color().0));
                    self.enemies.push(e);
                }
                Ev::Explode(pos, r) => self.explode(pos, r, 40.0, true),
                Ev::Slam(x) => {
                    let base = vec2(x, FLOOR);
                    self.add_shake(20.0);
                    self.hitstop = self.hitstop.max(0.05);
                    self.dust(base, 18, 3.0);
                    self.streaks(base - vec2(0.0, 6.0), vec2(0.0, -1.0), 1.2, 22, 620.0, col(255, 190, 120));
                    self.fxs.push(Fx::ring(base - vec2(0.0, 4.0), 10.0, 220.0, 8.0, 0.45, col(255, 120, 60)));
                    self.fxs.push(Fx::glow(base - vec2(0.0, 6.0), 14.0, 90.0, 0.22, col(255, 160, 80)));
                    let enraged = self.enemies.iter().any(|e| e.kind == Kind::Warden && e.phase > 0);
                    let speeds: &[f32] = if enraged { &[470.0, 310.0] } else { &[440.0] };
                    for &sp in speeds {
                        for d in [-1.0f32, 1.0] {
                            let mut p = Proj::bullet(base, vec2(d * sp, 0.0), 2.4, false);
                            p.shape = 1;
                            p.dmg = 18.0;
                            self.projs.push(p);
                        }
                    }
                    self.audio.play(S_KILL, 0.8);
                }
                Ev::Beam(from, ang) => {
                    let d = vec2(ang.cos(), ang.sin());
                    let pc = self.p.center();
                    let t = (pc - from).dot(d).max(0.0);
                    let closest = from + d * t;
                    if (pc - closest).length() < 30.0 {
                        self.hurt_player(26.0, from.x);
                    }
                    self.add_shake(3.0);
                }
                Ev::Strike(pos, face, dmg) => {
                    let ang = if face >= 0.0 { 0.0 } else { std::f32::consts::PI };
                    self.swing = -self.swing;
                    self.fxs.push(Fx::slash(ang, 90.0, 1.0, self.swing, col(200, 160, 255)));
                    self.streaks(pos, vec2(face, 0.0), 0.8, 10, 500.0, col(220, 190, 255));
                    let pc = self.p.center();
                    if (pc - pos).length() < 100.0 && ((pc.x - pos.x) * face >= -10.0) {
                        self.hurt_player(dmg, pos.x);
                    }
                    self.audio.play(S_SLASH, 0.5);
                }
                Ev::Say(p, s, c, sz) => self.popup(p, s, c, sz),
                Ev::Fx(f) => self.fxs.push(f),
                Ev::Shake(v) => self.add_shake(v),
                Ev::Dust(p, n) => self.dust(p, n, 1.4),
            }
        }
        if shot {
            self.audio.play(S_SHOOT, 0.35);
        }
    }

    pub fn explode(&mut self, pos: Vec2, radius: f32, dmg: f32, hurts_player: bool) {
        let c = col(255, 170, 60);
        self.fxs.push(Fx::glow(pos, 16.0, radius * 0.9, 0.28, c));
        self.fxs.push(Fx::ring(pos, 10.0, radius * 1.4, 9.0, 0.4, c));
        self.fxs.push(Fx::ring(pos, 6.0, radius * 0.9, 5.0, 0.3, WHITE));
        self.streaks(pos, Vec2::ZERO, 0.0, 26, 760.0, col(255, 230, 160));
        self.embers(pos, c, 16);
        self.dust(pos + vec2(0.0, 20.0), 8, 2.0);
        self.add_shake(12.0);
        self.hitstop = self.hitstop.max(0.05);
        self.audio.play(S_KILL, 0.8);
        self.audio.play(S_SPLAT, 0.5);
        let mut hits = vec![];
        for (i, e) in self.enemies.iter().enumerate() {
            if !e.dead && (e.center() - pos).length() < radius * 1.2 + e.size.x * 0.5 {
                hits.push(i);
            }
        }
        for i in hits {
            let d = (self.enemies[i].center() - pos).normalize_or_zero();
            self.damage_enemy_ex(i, dmg, d, 520.0, false, true);
        }
        if hurts_player && (self.p.center() - pos).length() < radius * 0.72 {
            self.hurt_player(22.0, pos.x);
        }
        let mut gone = vec![];
        for (i, p) in self.projs.iter().enumerate() {
            if !p.friendly && p.shape != 1 && (p.pos - pos).length() < radius * 1.2 {
                gone.push(i);
            }
        }
        for &i in gone.iter().rev() {
            let at = self.projs[i].pos;
            self.projs.swap_remove(i);
            self.streaks(at, Vec2::ZERO, 0.0, 4, 220.0, col(255, 220, 140));
        }
    }

    pub fn add_burst(&mut self, v: f32) {
        let was = self.burst;
        let gain = v * (1.0 + 0.5 * self.rank(Hunger) as f32);
        self.burst = (self.burst + gain).min(100.0);
        if was < 100.0 && self.burst >= 100.0 {
            let c = self.p.center();
            self.popup(self.p.pos - vec2(0.0, 100.0), "VOID BURST READY [Q]".to_string(), col(255, 90, 255), 30.0);
            self.fxs.push(Fx::ring(c, 10.0, 130.0, 6.0, 0.5, col(255, 90, 255)));
            self.audio.play(S_UPGRADE, 0.5);
        }
    }

    pub fn void_burst(&mut self) {
        self.burst = 0.0;
        let c = self.p.center();
        let violet = col(240, 110, 255);
        self.p.invuln = self.p.invuln.max(0.8);
        self.fxs.push(Fx::ring(c, 20.0, 640.0, 16.0, 0.6, WHITE));
        self.fxs.push(Fx::ring(c, 10.0, 480.0, 10.0, 0.5, violet));
        self.fxs.push(Fx::ring(c, 6.0, 320.0, 8.0, 0.4, col(120, 235, 255)));
        self.fxs.push(Fx::glow(c, 30.0, 260.0, 0.35, violet));
        self.streaks(c, Vec2::ZERO, 0.0, 46, 1100.0, WHITE);
        self.embers(c, violet, 30);
        self.flash = Color::new(1.0, 0.9, 1.0, 0.55);
        self.punch = self.punch.max(0.08);
        self.add_shake(28.0);
        self.hitstop = self.hitstop.max(0.18);
        self.audio.play(S_UPGRADE, 1.0);
        self.audio.play(S_KILL, 1.0);
        let mut hits = vec![];
        for (i, e) in self.enemies.iter().enumerate() {
            if !e.dead && (e.center() - c).length() < 640.0 {
                hits.push(i);
            }
        }
        for i in hits {
            let d = (self.enemies[i].center() - c).normalize_or_zero();
            self.damage_enemy_ex(i, 85.0, d, 900.0, true, true);
        }
        let mut gone = vec![];
        for (i, p) in self.projs.iter().enumerate() {
            if !p.friendly && (p.pos - c).length() < 640.0 {
                gone.push(i);
            }
        }
        for &i in gone.iter().rev() {
            let at = self.projs[i].pos;
            self.projs.swap_remove(i);
            self.streaks(at, Vec2::ZERO, 0.0, 5, 300.0, violet);
        }
    }

    pub fn nova(&mut self, pos: Vec2, radius: f32, dmg: f32) {
        let c = col(100, 230, 255);
        self.fxs.push(Fx::ring(pos, 8.0, radius, 8.0, 0.35, c));
        self.fxs.push(Fx::ring(pos, 4.0, radius * 0.7, 4.0, 0.25, WHITE));
        self.fxs.push(Fx::glow(pos, 10.0, radius * 0.5, 0.2, c));
        self.streaks(pos, Vec2::ZERO, 0.0, 16, 600.0, col(160, 240, 255));
        self.add_shake(6.0);
        let mut hits = vec![];
        for (i, e) in self.enemies.iter().enumerate() {
            if !e.dead && (e.center() - pos).length() < radius + e.size.x * 0.5 {
                hits.push(i);
            }
        }
        for i in hits {
            let d = (self.enemies[i].center() - pos).normalize_or_zero();
            self.damage_enemy_ex(i, dmg, d, 600.0, false, true);
        }
    }

    pub fn chain_lightning(&mut self, from: Vec2, skip: &[usize], dmg: f32, jumps: usize) {
        let mut at = from;
        let mut used: Vec<usize> = skip.to_vec();
        for _ in 0..jumps {
            let mut best: Option<(usize, f32)> = None;
            for (i, e) in self.enemies.iter().enumerate() {
                if e.dead || used.contains(&i) {
                    continue;
                }
                let d = (e.center() - at).length();
                if d < 300.0 && best.map_or(true, |b| d < b.1) {
                    best = Some((i, d));
                }
            }
            let Some((i, _)) = best else { break };
            used.push(i);
            let to = self.enemies[i].center();
            self.fxs.push(Fx::bolt(at, to, 2.0, 0.18, col(120, 200, 255)));
            self.fxs.push(Fx::glow(to, 4.0, 26.0, 0.14, col(150, 220, 255)));
            let d = (to - at).normalize_or_zero();
            self.damage_enemy_ex(i, dmg, d, 120.0, false, true);
            at = to;
        }
    }

    pub fn update_blades(&mut self, dt: f32) {
        let _ = dt;
        let n = 2 * self.rank(Orbit) as usize;
        if n == 0 {
            return;
        }
        let c = self.p.center();
        let rad = 64.0 + if n > 4 { 12.0 } else { 0.0 };
        let mut hits: Vec<(usize, Vec2)> = vec![];
        let mut cut: Vec<usize> = vec![];
        for k in 0..n {
            let a = self.time * 7.0 + k as f32 * std::f32::consts::TAU / n as f32;
            let bp = c + vec2(a.cos(), a.sin()) * rad;
            for (i, e) in self.enemies.iter().enumerate() {
                if e.dead || e.orb_cd > 0.0 {
                    continue;
                }
                let r = e.rect();
                if Rect::new(r.x - 14.0, r.y - 14.0, r.w + 28.0, r.h + 28.0).contains(bp) && !hits.iter().any(|h| h.0 == i) {
                    hits.push((i, vec2(-a.sin(), a.cos())));
                }
            }
            for (i, p) in self.projs.iter().enumerate() {
                if !p.friendly && p.shape != 1 && (p.pos - bp).length() < 20.0 {
                    cut.push(i);
                }
            }
        }
        cut.sort_unstable();
        cut.dedup();
        for &i in cut.iter().rev() {
            let at = self.projs[i].pos;
            self.projs.swap_remove(i);
            self.streaks(at, Vec2::ZERO, 0.0, 5, 260.0, col(120, 255, 255));
        }
        for (i, d) in hits {
            self.enemies[i].orb_cd = 0.3;
            let dmg = 13.0 * (1.0 + 0.25 * self.rank(Heavy) as f32);
            self.damage_enemy_ex(i, dmg, d, 220.0, false, true);
        }
    }

    pub fn update_orbs(&mut self, dt: f32) {
        let pc = self.p.center();
        let mut heal = 0.0;
        for o in self.orbs.iter_mut() {
            o.life -= dt;
            let d = pc - o.pos;
            let dist = d.length();
            if dist < 190.0 {
                o.vel += d / dist.max(1.0) * 2200.0 * dt;
                o.vel *= (1.0 - 3.0 * dt).max(0.0);
            } else {
                o.vel.y += GRAV * 0.5 * dt;
            }
            o.pos += o.vel * dt;
            if o.pos.y > FLOOR - 6.0 {
                o.pos.y = FLOOR - 6.0;
                o.vel.y *= -0.45;
                o.vel.x *= 0.8;
            }
            if dist < 24.0 {
                heal += 10.0;
                o.life = 0.0;
            }
        }
        if heal > 0.0 {
            self.p.hp = (self.p.hp + heal).min(self.p.max_hp);
            self.fxs.push(Fx::ring(pc, 6.0, 50.0, 3.0, 0.3, col(90, 255, 130)));
            self.audio.play(S_CHIME, 0.35);
            self.popup(self.p.pos - vec2(0.0, 70.0), "+HP".to_string(), col(90, 255, 130), 22.0);
        }
        self.orbs.retain(|o| o.life > 0.0);
    }

    pub fn update_projs(&mut self, dt: f32) {
        let pr = self.p.rect();
        let mut hurt: Option<(f32, f32)> = None;
        let mut hits: Vec<(usize, Vec2, f32)> = vec![];
        let mut trail: Vec<(Vec2, u8, bool)> = vec![];
        let mut pops: Vec<Vec2> = vec![];
        let mut marks: Vec<(usize, u32)> = vec![];
        for pj in self.projs.iter_mut() {
            pj.life -= dt;
            pj.pos += pj.vel * dt;
            trail.push((pj.pos, pj.shape, pj.friendly));
            if pj.friendly {
                for (i, e) in self.enemies.iter().enumerate() {
                    let r = e.rect();
                    if !e.dead && Rect::new(r.x - pj.r, r.y - pj.r, r.w + pj.r * 2.0, r.h + pj.r * 2.0).contains(pj.pos) {
                        if pj.pierce {
                            if e.last_dash != pj.id {
                                hits.push((i, pj.vel.normalize_or_zero(), pj.dmg));
                                marks.push((i, pj.id));
                            }
                            continue;
                        }
                        hits.push((i, pj.vel.normalize_or_zero(), pj.dmg));
                        pj.life = 0.0;
                        break;
                    }
                }
            } else {
                let hit = if pj.shape == 1 {
                    Rect::new(pj.pos.x - 18.0, FLOOR - 42.0, 36.0, 42.0).overlaps(&pr)
                } else {
                    Rect::new(pr.x - pj.r, pr.y - pj.r, pr.w + pj.r * 2.0, pr.h + pj.r * 2.0).contains(pj.pos)
                };
                if hit {
                    hurt = Some((pj.dmg, pj.pos.x - pj.vel.x.signum() * 10.0));
                    if pj.shape != 1 {
                        pj.life = 0.0;
                    }
                }
            }
            if pj.shape == 1 {
                if pj.pos.x < 0.0 || pj.pos.x > ARENA {
                    pj.life = 0.0;
                }
            } else if pj.pos.y > FLOOR || pj.pos.x < 0.0 || pj.pos.x > ARENA || pj.pos.y < -200.0 {
                pj.life = 0.0;
                pops.push(pj.pos);
            }
        }
        for (pos, shape, friendly) in trail {
            if shape == 1 {
                self.dust(vec2(pos.x, FLOOR), 1, 0.3);
                self.part(pos - vec2(0.0, 4.0), vec2(rnd(-40.0, 40.0), rnd(-260.0, -80.0)), rnd(0.15, 0.3), 2.2, col(255, 190, 90), 1, false, 3.0);
            } else if shape == 3 {
                self.part(pos + vec2(rnd(-30.0, 30.0), rnd(-30.0, 30.0)), Vec2::ZERO, 0.25, 3.5, col(255, 225, 120), 3, false, 0.0);
            } else if friendly {
                self.part(pos, Vec2::ZERO, 0.18, 2.5, col(255, 240, 200), 3, false, 0.0);
            } else {
                self.part(pos, vec2(rnd(-20.0, 20.0), rnd(-20.0, 20.0)), 0.3, 4.5, if shape == 2 { col(255, 90, 220) } else { col(90, 240, 255) }, 3, false, 2.0);
            }
        }
        for pos in pops {
            self.streaks(pos, Vec2::ZERO, 0.0, 5, 240.0, col(120, 255, 255));
        }
        self.projs.retain(|p| p.life > 0.0);
        for (i, id) in marks {
            self.enemies[i].last_dash = id;
        }
        for (i, d, dmg) in hits {
            self.damage_enemy_ex(i, dmg, d, if dmg > 25.0 { 380.0 } else { 200.0 }, false, dmg < 20.0);
        }
        if let Some((d, x)) = hurt {
            self.hurt_player(d, x);
        }
    }

    // ---------- drawing ----------

    pub fn draw_enemy(&self, e: &Enemy, cx: f32, shy: f32) {
        if e.elite {
            let c = e.center() + vec2(-cx, shy);
            let radius = e.size.max_element() * 0.65;
            draw_poly_lines(c.x, c.y, 6, radius, self.time * 55.0, 2.0, col(255, 185, 75));
        }
        let feet = vec2(e.pos.x - cx, e.pos.y + shy);
        if e.marked > 0.0 {
            let top = feet.y - e.size.y - 16.0;
            draw_poly_lines(feet.x, top, 4, 8.0, 0.0, 3.0, Weapon::Rail.color());
            draw_circle(feet.x, top, 2.5, WHITE);
        }
        let hit = e.flash > 0.0;
        let kind = e.kind;
        let toward = if self.p.pos.x >= e.pos.x { 1.0 } else { -1.0 };
        let face = if matches!(kind, Kind::Guard) || (kind == Kind::Brute && e.mode >= 1 && e.mode <= 2) { e.face } else { toward };
        let (mut c, mut g) = kind.color();
        let fast = (e.wind * if kind == Kind::Bomber { 36.0 } else { 20.0 }) as i32 % 2 == 0;
        let tele = e.wind > 0.0 && fast;
        if hit {
            c = WHITE;
            g = WHITE;
        } else if tele {
            c = col(255, 255, 90);
            g = col(255, 255, 0);
        }
        let shadow_y = if kind.flying() { FLOOR + shy } else { feet.y };
        let height_fade = if kind.flying() { (1.0 - (FLOOR - e.pos.y) / 500.0).clamp(0.1, 1.0) } else { 1.0 };
        let sw = if kind == Kind::Warden { 70.0 } else { e.size.x * 0.8 };
        draw_ellipse(feet.x, shadow_y, sw * height_fade, 4.0, 0.0, Color::new(0.0, 0.0, 0.0, 0.4 * height_fade));
        let airborne = !e.on_ground || e.kvel.length() > 120.0;
        let eye = col(255, 255, 120);
        let top;
        match kind {
            Kind::Rusher => {
                let mut pose = if airborne { air_pose(if e.vel.y < 0.0 { 0 } else { 2 }) } else { run_pose(seq(e.t, 10.0)) };
                if !airborne {
                    pose.lean += 18.0;
                    pose.arms = [[75.0, 85.0], [85.0, 95.0]];
                }
                let f = draw_figure(feet, face, 0.0, &pose, &RIG_RUSHER, c, g);
                draw_circle(f.head.x + face * 2.5, f.head.y - 1.0, 1.7, eye);
                draw_line(f.head.x - 3.0, f.head.y - 5.0, f.head.x - 5.0, f.head.y - 11.0, 2.0, c);
                draw_line(f.head.x + 3.0, f.head.y - 5.0, f.head.x + 5.0, f.head.y - 11.0, 2.0, c);
                top = f.head.y - 11.0;
            }
            Kind::Imp => {
                let pose = if airborne { air_pose(if e.vel.y < 0.0 { 0 } else { 2 }) } else { run_pose(seq(e.t, 16.0)) };
                let f = draw_figure(feet, face, 0.0, &pose, &RIG_IMP, c, g);
                draw_circle(f.head.x + face * 1.6, f.head.y - 0.5, 1.2, col(40, 60, 0));
                draw_line(f.head.x - 2.0, f.head.y - 3.5, f.head.x - 3.5, f.head.y - 8.0, 1.6, c);
                draw_line(f.head.x + 2.0, f.head.y - 3.5, f.head.x + 3.5, f.head.y - 8.0, 1.6, c);
                top = f.head.y - 8.0;
            }
            Kind::Splitter => {
                let pose = if airborne { air_pose(1) } else { run_pose(seq(e.t, 6.0)) };
                let f = draw_figure(feet, face, 0.0, &pose, &RIG_BLOB, c, g);
                let pulse = 1.0 + 0.12 * (e.t * 8.0).sin();
                let mid = (f.neck + feet) * 0.5 - vec2(0.0, 4.0);
                let mut gl = g;
                gl.a = 0.35;
                draw_circle(mid.x, mid.y, 10.0 * pulse, gl);
                for k in 0..3 {
                    let a = e.t * 2.0 + k as f32 * 2.1;
                    draw_circle(mid.x + a.cos() * 4.0, mid.y + a.sin() * 4.0, 2.4, if hit { WHITE } else { col(220, 255, 200) });
                }
                draw_circle(f.head.x + face * 3.0, f.head.y - 1.0, 2.2, col(20, 60, 20));
                top = f.head.y - 11.0;
            }
            Kind::Jumper => {
                let pose = if !e.on_ground {
                    air_pose(if e.vel.y < 0.0 { 0 } else { 2 })
                } else if e.wind > 0.0 {
                    crouch_pose(2)
                } else {
                    crouch_pose(seq(e.t, 4.0).min(1))
                };
                let f = draw_figure(feet, face, 0.0, &pose, &RIG_JUMPER, c, g);
                draw_circle(f.head.x + face * 2.5, f.head.y - 1.0, 1.7, eye);
                for k in -1..=1 {
                    let hx = f.head.x + k as f32 * 3.5;
                    draw_line(hx, f.head.y - 5.0, hx + k as f32 * 1.5, f.head.y - 10.0, 1.8, c);
                }
                top = f.head.y - 10.0;
            }
            Kind::Flyer => {
                let ctr = e.center();
                let ctr = vec2(ctr.x - cx, ctr.y + shy);
                draw_bat(ctr, e.t, e.aux > 0.0, face, c, g);
                top = ctr.y - 30.0;
            }
            Kind::Bomber => {
                let pose = if airborne { air_pose(1) } else { run_pose(seq(e.t, 14.0)) };
                let f = draw_figure(feet, face, 0.0, &pose, &RIG_JUMPER, c, g);
                draw_circle(f.head.x + face * 2.5, f.head.y - 1.0, 1.7, eye);
                let b = f.neck + vec2(-face * 3.0, 6.0);
                let pulse = if e.wind > 0.0 { 1.0 + 0.3 * (e.t * 40.0).sin() } else { 1.0 + 0.1 * (e.t * 9.0).sin() };
                draw_circle(b.x, b.y, 11.0 * pulse, Color::new(1.0, 0.3, 0.1, 0.3));
                draw_circle(b.x, b.y, 7.0 * pulse, if hit { WHITE } else { col(40, 10, 10) });
                draw_circle_lines(b.x, b.y, 7.0 * pulse, 2.0, c);
                draw_line(b.x, b.y - 6.0, b.x + 2.0, b.y - 11.0, 1.5, col(255, 220, 120));
                draw_circle(b.x + 2.0, b.y - 11.0, 2.0 + (e.t * 30.0).sin().abs() * 1.5, col(255, 240, 160));
                top = f.head.y - 8.0;
            }
            Kind::Shooter => {
                let mut pose = if airborne {
                    air_pose(1)
                } else if e.vel.x.abs() > 1.0 {
                    run_pose(seq(e.t, 5.0))
                } else {
                    idle_pose(seq(e.t, 3.0))
                };
                let pc = self.p.center();
                let from_w = e.center() - vec2(0.0, 6.0);
                let d = (pc - from_w).normalize_or_zero();
                let aiming = e.wind > 0.0 || e.cd > 1.9;
                if aiming {
                    let a = (d.x * face).atan2(d.y).to_degrees();
                    pose.arms[1] = [a, a];
                    pose.lean = 4.0;
                }
                let f = draw_figure(feet, face, 0.0, &pose, &RIG_SHOOTER, c, g);
                draw_circle(f.head.x + face * 2.5, f.head.y - 1.0, 1.7, eye);
                let gd = if aiming { d } else { vec2(face, 0.3).normalize() };
                let tip = f.hand_front + gd * 16.0;
                draw_line(f.hand_front.x, f.hand_front.y, tip.x, tip.y, 4.0, col(220, 240, 255));
                if e.wind > 0.0 {
                    let to = vec2(pc.x - cx, pc.y + shy);
                    draw_line(tip.x, tip.y, to.x, to.y, 1.5, Color::new(1.0, 0.2, 0.2, 0.55));
                    draw_circle(tip.x, tip.y, 4.0 + (1.0 - e.wind / 0.7) * 6.0, Color::new(1.0, 0.3, 0.3, 0.7));
                }
                top = f.head.y - 8.0;
            }
            Kind::Brute => {
                let mut pose = match e.mode {
                    1 => crouch_pose(2),
                    2 => {
                        let mut p = run_pose(seq(e.t, 16.0));
                        p.lean += 28.0;
                        p
                    }
                    3 => {
                        let mut p = idle_pose(seq(e.t, 2.0));
                        p.lean = -14.0;
                        p.arms = [[10.0, 20.0], [12.0, 22.0]];
                        p
                    }
                    _ => run_pose(seq(e.t, 5.0)),
                };
                if e.mode == 0 {
                    pose.lean += 8.0;
                }
                let f = draw_figure(feet, face, 0.0, &pose, &RIG_BRUTE, c, g);
                draw_circle(f.head.x + face * 3.5, f.head.y - 1.0, 2.6, if e.mode == 3 { col(120, 120, 120) } else { col(255, 60, 40) });
                for s in [-1.0f32, 1.0] {
                    draw_line(f.head.x + s * 6.0, f.head.y - 7.0, f.head.x + s * 12.0, f.head.y - 18.0, 4.0, c);
                }
                if e.mode == 3 {
                    for k in 0..3 {
                        let a = e.t * 6.0 + k as f32 * 2.1;
                        draw_circle(f.head.x + a.cos() * 14.0, f.head.y - 16.0 + a.sin() * 3.0, 2.0, col(255, 240, 120));
                    }
                }
                top = f.head.y - 18.0;
            }
            Kind::Guard => {
                let mut pose = if e.vel.x.abs() > 1.0 && e.mode == 0 { run_pose(seq(e.t, 6.0)) } else { idle_pose(seq(e.t, 3.0)) };
                match e.mode {
                    1 => pose = attack_pose(0),
                    2 => pose = attack_pose(2),
                    _ => {}
                }
                let f = draw_figure(feet, face, 0.0, &pose, &RIG_SHOOTER, c, g);
                draw_circle(f.head.x + face * 2.5, f.head.y - 1.0, 1.7, eye);
                // shield
                let up = e.stun > 0.0;
                let sx = feet.x + face * if up { 10.0 } else { 20.0 };
                let (y0, y1) = if up { (feet.y - 16.0, feet.y - 2.0) } else { (feet.y - 58.0, feet.y - 2.0) };
                let sc = if up { Color::new(0.5, 0.6, 0.9, 0.5) } else { col(170, 210, 255) };
                draw_line(sx, y0, sx + face * 2.0, y1, 12.0, Color::new(0.3, 0.5, 1.0, 0.25));
                draw_line(sx, y0, sx + face * 2.0, y1, 6.0, sc);
                if !up && !hit {
                    draw_line(sx + face * 1.0, y0 + 4.0, sx + face * 1.0, y1 - 4.0, 2.0, WHITE);
                }
                top = f.head.y - 10.0;
            }
            Kind::Phantom => {
                let a = match e.mode {
                    1 => 0.25 + 0.2 * (e.t * 40.0).sin().abs(),
                    _ => 0.85,
                };
                let mut cc = c;
                cc.a = a;
                let mut gg = g;
                gg.a = a;
                let pose = if e.mode == 2 { attack_pose(0) } else { idle_pose(seq(e.t, 4.0)) };
                let f = draw_figure(feet, face, 0.0, &pose, &RIG_PLAYER, cc, gg);
                draw_circle(f.head.x + face * 2.5, f.head.y - 1.0, 1.8, WHITE);
                if e.mode == 1 {
                    // destination marker
                    let mx = e.tx - cx;
                    let mut mk = col(190, 150, 255);
                    mk.a = 0.5 + 0.4 * (e.t * 30.0).sin().abs();
                    draw_line(mx, FLOOR + shy - 60.0, mx, FLOOR + shy, 2.0, mk);
                    draw_circle_lines(mx, FLOOR + shy - 2.0, 16.0 * (e.wind / 0.65).max(0.2), 2.0, mk);
                }
                top = f.head.y - 8.0;
            }
            Kind::Warden => {
                let enraged = e.phase > 0;
                if enraged && !hit && !tele {
                    c = col(255, 90, 60);
                    g = col(255, 30, 0);
                }
                let mut pose = match e.mode {
                    1 | 6 => {
                        let mut p = idle_pose(seq(e.t, 3.0));
                        p.arms = [[165.0, 175.0], [175.0, 170.0]];
                        p.lean = -6.0;
                        p
                    }
                    2 => crouch_pose(2),
                    3 => air_pose(if e.vel.y < 0.0 { 0 } else { 2 }),
                    4 => {
                        let mut p = attack_pose(0);
                        p.lean = -14.0;
                        p
                    }
                    5 => {
                        let mut p = run_pose(seq(e.t, 14.0));
                        p.lean += 22.0;
                        p
                    }
                    _ => {
                        if e.vel.x.abs() > 1.0 {
                            run_pose(seq(e.t, 3.5))
                        } else {
                            idle_pose(seq(e.t, 2.5))
                        }
                    }
                };
                if e.mode == 0 {
                    pose.lean += 6.0;
                }
                let aura = 0.12 + 0.07 * (e.t * if enraged { 9.0 } else { 3.0 }).sin();
                let mid = vec2(feet.x, feet.y - 76.0);
                draw_circle(mid.x, mid.y, 96.0, Color::new(g.r, g.g, g.b, aura));
                let f = draw_figure(feet, face, 0.0, &pose, &RIG_BOSS, c, g);
                // crown + eyes
                for k in -2..=2 {
                    let kx = f.head.x + k as f32 * 6.0;
                    draw_line(kx, f.head.y - 14.0, kx + k as f32 * 2.0, f.head.y - 30.0 + (k as f32).abs() * 4.0, 4.0, c);
                }
                draw_circle(f.head.x + face * 5.0, f.head.y - 2.0, 4.0, if enraged { col(255, 255, 255) } else { eye });
                // chest core
                let core = (f.neck + feet) * 0.5 + vec2(0.0, -10.0);
                draw_circle(core.x, core.y, 12.0 + 3.0 * (e.t * 6.0).sin(), Color::new(g.r, g.g, g.b, 0.35));
                draw_circle(core.x, core.y, 6.0, WHITE);
                top = f.head.y - 30.0;
            }
            Kind::Eye => {
                self.draw_eye(e, cx, shy, c, g, hit);
                top = feet.y - 150.0;
            }
        }
        // generic telegraph ring
        let wmax = if e.wmax > 0.0 { e.wmax } else { kind.windmax() };
        if e.wind > 0.0 && wmax > 0.0 && !matches!(kind, Kind::Bomber | Kind::Phantom) {
            let k = (e.wind / wmax).clamp(0.0, 1.0);
            let ec = e.center();
            let (x, y) = (ec.x - cx, ec.y + shy);
            let big = if kind.is_boss() { 3.0 } else { 1.0 };
            let mut rc = col(255, 255, 120);
            rc.a = 0.9 - 0.6 * k;
            draw_circle_lines(x, y, (14.0 + 36.0 * k) * big, 2.5, rc);
            rc.a *= 0.25;
            draw_circle(x, y, (10.0 + 14.0 * (1.0 - k)) * big, rc);
        }
        if e.hp < e.max_hp && !kind.is_boss() {
            let w = 30.0;
            draw_rectangle(feet.x - w / 2.0, top - 8.0, w, 3.0, col(60, 0, 0));
            draw_rectangle(feet.x - w / 2.0, top - 8.0, w * (e.hp / e.max_hp).max(0.0), 3.0, col(255, 60, 60));
        }
    }

    fn draw_eye(&self, e: &Enemy, cx: f32, shy: f32, c: Color, g: Color, hit: bool) {
        let ec = e.center();
        let ctr = vec2(ec.x - cx, ec.y + shy);
        let enraged = e.phase > 0;
        let r = 46.0;
        // tentacles
        for i in 0..7 {
            let base_a = std::f32::consts::PI * (0.15 + 0.7 * i as f32 / 6.0);
            let mut prev = ctr + vec2(base_a.cos(), base_a.sin()) * (r - 6.0);
            for s in 1..=7 {
                let k = s as f32;
                let wob = (e.t * 3.0 + i as f32 * 0.9 + k * 0.6).sin() * k * 2.6;
                let q = prev + vec2(wob * 0.35 + (base_a.cos()) * 3.0, 9.0);
                draw_line(prev.x, prev.y, q.x, q.y, (7.0 - k * 0.7).max(1.5) * 1.0, if hit { WHITE } else { Color::new(g.r, g.g, g.b, 0.85) });
                prev = q;
            }
        }
        let pulse = 1.0 + 0.04 * (e.t * if enraged { 10.0 } else { 4.0 }).sin();
        draw_circle(ctr.x, ctr.y, r * 1.7, Color::new(g.r, g.g, g.b, 0.12));
        draw_circle(ctr.x, ctr.y, r * 1.25 * pulse, Color::new(g.r, g.g, g.b, 0.18));
        draw_circle(ctr.x, ctr.y, r, if hit { WHITE } else { col(14, 6, 24) });
        draw_circle_lines(ctr.x, ctr.y, r, 4.0, c);
        let pc = self.p.center();
        let look = (pc - ec).normalize_or_zero();
        let ip = ctr + look * 14.0;
        let iris = if hit { col(255, 255, 255) } else if enraged { col(255, 60, 60) } else { c };
        draw_circle(ip.x, ip.y, 24.0, Color::new(iris.r, iris.g, iris.b, 0.3));
        draw_circle(ip.x, ip.y, 19.0, iris);
        draw_ellipse(ip.x, ip.y, 5.0, 15.0, 0.0, col(10, 0, 20));
        draw_circle(ip.x - 6.0, ip.y - 7.0, 3.0, Color::new(1.0, 1.0, 1.0, 0.8));
        // telegraphs and beam
        let ang = e.tx;
        let d = vec2(ang.cos(), ang.sin());
        if e.mode == 2 && e.wind > 0.0 {
            let k = (e.wind / e.wmax.max(0.01)).clamp(0.0, 1.0);
            let end = ctr + d * 1700.0;
            draw_line(ctr.x, ctr.y, end.x, end.y, 1.5 + 5.0 * (1.0 - k), Color::new(1.0, 0.2, 0.3, 0.25 + 0.5 * (1.0 - k)));
            draw_circle(ctr.x + d.x * 40.0, ctr.y + d.y * 40.0, 10.0 + 14.0 * (1.0 - k), Color::new(1.0, 0.4, 0.5, 0.6));
        }
        if e.mode == 5 {
            let end = ctr + d * 1700.0;
            let k = (e.aux / 0.45).clamp(0.0, 1.0);
            draw_line(ctr.x, ctr.y, end.x, end.y, 44.0 * k + 6.0, Color::new(1.0, 0.2, 0.6, 0.25));
            draw_line(ctr.x, ctr.y, end.x, end.y, 22.0 * k + 3.0, Color::new(1.0, 0.5, 0.8, 0.8));
            draw_line(ctr.x, ctr.y, end.x, end.y, 9.0 * k + 2.0, WHITE);
            draw_circle(ctr.x + d.x * 40.0, ctr.y + d.y * 40.0, 30.0 * k + 6.0, Color::new(1.0, 0.7, 0.9, 0.7));
        }
        if e.mode == 4 && e.wind > 0.0 {
            let end = ctr + d * 600.0;
            draw_line(ctr.x, ctr.y, end.x, end.y, 3.0, Color::new(1.0, 0.9, 0.2, 0.5));
        }
        if e.mode == 1 {
            draw_circle_lines(ctr.x, ctr.y, r + 8.0 + (e.t * 8.0).sin() * 3.0, 2.5, Color::new(1.0, 0.5, 1.0, 0.6));
        }
    }
}

fn ai_warden(e: &mut Enemy, dt: f32, pc: Vec2, ev: &mut Vec<Ev>) {
    let to_p = pc.x - e.pos.x;
    let dirx = if to_p >= 0.0 { 1.0 } else { -1.0 };
    let enraged = e.hp < e.max_hp * 0.5;
    let spd = if enraged { 0.78 } else { 1.0 };
    if enraged && e.phase == 0 {
        e.phase = 1;
        e.mode = 0;
        e.cd = 0.7;
        e.wind = 0.0;
        ev.push(Ev::Say(e.center() - vec2(0.0, 120.0), "ENRAGED".into(), col(255, 60, 40), 48.0));
        ev.push(Ev::Fx(Fx::ring(e.center(), 20.0, 480.0, 12.0, 0.6, col(255, 60, 40))));
        ev.push(Ev::Shake(24.0));
    }
    match e.mode {
        0 => {
            e.face = dirx;
            e.vel.x = if to_p.abs() > 230.0 { dirx * if enraged { 110.0 } else { 75.0 } } else { 0.0 };
            e.cd -= dt;
            if e.cd <= 0.0 {
                const PAT: [u8; 8] = [1, 2, 6, 4, 2, 1, 4, 6];
                let m = PAT[(e.n % 8) as usize];
                e.n += 1;
                e.mode = m;
                let w = match m {
                    1 => 0.8,
                    2 => 0.7,
                    4 => 0.8,
                    _ => 1.0,
                };
                set_wind(e, w * spd);
            }
        }
        1 => {
            e.vel.x = 0.0;
            e.face = dirx;
            e.wind -= dt;
            if e.wind <= 0.0 {
                let from = e.center() - vec2(0.0, 20.0);
                let base = (pc - from).y.atan2((pc - from).x);
                let count = if enraged { 11 } else { 7 };
                let spread = if enraged { 0.95 } else { 0.7 };
                for k in 0..count {
                    let a = base + spread * (k as f32 / (count - 1) as f32 * 2.0 - 1.0);
                    ev.push(bullet(from, a, 370.0, 12.0));
                }
                ev.push(Ev::Fx(Fx::glow(from, 10.0, 60.0, 0.2, col(255, 160, 90))));
                e.mode = 0;
                e.cd = 1.5 * spd;
            }
        }
        2 => {
            e.vel.x = 0.0;
            e.wind -= dt;
            if e.wind <= 0.0 {
                e.vel = vec2((to_p / 0.95).clamp(-650.0, 650.0), -1050.0);
                e.on_ground = false;
                e.mode = 3;
                ev.push(Ev::Dust(e.pos, 10));
            }
        }
        3 => {
            if e.on_ground {
                ev.push(Ev::Slam(e.pos.x));
                e.mode = 0;
                e.vel.x = 0.0;
                e.cd = 1.7 * spd;
            }
        }
        4 => {
            e.vel.x = 0.0;
            e.face = dirx;
            e.wind -= dt;
            if e.wind <= 0.0 {
                e.mode = 5;
                e.aux = 1.15;
                e.face = dirx;
            }
        }
        5 => {
            e.vel.x = e.face * 640.0;
            e.aux -= dt;
            if (e.t * 24.0) as i32 % 2 == 0 {
                ev.push(Ev::Dust(e.pos, 1));
            }
            if e.pos.x < 110.0 || e.pos.x > ARENA - 110.0 {
                e.aux = 0.0;
                ev.push(Ev::Shake(16.0));
            }
            if e.aux <= 0.0 {
                e.mode = 0;
                e.vel.x = 0.0;
                e.cd = 1.4 * spd;
            }
        }
        _ => {
            e.vel.x = 0.0;
            e.wind -= dt;
            if e.wind <= 0.0 {
                let c = e.center();
                for k in 0..3 {
                    let off = (k as f32 - 1.0) * 120.0;
                    ev.push(Ev::Spawn(Kind::Imp, vec2((e.pos.x + off).clamp(40.0, ARENA - 40.0), FLOOR - 70.0)));
                }
                if enraged {
                    ev.push(Ev::Spawn(Kind::Bomber, vec2((e.pos.x - dirx * 90.0).clamp(40.0, ARENA - 40.0), FLOOR)));
                }
                ev.push(Ev::Fx(Fx::ring(c, 10.0, 200.0, 8.0, 0.4, col(255, 120, 90))));
                e.mode = 0;
                e.cd = 1.6 * spd;
            }
        }
    }
}

fn ai_eye(e: &mut Enemy, dt: f32, pc: Vec2, ev: &mut Vec<Ev>) {
    let enraged = e.hp < e.max_hp * 0.5;
    let ec = e.center();
    if enraged && e.phase == 0 {
        e.phase = 1;
        e.mode = 0;
        e.cd = 0.8;
        e.wind = 0.0;
        ev.push(Ev::Say(ec - vec2(0.0, 110.0), "ENRAGED".into(), col(255, 60, 200), 48.0));
        ev.push(Ev::Fx(Fx::ring(ec, 20.0, 500.0, 12.0, 0.6, col(255, 60, 200))));
        ev.push(Ev::Shake(24.0));
    }
    let spd: f32 = if enraged { 0.75 } else { 1.0 };
    let hover = |e: &mut Enemy, dt: f32, k: f32| {
        let tx = pc.x + (e.t * 0.7).sin() * 280.0;
        let ty = 170.0 + (e.t * 1.3).sin() * 30.0;
        e.pos.x += ((tx - e.pos.x) * 1.4 * k).clamp(-260.0, 260.0) * dt;
        e.pos.y += ((ty + 48.0 - e.pos.y) * 1.4 * k).clamp(-200.0, 200.0) * dt;
    };
    match e.mode {
        0 => {
            hover(e, dt, 1.0);
            e.cd -= dt;
            if e.cd <= 0.0 {
                const PAT: [u8; 8] = [1, 3, 2, 4, 1, 3, 4, 2];
                let m = PAT[(e.n % 8) as usize];
                e.n += 1;
                e.mode = m;
                match m {
                    1 => {
                        e.aux = 2.6;
                        e.aux2 = 0.0;
                        e.tx = rnd(0.0, std::f32::consts::TAU);
                    }
                    2 => {
                        set_wind(e, 1.0 * spd.max(0.8));
                        e.tx = (pc.y - ec.y).atan2(pc.x - ec.x);
                    }
                    3 => {
                        set_wind(e, 0.7 * spd);
                        e.aux = 0.0;
                        e.aux2 = 0.0;
                    }
                    _ => {
                        set_wind(e, 0.75 * spd);
                        e.tx = (pc.y - ec.y).atan2(pc.x - ec.x);
                    }
                }
            }
        }
        1 => {
            hover(e, dt, 0.35);
            e.aux -= dt;
            e.aux2 -= dt;
            if e.aux2 <= 0.0 {
                e.aux2 = if enraged { 0.055 } else { 0.08 };
                e.tx += 0.46;
                ev.push(bullet(ec, e.tx, 290.0, 10.0));
                if enraged {
                    ev.push(bullet(ec, e.tx + std::f32::consts::PI, 290.0, 10.0));
                }
            }
            if e.aux <= 0.0 {
                e.mode = 0;
                e.cd = 1.5 * spd;
            }
        }
        2 => {
            hover(e, dt, 0.2);
            e.wind -= dt;
            if e.wind > 0.35 {
                e.tx = (pc.y - ec.y).atan2(pc.x - ec.x);
            }
            if e.wind <= 0.0 {
                e.mode = 5;
                e.aux = 0.45;
            }
        }
        5 => {
            e.aux -= dt;
            ev.push(Ev::Beam(ec, e.tx));
            if e.aux <= 0.0 {
                e.mode = 0;
                e.cd = 1.6 * spd;
            }
        }
        3 => {
            hover(e, dt, 0.3);
            e.wind -= dt;
            if e.wind <= 0.0 {
                let n = 20;
                for k in 0..n {
                    let a = e.aux + k as f32 / n as f32 * std::f32::consts::TAU;
                    ev.push(bullet(ec, a, 250.0, 10.0));
                }
                ev.push(Ev::Fx(Fx::ring(ec, 20.0, 120.0, 6.0, 0.3, col(255, 90, 220))));
                e.aux2 += 1.0;
                e.aux += 0.16;
                let rings = if enraged { 3.0 } else { 2.0 };
                if e.aux2 < rings {
                    set_wind(e, 0.45);
                } else {
                    e.mode = 0;
                    e.cd = 1.5 * spd;
                }
            }
        }
        4 => {
            e.wind -= dt;
            if e.wind > 0.25 {
                e.tx = (pc.y - ec.y).atan2(pc.x - ec.x);
            }
            if e.wind <= 0.0 {
                e.mode = 7;
                e.aux = 0.6;
                e.vel = vec2(e.tx.cos(), e.tx.sin()) * 800.0;
            }
        }
        _ => {
            e.aux -= dt;
            e.pos += e.vel * dt;
            if ec.y > FLOOR - 50.0 && e.vel.y > 0.0 {
                e.vel.y = 0.0;
                e.aux = e.aux.min(0.12);
            }
            if e.aux <= 0.0 {
                e.mode = 0;
                e.cd = 1.2 * spd;
            }
        }
    }
    e.pos.x = e.pos.x.clamp(60.0, ARENA - 60.0);
    e.pos.y = e.pos.y.clamp(100.0, FLOOR - 4.0 + 48.0 - 60.0);
}

impl Game {
    pub fn boss_down(&mut self, pos: Vec2) {
        let (bc, _) = if self.enemies.iter().any(|e| e.kind == Kind::Eye) { Kind::Eye.color() } else { Kind::Warden.color() };
        let idxs: Vec<usize> = self.enemies.iter().enumerate().filter(|(_, e)| !e.dead).map(|(i, _)| i).collect();
        for i in idxs {
            self.enemies[i].dead = true;
            let p = self.enemies[i].center();
            let k = self.enemies[i].kind;
            self.gore(p, Vec2::ZERO, 14, std::f32::consts::PI, 420.0, 1);
            self.fxs.push(Fx::ring(p, 6.0, 70.0, 4.0, 0.3, k.color().0));
        }
        self.projs.retain(|p| p.friendly);
        self.to_spawn = 0;
        self.gore(pos, Vec2::ZERO, 160, std::f32::consts::PI, 900.0, 18);
        self.fxs.push(Fx::glow(pos, 30.0, 320.0, 0.6, bc));
        self.fxs.push(Fx::ring(pos, 20.0, 700.0, 16.0, 0.9, WHITE));
        self.fxs.push(Fx::ring(pos, 10.0, 520.0, 12.0, 0.7, bc));
        self.fxs.push(Fx::ring(pos, 6.0, 360.0, 8.0, 0.55, WHITE));
        self.streaks(pos, Vec2::ZERO, 0.0, 70, 1300.0, WHITE);
        self.embers(pos, bc, 50);
        self.popup(pos - vec2(0.0, 90.0), "BOSS DOWN".to_string(), col(255, 240, 140), 64.0);
        self.flash = Color::new(1.0, 1.0, 1.0, 0.85);
        self.punch = self.punch.max(0.12);
        self.add_shake(32.0);
        self.hitstop = self.hitstop.max(0.5);
        self.p.hp = (self.p.hp + self.p.max_hp * 0.3).min(self.p.max_hp);
        self.burst = 100.0;
        for _ in 0..6 {
            self.orbs.push(Orb { pos, vel: vec2(rnd(-320.0, 320.0), rnd(-620.0, -300.0)), life: 14.0 });
        }
    }
}
