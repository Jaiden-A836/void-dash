//! Weapon switching, attack timing and instant ranged attacks.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(super) enum Weapon {
    #[default]
    Blade,
    Rail,
    Scatter,
}
use Weapon::*;

pub(super) const WEAPONS: [Weapon; 3] = [Blade, Rail, Scatter];

impl Weapon {
    pub(super) fn name(self) -> &'static str {
        match self {
            Blade => "VOID BLADE",
            Rail => "ARC RAIL",
            Scatter => "RIFT SCATTER",
        }
    }
    pub(super) fn color(self) -> Color {
        match self {
            Blade => col(90, 230, 255),
            Rail => col(183, 146, 255),
            Scatter => col(255, 143, 85),
        }
    }
    pub(super) fn mastery(self) -> &'static str {
        match self {
            Blade => "Finishers release a nova",
            Rail => "Overloads arc to 3 more targets",
            Scatter => "Finishers clear nearby bullets",
        }
    }

    pub(super) fn description(self) -> &'static str {
        match self {
            Blade => "Fast cleave. Parries reset dash.",
            Rail => "Pierce and mark for Blade or Scatter.",
            Scatter => "Twin blasts. Break guards up close.",
        }
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Recovery {
    pub(super) remaining: f32,
    pub(super) delay: f32,
    pub(super) chain: u8,
    window: f32,
}

impl Recovery {
    pub(super) fn charge(&self) -> f32 {
        1.0 - (self.remaining / self.delay.max(0.001)).clamp(0.0, 1.0)
    }
}

pub(super) struct Arsenal {
    pub(super) active: Weapon,
    pub(super) levels: [u32; 3],
    pub(super) slots: [Recovery; 3],
    pub(super) lock: f32,
}

impl Default for Arsenal {
    fn default() -> Self {
        Self {
            active: Blade,
            levels: [1, 0, 0],
            slots: [Recovery::default(); 3],
            lock: 0.0,
        }
    }
}

impl Arsenal {
    pub(super) fn current(&self) -> &Recovery {
        &self.slots[self.active as usize]
    }

    pub(super) fn tick(&mut self, dt: f32) {
        self.lock = (self.lock - dt).max(0.0);
        for slot in &mut self.slots {
            slot.remaining = (slot.remaining - dt).max(0.0);
            slot.window = (slot.window - dt).max(0.0);
            if slot.window <= 0.0 {
                slot.chain = 0;
            }
        }
    }

    pub(super) fn cost(&self, w: Weapon) -> Option<u32> {
        match self.levels[w as usize] {
            0 => Some(12),
            1..=4 => Some(10 + 8 * self.levels[w as usize]),
            _ => None,
        }
    }
}

// Clip the shot to the target's expanded bounds, including axis-aligned shots.
fn entry(origin: Vec2, dir: Vec2, range: f32, width: f32, r: Rect) -> Option<f32> {
    let mut near = 0.0f32;
    let mut far = range;
    for (p, d, min, max) in [
        (origin.x, dir.x, r.x - width, r.x + r.w + width),
        (origin.y, dir.y, r.y - width, r.y + r.h + width),
    ] {
        if d.abs() < 1e-6 {
            if p < min || p > max {
                return None;
            }
        } else {
            let a = (min - p) / d;
            let b = (max - p) / d;
            near = near.max(a.min(b));
            far = far.min(a.max(b));
        }
    }
    (near <= far).then_some(near)
}

impl Game {
    pub(super) fn equip(&mut self, w: Weapon) {
        if self.arsenal.levels[w as usize] > 0 && self.arsenal.active != w {
            self.arsenal.active = w;
            self.p.attack_buffer = 0.0;
            self.p.slash_t = 0.0;
        }
    }

    pub(super) fn cycle_weapon(&mut self) {
        for step in 1..WEAPONS.len() {
            let w = WEAPONS[(self.arsenal.active as usize + step) % WEAPONS.len()];
            if self.arsenal.levels[w as usize] > 0 {
                self.equip(w);
                break;
            }
        }
    }

    pub(super) fn consume_attack(&mut self, held: bool, dt: f32) -> bool {
        let ready = self.arsenal.lock <= 0.0
            && self.arsenal.current().remaining <= 0.0
            && self.p.dash_t <= 0.0;
        if ready && (held || self.p.attack_buffer > 0.0) {
            self.p.attack_buffer = 0.0;
            return true;
        }
        self.p.attack_buffer = (self.p.attack_buffer - dt).max(0.0);
        false
    }

