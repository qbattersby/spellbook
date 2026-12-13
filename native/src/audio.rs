//! Original, locally synthesized effects and an optional moonlit score.
//! AppKit adjusts only these local sounds. System volume is untouched.
use crate::{announcer::Announcer, library::Store};
use objc2::{AnyThread, rc::Retained};
use objc2_app_kit::NSSound;
use objc2_foundation::NSData;
use serde::{Deserialize, Serialize};
use std::{cell::OnceCell, env, f32::consts::TAU, path::PathBuf};

#[derive(Clone, Copy, Debug)]
pub enum Cue {
    Page,
    Shelf,
    Draw,
    Copy,
    Bookmark,
    Open,
    Save,
    Check,
}

#[derive(Default, Deserialize, Serialize)]
struct Settings {
    sound: bool,
    music: bool,
    #[serde(default)]
    silence_names: bool,
}

type Voice = OnceCell<Option<Retained<NSSound>>>;

#[derive(Default)]
pub struct Soundscape {
    settings: Settings,
    storage: Store,
    pub save_failed: bool,
    pub music_failed: bool,
    focused: bool,
    effects: [Voice; Cue::Check as usize + 1],
    music: Voice,
    announcer: Announcer,
}

impl Soundscape {
    pub fn load() -> Self {
        if cfg!(test) || rune::is_headless() {
            return Self::default();
        }
        let Some(home) = env::var_os("HOME").filter(|home| !home.is_empty()) else {
            return Self::default();
        };
        let path = PathBuf::from(home).join("Library/Application Support/Spellbook/audio.json");
        let mut audio = Self::read(path);
        // A restored soundtrack needn't wait for the first window focus event.
        audio.sync();
        audio
    }

    fn read(path: PathBuf) -> Self {
        let (storage, mut settings) = Store::read::<Settings>(path);
        // Only a first launch opts into effects. Invalid settings fail silent.
        if matches!(storage, Store::Local { previous: None, .. }) {
            settings.sound = true;
        }
        Self {
            save_failed: matches!(storage, Store::Unreadable),
            music_failed: false,
            storage,
            settings,
            music: Voice::new(),
            announcer: Announcer::default(),
            focused: false,
            effects: Default::default(),
        }
    }

    pub fn sound_on(&self) -> bool {
        self.settings.sound
    }
    pub fn music_on(&self) -> bool {
        self.settings.music
    }

    pub fn names_on(&self) -> bool {
        !self.settings.silence_names
    }

    pub fn toggle_names(&mut self) {
        self.settings.silence_names = !self.settings.silence_names;
        self.changed();
    }

    pub fn announce(&self, card: Option<&crate::library::Card>) {
        if let Some(card) = card
            && self.audible()
            && self.names_on()
        {
            self.announcer.speak(card);
        } else {
            self.announcer.stop();
        }
    }

    pub fn toggle_sound(&mut self) {
        self.settings.sound = !self.settings.sound;
        self.changed();
    }

    pub fn toggle_music(&mut self) {
        self.settings.music = !self.settings.music;
        self.changed();
    }

    fn changed(&mut self) {
        self.sync();
        self.save_failed = self.storage.write(&self.settings).is_err();
    }

    pub fn focus(&mut self, focused: bool) {
        if self.focused != focused {
            self.focused = focused;
            self.sync();
        }
    }

    fn enabled(&self) -> bool {
        !cfg!(test) && !matches!(self.storage, Store::Session) && self.sound_on()
    }

    fn audible(&self) -> bool {
        self.enabled() && self.focused
    }

    fn stop_foreground(&self) {
        self.announcer.stop();
        for effect in &self.effects {
            stop(effect);
        }
    }

    fn sync(&mut self) {
        if !self.audible() {
            self.stop_foreground();
        } else if !self.names_on() {
            self.announcer.stop();
        }
        // Only the explicitly enabled soundtrack continues between windows.
        if self.enabled() && self.music_on() {
            self.music_failed = !self
                .music
                .get_or_init(looping_score)
                .as_ref()
                .is_some_and(|song| song.isPlaying() || song.play());
            if self.music_failed {
                self.music.take(); // Allow a fresh decode on the next attempt.
            }
        } else {
            stop(&self.music);
            self.music_failed = false;
        }
    }

