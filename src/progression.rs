//! Run-local shard economy, card pool and weapon forge.
use super::*;
use Rarity::*;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Rarity {
    Common,
    Rare,
    Epic,
    Legendary,
}

impl Rarity {
    fn weight(self, wave: u32) -> u32 {
        let tier = (wave / 5).min(8);
        match self {
            Common => 100,
            Rare => 48 + 6 * tier,
            Epic => 16 + 5 * tier,
            Legendary => 4 + 3 * tier,
        }
    }

    fn style(self) -> (&'static str, Color) {
        match self {
            Common => ("COMMON", col(158, 218, 207)),
            Rare => ("RARE", col(86, 193, 255)),
            Epic => ("EPIC", col(212, 135, 255)),
            Legendary => ("LEGENDARY", col(255, 199, 84)),
        }
    }
}

struct Card {
    name: &'static str,
    effect: &'static str,
    rarity: Rarity,
    cap: u32,
}

// Keep the rank storage, draw pool and card labels in the same order.
macro_rules! catalog {
    ($($id:ident, $name:literal, $effect:literal, $rarity:ident, $cap:literal;)*) => {
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub(super) enum Upgrade { $($id,)* }
        const POOL: &[Upgrade] = &[$(Upgrade::$id,)*];
        const CARDS: &[Card] = &[$(Card { name: $name, effect: $effect, rarity: $rarity, cap: $cap },)*];
    }
}

catalog! {
    LongDash, "LONG DASH", "+25% dash distance", Common, 3;
    QuickDash, "QUICK DASH", "-20% dash cooldown", Rare, 4;
    Shrapnel, "SHRAPNEL", "Kills spray bone splinters (+3)", Rare, 3;
    Vampiric, "VAMPIRIC", "Dash kills heal 6 HP", Rare, 3;
    Heavy, "HEAVY HITS", "+30% damage and knockback", Rare, 5;
    Cleave, "CHAIN CLEAVE", "Wider swings, +25 reach", Common, 3;
    Bloodrush, "BLOODRUSH", "Kills refund 0.3s, dash kills reset", Epic, 3;
    Tough, "TOUGH", "+25 max HP and heal 25", Common, 0;
    Storm, "STORM BLADE", "Chain lightning on attack hits", Epic, 4;
    Nova, "DASH NOVA", "Bigger blast at dash end", Rare, 4;
    Orbit, "BLADE ORBIT", "+2 orbiting blades block fire", Epic, 4;
    Volatile, "VOLATILE", "Kills trigger chain explosions", Legendary, 3;
    Wings, "WINGS", "+1 extra jump", Rare, 3;
    Executioner, "EXECUTIONER", "+12% triple crit chance", Epic, 5;
    Adrenaline, "ADRENALINE", "+10% speed, -12% attack delay", Rare, 4;
    Hunger, "VOID HUNGER", "+50% burst charge", Common, 4;
    Plating, "PLATING", "Take 8% less damage per rank", Rare, 5;
    Siphon, "SIPHON", "Every fifth combo kill heals 5 HP", Common, 4;
    Overdrive, "OVERDRIVE", "+4% damage per 5 combo (max 25)", Rare, 4;
    Capacitor, "CAPACITOR", "Start each wave with +15 burst", Common, 4;
    Optics, "OPTICS", "+25% gun range", Common, 4;
    Crossfire, "CROSSFIRE", "+2 scatter pellets, wider rail", Epic, 3;
    Reaper, "REAPER", "+10% execute threshold vs mobs", Epic, 3;
    Jackpot, "JACKPOT", "+1 shard every fifth combo kill", Rare, 3;
    Afterburn, "AFTERBURN", "Dash primes +50% attack damage", Legendary, 2;
    Eclipse, "ECLIPSE", "+15% damage to bosses", Common, 0;
    Core, "VOID CORE", "+6% weapon damage", Common, 0;
}

use Upgrade::*;

