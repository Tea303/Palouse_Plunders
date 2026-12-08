use std::collections::HashMap;
use macroquad::audio::{load_sound, play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound};
use macroquad::prelude::get_time;

#[derive(Hash, Eq, PartialEq, Clone, Copy, Debug)]
pub enum Sfx {
    Hit,
    // Add more later: Shoot, Kill, UiClick, etc.
}

pub struct AudioManager {
    sfx: HashMap<Sfx, Sound>,
    last_played: HashMap<Sfx, f64>,
    bgm: Option<Sound>,
    pub master_volume: f32,
    pub bgm_volume: f32,
    pub sfx_volume: f32,
    sfx_cooldown: f64,
}

impl AudioManager {
    /// Asynchronously loads all audio assets at startup.
    pub async fn load() -> Self {
        let mut sfx = HashMap::new();

        if let Ok(hit) = load_sound("assets/audio/squirlHit.wav").await {
            sfx.insert(Sfx::Hit, hit);
        }

        let bgm = load_sound("assets/audio/bgm.ogg").await.ok();

        Self {
            sfx,
            last_played: HashMap::new(),
            bgm,
            master_volume: 1.0,
            bgm_volume: 0.4,
            sfx_volume: 0.8,
            sfx_cooldown: 0.06, // 60ms minimum gap between identical sounds
        }
    }

    pub fn play_sfx(&mut self, effect: Sfx) {
        let now = get_time();
        if let Some(&last) = self.last_played.get(&effect) {
            if now - last < self.sfx_cooldown {
                return; // Skip to prevent volume spikes
            }
        }

        if let Some(sound) = self.sfx.get(&effect) {
            play_sound(
                sound,
                PlaySoundParams {
                    looped: false,
                    volume: (self.master_volume * self.sfx_volume).clamp(0.0, 1.0),
                },
            );
            self.last_played.insert(effect, now);
        }
    }

    pub fn play_bgm(&self) {
        if let Some(sound) = &self.bgm {
            play_sound(
                sound,
                PlaySoundParams {
                    looped: true,
                    volume: (self.master_volume * self.bgm_volume).clamp(0.0, 1.0),
                },
            );
        }
    }

    pub fn stop_bgm(&self) {
        if let Some(sound) = &self.bgm {
            stop_sound(sound);
        }
    }

    pub fn update_bgm_volume(&self) {
        if let Some(sound) = &self.bgm {
            set_sound_volume(sound, (self.master_volume * self.bgm_volume).clamp(0.0, 1.0));
        }
    }
}