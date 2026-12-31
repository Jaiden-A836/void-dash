use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};
use macroquad::rand;
use std::f32::consts::PI;

pub const S_DASH: usize = 0;
pub const S_SLASH: usize = 1;
pub const S_HIT: usize = 2;
pub const S_SPLAT: usize = 3;
pub const S_KILL: usize = 4;
pub const S_HURT: usize = 5;
pub const S_OVER: usize = 6;
pub const S_UPGRADE: usize = 7;
pub const S_SHOOT: usize = 8;
pub const S_RAIL: usize = 9;
pub const S_SCATTER: usize = 10;
pub const S_CHIME: usize = 11; // 6 pitches: 11..=16

fn wav(samples: &[f32]) -> Vec<u8> {
    let sr = 22050u32;
    let n = samples.len() as u32;
    let mut v = Vec::with_capacity(44 + samples.len() * 2);
    v.extend(b"RIFF");
    v.extend((36 + n * 2).to_le_bytes());
    v.extend(b"WAVEfmt ");
    v.extend(16u32.to_le_bytes());
    v.extend(1u16.to_le_bytes());
    v.extend(1u16.to_le_bytes());
    v.extend(sr.to_le_bytes());
    v.extend((sr * 2).to_le_bytes());
    v.extend(2u16.to_le_bytes());
    v.extend(16u16.to_le_bytes());
    v.extend(b"data");
    v.extend((n * 2).to_le_bytes());
    for s in samples {
        v.extend(((s.clamp(-1.0, 1.0) * 30000.0) as i16).to_le_bytes());
    }
    v
}

fn synth(dur: f32, f: impl Fn(f32, f32) -> f32) -> Vec<u8> {
    let sr = 22050.0;
    let n = (dur * sr) as usize;
    let mut s = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / sr;
        s.push(f(t, t / dur) * 0.4);
    }
    wav(&s)
}

fn noise() -> f32 {
    rand::gen_range(-1.0f32, 1.0)
}

fn chirp(f0: f32, f1: f32, dur: f32, t: f32) -> f32 {
    let k = (f1 / f0).ln();
    (2.0 * PI * f0 * dur / k * ((k * t / dur).exp() - 1.0)).sin()
}

fn square(f: f32, t: f32) -> f32 {
    if (2.0 * PI * f * t).sin() >= 0.0 {
        1.0
    } else {
        -1.0
    }
}

#[derive(Default)]
pub struct Audio {
    sounds: Vec<Sound>,
}

impl Audio {
    /// Builds all effects in memory. If no audio device works, every call is a silent no-op.
    pub async fn new() -> Audio {
        let mut raw: Vec<Vec<u8>> = vec![
            synth(0.18, |t, p| (chirp(900.0, 160.0, 0.18, t) * 0.6 + noise() * 0.5) * (1.0 - p)),
            synth(0.09, |_, p| noise() * (1.0 - p).powi(3)),
            synth(0.08, |t, p| (square(140.0, t) * 0.6 + noise() * 0.4) * (1.0 - p).powi(2)),
            synth(0.25, |_, p| noise() * 0.9 * (1.0 - p).powi(2)),
            synth(0.30, |t, p| (chirp(160.0, 40.0, 0.3, t) * 0.8 + noise() * 0.4 * (1.0 - p)) * (1.0 - p)),
            synth(0.25, |t, p| ((t * 220.0) % 1.0 * 2.0 - 1.0) * (1.0 - p)),
            synth(0.90, |t, p| chirp(300.0, 40.0, 0.9, t) * (1.0 - p)),
            synth(0.35, |t, p| {
                let f = [523.0, 659.0, 784.0, 1046.0][((p * 4.0) as usize).min(3)];
                (2.0 * PI * f * t).sin() * (1.0 - p)
            }),
            synth(0.15, |t, p| square(1.0, t) * 0.0 + chirp(500.0, 150.0, 0.15, t) * (1.0 - p)),
            synth(0.32, |t, p| {
                (chirp(2100.0, 110.0, 0.32, t) * 0.6 + noise() * 0.25) * (1.0 - p).powi(2)
            }),
            synth(0.28, |t, p| {
                noise() * 0.85 * (1.0 - p).powi(6)
                    + chirp(155.0, 35.0, 0.28, t) * 0.85 * (1.0 - p).powi(2)
            }),
        ];
        for r in [1.0f32, 1.125, 1.25, 1.5, 1.667, 2.0] {
            let f = 520.0 * r;
            raw.push(synth(0.14, move |t, p| {
                (2.0 * PI * f * t).sin() * (1.0 - p).powi(2) + 0.3 * (4.0 * PI * f * t).sin() * (1.0 - p)
            }));
        }
        let mut sounds = Vec::new();
        for bytes in raw {
            match load_sound_from_bytes(&bytes).await {
                Ok(s) => sounds.push(s),
                Err(_) => {
                    sounds.clear();
                    break;
                }
            }
        }
        Audio { sounds }
    }

    pub fn play(&self, i: usize, volume: f32) {
        if let Some(s) = self.sounds.get(i) {
            play_sound(s, PlaySoundParams { looped: false, volume });
        }
    }
}