const LINKS: &[(Upgrade, Upgrade, &str)] = &[
    (QuickDash, Nova, "Dash Nova hits twice as hard"),
    (Vampiric, Bloodrush, "Dash kills also give 12 burst"),
    (Storm, Hunger, "Lightning gets two extra jumps"),
    (Executioner, Crossfire, "Gun crits deal 4x damage"),
    (Capacitor, Tough, "Wave clears heal 15 more HP"),
];

#[derive(Default)]
pub(super) struct Build {
    ranks: [u32; CARDS.len()],
    pub(super) shards: u32,
    message: String,
    rerolls: u32,
    bonus_bought: bool,
    pub(super) primed: bool,
}

impl Game {
    pub(super) fn rank(&self, u: Upgrade) -> u32 {
        self.build.ranks[u as usize]
    }

    pub(super) fn linked(&self, a: Upgrade, b: Upgrade) -> bool {
        self.rank(a) > 0 && self.rank(b) > 0
    }

    pub(super) fn reward_kill(&mut self, kind: Kind) {
        let milestone = self.combo > 0 && self.combo.is_multiple_of(5);
        let bonus = if milestone { 1 + self.rank(Jackpot) } else { 0 };
        let payout = if kind.is_boss() { 15 } else { 1 };
        self.build.shards += payout + bonus;
        if milestone && self.rank(Siphon) > 0 {
            self.p.hp = (self.p.hp + 5.0 * self.rank(Siphon) as f32).min(self.p.max_hp);
        }
    }

    pub(super) fn open_shop(&mut self) {
        let heal = if self.linked(Capacitor, Tough) {
            30.0
        } else {
            15.0
        };
        self.p.hp = (self.p.hp + heal).min(self.p.max_hp);
        self.build.shards += 5;
        self.build.message.clear();
        self.build.rerolls = 0;
        self.build.bonus_bought = false;
        self.projs.clear();
        self.p.attack_buffer = 0.0;
        self.arsenal.slots.fill(Default::default());
        self.arsenal.lock = 0.0;
        self.pick_choices();
        self.state = State::Upgrade;
        self.audio.play(S_UPGRADE, 0.6);
    }

    pub(super) fn pick_choices(&mut self) {
        let has_gun = WEAPONS
            .iter()
            .any(|&w| w != Weapon::Blade && self.arsenal.levels[w as usize] > 0);
        let mut pool: Vec<_> = POOL
            .iter()
            .copied()
            .filter(|&u| {
                let cap = CARDS[u as usize].cap;
                let available = cap == 0 || self.rank(u) < cap;
                let gun_only = matches!(u, Optics | Crossfire);
                available && (!gun_only || has_gun)
            })
            .collect();
        let wave = self.wave;
        // Reserve a boss reward and a synergy slot independently, even on wave 15.
        let completes_link = |u: Upgrade| {
            LINKS.iter().any(|&(a, b, _)| {
                self.build.ranks[u as usize] == 0
                    && ((a == u && self.build.ranks[b as usize] > 0)
                        || (b == u && self.build.ranks[a as usize] > 0))
            })
        };
        for (slot, choice) in self.choices.iter_mut().enumerate() {
            let best = if slot == 0 && wave.is_multiple_of(5) {
                pool.iter().map(|&u| CARDS[u as usize].rarity).max()
            } else {
                None
            };
            let favor_link =
                slot == 1 && wave.is_multiple_of(3) && pool.iter().copied().any(completes_link);
            let weight = |u: Upgrade| {
                let rarity = CARDS[u as usize].rarity;
                if best.is_some_and(|tier| tier != rarity) || (favor_link && !completes_link(u)) {
                    return 0;
                }
                rarity.weight(wave)
            };
            // Three uncapped common cards keep every slot drawable in endless runs.
            let total = pool.iter().copied().map(weight).sum::<u32>();
            let mut roll = rand::gen_range(0, total);
            let index = pool
                .iter()
                .position(|&u| {
                    let odds = weight(u);
                    if roll < odds {
                        return true;
                    }
                    roll -= odds;
                    false
                })
                .expect("a positive roll weight must select a card");
            *choice = pool.swap_remove(index);
        }
    }

