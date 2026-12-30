//! Real-time chiptune voices. Nothing in this file allocates once the synth is built.

use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wave {
    Pulse(f32),
    /// Triangle stepped to 16 levels, like an 8-bit sound chip.
    Triangle4,
    Triangle,
    Saw,
    Sine,
    /// Two-operator FM: carrier sine modulated by a sine at `ratio` with `index`.
    Fm {
        ratio: f32,
        index: f32,
    },
    /// Long-period noise.
    Noise,
    /// Short-period (metallic) noise.
    NoiseShort,
    /// Drum kit: the note number picks kick, snare or hat.
    Drums,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Inst {
    pub wave: Wave,
    pub attack: f32,
    pub decay: f32,
    pub sustain: f32,
    pub release: f32,
    pub volume: f32,
    pub vibrato_depth: f32,
    pub vibrato_rate: f32,
    /// Square-ish volume steps (no smooth envelope), for the PC speaker.
    pub gate_only: bool,
}

impl Inst {
    pub const fn new(wave: Wave, volume: f32) -> Inst {
        Inst {
            wave,
            attack: 0.003,
            decay: 0.12,
            sustain: 0.6,
            release: 0.06,
            volume,
            vibrato_depth: 0.0,
            vibrato_rate: 5.5,
            gate_only: false,
        }
    }

    pub const fn env(mut self, attack: f32, decay: f32, sustain: f32, release: f32) -> Inst {
        self.attack = attack;
        self.decay = decay;
        self.sustain = sustain;
        self.release = release;
        self
    }

    pub const fn vibrato(mut self, depth: f32, rate: f32) -> Inst {
        self.vibrato_depth = depth;
        self.vibrato_rate = rate;
        self
    }

    pub const fn gated(mut self) -> Inst {
        self.gate_only = true;
        self
    }
}

pub fn midi_hz(note: f32) -> f32 {
    440.0 * 2f32.powf((note - 69.0) / 12.0)
}

#[derive(Clone, Copy)]
pub struct Voice {
    inst: Inst,
    freq: f32,
    note: u8,
    phase: f32,
    mod_phase: f32,
    lfsr: u16,
    noise_out: f32,
    level: f32,
    age: f32,
    gate: bool,
    active: bool,
    drum_pitch: f32,
}

impl Default for Voice {
    fn default() -> Self {
        Voice {
            inst: Inst::new(Wave::Pulse(0.5), 0.0),
            freq: 440.0,
            note: 69,
            phase: 0.0,
            mod_phase: 0.0,
            lfsr: 1,
            noise_out: 1.0,
            level: 0.0,
            age: 0.0,
            gate: false,
            active: false,
            drum_pitch: 0.0,
        }
    }
}

impl Voice {
    pub fn note_on(&mut self, inst: Inst, note: u8, velocity: f32) {
        self.inst = Inst {
            volume: inst.volume * velocity,
            ..inst
        };
        self.note = note;
        self.freq = midi_hz(note as f32);
        self.age = 0.0;
        self.gate = true;
        self.active = true;
        self.drum_pitch = 1.0;
        if !matches!(inst.wave, Wave::Noise | Wave::NoiseShort | Wave::Drums) {
            self.phase = 0.0;
        }
    }

    pub fn note_off(&mut self) {
        self.gate = false;
    }

    pub fn set_freq(&mut self, hz: f32) {
        self.freq = hz;
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    fn envelope(&mut self, dt: f32) -> f32 {
        let i = &self.inst;
        if i.gate_only {
            self.level = if self.gate { 1.0 } else { 0.0 };
            if !self.gate {
                self.active = false;
            }
            return self.level;
        }
        if self.gate {
            let target = if self.age < i.attack {
                self.age / i.attack.max(1e-4)
            } else {
                let d = (self.age - i.attack) / i.decay.max(1e-4);
                if d < 1.0 {
                    1.0 - (1.0 - i.sustain) * d
                } else {
                    i.sustain
                }
            };
            self.level = target;
        } else {
            self.level -= dt / i.release.max(1e-4);
            if self.level <= 0.0 {
                self.level = 0.0;
                self.active = false;
            }
        }
        self.level
    }

    fn step_noise(&mut self, short: bool) {
        let tap = if short { 6 } else { 1 };
        let bit = (self.lfsr ^ (self.lfsr >> tap)) & 1;
        self.lfsr = (self.lfsr >> 1) | (bit << 14);
        self.noise_out = if self.lfsr & 1 == 0 { 1.0 } else { -1.0 };
    }

    pub fn sample(&mut self, rate: f32) -> f32 {
        if !self.active {
            return 0.0;
        }
        let dt = 1.0 / rate;
        self.age += dt;
        let env = self.envelope(dt);
        let mut freq = self.freq;
        if self.inst.vibrato_depth > 0.0 && self.age > 0.15 {
            freq *= 2f32.powf(
                self.inst.vibrato_depth * (TAU * self.inst.vibrato_rate * self.age).sin() / 12.0,
            );
        }
        let out = match self.inst.wave {
            Wave::Pulse(duty) => {
                self.advance(freq, rate);
                if self.phase < duty { 1.0 } else { -1.0 }
            }
            Wave::Triangle4 => {
                self.advance(freq, rate);
                let tri = 1.0 - 4.0 * (self.phase - 0.5).abs();
                (tri * 7.5).round() / 7.5
            }
            Wave::Triangle => {
                self.advance(freq, rate);
                1.0 - 4.0 * (self.phase - 0.5).abs()
            }
            Wave::Saw => {
                self.advance(freq, rate);
                self.phase * 2.0 - 1.0
            }
            Wave::Sine => {
                self.advance(freq, rate);
                (TAU * self.phase).sin()
            }
            Wave::Fm { ratio, index } => {
                self.advance(freq, rate);
                self.mod_phase = (self.mod_phase + freq * ratio / rate).fract();
                let decay = (-self.age * 6.0).exp();
                (TAU * self.phase + index * (0.4 + decay) * (TAU * self.mod_phase).sin()).sin()
            }
            Wave::Noise | Wave::NoiseShort => {
                if self.advance(freq * 4.0, rate) {
                    self.step_noise(self.inst.wave == Wave::NoiseShort);
                }
                self.noise_out
            }
            Wave::Drums => self.drum(rate),
        };
        out * env * self.inst.volume
    }

    fn drum(&mut self, rate: f32) -> f32 {
        let age = self.age;
        match self.note {
            0..=36 => {
                self.drum_pitch = 150.0 * (-age * 28.0).exp() + 45.0;
                self.advance(self.drum_pitch, rate);
                let amp = (-age * 9.0).exp();
                if age > 0.35 {
                    self.active = false;
                }
                (TAU * self.phase).sin() * amp * 1.4
            }
            37..=40 => {
                if self.advance(5200.0, rate) {
                    self.step_noise(false);
                }
                let amp = (-age * 18.0).exp();
                if age > 0.25 {
                    self.active = false;
                }
                let body = (TAU * age * 190.0).sin() * (-age * 30.0).exp();
                (self.noise_out * 0.8 + body * 0.6) * amp
            }
            _ => {
                if self.advance(9000.0, rate) {
                    self.step_noise(true);
                }
                let amp = (-age * 45.0).exp();
                if age > 0.1 {
                    self.active = false;
                }
                self.noise_out * amp * 0.5
            }
        }
    }

    /// Advances the phase; returns true when it wrapped.
    fn advance(&mut self, freq: f32, rate: f32) -> bool {
        self.phase += freq / rate;
        if self.phase >= 1.0 {
            self.phase -= self.phase.floor();
            true
        } else {
            false
        }
    }
}

/// One-pole low-pass filter.
#[derive(Clone, Copy, Default)]
pub struct LowPass {
    state: f32,
}

impl LowPass {
    pub fn run(&mut self, x: f32, k: f32) -> f32 {
        self.state += (x - self.state) * k;
        self.state
    }
}

/// One-pole high-pass filter that removes DC offset.
#[derive(Clone, Copy, Default)]
pub struct HighPass {
    prev_in: f32,
    prev_out: f32,
}

impl HighPass {
    pub fn run(&mut self, x: f32) -> f32 {
        let y = 0.996 * (self.prev_out + x - self.prev_in);
        self.prev_in = x;
        self.prev_out = y;
        y
    }
}
