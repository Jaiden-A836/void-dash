//! Gameplay checks that run without a window or audio device.

use super::*;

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