    fn reroll_cost(&self) -> u32 {
        4 + 3 * self.build.rerolls
    }
    fn bonus_cost(&self) -> u32 {
        14 + self.wave
    }

    fn spend(&mut self, price: u32) -> bool {
        if self.build.shards < price {
            self.build.message = format!("Need {} more shards", price - self.build.shards);
            return false;
        }
        self.build.message.clear();
        self.build.shards -= price;
        self.audio.play(S_UPGRADE, 0.6);
        true
    }

    pub(super) fn reroll(&mut self) {
        if self.spend(self.reroll_cost()) {
            self.build.rerolls += 1;
            self.pick_choices();
        }
    }

    pub(super) fn take_card(&mut self, slot: usize, bonus: bool) {
        let u = self.choices[slot];
        if bonus {
            if self.build.bonus_bought || !self.spend(self.bonus_cost()) {
                return;
            }
            self.build.bonus_bought = true;
            self.build.message = format!(
                "{} acquired. Choose your free card.",
                CARDS[u as usize].name
            );
        }
        self.build.ranks[u as usize] += 1;
        if u == Tough {
            self.p.max_hp += 25.0;
            self.p.hp = (self.p.hp + 25.0).min(self.p.max_hp);
        }
        if bonus {
            self.pick_choices();
        } else {
            self.audio.play(S_UPGRADE, 0.8);
            let c = self.p.center();
            self.fxs.push(Fx::ring(c, 10.0, 220.0, 7.0, 0.55, gold()));
            self.embers(c, gold(), 30);
            self.state = State::Play;
            self.start_wave();
        }
    }

    pub(super) fn forge(&mut self, weapon: Weapon) {
        let Some(cost) = self.arsenal.cost(weapon) else {
            self.equip(weapon);
            self.build.message = format!("{} equipped at max level", weapon.name());
            return;
        };
        if self.spend(cost) {
            self.arsenal.levels[weapon as usize] += 1;
            self.equip(weapon);
            self.build.message = format!(
                "{} equipped at level {}",
                weapon.name(),
                self.arsenal.levels[weapon as usize]
            );
        }
    }

    pub(super) fn update_shop(&mut self) {
        if is_key_pressed(KeyCode::Tab) {
            let previous = self.arsenal.active;
            self.cycle_weapon();
            self.build.message = if self.arsenal.active == previous {
                "Unlock a gun with G or H for 12 shards".into()
            } else {
                format!("{} equipped", self.arsenal.active.name())
            };
        }
        let click = is_mouse_button_pressed(MouseButton::Left);
        let mouse = mouse_v();
        if is_key_pressed(KeyCode::R) || click && reroll_rect().contains(mouse) {
            self.reroll();
            return;
        }
        for (i, weapon) in WEAPONS.into_iter().enumerate() {
            if is_key_pressed([KeyCode::F, KeyCode::G, KeyCode::H][i])
                || click && forge_rect(i).contains(mouse)
            {
                self.forge(weapon);
                return;
            }
        }
        for (i, key) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3]
            .into_iter()
            .enumerate()
        {
            let buy = is_key_pressed([KeyCode::Key4, KeyCode::Key5, KeyCode::Key6][i])
                || click && buy_rect(i).contains(mouse);
            if buy {
                self.take_card(i, true);
                return;
            }
            if is_key_pressed(key) || click && card_rect(i).contains(mouse) {
                self.take_card(i, false);
                return;
            }
        }
    }
}

fn gold() -> Color {
    col(255, 211, 105)
}
fn card_rect(k: usize) -> Rect {
    Rect::new(100.0 + 365.0 * k as f32, 130.0, 350.0, 191.0)
}
fn buy_rect(k: usize) -> Rect {
    Rect::new(card_rect(k).x, 330.0, 350.0, 44.0)
}
fn forge_rect(k: usize) -> Rect {
    Rect::new(card_rect(k).x, 442.0, 350.0, 137.0)
}
fn reroll_rect() -> Rect {
    Rect::new(493.0, 593.0, 294.0, 44.0)
}

fn card_text(text: &str, x: f32, y: f32, size: f32, tint: Color) {
    let width = label_size(text, size).width;
    label_text(text, x, y, size * (316.0 / width).min(1.0), tint);
}