    pub(super) fn attack(&mut self, aim: Vec2) {
        let w = self.arsenal.active;
        let step = self.arsenal.current().chain;
        let fin = step == 2;
        self.p.face = if aim.x >= 0.0 { 1.0 } else { -1.0 };
        let level = self.arsenal.levels[w as usize];
        let mut power = 1.0 + 0.2 * (level - 1) as f32 + 0.06 * self.rank(Core) as f32;
        if self.build.primed {
            power += 0.5 * self.rank(Afterburn) as f32;
            self.build.primed = false;
            self.fxs.push(Fx::ring(
                self.p.center(),
                5.0,
                85.0,
                4.0,
                0.18,
                col(255, 145, 80),
            ));
        }
        let mastered = fin && level >= 3;
        match w {
            Blade => {
                self.slash(aim, fin, power);
                if mastered {
                    self.nova(self.p.center(), 175.0, 24.0 * power);
                }
            }
            Rail | Scatter => self.shoot(aim, fin, power, mastered),
        }
        let cd = match w {
            Blade => [0.21, 0.21, 0.36],
            Rail => [0.72, 0.72, 0.9],
            Scatter => [0.22, 0.95, 1.15],
        }[step as usize];
        let speed = if self.frenzy() { 0.6 } else { 1.0 };
        let delay = cd * speed * 0.88f32.powi(self.rank(Adrenaline) as i32);
        // A brief shared commitment prevents three shots on consecutive frames.
        self.arsenal.lock = delay.min(0.18);
        self.arsenal.slots[w as usize] = Recovery {
            remaining: delay,
            delay,
            chain: (step + 1) % 3,
            window: delay + 1.25,
        };
    }

    fn shoot(&mut self, aim: Vec2, fin: bool, power: f32, mastered: bool) {
        let w = self.arsenal.active;
        let origin = self.p.center();
        let rail = w == Rail;
        let tint = if fin { col(255, 220, 104) } else { w.color() };
        let mod_rank = self.rank(Crossfire);
        let range = if rail { 1180.0 } else { 265.0 } * (1.0 + 0.25 * self.rank(Optics) as f32);
        let width = if rail {
            5.0 + 4.0 * mod_rank as f32 + if fin { 8.0 } else { 0.0 }
        } else {
            3.0
        };
        let count = if rail {
            1
        } else {
            (if fin { 9 } else { 5 }) + 2 * mod_rank
        };
        let base = if rail {
            if fin {
                88.0
            } else {
                42.0
            }
        } else {
            13.0
        };
        // Resolve the entire fan against one snapshot, then apply one hit per enemy.
        let mut hits = vec![0u32; self.enemies.len()];
        for i in 0..count {
            let offset = if rail {
                0.0
            } else {
                0.36 * (2.0 * i as f32 / (count - 1) as f32 - 1.0)
            };
            let dir = Vec2::from_angle(offset).rotate(aim);
            let mut end = range;
            let mut nearest = None;
            for (j, e) in self.enemies.iter().enumerate() {
                if e.dead {
                    continue;
                }
                if let Some(dist) = entry(origin, dir, end, width, e.rect()) {
                    if rail {
                        hits[j] += 1;
                    } else {
                        nearest = Some(j);
                        end = dist;
                    }
                }
            }
            if let Some(j) = nearest {
                hits[j] += 1;
            }
            // Anchor the tracer to the actual hitscan segment at every frame.
            let tip = origin + dir * end;
            self.fxs.push(Fx::tracer(
                origin,
                tip,
                if rail { width * 2.0 } else { 3.0 },
                tint,
            ));
        }
        self.fxs
            .push(Fx::glow(origin + aim * 30.0, 7.0, 42.0, 0.13, tint));
        if rail {
            self.audio.play(S_RAIL, 0.72);
            self.fxs
                .push(Fx::ring(origin + aim * 45.0, 4.0, 33.0, 3.0, 0.2, tint));
        } else {
            self.audio.play(S_SCATTER, 0.85);
            self.streaks(origin + aim * 30.0, aim, 0.4, 14, 650.0, tint);
            self.punch = self.punch.max(if fin { 0.045 } else { 0.022 });
        }
        self.add_shake(if fin {
            7.0
        } else if rail {
            3.0
        } else {
            5.0
        });
        let mut landed = vec![];
        for (i, n) in hits.into_iter().enumerate() {
            let e = &self.enemies[i];
            if n == 0 || e.dead {
                continue;
            }
            let pos = e.center();
            let distance = pos.distance(origin);
            let breaching = !rail && distance <= 125.0;
            if e.kind == Kind::Guard
                && e.stun <= 0.0
                && (origin.x - e.pos.x).signum() == e.face.signum()
            {
                if !fin && !breaching {
                    self.popup(pos, "BLOCKED".into(), tint, 20.0);
                    continue;
                }
                self.enemies[i].stun = 1.5;
                self.popup(pos, "GUARD BREAK".into(), tint, 24.0);
            }
            let mut dmg = base * n as f32 * power;
            if rail {
                if distance >= 300.0 {
                    dmg *= 1.5;
                }
                self.enemies[i].marked = 2.5;
            } else {
                dmg = self.detonate_mark(i, dmg);
            }
            if rnd(0.0, 1.0) < 0.12 * self.rank(Executioner) as f32 {
                dmg *= if self.linked(Executioner, Crossfire) {
                    4.0
                } else {
                    3.0
                };
                self.popup(pos, "CRIT!".into(), tint, 25.0);
            }
            if self.rank(Reaper) > 0 && self.weak_target(i) {
                dmg = dmg.max(self.enemies[i].hp + 1.0);
                self.popup(pos, "EXECUTED".into(), tint, 25.0);
            }
            self.damage_enemy(i, dmg, aim, if rail { 100.0 } else { 840.0 }, false);
            landed.push(i);
        }
        if mastered && !rail {
            self.projs
                .retain(|p| p.friendly || p.shape == 1 || p.pos.distance(origin) > 225.0);
            self.fxs
                .push(Fx::ring(origin, 5.0, 225.0, 6.0, 0.24, w.color()));
        }
        if mastered && rail {
            // Use distance, since storage order depends on which enemies died.
            if let Some(&last) = landed.iter().max_by(|&&a, &&b| {
                let distance = |j: usize| (self.enemies[j].center() - origin).dot(aim);
                distance(a).total_cmp(&distance(b))
            }) {
                self.chain_lightning(self.enemies[last].center(), &landed, 24.0 * power, 3);
            }
        }
        self.arc_hits(origin, &landed);
        if fin {
            self.parry(origin, aim, 145.0, 0.85);
        }
    }

