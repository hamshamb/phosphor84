//! Procedural audio: a small mixer running in the output device callback, fed by commands
//! from the game thread. If no device is available the game runs silently.

pub mod music;
pub mod synth;

use crate::cabinets::CabinetId;
use music::Track;
use std::sync::mpsc::{Receiver, Sender, channel};
use synth::{HighPass, Inst, LowPass, Voice, Wave};
use tinyaudio::{OutputDevice, OutputDeviceParameters, run_output_device};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sfx {
    MenuMove,
    MenuOk,
    MenuBack,
    Move,
    Rotate,
    Lock,
    HardDrop,
    Clear(u8),
    LevelUp,
    GameOver,
    Complete,
    Best,
    Pause,
}

impl Sfx {
    pub fn caption(self) -> &'static str {
        match self {
            Sfx::MenuMove | Sfx::MenuOk | Sfx::MenuBack | Sfx::Move | Sfx::Rotate => "",
            Sfx::Lock => "THUD",
            Sfx::HardDrop => "SLAM",
            Sfx::Clear(4) => "FOUR LINES!",
            Sfx::Clear(_) => "LINE CLEAR",
            Sfx::LevelUp => "LEVEL UP",
            Sfx::GameOver => "GAME OVER",
            Sfx::Complete => "FANFARE",
            Sfx::Best => "NEW BEST",
            Sfx::Pause => "PAUSE",
        }
    }
}

/// The sound chip each cabinet imitates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    Shell,
    Terminal,
    Speaker,
    PcFm,
    Arcade,
    Console8,
    Handheld,
    Console16,
    HandheldColor,
}

impl Profile {
    pub fn for_cabinet(id: CabinetId) -> Profile {
        match id {
            CabinetId::Phosphor => Profile::Terminal,
            CabinetId::Micro => Profile::Speaker,
            CabinetId::Pixel => Profile::PcFm,
            CabinetId::CoinOp => Profile::Arcade,
            CabinetId::Cartridge => Profile::Console8,
            CabinetId::Pocket => Profile::Handheld,
            CabinetId::Super => Profile::Console16,
            CabinetId::PocketColor => Profile::HandheldColor,
        }
    }

    fn tone(self) -> Inst {
        let wave = match self {
            Profile::Shell => Wave::Triangle,
            Profile::Terminal | Profile::Speaker => Wave::Pulse(0.5),
            Profile::PcFm => Wave::Fm {
                ratio: 2.0,
                index: 0.8,
            },
            Profile::Arcade => Wave::Fm {
                ratio: 3.0,
                index: 1.2,
            },
            Profile::Console8 => Wave::Pulse(0.25),
            Profile::Handheld => Wave::Pulse(0.5),
            Profile::Console16 => Wave::Sine,
            Profile::HandheldColor => Wave::Pulse(0.125),
        };
        let inst = Inst::new(wave, 0.3).env(0.001, 0.05, 0.8, 0.02);
        if matches!(self, Profile::Speaker | Profile::Terminal) {
            inst.gated()
        } else {
            inst
        }
    }

    /// Low-pass coefficient: small speakers and filtered outputs sound duller.
    fn filter(self) -> f32 {
        match self {
            Profile::Speaker | Profile::Terminal => 0.9,
            Profile::Handheld | Profile::HandheldColor => 0.35,
            Profile::Console16 => 0.45,
            _ => 0.6,
        }
    }

    pub fn tracks(self) -> &'static [usize] {
        match self {
            Profile::Shell => &[0],
            Profile::Terminal => &[],
            Profile::Speaker => &[1],
            Profile::PcFm => &[2],
            Profile::Arcade => &[3],
            Profile::Console8 => &[4, 5],
            Profile::Handheld => &[6, 7],
            Profile::Console16 => &[8, 9],
            Profile::HandheldColor => &[10, 11],
        }
    }
}

