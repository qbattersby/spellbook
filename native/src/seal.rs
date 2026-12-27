//! Card art, rotating brasswork and the brief entrance choreography.
use crate::{
    crests,
    icons::icon,
    library::{Card, Shelf},
    monsters, ui,
};
use rune::{Beat, El, Pixels, Sequence, el};
use std::{cell::RefCell, collections::VecDeque, fmt::Write, sync::LazyLock};

const RETINA: u32 = 234 * 2;
const ENGRAVING: &str = include_str!("../../seal.svg");

// The bezel shares the engraving's 320-unit coordinate system. The dashed
// circles graduate the dial into 120 minor divisions and 24 major divisions.
const BEZEL: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 320 320" fill="none">
  <defs>
    <radialGradient id="glass" cx=".32" cy=".17" r=".84">
      <stop stop-color="#394ba0"/><stop offset=".26" stop-color="#202c69"/>
      <stop offset=".66" stop-color="#0c1234"/><stop offset=".91" stop-color="#262c6c"/>
      <stop offset="1" stop-color="#070925"/>
    </radialGradient>
    <radialGradient id="glint">
      <stop stop-color="#ffffdb"/><stop offset=".22" stop-color="#ffdc8b" stop-opacity=".8"/>
      <stop offset="1" stop-color="#ff9d45" stop-opacity="0"/>
    </radialGradient>
    <g id="flare">
      <circle r="13" fill="url(#glint)"/>
      <path d="M0-11Q1-1 14 0Q1 1 0 11Q-1 1-14 0Q-1-1 0-11Z" fill="#fff4c0"/>
    </g>
    <radialGradient id="halo">
      <stop offset=".48" stop-color="#f7bb68" stop-opacity=".24"/>
      <stop offset=".64" stop-color="#8078ff" stop-opacity=".15"/>
      <stop offset=".9" stop-color="#314fda" stop-opacity=".04"/>
      <stop offset="1" stop-color="#314fda" stop-opacity="0"/>
    </radialGradient>
    <linearGradient id="brass" x1="0" y1="0" x2=".5" y2="1">
      <stop stop-color="#d8984d"/><stop offset=".3" stop-color="#ffe2ac"/>
      <stop offset=".57" stop-color="#915f36"/><stop offset="1" stop-color="#f5c885"/>
    </linearGradient>
    <g id="needle">
      <path d="M0-159 6-147 0-134-6-147Z" fill="#17244d" stroke="#efc380"/>
      <path d="M0-157 4-147 0-137Z" fill="#f5c585"/>
      <circle cy="-147" r="2.2" fill="#b6eaff"/>
    </g>
    <g id="quarter">
      <use xlink:href="#needle"/>
      <g transform="rotate(45)">
        <circle cy="-146" r="5" fill="#17244d" stroke="#a98457"/>
        <circle cy="-146" r="2.2" fill="#8ac9ff"/>
      </g>
    </g>
  </defs>
  <g transform="translate(160 160)">
    <circle r="152" fill="url(#glass)" stroke="#041520" stroke-width="3"/>
    <circle r="159" fill="url(#halo)"/>
    <path d="M-132-42A140 140 0 0 1 63-124Q-64-88-132-42Z" fill="#d6deff" opacity=".1"/>
    <circle r="153" stroke="url(#brass)" stroke-width="1.8"/>
    <circle r="151" stroke="url(#brass)" stroke-width="1.2"/>
    <circle r="146" stroke="#92a8ff" stroke-width="4" stroke-dasharray="1 6.645"/>
    <circle r="146" stroke="#f4c17a" stroke-width="7" stroke-dasharray="1.5 36.723"/>
    <circle r="141" stroke="#7d95e2" stroke-opacity=".72"/>
    <circle r="97" stroke="#899bff" stroke-width="2.4" stroke-dasharray="2 8.158"/>
    <use xlink:href="#quarter"/><use xlink:href="#quarter" transform="rotate(90)"/>
    <use xlink:href="#quarter" transform="rotate(180)"/><use xlink:href="#quarter" transform="rotate(270)"/>
    <use xlink:href="#flare" transform="translate(-73 -132) rotate(-29)"/>
    <use xlink:href="#flare" transform="translate(126 84) rotate(32) scale(.64)"/>
  </g>