    pub fn cue(&self, cue: Cue) {
        if !self.audible() {
            return;
        }
        // One instance per gesture. Holding an arrow never stacks page noises.
        if let Some(voice) = self.effects[cue as usize].get_or_init(|| sound(effect(cue)))
            && !voice.isPlaying()
        {
            voice.play();
        }
    }
}

impl Drop for Soundscape {
    fn drop(&mut self) {
        self.stop_foreground();
        stop(&self.music);
    }
}

fn stop(voice: &Voice) {
    if let Some(Some(sound)) = voice.get() {
        sound.stop();
    }
}

pub(super) fn sound(bytes: Vec<u8>) -> Option<Retained<NSSound>> {
    NSSound::initWithData(NSSound::alloc(), &NSData::with_bytes(&bytes))
}

fn looping_score() -> Option<Retained<NSSound>> {
    let song = sound(score())?;
    song.setLoops(true);
    Some(song)
}

const RATE: u32 = 24_000;
const LOOP: f32 = 48.;

// Stereo PCM16. Each side gets its own air and reflections.
fn wav(duration: f32, mut sample: impl FnMut(f32) -> [f32; 2]) -> Vec<u8> {
    let frames = (duration * RATE as f32).round() as u32;
    let bytes = frames * 4;
    let mut out = Vec::with_capacity(44 + bytes as usize);
    out.extend(b"RIFF");
    out.extend((bytes + 36).to_le_bytes());
    out.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
    out.extend(RATE.to_le_bytes());
    out.extend((RATE * 4).to_le_bytes());
    out.extend(b"\x04\0\x10\0data");
    out.extend(bytes.to_le_bytes());
    for i in 0..frames {
        for value in sample(i as f32 / RATE as f32) {
            out.extend(((value * i16::MAX as f32) as i16).to_le_bytes());
        }
    }
    out
}

// A seeded breath source split into paper, wind and low rolling thunder.
#[derive(Default)]
struct Air {
    seed: u32,
    mid: f32,
    bass: f32,
}

impl Air {
    fn next(&mut self) -> (f32, f32, f32) {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let white = self.seed as i32 as f32 / i32::MAX as f32;
        self.mid += 0.19 * (white - self.mid);
        self.bass += 0.026 * (self.mid - self.bass);
        (white - self.mid, self.mid - self.bass, self.bass)
    }
}

fn wave(t: f32, hz: f32) -> f32 {
    (TAU * t * hz).sin()
}

fn swell(t: f32, attack: f32, decay: f32) -> f32 {
    (t / attack).clamp(0., 1.) * (-t.max(0.) / decay).exp()
}

// A glass strike with a slightly stretched fifth and a quickly dying overtone.
fn chime(t: f32, hz: f32, decay: f32) -> f32 {
    if t < 0. || t > 7. * decay {
        return 0.;
    }
    let env = swell(t, 0.006, decay);
    env * (wave(t, hz) + 0.25 * wave(t, hz * 1.504) + env * 0.17 * wave(t, hz * 3.04))
}