#[derive(Clone, Copy)]
struct Step {
    noise: bool,
    f0: f32,
    f1: f32,
    dur: f32,
    vol: f32,
}

const fn tone(f0: f32, f1: f32, dur: f32, vol: f32) -> Step {
    Step {
        noise: false,
        f0,
        f1,
        dur,
        vol,
    }
}

const fn noise(f0: f32, f1: f32, dur: f32, vol: f32) -> Step {
    Step {
        noise: true,
        f0,
        f1,
        dur,
        vol,
    }
}

macro_rules! seq {
    ($($s:expr),* $(,)?) => {{
        const S: &[Step] = &[$($s),*];
        S
    }};
}

fn steps(sfx: Sfx) -> &'static [Step] {
    match sfx {
        Sfx::MenuMove => seq![tone(660.0, 660.0, 0.03, 0.5)],
        Sfx::MenuOk => seq![tone(660.0, 660.0, 0.04, 0.6), tone(990.0, 990.0, 0.07, 0.6)],
        Sfx::MenuBack => seq![tone(520.0, 390.0, 0.07, 0.5)],
        Sfx::Move => seq![tone(300.0, 300.0, 0.018, 0.35)],
        Sfx::Rotate => seq![tone(500.0, 720.0, 0.035, 0.4)],
        Sfx::Lock => seq![noise(1800.0, 700.0, 0.05, 0.45)],
        Sfx::HardDrop => seq![
            noise(3000.0, 400.0, 0.09, 0.6),
            tone(180.0, 70.0, 0.06, 0.5)
        ],
        Sfx::Clear(1) => seq![
            tone(523.0, 523.0, 0.05, 0.6),
            tone(659.0, 659.0, 0.05, 0.6),
            tone(784.0, 784.0, 0.09, 0.6)
        ],
        Sfx::Clear(2) => seq![
            tone(523.0, 523.0, 0.045, 0.6),
            tone(659.0, 659.0, 0.045, 0.6),
            tone(784.0, 784.0, 0.045, 0.6),
            tone(1047.0, 1047.0, 0.1, 0.6),
        ],
        Sfx::Clear(3) => seq![
            tone(587.0, 587.0, 0.04, 0.6),
            tone(740.0, 740.0, 0.04, 0.6),
            tone(880.0, 880.0, 0.04, 0.6),
            tone(1175.0, 1175.0, 0.04, 0.6),
            tone(1480.0, 1480.0, 0.12, 0.6),
        ],
        Sfx::Clear(_) => seq![
            noise(4000.0, 1500.0, 0.06, 0.5),
            tone(523.0, 523.0, 0.05, 0.65),
            tone(659.0, 659.0, 0.05, 0.65),
            tone(784.0, 784.0, 0.05, 0.65),
            tone(1047.0, 1047.0, 0.05, 0.65),
            tone(784.0, 784.0, 0.05, 0.65),
            tone(1047.0, 1047.0, 0.05, 0.65),
            tone(1319.0, 1319.0, 0.05, 0.65),
            tone(1568.0, 1568.0, 0.18, 0.65),
        ],
        Sfx::LevelUp => seq![
            tone(784.0, 784.0, 0.06, 0.6),
            tone(988.0, 988.0, 0.06, 0.6),
            tone(1175.0, 1175.0, 0.06, 0.6),
            tone(1568.0, 1568.0, 0.16, 0.6),
        ],
        Sfx::GameOver => seq![
            tone(392.0, 392.0, 0.16, 0.6),
            tone(330.0, 330.0, 0.16, 0.6),
            tone(262.0, 262.0, 0.16, 0.6),
            tone(196.0, 98.0, 0.5, 0.6),
        ],
        Sfx::Complete => seq![
            tone(523.0, 523.0, 0.1, 0.6),
            tone(659.0, 659.0, 0.1, 0.6),
            tone(784.0, 784.0, 0.1, 0.6),
            tone(1047.0, 1047.0, 0.3, 0.6),
        ],
        Sfx::Best => seq![
            tone(659.0, 659.0, 0.08, 0.6),
            tone(784.0, 784.0, 0.08, 0.6),
            tone(988.0, 988.0, 0.08, 0.6),
            tone(1319.0, 1319.0, 0.25, 0.6),
        ],
        Sfx::Pause => seq![tone(880.0, 880.0, 0.05, 0.5), tone(660.0, 660.0, 0.06, 0.5)],
    }
}

