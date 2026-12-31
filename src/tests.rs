//! Gameplay checks that run without a window or audio device.

use super::*;

#[test]
fn resizing_keeps_the_camera_and_click_targets_aligned() {
    assert_eq!(game_viewport(1280, 720, 1.0), Rect::new(0.0, 0.0, W, H));
    for size in [(1280, 540, 1.0), (960, 711, 1.0), (2560, 1386, 1.0)] {
        let (width, height, dpi) = size;
        let view = game_viewport(width, height, dpi);
        let pixels = vec2(width as f32, height as f32);
        assert!(to_game(Vec2::ZERO, size).distance(view.point()) < 0.001);
        assert!(to_game(pixels, size).distance(view.point() + view.size()) < 0.001);
        assert!(view.contains(to_game(pixels - Vec2::ONE, size)));
        assert!(!view.contains(to_game(-Vec2::ONE, size)));
        assert!(!view.contains(to_game(pixels + Vec2::ONE, size)));
        let resume = pixels * 0.5 - vec2(0.0, 23.0 * pixels.y / view.h);
        assert!(pause_rect(0).contains(to_game(resume, size)));
    }
}

#[test]
fn large_windows_taper_zoom_independently_of_pixel_density() {
    assert_eq!(game_viewport(2560, 1440, 2.0), Rect::new(0.0, 0.0, W, H));
    for dpi in [1.0, 2.0] {
        let width = (1920.0 * dpi) as i32;
        let height = (1080.0 * dpi) as i32;
        let view = game_viewport(width, height, dpi);
        let scale = width as f32 / view.w / dpi;
        assert!((W * scale - 1568.0).abs() <= 1.0);
        assert!((H * scale - 882.0).abs() <= 1.0);
        assert!(view.center().distance(vec2(W, H) * 0.5) < 0.001);
        let cursor = to_game(vec2(960.0, 595.0) * dpi, (width, height, dpi));
        assert!(pause_rect(1).contains(cursor));
    }
}

#[test]
fn falling_onto_a_platform_stops_the_descent() {
    let (x, y, width) = PLATS[0];
    let mut pos = vec2(x + width / 2.0, y + 5.0);
    let mut vel = vec2(80.0, 300.0);

    assert!(land(&mut pos, &mut vel, y - 2.0, false, PW / 2.0));
    assert_eq!(pos.y, y);
    assert_eq!(vel, vec2(80.0, 0.0));
}

#[test]
fn platforms_allow_jumping_up_and_dropping_through() {
    let (x, y, width) = PLATS[0];
    for (speed, drop) in [(-300.0, false), (300.0, true)] {
        let mut pos = vec2(x + width / 2.0, y);
        let mut vel = vec2(0.0, speed);
        let prev_y = y - speed / 60.0;

        assert!(!land(&mut pos, &mut vel, prev_y, drop, PW / 2.0));
        assert_eq!(vel.y, speed);
    }
}

#[test]
fn dropping_through_platforms_still_stops_at_the_floor() {
    let mut pos = vec2(ARENA / 2.0, FLOOR + 5.0);
    let mut vel = vec2(0.0, 300.0);

    assert!(land(&mut pos, &mut vel, FLOOR - 1.0, true, PW / 2.0));
    assert_eq!(pos.y, FLOOR);
    assert_eq!(vel.y, 0.0);
}

#[test]
fn bosses_alternate_every_fifth_wave() {
    rand::srand(42);
    let mut game = Game::new(Audio::default());
    let mut bosses = Vec::new();

    for _ in 1..=15 {
        game.start_wave();
        for enemy in game.enemies.drain(..) {
            bosses.push((game.wave, enemy.kind.name()));
        }
    }

    assert_eq!(
        bosses,
        [(5, "THE WARDEN"), (10, "THE VOID EYE"), (15, "THE WARDEN")]
    );
}