</svg>"##;

fn raster(svg: &str) -> Pixels {
    let rgba = rune::image::svg_rgba_cover(svg.as_bytes(), RETINA)
        .expect("Spellbook's embedded seal must render");
    let image = Pixels::new();
    image.set(RETINA, RETINA, rgba);
    image
}

// The two original rings now move independently, under each skill's own device.
static BEARING: LazyLock<[Pixels; 2]> = LazyLock::new(|| {
    let (chart, _) = ENGRAVING
        .split_once(r#"<g id="Refactor""#)
        .expect("seal chart");
    [raster(BEZEL), raster(&format!("{chart}</g></svg>"))]
});

static LIBRARIAN: LazyLock<Pixels> = LazyLock::new(|| raster(include_str!("skull.svg")));

pub fn librarian(side: f32) -> El {
    el().size(side, side).pixels(&LIBRARIAN)
}

// A personal card's timestamp ID is assigned once on creation. Hash
// the immutable ID so editing a title and reopening the book keep the same art.
pub(crate) fn seed(id: &str) -> u64 {
    let mut n = 0xcbf29ce484222325u64;
    for byte in id.bytes() {
        n = (n ^ u64::from(byte)).wrapping_mul(0x100000001b3);
    }
    n = (n ^ (n >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    n = (n ^ (n >> 27)).wrapping_mul(0x94d049bb133111eb);
    n ^ (n >> 31)
}

fn artwork(card: &Card, hash: u64) -> String {
    if card.shelf() == Shelf::Terms {
        monsters::svg(&card.id, hash)
    } else {
        crate::sigils::crest(card).unwrap_or_else(|| crests::svg(&card.id, hash))
    }
}

// A small hot set avoids re-rasterizing during animations and limits the
// storage used even if a personal library grows to thousands of cards.
fn cached(card: &Card, hash: u64) -> Pixels {
    thread_local! {
        static PLATES: RefCell<VecDeque<(u64,Pixels)>> = const { RefCell::new(VecDeque::new()) };
    }
    PLATES.with_borrow_mut(|items| {
        if let Some((_, image)) = items.iter().find(|p| p.0 == hash) {
            return image.clone();
        }
        let image = raster(&artwork(card, hash));
        if items.len() == 16 {
            items.pop_front();
        }
        items.push_back((hash, image.clone()));
        image
    })
}

// A luminous ring, two tails and the broken shards of the casting circle.
// Separate clocks let the debris outrun the advancing wave front.
static WAVE: LazyLock<Pixels> = LazyLock::new(|| {
    raster(
        r##"
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 400 400" fill="none">
<defs><radialGradient id="r">
<stop offset=".1" stop-color="#9475ff" stop-opacity="0"/>
<stop offset=".65" stop-color="#8148ff" stop-opacity=".4"/>
<stop offset=".78" stop-color="#539aff" stop-opacity=".8"/>
<stop offset=".81" stop-color="#e8ffff"/>
<stop offset=".83" stop-color="#50e9ff" stop-opacity=".8"/>
<stop offset="1" stop-color="#5137ff" stop-opacity="0"/>
</radialGradient></defs>
<circle cx="200" cy="200" r="200" fill="url(#r)"/>
<path d="M25 200Q29 48 199 24Q44 63 25 200M375 200Q371 352 201 376Q356 337 375 200" fill="#f4faff"/>
<circle cx="200" cy="200" r="149" stroke="#fef7bd" stroke-width="3" stroke-dasharray="80 9 9 14"/>
</svg>"##,
    )
});

fn fragments(term: bool) -> Pixels {
    let mut s =
        String::from(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="-200 -200 400 400">"##);
    for i in 0..39 {
        let color = ["#68fcff", "#c2afff", "#ffda90", "#eef8ff"][i % 4];
        let angle = (i * 137) % 360;
        let extent = 104 + (i * 79) % 92;
        let inner = extent - 9 - (i * 47) % 62;
        let width = 1 + (i * 71) % 6;
        if term && i % 5 == 0 {
            write!(s,r##"<path transform="rotate({angle})" fill="{color}" d="M0 -{extent} -6 -120 3 -124 -8 -58 13 -134 2 -130Z"/>"##).unwrap();
        } else {
            write!(s,r##"<path transform="rotate({angle})" fill="{color}" d="M0 -{inner} {width} -{extent} -2 -{extent}Z"/>"##).unwrap();
        }
    }
    s.push_str("</svg>");
    raster(&s)
}

static LIGHTNING: LazyLock<Pixels> = LazyLock::new(|| fragments(true));
static SPLINTERS: LazyLock<Pixels> = LazyLock::new(|| fragments(false));

// First the portal tears open, then a snap past the landing point and two
// decreasing rebounds. Only the artwork moves, never the button's hit area.
const SUMMON: &[Beat] = &[
    Beat::new(0.).scale(0.07).rotate(-1.7).opacity(0.18),
    Beat::new(0.115).scale(0.49).rotate(-0.94),
    Beat::new(0.23).scale(1.19).rotate(0.21),
    Beat::new(0.33).scale(0.89).rotate(-0.12),
    Beat::new(0.46).scale(1.04).rotate(0.055),
    Beat::new(0.62).scale(0.985).rotate(-0.022),
    Beat::new(0.79),
];
const STRIKE: &[Beat] = &[
    Beat::new(0.).scale(0.13).rotate(1.41).opacity(0.14),
    Beat::new(0.085).scale(0.55).rotate(0.75),
    Beat::new(0.20).scale(1.16).rotate(-0.23),
    Beat::new(0.29).scale(0.91).rotate(0.13),
    Beat::new(0.43).scale(1.045).rotate(-0.046),
    Beat::new(0.65),
];
const BEZEL_SPIN: &[Beat] = &[
    Beat::new(0.).scale(0.2).rotate(-4.1).opacity(0.2),
    Beat::new(0.19).scale(1.06).rotate(-1.14),
    Beat::new(0.34).scale(0.92).rotate(0.12),
    Beat::new(0.52).scale(1.02).rotate(-0.05),
    Beat::new(0.8),
];
const CHART_SPIN: &[Beat] = &[
    Beat::new(0.).scale(0.28).rotate(6.6).opacity(0.35),
    Beat::new(0.29).scale(1.14).rotate(2.5),
    Beat::new(0.64).scale(0.98).rotate(-0.22),
    Beat::new(0.98),
];
const INSIGNIA: &[Beat] = &[
    Beat::new(0.).scale(0.025).rotate(-1.5).opacity(0.1),
    Beat::new(0.19).scale(1.34).rotate(0.19),
    Beat::new(0.30).scale(0.82).rotate(-0.12),
    Beat::new(0.47).scale(1.07).rotate(0.045),
    Beat::new(0.68),
];
const SHOCK: &[Beat] = &[
    Beat::new(0.).scale(0.12).opacity(0.),
    Beat::new(0.085).scale(0.68).opacity(0.92).rotate(0.42),
    Beat::new(0.23).scale(1.32).opacity(0.76).rotate(1.2),
    Beat::new(0.53).scale(1.97).opacity(0.).rotate(2.8),
];
const EXPLODE: &[Beat] = &[
    Beat::new(0.).scale(0.26).opacity(0.),
    Beat::new(0.085).scale(0.78).opacity(1.),
    Beat::new(0.26).scale(1.42).opacity(0.91).rotate(-0.08),
    Beat::new(0.59).scale(1.91).opacity(0.).rotate(-0.31),
];
const GLINT: &[Beat] = &[
    Beat::new(0.).scale(0.04).opacity(0.).rotate(-0.66),
    Beat::new(0.11).scale(1.34).opacity(1.).rotate(0.2),
    Beat::new(0.42).scale(0.08).opacity(0.).rotate(1.3),
];

pub fn portrait(card: &Card, entrance: u32, side: f32) -> El {
    let hash = seed(&card.id);
    let image = cached(card, hash);
    let term = card.shelf() == Shelf::Terms;
    let layer = |key: &str, pixels: &Pixels, beats, delay| {
        el().key(format!("{key}-{hash}-{entrance}"))
            .size(side, side)
            .absolute(0., 0.)
            .pixels(pixels)
            .sequence(Sequence::new(beats).delay(delay))
    };
    let mut art = el()
        .size(side, side)
        .child(layer("shock", &WAVE, SHOCK, 0.));
    if term {
        art = art.child(layer(
            "familiar",
            &image,
            if hash & 1 == 0 { SUMMON } else { STRIKE },
            0.025,
        ));
    } else {
        let [bezel, chart] = &*BEARING;
        art = art
            .child(layer("mount", bezel, BEZEL_SPIN, 0.))
            .child(layer("chart", chart, CHART_SPIN, 0.02))
            .child(layer("crest", &image, INSIGNIA, 0.10));
    }
    let splinters = if term { &*LIGHTNING } else { &*SPLINTERS };
    art = art.child(layer("shatter", splinters, EXPLODE, 0.12));
    for (i, (x, y)) in [
        (0.14, 0.26),
        (0.87, 0.68),
        (0.28, 0.88),
        (0.70, 0.09),
        (0.61, 0.62),
    ]
    .into_iter()
    .enumerate()
    {
        let size = side * if i == 0 { 0.21 } else { 0.14 };
        art = art.child(
            icon("star", size, if i % 2 == 0 { ui::ink() } else { ui::ice() })
                .key(format!("glint-{hash}-{entrance}-{i}"))
                .absolute(side * x - size / 2., side * y - size / 2.)
                .sequence(Sequence::new(GLINT).delay(0.28 + i as f64 * 0.093)),
        );
    }
    // Let the wave reach the panorama edges, feathering out before the copy.
    let window = if side >= 120. {
        let margin = side * 0.29;
        el().absolute(-margin, 0.)
            .size(side + margin * 2., side)
            .clip_fade_x(margin * 0.85)
            .child(art.absolute(margin, 0.))
    } else {
        el().absolute(-6., -6.)
            .size(side + 12., side + 12.)
            .clip_fade(6., 6., 6., 6.)
            .child(art.absolute(6., 6.))
    };
    el().key("seal").size(side, side).child(window)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_built_in_card_has_distinct_visible_art() {
        let mut plates = std::collections::HashSet::new();
        for card in crate::library::CARDS.iter() {
            let svg = artwork(card, seed(&card.id));
            let pixels = rune::image::svg_rgba_cover(svg.as_bytes(), 128).expect(&card.id);
            assert!(
                pixels.chunks_exact(4).filter(|p| p[3] > 200).count() > 600,
                "{}",
                card.id
            );
            assert!(plates.insert(pixels), "duplicate for {}", card.id);
        }
    }

    #[test]
    fn familiar_survives_a_rename_and_reload() {
        let mut card = Card::personal(None, "Hang on", "Keep the tests.", "simplify", "", "");
        let original = artwork(&card, seed(&card.id));
        card.title = "Changed".to_owned();
        let restored: Card = serde_json::from_slice(&serde_json::to_vec(&card).unwrap()).unwrap();
        assert_eq!(original, artwork(&restored, seed(&restored.id)));
        let other = Card::personal(None, "Hang on", "Keep the tests.", "simplify", "", "");
        assert_ne!(seed(&card.id), seed(&other.id));
    }
}