    pub(super) fn detonate_mark(&mut self, i: usize, damage: f32) -> f32 {
        let enemy = &mut self.enemies[i];
        if enemy.marked <= 0.0 {
            return damage;
        }
        enemy.marked = 0.0;
        let at = enemy.center();
        let tint = Rail.color();
        self.fxs.push(Fx::ring(at, 8.0, 92.0, 6.0, 0.25, tint));
        self.popup(at - vec2(0.0, 50.0), "RUPTURE".into(), tint, 23.0);
        self.hitstop = self.hitstop.max(0.065);
        damage * 1.5
    }

    pub(super) fn weak_target(&self, i: usize) -> bool {
        let e = &self.enemies[i];
        !e.kind.is_boss() && e.hp <= e.max_hp * (0.22 + 0.1 * self.rank(Reaper) as f32)
    }

    pub(super) fn arc_hits(&mut self, c: Vec2, landed: &[usize]) {
        let rank = self.rank(Storm);
        if rank > 0 && !landed.is_empty() {
            let src = self.enemies[landed[0]].center();
            self.fxs
                .push(Fx::bolt(c, src, 2.0, 0.16, col(120, 200, 255)));
            let extra = if self.linked(Storm, Hunger) { 2 } else { 0 };
            self.chain_lightning(
                src,
                landed,
                12.0 * (1.0 + 0.3 * rank as f32),
                1 + rank as usize + extra,
            );
        }
    }

    pub(super) fn draw_gun(&self, hand: Vec2) {
        let w = self.arsenal.active;
        let dir = self.aim().1;
        let side = vec2(-dir.y, dir.x);
        let rail = w == Rail;
        let recovery = self.arsenal.current();
        let recoil = if recovery.remaining > 0.0 {
            (1.0 - (recovery.delay - recovery.remaining) / 0.16).max(0.0)
        } else {
            0.0
        };
        let length = if rail { 52.0 } else { 33.0 };
        let tip = hand + dir * (length - recoil * if rail { 7.0 } else { 14.0 });
        let color = w.color();
        for offset in [-1.0, 1.0] {
            let root = hand + side * offset * 4.0;
            let end = tip + side * offset * if rail { 3.0 } else { 7.0 };
            draw_line(root.x, root.y, end.x, end.y, 6.0, col(44, 34, 64));
            draw_line(root.x, root.y, end.x, end.y, 2.5, color);
        }
        draw_circle(hand.x, hand.y, 4.0, WHITE);
        if recovery.chain == 2 {
            draw_circle(tip.x, tip.y, 4.0, col(255, 220, 104));
        }
    }
}