#[test]
fn a_hit_breaks_the_combo_and_blocks_immediate_repeat_damage() {
    rand::srand(42);
    let mut game = Game::new(Audio::default());
    game.reset();
    game.combo = 12;

    game.hurt_player(15.0, 0.0);
    assert_eq!(game.p.hp, 85.0);
    assert_eq!(game.combo, 0);
    game.hurt_player(15.0, 0.0);
    assert_eq!(game.p.hp, 85.0);
}

#[test]
fn retry_after_lethal_damage_starts_a_fresh_run() {
    rand::srand(42);
    let mut game = Game::new(Audio::default());
    game.reset();
    game.score = 500;
    game.hurt_player(150.0, 0.0);
    assert!(game.state == State::GameOver);
    assert_eq!(game.p.hp, 0.0);

    game.reset();

    assert!(game.state == State::Play);
    assert_eq!(game.wave, 1);
    assert_eq!(game.score, 0);
    assert_eq!(game.p.hp, 100.0);
}

#[test]
fn wave_one_pays_for_a_gun_and_retry_clears_the_loadout() {
    let mut game = Game::new(Audio::default());
    game.reset();
    game.forge(Weapon::Rail);
    assert_eq!(game.arsenal.active, Weapon::Blade);
    for _ in 0..game.to_spawn {
        game.combo += 1;
        game.reward_kill(Kind::Rusher);
    }
    game.open_shop();
    assert_eq!(game.build.shards, 14);
    game.forge(Weapon::Rail);
    assert_eq!(game.build.shards, 2);
    assert_eq!(game.arsenal.active, Weapon::Rail);
    game.attack(Vec2::X);
    let cd = game.arsenal.lock;
    game.cycle_weapon();
    assert_eq!(game.arsenal.active, Weapon::Blade);
    assert_eq!(game.arsenal.lock, cd);
    assert_eq!(game.arsenal.current().chain, 0);
    game.reset();
    assert_eq!(game.arsenal.levels, [1, 0, 0]);
    assert_eq!(game.build.shards, 0);
}

#[test]
fn bonus_card_is_once_per_clear_and_preserves_the_free_pick() {
    let mut game = Game::new(Audio::default());
    game.reset();
    game.open_shop();
    game.choices[0] = Tough;
    game.build.shards = 14;
    game.take_card(0, true);
    assert_eq!(game.rank(Tough), 0);
    game.build.shards = 40;
    game.take_card(0, true);
    assert_eq!(game.build.shards, 25);
    assert_eq!(game.rank(Tough), 1);
    assert_eq!(game.p.max_hp, 125.0);
    assert!(game.state == State::Upgrade);
    game.take_card(0, true);
    assert_eq!(game.build.shards, 25);
    game.choices[0] = Capacitor;
    game.take_card(0, false);
    assert_eq!(game.wave, 2);
    assert_eq!(game.burst, 15.0);
    game.p.hp = 50.0;
    game.open_shop();
    assert_eq!(game.p.hp, 80.0);
}

#[test]
fn rerolls_get_pricier_and_failed_purchases_preserve_the_hand() {
    let mut game = Game::new(Audio::default());
    game.reset();
    game.open_shop();
    game.build.shards = 10;
    game.reroll();
    assert_eq!(game.build.shards, 6);
    let hand = game.choices;
    game.reroll();
    assert_eq!(game.build.shards, 6);
    assert_eq!(game.choices, hand);
    game.build.shards += 1;
    game.reroll();
    assert_eq!(game.build.shards, 0);
}

#[test]
fn boss_rewards_are_distinct_and_exclude_maxed_legendaries() {
    let mut game = Game::new(Audio::default());
    game.wave = 5;
    for _ in 0..5 {
        game.pick_choices();
        let [a, b, c] = game.choices;
        assert_ne!(a, b);
        assert_ne!(b, c);
        assert_ne!(a, c);
        assert!(matches!(a, Volatile | Afterburn));
        assert!(!game.choices.contains(&Optics) && !game.choices.contains(&Crossfire));
        game.take_card(0, false);
        game.wave = 5;
    }
    assert_eq!(game.rank(Volatile), 3);
    assert_eq!(game.rank(Afterburn), 2);
    game.pick_choices();
    assert!(!game.choices.contains(&Volatile) && !game.choices.contains(&Afterburn));
}