pub(super) fn panel(r: Rect, accent: Color, enabled: bool) {
    let hover = enabled && r.contains(mouse_v());
    draw_rectangle(
        r.x,
        r.y,
        r.w,
        r.h,
        if hover {
            col(48, 36, 72)
        } else {
            col(21, 18, 39)
        },
    );
    draw_rectangle_lines(
        r.x,
        r.y,
        r.w,
        r.h,
        2.0,
        if hover {
            WHITE
        } else if enabled {
            accent
        } else {
            col(62, 57, 81)
        },
    );
}

impl Game {
    pub(super) fn draw_shop(&self) {
        let view = self.view;
        draw_rectangle(view.x, view.y, view.w, view.h, Color::new(0.02, 0.01, 0.06, 0.95));
        center_text(
            &format!(
                "WAVE {} CLEAR   /   {} SHARDS",
                self.wave, self.build.shards
            ),
            62.0,
            42.0,
            gold(),
        );
        center_text(
            "Take one free card to start the next wave. Spend shards first or save them.",
            102.0,
            23.0,
            WHITE,
        );
        let muted = col(170, 163, 203);
        let green = col(115, 241, 176);
        for (i, &u) in self.choices.iter().enumerate() {
            let r = card_rect(i);
            let card = &CARDS[u as usize];
            let (name, color) = card.rarity.style();
            panel(r, color, true);
            let x = r.x + 17.0;
            let y = r.y;
            let cap = if card.cap == 0 {
                String::new()
            } else {
                format!("/{}", card.cap)
            };
            label_text(
                format!("[{}]  {}    RANK {}{}", i + 1, name, self.rank(u) + 1, cap),
                x,
                y + 34.0,
                21.0,
                color,
            );
            label_text(card.name, x, y + 77.0, 32.0, WHITE);
            card_text(card.effect, x, y + 107.0, 19.0, WHITE);
            for &(a, b, effect) in LINKS {
                if u != a && u != b {
                    continue;
                }
                let other = if u == a { b } else { a };
                let active = self.rank(other) > 0;
                let label = if active { "LINKED" } else { "PAIR WITH" };
                label_text(
                    format!("{}  {}", label, CARDS[other as usize].name),
                    x,
                    y + 144.0,
                    18.0,
                    if active { green } else { muted },
                );
                label_text(
                    effect,
                    x,
                    y + 170.0,
                    18.0,
                    if active { green } else { muted },
                );
            }
            let cost = self.bonus_cost();
            let can_buy = !self.build.bonus_bought && self.build.shards >= cost;
            let buy = buy_rect(i);
            panel(buy, gold(), can_buy);
            let label = if self.build.bonus_bought {
                "BONUS TAKEN".into()
            } else {
                format!("[{}]  BUY EXTRA   /   {} SHARDS", i + 4, cost)
            };
            card_text(
                &label,
                x,
                buy.y + 29.0,
                20.0,
                if can_buy { gold() } else { muted },
            );

            let weapon = WEAPONS[i];
            let level = self.arsenal.levels[i];
            let cost = self.arsenal.cost(weapon);
            let can_forge = cost.is_some_and(|price| self.build.shards >= price);
            let f = forge_rect(i);
            let tint = weapon.color();
            panel(f, tint, can_forge || cost.is_none());
            label_text(
                format!("[{}]  {}   LV {}", ["F", "G", "H"][i], weapon.name(), level),
                x,
                f.y + 31.0,
                24.0,
                tint,
            );
            card_text(weapon.description(), x, f.y + 59.0, 19.0, WHITE);
            let status = if level >= 3 { "ACTIVE" } else { "LV 3" };
            card_text(
                &format!("{status}  {}", weapon.mastery()),
                x,
                f.y + 86.0,
                18.0,
                if level >= 3 { green } else { muted },
            );
            let action = match cost {
                None => "MAX LEVEL   /   EQUIP".into(),
                Some(n) if level == 0 => format!("UNLOCK + EQUIP   /   {n} SHARDS"),
                Some(n) => format!("+20% BASE DAMAGE   /   {n} SHARDS"),
            };
            card_text(
                &action,
                x,
                f.y + 118.0,
                19.0,
                if can_forge { gold() } else { muted },
            );
        }
        center_text(
            &format!(
                "EQUIPPED   /   {}     [TAB]  Switch weapon",
                self.arsenal.active.name()
            ),
            425.0,
            24.0,
            WHITE,
        );
        let cost = self.reroll_cost();
        let enabled = self.build.shards >= cost;
        panel(reroll_rect(), gold(), enabled);
        center_text(
            &format!("[R]  REROLL   /   {cost} SHARDS"),
            622.0,
            21.0,
            if enabled { gold() } else { muted },
        );
        center_text(
            if self.build.message.is_empty() {
                "Every third wave favors a link. Boss clears guarantee the best available rarity."
            } else {
                &self.build.message
            },
            678.0,
            20.0,
            muted,
        );
    }

