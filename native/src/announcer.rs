//! Play one local recording at a time, falling back to in-process macOS speech.
//! AppKit's embedded pitch controls also work with the compact offline voices.
#![allow(deprecated)]
use crate::{
    audio::sound,
    library::{CARDS, Card},
};
use objc2::{AnyThread, rc::Retained};
use objc2_app_kit::{NSSound, NSSpeechSynthesizer};
use objc2_foundation::NSString;
use std::{
    cell::{Cell, OnceCell},
    env, fs,
    path::{Path, PathBuf},
};

const VOICE: &str = "com.apple.voice.compact.en-GB.Daniel";

const RECORDING_VOLUME: f32 = 0.66;

#[derive(Default)]
pub struct Announcer {
    narrator: OnceCell<Option<Retained<NSSpeechSynthesizer>>>,
    playing: Cell<Option<Retained<NSSound>>>,
}

fn clip_name(card: &Card) -> Option<String> {
    if !Card::valid_slug(&card.id) {
        return None;
    }
    if !card.is_custom() && !CARDS.iter().any(|c| c.id == card.id) {
        return None;
    }
    Some(format!("{}.mp3", card.id))
}

fn bundle_contents(exe: &Path) -> Option<&Path> {
    let macos = exe.parent()?;
    let contents = macos.parent()?;
    (macos.ends_with("MacOS") && contents.ends_with("Contents")).then_some(contents)
}

fn recording(card: &Card) -> Option<Retained<NSSound>> {
    let name = clip_name(card)?;
    let root = if card.is_custom() {
        let home = PathBuf::from(env::var_os("HOME")?);
        if !home.is_absolute() {
            return None;
        }
        home.join("Library/Application Support/Spellbook")
    } else {
        bundle_contents(&env::current_exe().ok()?)?.join("Resources")
    };
    load_recording(&root, &name)
}

fn load_recording(root: &Path, name: &str) -> Option<Retained<NSSound>> {
    let voices = root.join("Voices");
    let file = voices.join(name);
    // A hand-added recording should never redirect to an unrelated file.
    if !root.symlink_metadata().ok()?.is_dir()
        || !voices.symlink_metadata().ok()?.is_dir()
        || !file.symlink_metadata().ok()?.is_file()
    {
        return None;
    }
    let clip = sound(fs::read(file).ok()?)?;
    clip.setVolume(RECORDING_VOLUME);
    Some(clip)
}

/// Use the real bundle and personal lookup without starting playback, loading
/// sound preferences, or printing the names of private cards.
pub fn check_recordings() -> bool {
    let book = crate::library::Book::local();
    let mut complete = true;
    for (kind, cards) in [
        ("Built-in", &book.cards[..CARDS.len()]),
        ("Personal", &book.cards[CARDS.len()..]),
    ] {
        let count = cards
            .iter()
            .filter(|card| {
                objc2::rc::autoreleasepool(|_| {
                    recording(card).is_some_and(|clip| clip.duration() > 0.)
                })
            })
            .count();
        println!("{kind} recordings decoded: {count}/{}", cards.len());
        complete &= count == cards.len();
    }
    if !book.notice.is_empty() {
        eprintln!("{}", book.notice);
        return false;
    }
    complete
}

fn narrator() -> Option<Retained<NSSpeechSynthesizer>> {
    let voice = NSString::from_str(VOICE);
    let synth = NSSpeechSynthesizer::initWithVoice(NSSpeechSynthesizer::alloc(), Some(&voice))
        .or_else(|| NSSpeechSynthesizer::initWithVoice(NSSpeechSynthesizer::alloc(), None))?;
    synth.setUsesFeedbackWindow(false);
    Some(synth)
}

fn line(title: &str) -> String {
    // Brackets are speech commands in AppKit. Personal titles are always plain text.
    let name: String = title
        .chars()
        .filter(|c| !matches!(c, '[' | ']') && !c.is_control())
        .take(96)
        .collect();
    format!("[[pbas 40.5]][[rate 93]][[volm 0.57]]{name}")
}

impl Announcer {
    pub fn stop(&self) {
        if let Some(clip) = self.playing.take() {
            clip.stop();
        }
        if let Some(Some(synth)) = self.narrator.get() {
            synth.stopSpeaking();
        }
    }