fn firing_lane(weapon: Weapon) -> Game {
    let mut game = Game::new(Audio::default());
    game.reset();
    game.build.shards = 12;
    game.forge(weapon);
    for distance in [180.0, 60.0, 1300.0] {
        let mut enemy = foes::make_enemy(Kind::Brute, game.p.pos.x + distance, 1);
        enemy.pos.y = game.p.center().y + enemy.size.y / 2.0;
        game.enemies.push(enemy);
    }
    game
}

#[test]
fn rail_pierces_in_range_and_overloads_on_the_third_shot() {
    let mut game = firing_lane(Weapon::Rail);
    for _ in 0..2 {
        game.attack(Vec2::X);
    }
    let hp = game.enemies[0].max_hp;
    assert_eq!(game.enemies[0].hp, hp - 84.0);
    assert_eq!(game.enemies[1].hp, hp - 84.0);
    assert_eq!(game.enemies[2].hp, hp);
    game.attack(Vec2::X);
    assert!(game.enemies[0].dead);
    assert_eq!(game.arsenal.current().chain, 0);
}

#[test]
fn scatter_stops_pellets_at_the_nearest_body_even_if_spawned_last() {
    let mut game = firing_lane(Weapon::Scatter);
    game.attack(Vec2::X);
    assert_eq!(game.enemies[0].hp, game.enemies[0].max_hp);
    assert_eq!(game.enemies[1].hp, game.enemies[1].max_hp - 65.0);
}

#[test]
fn elite_spawns_have_extra_health_and_pay_the_bonus_once() {
    let mut game = Game::new(Audio::default());
    game.wave = 6;
    game.to_spawn = 6;
    game.spawn(1.0);
    let e = &game.enemies[0];
    assert!(e.elite);
    let normal = foes::make_enemy(e.kind, e.pos.x, game.wave);
    assert_eq!(e.hp, normal.max_hp * 1.5);
    game.damage_enemy(0, 9999.0, Vec2::X, 0.0, false);
    game.damage_enemy(0, 9999.0, Vec2::X, 0.0, false);
    assert_eq!(game.build.shards, 4);
}

#[test]
fn third_level_rail_chains_off_the_farthest_hit_and_respects_the_forge_cap() {
    let mut game = firing_lane(Weapon::Rail);
    game.build.shards = 150;
    for _ in 0..5 {
        game.forge(Weapon::Rail);
    }
    assert_eq!(game.arsenal.levels[Weapon::Rail as usize], 5);
    assert_eq!(game.build.shards, 30);
    let mut target = foes::make_enemy(Kind::Brute, game.p.pos.x + 410.0, 1);
    target.pos.y -= 100.0;
    let hp = target.hp;
    game.enemies.push(target);
    game.arsenal.slots[game.arsenal.active as usize].chain = 2;
    game.attack(Vec2::X);
    assert!(game.enemies[3].hp < hp);
}

#[test]
fn mastered_scatter_clears_local_bullets_but_keeps_shockwaves_and_friendly_fire() {
    let mut game = firing_lane(Weapon::Scatter);
    game.build.shards = 44;
    game.forge(Weapon::Scatter);
    game.forge(Weapon::Scatter);
    let c = game.p.center();
    let mut wave = Proj::bullet(c, Vec2::X, 1.0, false);
    wave.shape = 1;
    game.projs.push(wave);
    game.projs
        .push(Proj::bullet(c + vec2(-70.0, 0.0), Vec2::X, 1.0, false));
    game.projs
        .push(Proj::bullet(c + vec2(-60.0, 0.0), Vec2::X, 1.0, true));
    game.projs
        .push(Proj::bullet(c + vec2(-250.0, 0.0), Vec2::X, 1.0, false));
    game.arsenal.slots[game.arsenal.active as usize].chain = 2;
    game.attack(Vec2::X);
    assert_eq!(game.projs.len(), 3);
    assert!(game.projs.iter().any(|p| p.friendly));
    assert!(game.projs.iter().any(|p| p.shape == 1));
}