enum Cmd {
    Music(Option<usize>),
    Sfx(Sfx),
    Profile(Profile),
    Volume { master: f32, music: f32, sfx: f32 },
}

struct SfxPlayer {
    steps: &'static [Step],
    index: usize,
    t: f32,
    phase: f32,
    lfsr: u16,
    out: f32,
}

impl SfxPlayer {
    fn new() -> Self {
        SfxPlayer {
            steps: &[],
            index: 0,
            t: 0.0,
            phase: 0.0,
            lfsr: 1,
            out: 1.0,
        }
    }

    fn start(&mut self, steps: &'static [Step]) {
        self.steps = steps;
        self.index = 0;
        self.t = 0.0;
    }

    fn sample(&mut self, rate: f32, tone: &Inst) -> f32 {
        let Some(step) = self.steps.get(self.index) else {
            return 0.0;
        };
        let k = (self.t / step.dur).min(1.0);
        let freq = step.f0 * (step.f1 / step.f0).powf(k);
        let env = if tone.gate_only { 1.0 } else { 1.0 - k * 0.6 };
        self.phase += freq / rate;
        let wrapped = self.phase >= 1.0;
        self.phase = self.phase.fract();
        let v = if step.noise {
            if wrapped {
                let bit = (self.lfsr ^ (self.lfsr >> 1)) & 1;
                self.lfsr = (self.lfsr >> 1) | (bit << 14);
                self.out = if self.lfsr & 1 == 0 { 1.0 } else { -1.0 };
            }
            self.out * (1.0 - k)
        } else {
            match tone.wave {
                Wave::Pulse(d) => {
                    if self.phase < d {
                        1.0
                    } else {
                        -1.0
                    }
                }
                Wave::Sine => (std::f32::consts::TAU * self.phase).sin(),
                Wave::Fm { ratio, index } => {
                    let p = std::f32::consts::TAU * self.phase;
                    (p + index * (p * ratio).sin()).sin()
                }
                _ => 1.0 - 4.0 * (self.phase - 0.5).abs(),
            }
        };
        self.t += 1.0 / rate;
        if self.t >= step.dur {
            self.t = 0.0;
            self.index += 1;
        }
        v * env * step.vol * tone.volume
    }
}

const MAX_VOICES: usize = 6;

struct Player {
    track: usize,
    row: u32,
    acc: f32,
    pos: [usize; MAX_VOICES],
    off_at: [u32; MAX_VOICES],
}

struct Mixer {
    rate: f32,
    rx: Receiver<Cmd>,
    tracks: Vec<Track>,
    player: Option<Player>,
    voices: [Voice; MAX_VOICES],
    sfx: [SfxPlayer; 2],
    profile: Profile,
    tone: Inst,
    master: f32,
    music: f32,
    effects: f32,
    lp: [LowPass; 2],
    hp: [HighPass; 2],
    echo: Vec<f32>,
    echo_pos: usize,
}

impl Mixer {
    fn new(rate: usize, rx: Receiver<Cmd>) -> Self {
        Mixer {
            rate: rate as f32,
            rx,
            tracks: music::build_all(),
            player: None,
            voices: [Voice::default(); MAX_VOICES],
            sfx: [SfxPlayer::new(), SfxPlayer::new()],
            profile: Profile::Shell,
            tone: Profile::Shell.tone(),
            master: 0.0,
            music: 0.0,
            effects: 0.0,
            lp: [LowPass::default(); 2],
            hp: [HighPass::default(); 2],
            echo: vec![0.0; rate * 18 / 100],
            echo_pos: 0,
        }
    }

