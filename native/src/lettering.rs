//! Spellbook's fonts are private to Rune and available offline.
use crate::library::Card;
use rune::{Color, El, Family, Gradient, TextStyle, col, hex, text};
use std::sync::Once;

pub fn register() {
    static INIT: Once = Once::new();
    INIT.call_once(|| {
        rune::text::add_static_font(include_bytes!("../fonts/BricolageGrotesque.ttf"));
        rune::text::add_static_font(include_bytes!("../fonts/Inter.ttf"));
    });
}

pub const fn inter(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight).family(Family::Named("Inter"))
}

const TYPE: Family = Family::Named("Bricolage Grotesque");
const LEADING: f32 = 1.04;

pub fn body(size: f32, height: f32) -> TextStyle {
    TextStyle::new(size, 445.)
        .family(TYPE)
        .optical_size(16.)
        .lh(height)
}

pub fn display(size: f32) -> TextStyle {
    TextStyle::new(size, 770.)
        .family(TYPE)
        .optical_size(72.)
        .variations("'wdth' 93")
        .tracking(-size * 0.043)
        .lh(size * LEADING)
}

fn width(text: &str) -> f32 {
    rune::text::measure(text, &[], display(64.), None).0 / 64.
}

// Prefer two balanced lines when one would force a much smaller headline.
fn lines(title: &str, available: f32, limit: f32) -> Vec<&str> {
    if width(title) * limit <= available {
        return vec![title];
    }
    let cost = |left: &str, right: &str| {
        let (a, b) = (width(left), width(right));
        a.max(b) + 0.18 * (a - b).abs()
    };
    let split = title
        .match_indices(' ')
        .map(|(i, _)| (&title[..i], &title[i + 1..]))
        .min_by(|(a, b), (c, d)| cost(a, b).total_cmp(&cost(c, d)));
    match split {
        Some((first, last)) => vec![first, last],
        None => vec![title],
    }
}

pub fn masthead(card: &Card, available: f32, height: f32) -> El {
    let limit = height.min(73.);
    let words = lines(&card.title, available, limit);
    let longest = words.iter().map(|w| width(w)).fold(0., f32::max);
    let size = limit
        .min(height / words.len() as f32 / LEADING)
        .min((available - 3.) / longest)
        .floor()
        .max(16.);
    let mut block = col()
        .key("masthead")
        .role("heading")
        .level(2)
        .label(card.title.clone())
        .w_full();
    for (i, words) in words.into_iter().enumerate() {
        let gradient = if i == 0 {
            Gradient::vertical(Color::WHITE, hex("#c1e2ff").unwrap())
        } else {
            Gradient::linear_deg(
                100.,
                [(0., hex("#88ddff").unwrap()), (1., hex("#c3aeff").unwrap())],
            )
        };
        block = block.child(
            text(words.to_string())
                .font(display(size))
                .key(format!("lettering-{i}"))
                .w_full()
                .truncate()
                .color(Color::WHITE)
                .text_gradient(gradient)
                .text_shadow(0., 2., 4., hex("#060720").unwrap()),
        );
    }
    block
}