    fn replace(&self, next: Option<Retained<NSSound>>) -> bool {
        self.stop();
        let Some(clip) = next else { return false };
        if !clip.play() {
            return false;
        }
        self.playing.set(Some(clip));
        true
    }

    pub fn speak(&self, card: &Card) {
        if self.replace(recording(card)) {
            return;
        }
        if let Some(synth) = self.narrator.get_or_init(narrator) {
            synth.startSpeakingString(&NSString::from_str(&line(&card.title)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn personal_titles_cannot_inject_voice_commands() {
        let safe = line("[[volm 1.0]]Runes\n[[rate 500]]");
        assert_eq!(safe.matches("[[").count(), 3);
        assert!(!safe.contains("[[volm 1.0]]"));
        assert!(safe.contains("Runes"));
    }

    #[test]
    fn filenames_use_validated_card_ids_only() {
        for c in CARDS.iter() {
            assert_eq!(clip_name(c), Some(format!("{}.mp3", c.id)));
        }
        let mut term = Card::personal(
            Some("personal-12ab"),
            "../private",
            "Try",
            "simplify",
            "",
            "",
        );
        assert_eq!(clip_name(&term).as_deref(), Some("personal-12ab.mp3"));
        for id in [
            "no-such-card",
            "personal-../secret",
            "personal-//foo",
            "personal-foo.mp3",
            r"personal-a\file",
            "personal-",
        ] {
            term.id = id.to_owned();
            assert!(clip_name(&term).is_none());
        }
        let personal = Card::personal_skill(None, "Skill", "Ask", "", "", "");
        assert_eq!(clip_name(&personal), Some(format!("{}.mp3", personal.id)));
    }

    #[test]
    fn bundle_lookup_requires_the_app_layout() {
        assert_eq!(
            bundle_contents(Path::new("/Spellbook.app/Contents/MacOS/Spellbook")),
            Some(Path::new("/Spellbook.app/Contents"))
        );
        assert!(bundle_contents(Path::new("/target/release/spellbook")).is_none());
    }

    #[test]
    fn private_titles_use_stable_id_and_safe_local_files() {
        let root = env::temp_dir().join(format!("spellbook-voice-{}", std::process::id()));
        let voices = root.join("Voices");
        fs::create_dir(&root).unwrap();
        fs::create_dir(&voices).unwrap();
        let mut card = Card::personal_skill(None, "A title", "Prompt", "", "", "");
        let name = clip_name(&card).unwrap();
        card.title = "A revised title".into();
        assert_eq!(clip_name(&card).unwrap(), name);
        let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("voices/swarm.mp3");
        let path = voices.join(&name);
        objc2::rc::autoreleasepool(|_| {
            assert!(load_recording(&root, &name).is_none());
            std::os::unix::fs::symlink(&sample, &path).unwrap();
            assert!(load_recording(&root, &name).is_none());
            fs::remove_file(&path).unwrap();
            fs::copy(sample, &path).unwrap();
            let clip = load_recording(&root, &name).unwrap();
            assert!(clip.duration() > 0. && !clip.isPlaying());
        });
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn changing_cards_cancels_active_speech() {
        objc2::rc::autoreleasepool(|_| {
            let announcer = Announcer::default();
            let muted = |name: &str| {
                let file = Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("voices")
                    .join(name);
                let clip = sound(fs::read(file).unwrap()).unwrap();
                clip.setVolume(0.);
                clip
            };
            let skill = muted("swarm.mp3");
            let term = muted("illegal.mp3");
            assert!(announcer.replace(Some(skill.clone())));
            assert!(skill.isPlaying());
            assert!(announcer.replace(Some(term.clone())));
            assert!(!skill.isPlaying() && term.isPlaying());
            announcer.stop();
            assert!(!term.isPlaying());
        });
    }

    #[test]
    fn all_built_in_recordings_decode_without_playing() {
        let voices = Path::new(env!("CARGO_MANIFEST_DIR")).join("voices");
        objc2::rc::autoreleasepool(|_| {
            for card in CARDS.iter() {
                let name = clip_name(card).unwrap();
                let file = voices.join(&name);
                assert!(file.is_file() && !file.is_symlink(), "{name}");
                let clip = sound(fs::read(file).unwrap())
                    .unwrap_or_else(|| panic!("Could not decode {name}"));
                assert!(clip.duration() > 0. && !clip.isPlaying(), "{name}");
            }
        });
    }
}