fn effect(cue: Cue) -> Vec<u8> {
    let duration = match cue {
        Cue::Page => 0.18,
        Cue::Shelf => 0.72,
        Cue::Draw => 1.65,
        Cue::Copy | Cue::Bookmark => 0.48,
        Cue::Open | Cue::Save | Cue::Check => 0.92,
    };
    let mut air = Air::default();
    wav(duration, |t| {
        let (paper, wind, bass) = air.next();
        let bell = |delay, hz, decay| chime(t - delay, hz, decay);
        let v = match cue {
            Cue::Page => {
                let folds = swell(t, 0.012, 0.025) + 0.6 * swell(t - 0.052, 0.015, 0.038);
                folds * (0.034 * paper + 0.14 * wind + 0.023 * wave(t, 640. - 1240. * t))
            }
            Cue::Shelf => {
                let arc = swell(t, 0.13, 0.15);
                arc * (0.20 * wind + 0.12 * wave(t, 123. + t * 465.))
                    + 0.055 * bell(0.14, 440., 0.12)
                    + 0.038 * bell(0.23, 659., 0.09)
            }
            Cue::Draw => {
                let crack = swell(t, 0.002, 0.033) + 0.42 * swell(t - 0.076, 0.003, 0.053);
                let rumble = swell(t, 0.04, 0.28) + 0.32 * swell(t - 0.22, 0.05, 0.25);
                crack * (0.12 * paper + 0.28 * wind)
                    + rumble * (0.48 * bass + 0.096 * wave(t, 58. + 49. / (1. + 8. * t)))
                    + 0.08 * bell(0.062, 294., 0.31)
                    + 0.062 * bell(0.124, 440., 0.24)
                    + 0.052 * bell(0.206, 698.5, 0.28)
                    + 0.039 * bell(0.275, 880., 0.23)
            }
            Cue::Copy => 0.061 * bell(0., 880., 0.061) + 0.051 * bell(0.052, 1319., 0.082),
            Cue::Bookmark => {
                0.075 * bell(0., 440., 0.053)
                    + 0.084 * bell(0.039, 293.7, 0.09)
                    + 0.067 * paper * swell(t, 0.002, 0.012)
            }
            Cue::Open => {
                0.085 * bell(0., 220., 0.21)
                    + 0.061 * bell(0.082, 329.6, 0.18)
                    + 0.035 * bell(0.148, 587.3, 0.16)
                    + 0.11 * wind * swell(t, 0.07, 0.12)
            }
            Cue::Save => {
                0.079 * bell(0., 349.2, 0.16)
                    + 0.064 * bell(0.073, 440., 0.17)
                    + 0.046 * bell(0.14, 698.5, 0.14)
            }
            Cue::Check => {
                0.072 * bell(0., 587.3, 0.14)
                    + 0.066 * bell(0.067, 880., 0.17)
                    + 0.044 * bell(0.136, 1174.7, 0.18)
            }
        };
        let fade = ((duration - t) / 0.028).min(1.);
        let pan = 0.22 * wave(t, 1. / duration);
        [fade * v * (1. - pan), fade * v * (1. + pan)]
    })
}