#[test]
fn mastered_blade_nova_hits_behind_the_player() {
    let mut game = Game::new(Audio::default());
    game.reset();
    game.build.shards = 44;
    game.forge(Weapon::Blade);
    game.forge(Weapon::Blade);
    let enemy = foes::make_enemy(Kind::Brute, game.p.pos.x - 110.0, 1);
    let hp = enemy.hp;
    game.enemies.push(enemy);
    game.arsenal.slots[game.arsenal.active as usize].chain = 2;
    game.attack(Vec2::X);
    assert!(game.enemies[0].hp < hp);
}

#[test]
fn third_wave_shop_completes_an_available_link_without_duplicating_cards() {
    let mut game = Game::new(Audio::default());
    game.reset();
    game.choices[0] = Tough;
    game.take_card(0, false);
    for wave in [3, 6, 15, 30] {
        game.wave = wave;
        game.pick_choices();
        // The first weighted draw can already complete the link.
        assert!(game.choices[..2].contains(&Capacitor));
        assert_eq!(
            game.choices
                .iter()
                .filter(|&&card| card == Capacitor)
                .count(),
            1
        );
    }
}

#[test]
fn endless_shops_keep_three_valid_cards_after_the_capped_pool_runs_out() {
    let mut game = Game::new(Audio::default());
    game.reset();
    for wave in 1..=200 {
        game.wave = wave;
        game.pick_choices();
        let [a, b, c] = game.choices;
        assert!(a != b && b != c && a != c);
        if let Some(slot) = game
            .choices
            .iter()
            .position(|&card| !matches!(card, Tough | Eclipse | Core))
        {
            game.take_card(slot, false);
        }
        game.enemies.clear();
    }
    assert!(game
        .choices
        .iter()
        .all(|&u| matches!(u, Tough | Eclipse | Core)));
}

#[test]
fn buffered_tap_fires_once_when_the_cooldown_ends() {
    let mut game = Game::new(Audio::default());
    game.p.attack_buffer = 0.15;
    game.arsenal.lock = 0.1;
    assert!(!game.consume_attack(false, 0.05));
    game.arsenal.lock = 0.0;
    assert!(game.consume_attack(false, 0.05));
    assert!(!game.consume_attack(false, 0.05));
    assert!(game.consume_attack(true, 0.05));
}

#[test]
fn aim_undoes_camera_zoom_scroll_and_shake() {
    let mut game = Game::new(Audio::default());
    game.resize(game_viewport(1920, 1080, 1.0));
    game.cam_x = 420.0;
    game.punch = 0.1;
    game.view_shift = vec2(-11.0, 8.0);
    let target = vec2(925.0, 545.0);
    let center = vec2(W, H) * 0.5;
    let mut camera = screen_camera(game.view);
    camera.target.y += game.camera_y();
    camera.zoom *= 1.1;
    let local = target - vec2(game.cam_x, 0.0) + game.view_shift;
    let screen = center + (local - camera.target) * camera.zoom * game.view.size() * 0.5;
    assert!(game.screen_to_world(screen).distance(target) < 0.001);
}

#[test]
fn shopping_clears_queued_attacks_and_allows_switching_at_max_rank() {
    let mut game = Game::new(Audio::default());
    game.reset();
    game.p.attack_buffer = 0.15;
    game.arsenal.slots[game.arsenal.active as usize].chain = 2;
    game.arsenal.lock = 0.48;
    game.open_shop();
    assert_eq!(game.arsenal.current().chain, 0);
    assert_eq!(game.arsenal.lock, 0.0);
    assert!(!game.consume_attack(false, 0.016));
    game.build.shards = 132;
    for _ in 0..5 {
        game.forge(Weapon::Rail);
    }
    game.cycle_weapon();
    assert_eq!(game.arsenal.active, Weapon::Blade);
    game.forge(Weapon::Rail);
    assert_eq!(game.arsenal.active, Weapon::Rail);
    assert_eq!(game.build.shards, 0);
}