    fn handle(&mut self, cmd: Cmd) {
        match cmd {
            Cmd::Music(track) => {
                for v in &mut self.voices {
                    v.note_off();
                }
                self.player = track
                    .filter(|&t| t < self.tracks.len())
                    .map(|track| Player {
                        track,
                        row: u32::MAX,
                        acc: f32::MAX,
                        pos: [0; MAX_VOICES],
                        off_at: [u32::MAX; MAX_VOICES],
                    });
            }
            Cmd::Sfx(s) => {
                if self.profile == Profile::Terminal
                    && !matches!(
                        s,
                        Sfx::Clear(_) | Sfx::GameOver | Sfx::LevelUp | Sfx::Best | Sfx::Complete
                    )
                {
                    return;
                }
                let lane = matches!(s, Sfx::Move | Sfx::Rotate | Sfx::MenuMove) as usize;
                self.sfx[lane].start(steps(s));
            }
            Cmd::Profile(p) => {
                self.profile = p;
                self.tone = p.tone();
            }
            Cmd::Volume { master, music, sfx } => {
                self.master = master;
                self.music = music;
                self.effects = sfx;
            }
        }
    }

    fn advance_music(&mut self) {
        let Some(player) = self.player.as_mut() else {
            return;
        };
        let track = &self.tracks[player.track];
        let spr = self.rate / track.rows_per_sec;
        player.acc += 1.0;
        if player.acc < spr {
            return;
        }
        player.acc = if player.acc == f32::MAX {
            0.0
        } else {
            player.acc - spr
        };
        player.row = if player.row == u32::MAX {
            0
        } else {
            (player.row + 1) % track.length
        };
        for (c, ch) in track.channels.iter().enumerate().take(MAX_VOICES) {
            let crow = player.row % ch.length;
            if player.off_at[c] == player.row {
                self.voices[c].note_off();
                player.off_at[c] = u32::MAX;
            }
            if crow == 0 {
                player.pos[c] = 0;
            }
            while let Some(note) = ch.notes.get(player.pos[c]) {
                if note.start != crow {
                    break;
                }
                self.voices[c].note_on(ch.inst, note.pitch, 1.0);
                player.off_at[c] = (player.row + note.len) % track.length;
                player.pos[c] += 1;
            }
        }
    }

    fn render(&mut self, out: &mut [f32]) {
        while let Ok(cmd) = self.rx.try_recv() {
            self.handle(cmd);
        }
        let echo_len = self.echo.len();
        let use_echo = self.profile == Profile::Console16;
        let k = self.profile.filter();
        for frame in out.as_chunks_mut::<2>().0 {
            self.advance_music();
            let (mut l, mut r) = (0.0, 0.0);
            if let Some(player) = &self.player {
                let track = &self.tracks[player.track];
                for (c, ch) in track.channels.iter().enumerate().take(MAX_VOICES) {
                    let s = self.voices[c].sample(self.rate);
                    l += s * (1.0 - ch.pan.max(0.0));
                    r += s * (1.0 + ch.pan.min(0.0));
                }
            } else {
                for v in &mut self.voices {
                    v.sample(self.rate);
                }
            }
            l *= self.music;
            r *= self.music;
            let fx = (self.sfx[0].sample(self.rate, &self.tone)
                + self.sfx[1].sample(self.rate, &self.tone))
                * self.effects;
            l += fx;
            r += fx;
            if use_echo {
                let delayed = self.echo[self.echo_pos];
                self.echo[self.echo_pos] = (l + r) * 0.5 + delayed * 0.35;
                self.echo_pos = (self.echo_pos + 1) % echo_len;
                l += delayed * 0.3;
                r += delayed * 0.3;
            }
            let l = self.hp[0].run(self.lp[0].run(l, k)) * self.master;
            let r = self.hp[1].run(self.lp[1].run(r, k)) * self.master;
            frame[0] = soft_clip(l);
            frame[1] = soft_clip(r);
        }
    }
}

