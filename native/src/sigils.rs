//! Sidebar miniatures. An optional icon name selects local art, never markup
//! or a path. Unrecognised names use the card's original crest or familiar.
use crate::{
    crests,
    library::{Card, Shelf},
    monsters, seal,
};
use rune::{El, Pixels, el};
use std::{cell::RefCell, collections::HashMap};

const SIZE: u32 = 64;

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
enum Art {
    Motif(usize),
    Portrait(u64),
}

impl Art {
    fn for_card(card: &Card) -> Self {
        card.icon
            .as_deref()
            .and_then(|name| MOTIFS.iter().position(|(key, _)| *key == name))
            .map(Self::Motif)
            .unwrap_or_else(|| Self::Portrait(seal::seed(&card.id)))
    }

    fn drawing(self, card: &Card) -> String {
        match self {
            Self::Motif(index) => format!("{ENAMEL}{}</g></svg>", MOTIFS[index].1),
            Self::Portrait(seed) if card.shelf() == Shelf::Terms => monsters::svg(&card.id, seed),
            // The full portrait reserves the outer ring for the rotating dial.
            Self::Portrait(seed) => {
                crests::svg(&card.id, seed).replacen("0 0 320 320", "50 50 220 220", 1)
            }
        }
    }
}

/// Leave the same space for the animated brass ring as the original crests.
pub fn crest(card: &Card) -> Option<String> {
    let motif @ Art::Motif(_) = Art::for_card(card) else {
        return None;
    };
    Some(
        motif
            .drawing(card)
            .replacen("0 0 32 32", "-10 -10 52 52", 1),
    )
}

pub fn badge(card: &Card, active: bool) -> El {
    // Rune rebuilds the entire shelf on every animation frame. Keep these
    // small rasters separate from the much larger full-size portrait cache.
    thread_local! {
        static BADGES: RefCell<HashMap<Art, Pixels>> = RefCell::new(HashMap::new());
    }
    let key = Art::for_card(card);
    BADGES.with_borrow_mut(|images| {
        let image = images.entry(key).or_insert_with(|| {
            let rgba = rune::image::svg_rgba_cover(key.drawing(card).as_bytes(), SIZE)
                .expect("Spellbook's embedded miniature must render");
            let pixels = Pixels::new();
            pixels.set(SIZE, SIZE, rgba);
            pixels
        });
        let side = if active { 32. } else { 29. };
        el().size(32., 32.)
            .center()
            .child(el().size(side, side).pixels(image))
    })
}

// Broad facets and a pale keyline stay legible even on a 1× screen.
const ENAMEL: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 32 32">
<defs>
  <linearGradient id="ice" x2=".35" y2="1">
    <stop stop-color="#f5ffff"/><stop offset=".4" stop-color="#75edff"/>
    <stop offset=".65" stop-color="#509aff"/><stop offset="1" stop-color="#4832b6"/>
  </linearGradient>
  <linearGradient id="iris" x2=".36" y2="1">
    <stop stop-color="#fae9ff"/><stop offset=".3" stop-color="#ce9dff"/>
    <stop offset=".7" stop-color="#8c50e7"/><stop offset="1" stop-color="#3b228c"/>
  </linearGradient>
  <linearGradient id="mint" x2=".4" y2="1">
    <stop stop-color="#dcffef"/><stop offset=".42" stop-color="#51f2d4"/>
    <stop offset="1" stop-color="#1751ab"/>
  </linearGradient>
  <linearGradient id="gold" x1=".2" x2=".74" y2="1">
    <stop stop-color="#fffedf"/><stop offset=".35" stop-color="#ffdc80"/>
    <stop offset=".68" stop-color="#d77832"/><stop offset=".93" stop-color="#ffeaa1"/>
  </linearGradient>
  <linearGradient id="ruby" x2=".5" y2="1">
    <stop stop-color="#fff2d9"/><stop offset=".32" stop-color="#ff9589"/>
    <stop offset=".69" stop-color="#d03f7a"/><stop offset="1" stop-color="#62246d"/>
  </linearGradient>
  <linearGradient id="pearl" x2=".15" y2="1">
    <stop stop-color="#fffde5"/><stop offset=".5" stop-color="#e1f7ff"/>
    <stop offset="1" stop-color="#8574d9"/>
  </linearGradient>
  <path id="shine" fill="#fffdd7" stroke="none" d="M0-4Q.4-.5 3.5 0Q.4.5 0 4Q-.4.5-3.5 0Q-.4-.5 0-4Z"/>
  <g id="pupil" stroke="none">
    <circle r="2.35" fill="#24153e"/><circle cx="-.75" cy="-.85" r=".82" fill="white"/>
  </g>
  <g id="gem">
    <path d="M0-4 3 0 0 4-3 0Z" stroke="#fff1b3" stroke-width=".9" fill="url(#ice)"/>
    <path d="M0-3 0 0-2.2 0Z" stroke="none" fill="white"/>
  </g>
</defs>
<g fill="url(#ice)" stroke="#ffedb3" stroke-width="1.25" stroke-linejoin="round" stroke-linecap="round">
"##;