    pub(super) fn draw_build(&self) {
        let weapon = self.arsenal.active;
        label_text(
            format!("{} SHARDS", self.build.shards),
            20.0,
            142.0,
            22.0,
            gold(),
        );
        label_text(
            format!(
                "[{}] {}  LV {}",
                weapon as usize + 1,
                weapon.name(),
                self.arsenal.levels[weapon as usize]
            ),
            20.0,
            168.0,
            21.0,
            weapon.color(),
        );
        if self.state == State::Play {
            let slot = self.arsenal.current();
            let color = if slot.chain == 2 {
                gold()
            } else {
                weapon.color()
            };
            for step in 0..3 {
                let x = 20.0 + step as f32 * 58.0;
                let charge = if step < slot.chain {
                    1.0
                } else if step == slot.chain {
                    slot.charge()
                } else {
                    0.0
                };
                draw_rectangle(x, 178.0, 54.0, 5.0, col(46, 38, 65));
                draw_rectangle(x, 178.0, 54.0 * charge, 5.0, color);
            }
            if slot.chain == 2 {
                label_text("FINISHER", 200.0, 186.0, 17.0, gold());
            }
            for (i, w) in WEAPONS.into_iter().enumerate() {
                let x = 20.0 + i as f32 * 90.0;
                let owned = self.arsenal.levels[i] > 0;
                let tint = if owned { w.color() } else { col(135, 128, 153) };
                let recovery = &self.arsenal.slots[i];
                let ready = recovery.charge();
                draw_rectangle(x, 196.0, 84.0, 25.0, col(23, 19, 39));
                if owned {
                    let bar = if recovery.chain == 2 { gold() } else { tint };
                    draw_rectangle(x, 218.0, 84.0 * ready, 3.0, bar);
                }
                if w == weapon {
                    draw_rectangle_lines(x, 196.0, 84.0, 25.0, 2.0, tint);
                }
                let name = if owned {
                    ["Blade", "Rail", "Scatter"][i]
                } else {
                    "Locked"
                };
                label_text(format!("{} {}", i + 1, name), x + 6.0, 213.0, 17.0, tint);
            }
        }
        if self.build.primed {
            label_text("AFTERBURN READY", 20.0, 242.0, 19.0, gold());
        }
        if self.state != State::Play {
            return;
        }
        let mut y = 126.0;
        let mut right = self.view.w - 24.0;
        for &u in POOL {
            if self.rank(u) > 0 {
                let card = &CARDS[u as usize];
                let s = format!("{} {}", card.name, self.rank(u));
                let width = label_size(&s, 17.0).width;
                if y > 670.0 {
                    y = 126.0;
                    right -= 200.0;
                }
                label_text(&s, right - width, y, 17.0, card.rarity.style().1);
                y += 18.0;
            }
        }
        for &(a, b, effect) in LINKS {
            if self.linked(a, b) {
                let width = label_size(effect, 17.0).width;
                if y > 670.0 {
                    y = 126.0;
                    right -= 200.0;
                }
                label_text(effect, right - width, y, 17.0, col(115, 241, 176));
                y += 18.0;
            }
        }
    }
}