fn soft_clip(x: f32) -> f32 {
    let x = x.clamp(-1.5, 1.5);
    x - x * x * x / 6.75
}

pub struct Audio {
    tx: Option<Sender<Cmd>>,
    _device: Option<OutputDevice>,
    pub error: Option<String>,
    music: Option<usize>,
    profile: Profile,
    volumes: (f32, f32, f32),
}

impl Audio {
    pub fn start() -> Audio {
        let (tx, rx) = channel();
        let rate = 44_100;
        let mut mixer = Mixer::new(rate, rx);
        let params = OutputDeviceParameters {
            sample_rate: rate,
            channels_count: 2,
            channel_sample_count: 1024,
        };
        match run_output_device(params, move |data| mixer.render(data)) {
            Ok(device) => Audio {
                tx: Some(tx),
                _device: Some(device),
                error: None,
                music: None,
                profile: Profile::Shell,
                volumes: (-1.0, -1.0, -1.0),
            },
            Err(err) => Audio {
                tx: None,
                _device: None,
                error: Some(err.to_string()),
                music: None,
                profile: Profile::Shell,
                volumes: (-1.0, -1.0, -1.0),
            },
        }
    }

    fn send(&self, cmd: Cmd) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(cmd);
        }
    }

    pub fn available(&self) -> bool {
        self.tx.is_some()
    }

    pub fn set_profile(&mut self, profile: Profile) {
        if self.profile != profile {
            self.profile = profile;
            self.send(Cmd::Profile(profile));
        }
    }

    pub fn play_music(&mut self, track: Option<usize>) {
        if self.music != track {
            self.music = track;
            self.send(Cmd::Music(track));
        }
    }

    pub fn sfx(&self, sfx: Sfx) {
        self.send(Cmd::Sfx(sfx));
    }

    pub fn set_volumes(&mut self, master: f32, music: f32, sfx: f32) {
        if self.volumes != (master, music, sfx) {
            self.volumes = (master, music, sfx);
            self.send(Cmd::Volume { master, music, sfx });
        }
    }
}

/// Songs offered on a cabinet: its own soundtrack, then songs from mods.
pub fn tracks_for(cab: CabinetId) -> Vec<usize> {
    let profile = Profile::for_cabinet(cab);
    let mut tracks = profile.tracks().to_vec();
    if profile != Profile::Terminal {
        let mods = crate::mods::get().songs.iter().enumerate();
        tracks.extend(
            mods.filter(|(_, s)| s.cabinets[cab.index()])
                .map(|(i, _)| music::BUILT_IN + i),
        );
    }
    tracks
}

pub fn track_name(index: usize) -> &'static str {
    music::song_name(index)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Run with `cargo test --release mixer_cost -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn mixer_cost() {
        let (tx, rx) = channel();
        let mut mixer = Mixer::new(44_100, rx);
        let mut buf = vec![0.0f32; 2048];
        for (profile, track) in [
            (Profile::Shell, 0),
            (Profile::Speaker, 1),
            (Profile::PcFm, 2),
            (Profile::Arcade, 3),
            (Profile::Console8, 4),
            (Profile::Handheld, 6),
            (Profile::Console16, 8),
            (Profile::HandheldColor, 10),
        ] {
            tx.send(Cmd::Profile(profile)).unwrap();
            tx.send(Cmd::Volume {
                master: 1.0,
                music: 1.0,
                sfx: 1.0,
            })
            .unwrap();
            tx.send(Cmd::Music(Some(track))).unwrap();
            let blocks = 44_100 * 10 / 1024;
            let t = std::time::Instant::now();
            for _ in 0..blocks {
                mixer.render(&mut buf);
            }
            let secs = t.elapsed().as_secs_f64();
            println!("{profile:?}: {:.2}% of one core", secs / 10.0 * 100.0);
        }
    }
}