#[test]
fn swapping_keeps_recovery_and_finisher_progress_per_weapon() {
    let mut game = firing_lane(Weapon::Rail);
    game.equip(Weapon::Scatter);
    assert_eq!(game.arsenal.active, Weapon::Rail);
    game.attack(Vec2::Y);
    game.equip(Weapon::Blade);
    assert!(!game.consume_attack(true, 0.01));
    game.arsenal.tick(0.19);
    assert!(game.consume_attack(true, 0.01));
    game.attack(Vec2::Y);
    game.arsenal.tick(0.25);
    game.equip(Weapon::Rail);
    assert_eq!(game.arsenal.current().chain, 1);
    assert!(!game.consume_attack(true, 0.01));
    game.arsenal.tick(0.3);
    assert!(game.consume_attack(true, 0.01));
    game.attack(Vec2::Y);
    game.equip(Weapon::Blade);
    game.arsenal.tick(1.4);
    assert_eq!(game.arsenal.current().chain, 0);
    game.equip(Weapon::Rail);
    assert_eq!(game.arsenal.current().chain, 2);
}

#[test]
fn rail_rewards_distance_and_marks_for_one_follow_up() {
    let mut game = firing_lane(Weapon::Rail);
    game.enemies[0].pos.x = game.p.pos.x + 500.0;
    game.attack(Vec2::X);
    let distant = &game.enemies[0];
    assert_eq!(distant.max_hp - distant.hp, 63.0);
    assert!(distant.marked > 0.0);
    game.arsenal.tick(0.2);
    game.equip(Weapon::Blade);
    let hp = game.enemies[1].hp;
    game.attack(Vec2::X);
    assert_eq!(hp - game.enemies[1].hp, 42.0);
    assert_eq!(game.enemies[1].marked, 0.0);
    game.arsenal.tick(0.22);
    game.attack(Vec2::X);
    assert_eq!(hp - game.enemies[1].hp, 70.0);
}

#[test]
fn scatter_breaches_a_facing_guard_only_at_close_range_then_recovers() {
    let mut game = firing_lane(Weapon::Scatter);
    let mut guard = foes::make_enemy(Kind::Guard, game.p.pos.x + 180.0, 1);
    guard.face = -1.0;
    guard.pos.y = game.p.center().y + guard.size.y / 2.0;
    guard.hp = 500.0;
    game.enemies = vec![guard];
    game.attack(Vec2::X);
    assert_eq!(game.enemies[0].hp, 500.0);
    game.arsenal.tick(0.23);
    assert!(game.consume_attack(true, 0.01));
    game.enemies[0].pos.x = game.p.pos.x + 40.0;
    game.attack(Vec2::X);
    assert!(game.enemies[0].stun > 0.0);
    assert!(game.enemies[0].hp < 500.0);
    game.arsenal.tick(0.4);
    assert!(!game.consume_attack(true, 0.01));
}

#[test]
fn blade_parry_refunds_dash_only_on_a_reflection() {
    let mut game = Game::new(Audio::default());
    game.reset();
    game.p.dash_cd = 0.7;
    game.attack(Vec2::X);
    assert_eq!(game.p.dash_cd, 0.7);
    game.projs.push(Proj::bullet(
        game.p.center() + Vec2::X * 50.0,
        -Vec2::X,
        1.0,
        false,
    ));
    game.arsenal.tick(0.22);
    game.attack(Vec2::X);
    assert!(game.projs[0].friendly);
    assert_eq!(game.p.dash_cd, 0.0);
}

#[test]
fn quitting_a_paused_run_clears_combat_state_and_purchases() {
    let mut game = firing_lane(Weapon::Scatter);
    game.paused = true;
    game.clear_run();
    assert!(game.state == State::Title);
    assert!(!game.paused);
    assert!(game.enemies.is_empty());
    assert_eq!(game.arsenal.levels, [1, 0, 0]);
    game.reset();
    assert!(game.state == State::Play);
    assert_eq!(game.wave, 1);
}
