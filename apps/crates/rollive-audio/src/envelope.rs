use crate::decibels::coefficient;

/// Peak follower; a zero attack tracks rises instantly, which is what keeps a limiter's ceiling.
#[derive(Debug, Clone)]
pub struct Envelope {
    attack: f32,
    release: f32,
    level: f32,
}

impl Envelope {
    pub fn new(attack_ms: f32, release_ms: f32, rate: u32) -> Self {
        Self {
            attack: coefficient(attack_ms, rate),
            release: coefficient(release_ms, rate),
            level: 0.0,
        }
    }

    pub fn follow(&mut self, input: f32) -> f32 {
        let input = input.abs();
        let coefficient = if input > self.level {
            self.attack
        } else {
            self.release
        };
        self.level = input + coefficient * (self.level - input);
        self.level
    }
}