fn score() -> Vec<u8> {
    // Suspended D minor, six bars. Wind swells around a different answer in each bar.
    let phrases = [
        (293.7, 440.),
        (349.2, 329.6),
        (220., 293.7),
        (440., 523.25),
        (392., 329.6),
        (293.7, 220.),
    ];
    let mut air = Air::default();
    wav(LOOP, |t| {
        let (_, wind, bass) = air.next();
        let (a, b) = phrases[(t / 8.) as usize];
        let beat = t % 8.;
        let first = chime(beat, a, 1.05);
        let shimmer = chime(beat - 0.45, b * 2., 0.55);
        let answer = chime(beat - 3.52, b, 0.63);
        let echo = chime(beat - 3.96, b * 1.002, 0.49);
        let swell = 0.65 + 0.22 * wave(t, 3. / LOOP) + 0.13 * wave(t, 7. / LOOP);
        // Let the first bell cut through immediately, then breathe in the low strings.
        let edge = (t.min(LOOP - t) / 0.65).min(1.);
        let drone = 0.024 * wave(t, 73.42) + 0.019 * wave(t, 110.) + 0.022 * wave(t, 146.83);
        let body = edge * swell * (drone + 0.098 * bass + 0.012 * wind);
        [
            body + 0.067 * first + 0.024 * shimmer + 0.039 * answer + 0.025 * echo,
            body + 0.041 * first
                + 0.038 * shimmer
                + 0.064 * answer
                + edge * 0.012 * wave(t, 146.96),
        ]
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const CUES: [Cue; 8] = [
        Cue::Page,
        Cue::Shelf,
        Cue::Draw,
        Cue::Copy,
        Cue::Bookmark,
        Cue::Open,
        Cue::Save,
        Cue::Check,
    ];

    fn samples(data: &[u8]) -> impl Iterator<Item = f32> + '_ {
        data[44..]
            .chunks_exact(2)
            .map(|pair| i16::from_le_bytes([pair[0], pair[1]]) as f32 / 32768.)
    }

    fn check_level(bytes: &[u8], ceiling: f32) -> f32 {
        assert_eq!(&bytes[..4], b"RIFF");
        assert_eq!(&bytes[8..12], b"WAVE");
        assert_eq!(&bytes[24..28], &RATE.to_le_bytes());
        assert_eq!(&bytes[40..44], &((bytes.len() - 44) as u32).to_le_bytes());
        let mut peak = 0f32;
        let mut power = 0.;
        for sample in samples(bytes) {
            peak = peak.max(sample.abs());
            power += sample * sample;
        }
        let rms = (power * 2. / (bytes.len() - 44) as f32).sqrt();
        assert!(
            peak < ceiling && rms > 0.002 && rms < 0.05,
            "peak {peak}, rms {rms}"
        );
        assert_eq!(&bytes[44..48], &[0; 4]);
        assert_eq!(&bytes[bytes.len() - 4..], &[0; 4]);
        rms
    }

    #[test]
    fn synth_is_repeatable_and_has_headroom() {
        for cue in CUES {
            let sound = effect(cue);
            check_level(&sound, 0.55);
            assert_eq!(sound, effect(cue));
        }
        let music = score();
        let rms = check_level(&music, 0.16);
        assert!((-33.0..=-32.0).contains(&(20. * rms.log10())));
        // The first quarter-second should already carry the opening bell.
        assert!(
            samples(&music)
                .take(RATE as usize / 2)
                .any(|v| v.abs() > 0.05)
        );
        assert_eq!(music.len(), 44 + LOOP as usize * RATE as usize * 4);
    }

    #[test]
    fn appkit_decodes_every_track_without_playback() {
        objc2::rc::autoreleasepool(|_| {
            for cue in CUES {
                let bytes = effect(cue);
                let duration = (bytes.len() - 44) as f64 / (4. * RATE as f64);
                let voice = sound(bytes).expect("AppKit could not decode cue");
                assert!((voice.duration() - duration).abs() < 0.001, "{cue:?}");
                assert!(!voice.loops() && !voice.isPlaying());
            }
            let music = looping_score().expect("AppKit could not decode the score");
            assert!((music.duration() - LOOP as f64).abs() < 0.001);
            assert!(music.loops() && !music.isPlaying());
        });
    }

    #[test]
    fn headless_toggles_have_no_audio_or_storage() {
        let mut audio = Soundscape::load();
        audio.focus(true);
        audio.toggle_sound();
        audio.toggle_music();
        for cue in CUES {
            audio.cue(cue);
        }
        audio.announce(Some(&crate::library::CARDS[0]));
        audio.announce(None);
        assert!(!audio.audible());
        assert!(audio.effects.iter().all(|voice| voice.get().is_none()));
        assert!(audio.music.get().is_none());
    }

    #[test]
    fn conflicting_preferences_stay_muted_and_report_write_failure() {
        let path = env::temp_dir().join(format!(
            "spellbook-audio-conflict-{}.json",
            std::process::id()
        ));
        let mut session = Soundscape::read(path.clone());
        fs::write(&path, b"external changes").unwrap();
        session.toggle_sound();
        assert!(session.save_failed && !session.sound_on());
        assert_eq!(fs::read(&path).unwrap(), b"external changes");
        let restored = Soundscape::read(path.clone());
        assert!(restored.save_failed && !restored.sound_on());
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn muted_music_preference_survives_restart() {
        let dir = env::temp_dir().join(format!("spellbook-audio-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("audio.json");
        let mut original = Soundscape::read(path.clone());
        assert!(original.sound_on() && !original.music_on());
        original.toggle_music();
        original.toggle_names();
        original.toggle_sound();
        let mut restored = Soundscape::read(path.clone());
        assert!(!restored.sound_on() && restored.music_on() && !restored.names_on());
        restored.focus(true);
        assert!(!restored.audible());
        restored.focus(false);
        restored.toggle_sound();
        assert!(!restored.audible());
        assert!(restored.sound_on() && restored.music_on());
        assert!(original.music.get().is_none() && restored.music.get().is_none());
        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