const MOTIFS: &[(&str, &str)] = &[
    (
        "crown",
        r##"
    <path fill="url(#gold)" d="M3 8 10 14 16 4 22 14 29 8 25 24Q16 27 7 24Z"/>
    <path fill="#663ba4" stroke="none" d="M5 11 11 17 8 21ZM27 11 24 21 21 17Z"/>
    <path fill="url(#iris)" d="M6 21Q16 19 26 21L25 25Q16 27 7 25Z"/>
    <use xlink:href="#gem" x="16" y="16"/>
    <g fill="#fff1b3" stroke="none"><circle cx="3" cy="8" r="1.8"/><circle cx="29" cy="8" r="1.8"/></g>
    <use xlink:href="#shine" x="16" y="5"/>"##,
    ),
    (
        "seal",
        r##"
    <path fill="url(#iris)" d="M10 17 5 29 11 27 14 30 16 22 20 30 22 26 28 28 22 16Z"/>
    <path fill="url(#ruby)" d="M16 2 20 4 25 5 26 10 28 14 25 18 24 22 19 23 16 25 12 23 8 22 6 18 4 14 6 10 7 5 12 4Z"/>
    <circle cx="16" cy="13.5" r="8" fill="#76224c" stroke="#ffb997"/>
    <path d="m11.5 13.5 3.3 3.5 6.1-7" fill="none" stroke-width="2.4"/>"##,
    ),
    (
        "mail",
        r##"
    <rect x="3" y="7" width="26" height="19" rx="3" fill="url(#iris)"/>
    <path d="M4 25 14 15H18L28 25" stroke="#b6dfff"/>
    <path d="M3 9Q3 7 6 7H26Q29 7 29 9L16 19Z" fill="url(#pearl)"/>
    <circle cx="16" cy="18" r="4" fill="url(#ruby)"/>
    <use xlink:href="#shine" x="23" y="7"/>"##,
    ),
    (
        "sunrise",
        r##"
    <path fill="none" stroke-width="2" d="M16 3V7M7 6 9 9M25 6 23 9M3 13 6 14M29 13 26 14"/>
    <path d="M8 19a8 8 0 0 1 16 0Z" fill="url(#gold)"/>
    <path d="M3 15Q11 15 16 20 21 15 29 15V25Q22 25 16 29 10 25 3 25Z" fill="url(#iris)" stroke="#c4caff"/>
    <path d="M5 21Q11 21 16 25 21 21 27 21M16 20V28" fill="none" stroke="#b6faff"/>"##,
    ),
    (
        "brain",
        r##"
    <path d="M16 7C15 2 8 2 8 8Q3 9 5 15 1 19 6 23 7 28 12 28 16 28 16 24Z" fill="url(#iris)" stroke="#efd2ff"/>
    <path d="M16 7C17 2 24 2 24 8Q29 9 27 15 31 19 26 23 25 28 20 28 16 28 16 24Z" stroke="#a9ffff"/>
    <path d="M8 8Q12 8 12 12M5 15Q8 14 9 17M6 23Q11 24 12 20M24 8Q20 8 20 12M27 15Q24 14 23 17M26 23Q21 24 20 20" fill="none" stroke="#36246f" stroke-width="1.7"/>
    <use xlink:href="#gem" x="16" y="16"/>"##,
    ),
    (
        "eye",
        r##"
    <path d="M3 16Q16-1 29 16 16 33 3 16Z" fill="url(#pearl)"/>
    <path d="M16 3V6M6 6 8 8M26 6 24 8M16 26V29M6 26 8 24M26 26 24 24" fill="none" stroke-width="1.8"/>
    <circle cx="16" cy="16" r="7" fill="url(#iris)" stroke="#271446"/>
    <path d="M16 10Q22 16 16 22 10 16 16 10Z" fill="#100b32" stroke="#69e7ff"/>
    <circle cx="13" cy="13" r="1.8" fill="white" stroke="none"/>"##,
    ),
    (
        "shield",
        r##"
    <path fill="url(#gold)" d="M4 8 16 3 28 8Q28 23 16 29 4 23 4 8Z"/>
    <path fill="url(#mint)" stroke="#371f68" d="M7 10 16 6 25 10Q24 21 16 26 8 21 7 10Z"/>
    <path d="M16 7 24 10Q23 20 16 25Z" fill="#193479" opacity=".6" stroke="none"/>
    <path d="m11 15 4 4 6-7" fill="none" stroke="white" stroke-width="2.5"/>"##,
    ),
    (
        "tickets",
        r##"
    <rect x="6" y="6" width="21" height="17" rx="3" fill="url(#iris)" transform="rotate(12 16 16)"/>
    <g transform="rotate(-12 16 17)">
    <path d="M4 10H28V15A3 3 0 0 0 28 21V26H4V21A3 3 0 0 0 4 15Z"/>
    <path d="M21 11V25" stroke="#2e2667" stroke-dasharray="2 3"/>
    <path d="M13 13 15 16 18 17 16 20 16 23 13 21 10 23 10 20 8 17 11 16Z" fill="url(#gold)" stroke="#38216b"/>
    </g>"##,
    ),
    (
        "lens",
        r##"
    <path d="M19 21 22 18 29 25Q30 29 26 29Z" fill="url(#gold)"/>
    <circle cx="13.5" cy="13.5" r="10.6" fill="url(#iris)"/>
    <circle cx="13.5" cy="13.5" r="8.2" fill="#23235c" stroke="#bcd9ff"/>
    <path d="M7 15 11 15 13 10 16 18 18 14H20" stroke="#68fff1" stroke-width="1.8" fill="none"/>
    <use xlink:href="#shine" x="8" y="6"/>"##,
    ),
    (
        "shelves",
        r##"
    <path d="M3 6H9V25H3Z" fill="url(#iris)"/><path d="M10 3H16V25H10Z" fill="url(#mint)"/>
    <path d="M17 8 23 6 29 23 23 25Z" fill="url(#ruby)"/>
    <path d="M4 10H8M4 21H8M11 7H15M11 20H15M19 12 24 10M22 21 27 19M2 28H30" fill="none" stroke-width="1.6"/>"##,
    ),
    (
        "clock",
        r##"
    <path fill="url(#gold)" d="M13 2H19V7H13Z"/><circle cx="16" cy="17" r="12" fill="url(#ice)"/>
    <circle cx="16" cy="17" r="9.5" fill="#25245c" stroke="#c0faff"/>
    <path d="M16 10V17L21 20" fill="none" stroke-width="2"/><circle cx="16" cy="17" r="1.7" fill="url(#gold)"/>
    <use xlink:href="#shine" x="8" y="9"/>"##,
    ),
    (
        "telescope",
        r##"
    <path d="M9 29 16 16 23 29M16 16V27" fill="none" stroke-width="2"/>
    <g transform="rotate(-24 16 13)">
    <path d="M2 11H12V15H2Z" fill="url(#iris)"/><path d="M8 10H19V16H8Z"/>
    <path d="M14 9 27 7V19L14 17Z" fill="url(#iris)"/>
    <ellipse cx="27" cy="13" rx="2.5" ry="6.5"/>
    </g><circle cx="16" cy="17" r="2.3" fill="url(#gold)"/>
    <use xlink:href="#shine" x="9" y="6"/>"##,
    ),
    (
        "swords",
        r##"
    <g id="sword">
    <path d="M5 27 12 20" stroke-width="3.5"/><path d="M9 19 23 4 29 3 28 9 13 23Z" fill="url(#pearl)"/>
    <path d="M11 21 27 5" stroke="#6584d9" fill="none"/>
    <path d="M6 16 16 26" stroke="#ffd37b" stroke-width="2.7"/><circle cx="5" cy="27" r="2" fill="url(#iris)"/>
    </g><use xlink:href="#sword" transform="translate(32) scale(-1 1)"/>
    <use xlink:href="#gem" x="16" y="16"/>"##,
    ),
    (
        "castle",
        r##"
    <path fill="url(#iris)" d="M10 10 16 2 22 10V26H10Z"/>
    <path d="M4 13H28V28H4Z"/><path fill="#281a69" d="M12 28V22a4 4 0 0 1 8 0V28Z"/>
    <path d="M3 6H6V9H8V6H11V14H3ZM21 6H24V9H26V6H29V14H21Z" fill="url(#pearl)"/>
    <path d="M7 18V21M25 18V21" stroke="#2f2772" stroke-width="2"/>
    <use xlink:href="#shine" x="16" y="10"/>"##,
    ),
    (
        "palette",
        r##"
    <path d="M28 16Q27 26 20 24C16 22 15 23 16 26Q17 30 12 28C2 25 0 12 9 6 18-1 30 6 28 16Z" fill="url(#pearl)"/>
    <g stroke="#3a215f" stroke-width="1">
    <circle cx="8" cy="17" r="2.6" fill="url(#iris)"/><circle cx="11" cy="11" r="2.6" fill="url(#ice)"/>
    <circle cx="17" cy="8" r="2.6" fill="url(#mint)"/><circle cx="23" cy="12" r="2.6" fill="url(#ruby)"/>
    <circle cx="21" cy="19" r="2.3" fill="#22174b"/></g>"##,
    ),
    (
        "ruler",
        r##"
    <path d="M3 7V25M29 7V25" stroke="#92f4ff" stroke-width="2.2"/>
    <rect x="6" y="10" width="20" height="12" rx="2" fill="url(#gold)"/>
    <path d="M10 11V15M14 11V18M18 11V15M22 11V18" stroke="#5c3270" stroke-width="1.6" fill="none"/>
    <use xlink:href="#shine" x="6" y="10"/>"##,
    ),
    (
        "cart",
        r##"
    <path d="M3 5H7L11 22H26" fill="none" stroke-width="2.1"/>
    <path d="M8 9H29L26 19H11Z" fill="url(#iris)"/>
    <path d="M15 10 16 18M23 10 22 18M10 14H27" fill="none" stroke="#c1eaff"/>
    <circle cx="13" cy="26" r="2.5"/><circle cx="24" cy="26" r="2.5"/>
    <use xlink:href="#shine" x="20" y="7"/>"##,
    ),
    (
        "bolt",
        r##"
    <circle cx="16" cy="16" r="11.5" fill="url(#iris)" stroke="#e1ceff"/>
    <path fill="url(#gold)" d="M17 2H24L18 13H26L11 30 14 19H6Z"/>
    <path d="M18 4 9 17H15" fill="none" stroke="#fffde3"/>
    <use xlink:href="#shine" x="6" y="8"/>"##,
    ),
    (
        "leaf",
        r##"
    <path fill="url(#mint)" d="M7 25C2 14 9 9 18 7Q25 6 28 3 29 17 22 24 15 30 7 25Z"/>
    <path d="M4 29Q10 20 23 11M11 21V15M16 17 22 17M9 24 17 23" stroke="#244676" stroke-width="1.7" fill="none"/>
    <path d="M3 29 11 21" stroke-width="1.5"/>
    <use xlink:href="#shine" x="9" y="8"/>"##,
    ),
    (
        "gauge",
        r##"
    <path d="M4 24a13 13 0 1 1 24 0L24 22A9 9 0 1 0 8 22Z" fill="url(#mint)"/>
    <path d="M16 6V10M7 10 10 13M25 10 22 13M3 19H7M25 19H29" stroke="#372878" fill="none"/>
    <path d="M14 19 21 12 18 21Z" fill="url(#ruby)"/>
    <circle cx="16" cy="20" r="3.1" fill="url(#gold)"/>
    <path d="M12 27H20" stroke="#a4efff" stroke-width="2.3"/>"##,
    ),
    (
        "coins",
        r##"
    <path d="M3 15H20V25Q11 31 3 25Z" fill="url(#gold)"/>
    <path d="M3 20Q11 26 20 20" fill="none" stroke="#834134"/>
    <ellipse cx="11.5" cy="15" rx="8.5" ry="4" fill="url(#gold)"/>
    <circle cx="20" cy="13" r="9.5" fill="url(#gold)"/>
    <circle cx="20" cy="13" r="7" fill="#522a78"/><use xlink:href="#gem" x="20" y="13"/>
    <use xlink:href="#shine" x="25" y="6"/>"##,
    ),
    (
        "hourglass",
        r##"
    <path d="M7 5H25Q25 13 18 16 25 19 25 27H7Q7 19 14 16 7 13 7 5Z" fill="url(#iris)"/>
    <path d="M11 9H21Q19 13 16 14 13 13 11 9ZM10 25Q16 18 22 25Z" fill="url(#gold)" stroke-width=".9"/>
    <path d="M6 4H26M6 28H26" stroke-width="2.6"/>
    <path d="M16 15V20" stroke-dasharray="1 2"/>
    <use xlink:href="#shine" x="8" y="5"/>"##,
    ),
    (
        "checklist",
        r##"
    <rect x="6" y="5" width="20" height="24" rx="3" fill="url(#ice)"/>
    <path d="M9 8H23V26H9Z" fill="#302660" stroke="none"/>
    <rect x="11" y="3" width="10" height="5" rx="2" fill="url(#gold)"/>
    <path fill="none" d="m11 14 2 2 3-4M11 21 13 23 16 19" stroke="#7ffff6" stroke-width="1.8"/>
    <path fill="none" d="M19 14H21M19 21H21" stroke-width="1.7"/>"##,
    ),
    (
        "torch",
        r##"
    <path d="M13 18H19L18 29H14Z" fill="url(#iris)"/>
    <path d="M12 18Q4 13 12 6L13 11Q17 8 16 2 21 5 21 10L24 8Q26 15 20 18Z" fill="url(#ruby)"/>
    <path d="M13 18Q11 14 18 10 17 13 20 15L19 18Z" fill="url(#gold)"/>
    <path d="M9 17H23L20 22H12Z" fill="url(#gold)"/>
    <use xlink:href="#shine" x="7" y="7"/>"##,
    ),
    (
        "book",
        r##"
    <path d="M3 9Q10 9 16 13 22 9 29 9V26Q22 25 16 29 10 25 3 26Z" fill="url(#iris)"/>
    <path d="M5 6Q11 6 16 10 21 6 27 6V22Q21 22 16 26 11 22 5 22Z" fill="url(#pearl)"/>
    <path d="M16 10V25M8 11 13 13M8 15 13 17M19 13 24 11M19 17 24 15" stroke="#44377d" fill="none"/>
    <use xlink:href="#shine" x="23" y="5"/>"##,
    ),
    (
        "rocket",
        r##"
    <path d="M11 13Q5 16 5 26L12 22H20L27 26Q27 16 21 13Z" fill="url(#ruby)"/>
    <path d="M11 22Q7 10 16 2 25 10 21 22Z" fill="url(#pearl)"/>
    <path d="M12 8Q13 5 16 2 19 5 20 8Z" fill="url(#ruby)" stroke="none"/>
    <circle cx="16" cy="13" r="3.3" stroke="#352365"/>
    <path d="M13 24H19L16 30Z" fill="url(#gold)"/>
    <use xlink:href="#shine" x="25" y="8"/>"##,
    ),
    (
        "calendar",
        r##"
    <rect x="4" y="6" width="24" height="22" rx="4" fill="url(#iris)"/>
    <path d="M4 12H28V9Q28 6 25 6H7Q4 6 4 9Z" fill="url(#ice)"/>
    <path d="M10 3V9M22 3V9" stroke-width="2.6"/>
    <path d="M9 17H10M15 17H16M9 23H10M15 23H16" stroke="white" stroke-width="2.5"/>
    <use xlink:href="#gem" x="22" y="20"/>"##,
    ),
    (
        "vortex",
        r##"
    <path d="M29 14C27 3 9 1 6 12 9 8 17 8 20 12Q25 19 18 23 14 25 10 22C17 33 34 22 29 14Z" fill="url(#iris)" stroke="#eabbff"/>
    <path d="M3 18C5 29 23 31 26 20 23 24 15 24 12 20Q7 13 14 9 18 7 22 10C15-1-2 10 3 18Z" stroke="#9feeff"/>
    <use xlink:href="#shine" x="16" y="16"/>
    <use xlink:href="#shine" x="26" y="6"/>"##,
    ),
    (
        "owl",
        r##"
    <path d="M5 13Q1 18 3 25L7 22Q14 28 23 22L24 13Z" fill="url(#iris)"/>
    <path d="M5 10 3 3Q9 4 12 7 17 3 23 3L21 10C26 22 1 24 5 10Z" fill="url(#iris)"/>
    <path d="M6 7 12 10 20 6M8 17Q13 23 18 17L17 24H9Z" fill="url(#pearl)" stroke="none"/>
    <g fill="#ffe9a2" stroke="#492667" stroke-width="1.1">
      <circle cx="9" cy="12" r="4.6"/><circle cx="17.3" cy="12" r="4.6"/>
    </g>
    <use xlink:href="#pupil" x="9.6" y="12.5"/><use xlink:href="#pupil" x="17.8" y="12.5"/>
    <path d="M11 16 13 19 15 16 13 15Z" fill="url(#gold)" stroke="#5c3353" stroke-width=".7"/>
    <path d="M4 29 7 22H21L26 29Z" fill="url(#pearl)"/>
    <path d="M10 24 13 25 16 24Q17 28 13 28 9 28 10 24ZM12 26h.1M14 26h.1" fill="none" stroke="#493373" stroke-width=".8"/>
    <g transform="rotate(25 24 18)" stroke-width=".85">
      <rect x="22.5" y="7" width="4.3" height="16" rx=".8" fill="url(#gold)"/>
      <path d="M22.5 11V8Q25 5 26.8 8V11Z" fill="url(#ruby)"/>
      <path d="M22.5 23H26.8L24.6 27Z" fill="#311748" stroke="#592762"/>
    </g>
    <path d="M21 15Q29 15 24 21L20 20Z" fill="url(#iris)" stroke-width=".9"/>"##,
    ),
    (
        "trenchcoat",
        r##"
    <path d="M10 13 4 15 2 25 6 24 5 29 15 27 16 24 18 27 27 29 26 24 30 25 28 15 22 13Z" fill="url(#iris)"/>
    <path d="M7 23 5 29M25 23 27 29M6 19 10 21M26 19 22 21" stroke="#39225b" fill="none"/>
    <g id="stub" stroke="#422555" stroke-width=".8">
      <path d="M9 8H23V10Q20.7 11 23 12V14H9V12Q11.3 11 9 10Z"/>
      <path d="M19.2 8.5V13.5" stroke-dasharray=".75 1.15"/>
      <path d="M12.5 10.5V11.8M16.4 10.5V11.8" stroke="#271538" stroke-width="1.6"/>
    </g>
    <use xlink:href="#stub" y="6" fill="url(#gold)"/>
    <use xlink:href="#stub" y="12" fill="url(#ruby)"/>
    <path d="M10 11 4 13 8 17 6 19 12 27ZM22 11 28 13 24 17 26 19 20 27Z" fill="url(#ice)" stroke-width=".85"/>
    <g transform="rotate(-6 16 8)">
      <path d="M8 7 11 2 16 3 21 2 24 8Z" fill="url(#iris)"/>
      <path d="M9 6 23 6" stroke="#382155" stroke-width="1.9"/>
      <path d="M4 8Q16 5 28 8 25 10 16 9T4 8Z" fill="url(#gold)" stroke-width=".8"/>
    </g>"##,
    ),
    (
        "ghostmail",
        r##"
    <path d="M3 16 16 7 29 16V28H3Z" fill="#402264"/>
    <path d="M9 23 8 16Q1 15 3 10L8 12C7 0 24-1 24 11L29 8Q31 13 24 16L23 23Z" fill="url(#pearl)" stroke="#aeffff"/>
    <g fill="#211744" stroke="none">
      <ellipse cx="13" cy="10" rx="1.6" ry="2.4"/><ellipse cx="20" cy="9" rx="1.6" ry="2.4"/>
      <ellipse cx="17" cy="15" rx="1.8" ry="2.4"/>
    </g>
    <path d="M3 16 16 23 29 16V28H3Z" fill="url(#iris)"/>
    <path d="M3 28 16 20 29 28Z" stroke-width=".85"/>
    <circle cx="16" cy="22" r="3" fill="url(#ruby)"/><use xlink:href="#shine" x="6" y="5"/>"##,
    ),
    (
        "timebite",
        r##"
    <path d="M18 3A13 13 0 1 0 29 17Q23 19 23 14 17 15 19 10 14 9 18 3Z" fill="url(#gold)"/>
    <path d="M15 6A10 10 0 1 0 26 19Q21 19 21 16 16 16 17 11 14 10 15 6Z" fill="#302052" stroke="#70416a" stroke-width=".9"/>
    <path d="M7 16H8M16 24V25M9 22 10 21M22 22 21 21" fill="none" stroke="#7efbff" stroke-width="1.75"/>
    <path d="M11 10 16 16V21" fill="none" stroke-width="2"/>
    <circle cx="16" cy="16" r="1.8" fill="url(#ruby)"/>
    <path d="M22 5 24 3 26 6 24 8ZM26 12 28 10 30 13 28 14Z" fill="url(#gold)" stroke-width=".8"/>
    <circle cx="21.5" cy="10" r="1" fill="#c797ff" stroke="none"/>
    <use xlink:href="#shine" x="6" y="8"/>"##,
    ),
    (
        "kraken",
        r##"
    <g id="curl" fill="url(#mint)" stroke="#a8fff5" stroke-width="1">
      <path d="M13 18C3 23 0 12 6 13 1 7-2 25 9 23 1 25 5 32 10 28 4 28 13 23 16 22Z"/>
      <path d="M14 18C5 26 16 35 15 26Q13 29 14 25L16 22Z" fill="url(#iris)"/>
      <path d="M3.3 17Q4 22 10 21" stroke="#254b89" fill="none" stroke-dasharray=".3 2" stroke-width="1.4"/>
    </g>
    <use xlink:href="#curl" transform="translate(32) scale(-1 1)"/>
    <path d="M8 19C-1-3 33-3 24 19Q16 25 8 19Z" fill="url(#mint)" stroke="#acffff"/>
    <path d="M8 10Q16 14 24 10 23 19 16 19 9 19 8 10Z" fill="#fff6c6" stroke="#241448" stroke-width="1.4"/>
    <path d="M12 12Q16 13 20 12 20 18 16 18 12 18 12 12Z" fill="url(#ruby)" stroke="#43234b" stroke-width=".7"/>
    <path d="M16 13V16" stroke="#1d1239" stroke-width="2"/>
    <path d="M9 8Q12 4 17 5" stroke="white" fill="none" stroke-width="1.4"/>
    <circle cx="14.4" cy="14" r="1" stroke="none" fill="white"/>"##,
    ),
    (
        "botfight",
        r##"
    <path d="M16 4V9M9 23V29H23V23" fill="url(#iris)"/>
    <circle cx="16" cy="4" r="2" fill="url(#ruby)"/>
    <rect x="5.5" y="7" width="21" height="17" rx="4"/>
    <rect x="8" y="10" width="16" height="8" rx="3" fill="#241c54" stroke="#caffff" stroke-width=".85"/>
    <path d="M10 12 15 14.5Q10 18 10 12ZM22 12 17 14.5Q22 18 22 12Z" fill="#ffdd78" stroke="none"/>
    <path d="M13 20H19M13 26H19" stroke="white" stroke-width="1.6"/>
    <g id="glove" stroke-width="1">
      <path d="M4 23 10 22 12 27 6 29Z" fill="url(#pearl)"/>
      <path d="M4 25Q1 23 1.5 18C2 13 10 13 10 18Q15 20 10 24Z" fill="url(#ruby)"/>
      <path d="M10 18Q7 17 7 21" stroke="#81224f" fill="none"/>
      <path d="M3.5 18Q4 16.5 6 16.5" stroke="#ffeed5" fill="none"/>
    </g>
    <use xlink:href="#glove" transform="translate(32) scale(-1 1)"/>"##,
    ),
    (
        "kayaks",
        r##"
    <g id="hull" stroke-width="1.05">
      <path d="M9 2Q18 15 9 30 0 16 9 2Z"/>
      <path d="M9 5 9 27Q14 16 9 5Z" fill="#281744" stroke="none" opacity=".33"/>
      <path d="M7 9 11 12H6.5L11 9M7 23 11 20H6.5L11 23" stroke="#291954" stroke-width=".75" fill="none"/>
      <ellipse cx="9" cy="16" rx="2.8" ry="4.6" fill="#16133f"/>
      <path d="M7.2 17.8 9 17 10.8 17.8" fill="none" stroke="#7bf1ff"/>
    </g>
    <use xlink:href="#hull" x="14" fill="url(#ruby)"/>
    <path d="M16 5V27" fill="none" stroke-width="1.2"/>
    <path d="M16 10Q12.6 4 16 3 19.4 4 16 10ZM16 22Q12.6 28 16 29 19.4 28 16 22Z" fill="url(#gold)" stroke-width=".85"/>
    <path d="M3 10Q1 16 3 22M29 10Q31 16 29 22" fill="none" stroke="#9cf7ff" stroke-width="1.3"/>"##,
    ),
    (
        "groundhog",
        r##"
    <ellipse cx="16" cy="26" rx="14" ry="3.8" fill="#342050" stroke="#9f8dff"/>
    <g fill="url(#gold)">
      <circle cx="8" cy="9" r="4.4"/><circle cx="24" cy="9" r="4.4"/>
      <path d="M6 15Q6 7 13 6L11 3 17 5 20 3 19 6Q26 7 26 15 32 25 16 26 0 25 6 15Z"/>
    </g>
    <path d="M16 16C6 13 4 23 13 22L16 21 19 22C28 23 26 13 16 16Z" fill="#ffefc4" stroke="#a35236" stroke-width=".8"/>
    <use xlink:href="#pupil" x="11.5" y="13"/><use xlink:href="#pupil" x="20.5" y="13"/>
    <path d="M13 17Q16 15 19 17 16 22 13 17Z" fill="#3d1e36" stroke="none"/>
    <path d="M13 20H19L18.5 25H13.5ZM16 20V25" fill="white" stroke="#612d48" stroke-width=".8"/>
    <path d="M5 27Q8 20 11 27ZM21 27Q24 20 27 27Z" fill="url(#gold)" stroke-width=".85"/>"##,
    ),
    (
        "burger",
        r##"
    <path d="M4 22H28Q29 29 22 29H10Q3 29 4 22Z" fill="url(#gold)"/>
    <path d="M4 19Q1 22 6 24L10 23 15 25 20 23 25 24Q31 24 28 19Z" fill="url(#mint)" stroke="#6afe98"/>
    <rect x="3" y="15" width="26" height="7" rx="3.5" fill="#773344" stroke="#ef9478"/>
    <path d="M4 15H28Q29 18 26 18L23 18V21Q21 25 19 21V19L15 17 9 21 6 17Z" fill="url(#gold)" stroke="#fff09c" stroke-width=".95"/>
    <rect x="4" y="12.5" width="24" height="3.3" rx="1.6" fill="#f9404e" stroke="#ff9679"/>
    <path d="M3 13Q4 3 16 3 28 3 29 13Q16 15 3 13Z" fill="url(#gold)"/>
    <path d="M8 9 10 8M13 6H14.5M17 9 18 10M22 7 23 8M11.5 11H13" fill="none" stroke="#fffee0" stroke-width="1.45"/>
    <use xlink:href="#shine" x="25" y="7"/>"##,
    ),
    (
        "burning-server",
        r##"
    <path d="M5 23C1 18 0 13 5 8Q5 14 10 12 7 6 16 1Q14 7 20 10 25 8 23 5 33 13 27 24Z" fill="url(#ruby)" stroke="#ffbb80"/>
    <path d="M8 17Q9 11 12 10L14 13 16 7Q23 11 24 18Z" fill="url(#gold)" stroke="#fff79c"/>
    <g id="rack" stroke-width=".95">
      <rect x="5" y="13" width="22" height="5.1" rx="1.4" fill="url(#iris)"/>
      <path d="M8 15.6H17" stroke="#24114a" stroke-width="1.7"/>
      <circle cx="20.5" cy="15.5" r="1" fill="#74ffcc" stroke="none"/>
      <circle cx="24" cy="15.5" r="1" fill="#ffcf70" stroke="none"/>
    </g>
    <use xlink:href="#rack" y="5.5"/><use xlink:href="#rack" y="11"/>
    <path d="M27 26Q20 24 26 16L27 20 30 17Q31 24 27 26Z" fill="url(#gold)" stroke="#ffb880"/>
    <path d="M7 6 6 3M27 9 29 6" stroke="#ffb05e" fill="none"/>"##,
    ),
    (
        "suitcase",
        r##"
    <g transform="rotate(-10 7 14)">
      <path d="M11 9V6Q11 4 14 4H19Q21 4 21 6V9" fill="none" stroke-width="2.3"/>
      <rect x="3" y="8" width="26" height="6" rx="2.5" fill="url(#ruby)"/>
      <path d="M8 8V14M24 8V14" stroke-width="2.6"/>
    </g>
    <path d="M4 17Q2 11 9 13 13 8 18 12 24 8 28 12L29 17Z" fill="url(#iris)"/>
    <path d="M16 14Q23 10 30 15L26 20H18Z" fill="url(#mint)" stroke-width=".9"/>
    <rect x="3" y="16" width="26" height="13" rx="3" fill="#964169"/>
    <path d="M8 17V28M24 17V28" stroke="url(#gold)" stroke-width="2.5"/>
    <path d="M13 16H19V21H13Z" fill="url(#gold)"/>
    <path d="M9 13Q12 14 10 20L12 22Q9 26 5 22L6 14Z" fill="url(#pearl)" stroke="#f2d9ff"/>
    <path d="M6 16 10 17M6 18 10 19" fill="none" stroke="#6748af" stroke-width=".95"/>
    <path d="M15 24 21 22 22 25 16 27Z" fill="url(#ice)" stroke-width=".75"/>"##,
    ),
    (
        "tombstone",
        r##"
    <g transform="rotate(-6 14 25)">
      <path d="M5 26V12C5 0 23 0 23 12V26Z" fill="url(#pearl)" stroke="#c8ecff"/>
      <path d="M8 25V12C8 4 20 4 20 12V25Z" fill="#52428d" stroke="#8c78d7" stroke-width=".85"/>
      <path d="M10 14C7 7 21 7 18 14L16.5 15V17H11.5V15Z" fill="url(#pearl)" stroke="none"/>
      <path d="M12 12.5V13M16 12.5V13" stroke="#311b50" stroke-width="1.8"/>
      <path d="M10 20H18M12 22H16" stroke="#c0b7ff" fill="none" stroke-width="1"/>
    </g>
    <path d="M2 29 4 24H24L26 29Z" stroke="#b9b0ff" fill="url(#iris)"/>
    <path d="M23 29 26 19M24 24Q18 25 19 21 23 21 24 24ZM24 27Q26 23 30 24 30 27 24 27Z" fill="url(#mint)" stroke="#8affe2" stroke-width=".95"/>
    <path d="M24 14Q26 9 28 14 33 14 29 18 30 23 26 20 21 23 22 18 18 14 24 14Z" fill="url(#ruby)" stroke="#ffdcd4" stroke-width=".9"/>
    <circle cx="26" cy="16.8" r="1.9" fill="url(#gold)" stroke-width=".65"/>"##,
    ),
    (
        "permission",
        r##"
    <path d="M7 4H24Q29 4 29 10H22V26H5V10Q5 4 7 4Z" fill="url(#pearl)"/>
    <path d="M7 4H24Q21 5 21 10V24H5V10Q5 4 7 4Z" fill="url(#gold)"/>
    <path d="M9 8H18M9 11H14M9 19H15" stroke="#945143" stroke-width="1.45" fill="none"/>
    <path d="M3 23H21Q21 27 24 28H8Q3 28 3 23Z" fill="url(#pearl)"/>
    <path d="M10 16 13 13 17 17 27 6 30 9 17 25Z" fill="#07563f" stroke="#252247" stroke-width="2"/>
    <path d="M10 15 13 12 17 16 27 5 30 8 17 23Z" fill="#45ed92" stroke="#bbffb6" stroke-width="1.15"/>
    <use xlink:href="#shine" x="24" y="9"/>"##,
    ),
    (
        "mallet",
        r##"
    <ellipse cx="13" cy="26" rx="11.5" ry="3.8" fill="#322158" stroke="#7ef2e4"/>
    <path d="M5 26C5 11 21 11 21 26Q13 29 5 26Z" fill="url(#iris)"/>
    <use xlink:href="#pupil" x="10" y="20"/><use xlink:href="#pupil" x="16" y="20"/>
    <ellipse cx="13" cy="22.6" rx="2.8" ry="1.9" fill="url(#ruby)" stroke="#ffd5ca" stroke-width=".8"/>
    <ellipse cx="13" cy="26" rx="1.5" ry="1.2" stroke="none" fill="#260f3f"/>
    <g transform="rotate(-30 17 8)">
      <rect x="15.3" y="8" width="3.4" height="20" rx="1.5" fill="url(#gold)" stroke-width=".85"/>
      <rect x="8" y="4" width="18" height="8.5" rx="2" fill="url(#ruby)"/>
      <path d="M11 5V12M23 5V12" stroke-width="2.3"/>
    </g>
    <path d="M4 16 2 12 6 14 5 10" stroke="#ffcf74" fill="none" stroke-width="1.7"/>
    <use xlink:href="#shine" x="7" y="6"/>"##,
    ),
    (
        "parrot",
        r##"
    <path d="M6 30 9 15 17 21 12 30 11 25Z" fill="url(#mint)"/>
    <path d="M7 23Q6 13 10 8L7 5 13 6Q18 0 24 5L26 13 21 14Q25 28 7 23Z" fill="url(#ruby)" stroke="#ffcf95"/>
    <path d="M15 9C16 4 25 4 25 10L23 15Q15 16 15 9Z" fill="#ffeec6" stroke="none"/>
    <use xlink:href="#pupil" x="20" y="9.5"/>
    <path d="M24 9Q32 9 28 18 27 14 22 14Z" fill="url(#gold)" stroke="#ffedb3"/>
    <path d="M22 14 26 15Q25 18 22 17Z" fill="#281444" stroke="#ffdb9e" stroke-width=".8"/>
    <path d="M4 25C6 11 12 11 17 16Q14 24 4 25Z" stroke="#a6ffff"/>
    <path d="M6 23Q9 19 14 17M10 23 15 20" stroke="#4146b4" stroke-width=".95" fill="none"/>
    <path d="M13 26H27M16 24V27M19 24V27" stroke-width="1.7" fill="none"/>
    <use xlink:href="#shine" x="9" y="10"/>"##,
    ),
    (
        "pig",
        r##"
    <path d="M5 14Q0 9 3 3 8 3 12 7 16 6 20 7 24 3 29 3 32 9 27 14C33 34-1 34 5 14Z" fill="url(#ruby)" stroke="#ffd0d7"/>
    <path d="M6 11 5 6 9 8ZM26 11 27 6 23 8Z" fill="#aa356b" stroke="none"/>
    <path d="M7 11 9 13M10 10 11 12M25 11 23 13M22 10 21 12" stroke="#571944" stroke-width="1.3"/>
    <use xlink:href="#pupil" x="10.5" y="13.5"/><use xlink:href="#pupil" x="21.5" y="13.5"/>
    <ellipse cx="16" cy="18.5" rx="7.2" ry="4.2" fill="#ffabb7" stroke="#ffe0d4"/>
    <path d="M13.5 17.8V19.4M18.5 17.8V19.4" stroke="#632149" stroke-width="2.3"/>
    <path d="M9 24Q13 20 16 23 19 20 23 24 16 32 9 24Z" fill="#fa1245" stroke="#620d46" stroke-width=".95"/>
    <path d="M10 24Q16 25 22 24" fill="none" stroke="#770b42" stroke-width=".85"/>
    <path d="M14 26H17" fill="none" stroke="#ffd1eb" stroke-width=".85"/>
    <use xlink:href="#shine" x="26" y="20"/>"##,
    ),
    (
        "plug",
        r##"
    <path d="M14 21C7 35 29 30 28 23Q26 26 23 24 21 29 18 22Z" fill="url(#mint)" stroke="#c7ffff"/>
    <path d="M10 11V4Q12 1 14 4V11M19 11V4Q21 1 23 4V11" fill="url(#gold)"/>
    <path d="M5 10H27V14H25C26 27 6 27 7 14H5Z" fill="url(#mint)" stroke="#adffff"/>
    <path d="M6 13H26" fill="none" stroke="#1b537a" stroke-width="1.2"/>
    <path d="M9 15Q12 16 15 18 9 21 9 15ZM23 15Q20 16 17 18 23 21 23 15ZM13 21Q16 17 19 21Z" fill="#261841" stroke="none"/>
    <path d="M2 8 4 5 5 8 7 4M26 4 28 7 30 5" fill="none" stroke="#ffe575" stroke-width="1.45"/>"##,
    ),
    (
        "vampire",
        r##"
    <path d="M7 24 2 11 10 15H22L30 11 25 24Z" fill="url(#ruby)"/>
    <path d="M6 12C5 1 27 1 26 12L29 9Q30 16 25 17 24 25 16 25 8 25 7 17 2 16 3 9Z" fill="url(#iris)" stroke="#e4d7ff"/>
    <path d="M6 13Q5 8 4 5L12 6 16 2 20 6 28 5Q27 8 26 13L22 8 16 12 10 8Z" fill="#20133d" stroke="#c7a6ff" stroke-width=".9"/>
    <path d="M9 12 15 14Q10 19 9 12ZM23 12 17 14Q22 19 23 12Z" fill="#ff3c5f" stroke="#4b1241" stroke-width="1.15"/>
    <path d="M4 20H28V28H18V26H16V28H4Z" fill="#178a77" stroke="#a9ffde"/>
    <path d="M7 21H11V25H7ZM14 21H18V25H14ZM21 21H25V25H21Z" fill="#152344" stroke="none"/>
    <path d="M6 27H26" stroke="#ffde76" stroke-width="2" stroke-dasharray="1 2" fill="none"/>
    <path d="M9 18H23L20 24 18 20H14L12 24Z" fill="white" stroke="#361a4f" stroke-width=".85"/>"##,
    ),
    (
        "button",
        r##"
    <path d="M3 23C0 9 10 4 15 15S30 29 30 15C30-2 12-1 16 16" fill="none" stroke="#8affff" stroke-width="2.6"/>
    <path d="M3 23C0 9 10 4 15 15S30 29 30 15C30-2 12-1 16 16" fill="none" stroke="#423484" stroke-width="1" stroke-dasharray=".8 1.5"/>
    <g transform="rotate(18 25 5)" stroke-width=".85">
      <rect x="21" y="3" width="7.5" height="4.3" rx="1.5" fill="url(#gold)"/>
      <circle cx="23" cy="7" r="1.15" fill="#26144c"/><circle cx="27" cy="7" r="1.15" fill="#26144c"/>
    </g>
    <path d="M4 21Q16 15 28 21V25C28 31 4 31 4 25Z" fill="url(#iris)"/>
    <ellipse cx="16" cy="21" rx="12" ry="4.2" fill="#332159"/>
    <path d="M7 20V14C7 9 25 9 25 14V20C25 25 7 25 7 20Z" fill="#ab123e" stroke="#ff958d"/>
    <ellipse cx="16" cy="14" rx="9" ry="4.2" fill="#ff344b" stroke="#ffb78d"/>
    <path d="M10 14Q11 12 16 12" fill="none" stroke="#ffe9e1" stroke-width="1.6"/>
    <use xlink:href="#shine" x="6" y="21"/>"##,
    ),
    (
        "gatecrasher",
        r##"
    <path d="M12 8Q12 2 7 5 3 8 2 5 2 1 9 2 15 1 15 8Z" fill="url(#ruby)" stroke-width=".9"/>
    <path d="M5 13C5 3 19 3 19 13L17 19 12 22 6 19Z" fill="url(#pearl)" stroke="#adfaff"/>
    <path d="M12 7V11M4 12Q12 9 20 12L18 16 12 18 6 16Z" fill="#302253" stroke="#86aaff"/>
    <path d="M7 13Q9 15 10.5 13M13.5 13Q15 15 17 13" stroke="#ddfcff" stroke-width="1" fill="none"/>
    <path d="M5 17 12 20 19 17Q18 26 12 29 6 26 5 17Z" fill="url(#iris)"/>
    <path d="M3 20H10M1.8 23H8M5 26H11" fill="none" stroke="#a1fcff" stroke-width="1.3"/>
    <g transform="rotate(-17 22 23)">
      <path d="M17 22 14 19M19 26 15 28M23 27 22 30M27 25 29 27M24 20Q22 15 20 16M26 20Q26 16 29 16" fill="none" stroke-width="1.4"/>
      <ellipse cx="21" cy="23" rx="6.8" ry="5.2" fill="url(#ruby)"/>
      <path d="M15 22Q18 20 23 22" fill="none" stroke="#60204c" stroke-width=".9"/>
      <path d="M18 24h.1M21 25h.1M20 20h.1" stroke="#391842" stroke-width="2.1"/>
      <circle cx="26" cy="22.5" r="4" fill="#1b173d" stroke="#ffcec6" stroke-width=".9"/>
      <circle cx="27" cy="21.8" r="2.4" fill="white" stroke="none"/>
      <circle cx="28" cy="21.6" r="1.35" fill="#2b1744" stroke="none"/>
    </g>"##,
    ),
    (
        "joyfolder",
        r##"
    <path d="M3 24V8Q3 5 6 5H12L15 9H25Q28 9 28 12V24Z" fill="url(#gold)"/>
    <path d="M6 17 7 10 24 8 26 17Z" fill="url(#iris)" stroke="#e3caff" stroke-width=".85"/>
    <path d="M6 16 9 10 27 12 25 17Z" fill="url(#pearl)" stroke="none"/>
    <path d="M2 15Q2 13 5 13H28Q31 13 30 16L27 26Q26 28 23 28H7Q5 28 4 25Z" fill="url(#gold)"/>
    <path d="M8 19Q10 15 12 19M20 19Q22 15 24 19" stroke="#4a2143" stroke-width="1.8" fill="none"/>
    <path d="M12 21H20Q19 26 16 26 13 26 12 21Z" fill="#48153e" stroke="none"/>
    <path d="M13.8 24.5Q16 22 18.2 24.5 16 27.5 13.8 24.5Z" fill="#ff8aa0" stroke="none"/>
    <path d="M8 22H10M22 22H24" stroke="#eb627a" stroke-width="1.75"/>
    <path d="M22 10C11 4 19 0 22 4 25 0 33 4 22 10Z" fill="url(#ruby)" stroke-width=".95"/>
    <use xlink:href="#shine" x="6" y="10"/>"##,
    ),
    (
        "hotchip",
        r##"
    <path d="M7 17Q0 12 5 5L9 10Q8 4 16 1 15 6 21 9L24 4Q31 11 24 18Z" fill="url(#ruby)" stroke="#ffaf69"/>
    <path d="M10 14 11 9 14 11 16 6 22 13Z" fill="url(#gold)" stroke="#ffdd61"/>
    <g fill="none" stroke-width="1.8">
      <path d="M3 14H8M3 18H8M3 22H8M3 26H8M24 14H29M24 18H29M24 22H29M24 26H29"/>
      <path d="M10 26V30M14 26V30M18 26V30M22 26V30"/>
    </g>
    <rect x="6" y="10" width="20" height="18" rx="3" fill="url(#iris)" stroke="#f9cbff"/>
    <rect x="9" y="13" width="14" height="12" rx="1.5" fill="#201945" stroke="#7afaff" stroke-width=".95"/>
    <path d="M16 23C3 15 14 13 16 17 18 13 29 15 16 23Z" fill="url(#ruby)" stroke="#ff9977" stroke-width=".9"/>
    <path d="M13 17H14" stroke="#fff5df" stroke-width="1"/>
    <use xlink:href="#shine" x="25" y="12"/>"##,
    ),
    (
        "speedometer",
        r##"
    <path d="M2 11H13M5 15H11M1 19H12M4 23H13" stroke="#80eeff" stroke-width="1.8" fill="none"/>
    <circle cx="18" cy="17" r="12" fill="url(#iris)"/>
    <circle cx="18" cy="17" r="10" fill="#20153f" stroke="#272559" stroke-width="1"/>
    <g fill="none" stroke-width="2.1">
      <path d="M11 21Q7 15 13 10" stroke="#52ffd8"/>
      <path d="M15 9Q18 7.8 21 9" stroke="#ffe27b"/>
      <path d="M23 10Q29 15 25 21" stroke="#ff4d68"/>
    </g>
    <path d="M12 17H14M15 12 16 13.5M19.5 11 19 13" stroke="#c3d8ff" stroke-width="1" fill="none"/>
    <path d="M15.8 20 27 12.5" fill="none" stroke="#331638" stroke-width="3"/>
    <path d="M15.8 20 27 12.5" fill="none" stroke="#fff4b7" stroke-width="1.65"/>
    <circle cx="18" cy="18.5" r="2.25" fill="url(#ruby)" stroke-width="1"/>
    <rect x="13" y="22" width="10" height="2.8" rx="1.4" stroke="none" fill="#94f8ff"/>
    <path d="M16 22V25M20 22V25" stroke="#26234b" stroke-width="1"/>
    <use xlink:href="#shine" x="12" y="6"/>"##,
    ),
    (
        "tap",
        r##"
    <rect x="4" y="2" width="17.5" height="28" rx="3.5" fill="url(#ice)" stroke="#c4fdff"/>
    <rect x="6" y="4.5" width="13.5" height="22" rx="1.9" fill="#292057" stroke="none"/>
    <path d="M11 4.5H14" stroke="#91d9ff" stroke-width="1.7"/>
    <circle cx="13" cy="13" r="5.1" fill="url(#iris)" stroke="#dfa7ff" stroke-width="1"/>
    <circle cx="13" cy="13" r="3" fill="#ff5279" stroke="#fff0eb" stroke-width=".9"/>
    <path d="M24 10 27 7M25 14H30M14 21V24M9 19 7 21" stroke="#ffdc87" fill="none" stroke-width="1.7"/>
    <path d="M23 30 20 28 12 23Q10 21 13 20L17 21 11.8 14Q10.5 10.5 14 11.8L20 18Q21 15.6 23 17L24 18Q26 17 27.5 19L29 23Q30 25 28 27Z" fill="url(#gold)" stroke="#fff3c4" stroke-width="1.1"/>
    <path d="M20 18 22 20.5M24 18 25.7 20M17 21 19 23" stroke="#9a4b43" stroke-width="1.05" fill="none"/>
    <path d="M22 30 29 25" stroke="#9ffffd" stroke-width="2.2"/>"##,
    ),
    (
        "beanstalk",
        r##"
    <path d="M9 27C3 26 3 22 8 21Q11 16 16 20 22 16 24 22C31 22 30 28 25 28H9Z" fill="url(#pearl)" stroke="#c2eaff"/>
    <path d="M14 26C23 21 9 19 15 14S21 9 18 5" stroke="#064f5b" stroke-width="5.4" fill="none"/>
    <path d="M14 26C23 21 9 19 15 14S21 9 18 5" stroke="#65ffac" stroke-width="3.1" fill="none"/>
    <path d="M18 8Q10 10 9 2 18 1 18 8ZM19 10Q20 2 29 4 27 12 19 10ZM14 17Q5 20 3 11 12 9 14 17ZM17 21Q20 13 28 15 26 23 17 21Z" fill="url(#mint)" stroke="#aaffc5" stroke-width="1"/>
    <path d="M13 5 18 8M19 10 25 6M7 14 14 17M17 21 24 17" stroke="#186983" stroke-width="1.05" fill="none"/>
    <path d="M10 10H18V12H10ZM20 12H28V14H20ZM2 18H6V20H2ZM14 22H21V24H14Z" fill="#ff62d2" stroke="none"/>
    <path d="M3 8H7V10H3ZM13 12H20V14H13ZM8 17H15V19H8ZM25 20H30V22H25Z" fill="#64faff" stroke="none"/>
    <use xlink:href="#shine" x="9" y="24"/>"##,
    ),
    (
        "braincoin",
        r##"
    <circle cx="16" cy="16" r="13.5" fill="url(#gold)"/>
    <circle cx="16" cy="16" r="11.8" stroke="#975431" stroke-width="1.3" stroke-dasharray=".5 2.35" fill="none"/>
    <circle cx="16" cy="16" r="10.1" fill="#502956" stroke="#fff3aa" stroke-width="1"/>
    <g stroke="#ffd7d1" stroke-width=".85">
      <path d="M16 10Q12 7 11 12 8 12 9 16 6 19 11 21 12 25 16 22Z" fill="url(#ruby)"/>
      <path d="M16 10Q20 7 21 12 24 12 23 16 26 19 21 21 20 25 16 22Z" fill="url(#iris)"/>
    </g>
    <path d="M11 12Q13 12 13 14M9 16Q12 15 12 18M11 21Q14 21 14 19M21 12Q19 12 19 14M23 16Q20 15 20 18M21 21Q18 21 18 19" stroke="#602956" stroke-width="1.2" fill="none"/>
    <use xlink:href="#shine" x="6" y="7"/>
    <use xlink:href="#shine" x="25" y="25"/>"##,
    ),
    (
        "repeatcalendar",
        r##"
    <path d="M3 16A13 13 0 0 1 28 11M29 16A13 13 0 0 1 4 21" fill="none" stroke="#85fff3" stroke-width="2.5"/>
    <path d="M25 10H31L28 15ZM1 22H7L4 17Z" fill="#85fff3" stroke="#caffff" stroke-width=".65"/>
    <rect x="7" y="8" width="18" height="16.5" rx="2.5" fill="url(#pearl)" stroke="#f1d7ff" stroke-width=".95"/>
    <path d="M7 13V10Q7 8 9 8H23Q25 8 25 10V13Z" fill="url(#ruby)" stroke="none"/>
    <path d="M11 7V10M21 7V10" stroke-width="2"/>
    <path d="M17 24 24 18V23Q24 24 23 24Z" fill="url(#iris)" stroke="none"/>
    <path d="M17 24Q19 22 18 20 21 21 24 18" stroke="#6559b7" fill="url(#pearl)" stroke-width=".8"/>
    <path d="M9.5 16 13.5 16.5M17 16.5 21 16M12.5 21Q14 19 16 20" fill="none" stroke="#311441" stroke-width="1.45"/>
    <path d="M12 16.7V18M18.5 16.7V18" stroke="#311441" stroke-width="1.85"/>"##,
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::CARDS;
    use std::collections::HashSet;

    #[test]
    fn miniatures_render_distinctly_at_sidebar_size() {
        let mut unique = HashSet::new();
        let mut check = |name: &str, card: &Card| {
            let svg = Art::for_card(card).drawing(card);
            for side in [29, 32] {
                let rgba = rune::image::svg_rgba_cover(svg.as_bytes(), side).expect(name);
                let area = rgba.chunks_exact(4).filter(|px| px[3] > 100).count();
                assert!(area > 90, "{name} covered only {area} pixels at {side}");
                assert!(
                    unique.insert(rgba),
                    "duplicate miniature for {name} at {side}"
                );
            }
        };
        let mut card = Card::personal(None, "Test", "Ask", "simplify", "", "");
        for &(name, _) in MOTIFS {
            card.icon = Some(name.into());
            check(name, &card);
            let full = crest(&card).unwrap();
            let rgba = rune::image::svg_rgba_cover(full.as_bytes(), 320).expect(name);
            for (i, _) in rgba.chunks_exact(4).enumerate().filter(|(_, px)| px[3] > 0) {
                assert!(
                    (58..262).contains(&(i % 320)) && (58..262).contains(&(i / 320)),
                    "{name} outside bezel"
                );
            }
        }
        for card in CARDS.iter().filter(|c| c.shelf() == Shelf::Skills) {
            check(&card.title, card);
        }
    }

    #[test]
    fn unknown_names_retain_the_original_portrait() {
        let mut card = Card::personal(None, "Test", "Ask", "simplify", "", "");
        let original = Art::for_card(&card).drawing(&card);
        card.icon = Some("<script>not artwork</script>".into());
        card.title = "Renamed".into();
        assert_eq!(Art::for_card(&card).drawing(&card), original);
    }
}
