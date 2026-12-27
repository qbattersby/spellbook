//! White masks share one raster per glyph across sizes, themes and hover states.
use rune::{Color, El, Pixels, el};
use std::sync::LazyLock;

const RETINA: u32 = 64; // Twice the 32 pt brand mark.
const FAVOURITE: &str = r#"<path d="M12 2.2l3.05 6.2 6.85 1-4.96 4.83 1.17 6.81L12 17.83l-6.11 3.21 1.17-6.81L2.1 9.4l6.85-1Z"/>"#;

fn raster(body: &str) -> Pixels {
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"
            stroke="white" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
            {body}</svg>"#
    );
    let rgba = rune::image::svg_rgba_cover(svg.as_bytes(), RETINA)
        .expect("Spellbook's embedded icon must render");
    let pixels = Pixels::new();
    pixels.set(RETINA, RETINA, rgba);
    pixels
}

// Each match arm holds its own lazy image, including the shared fallback.
macro_rules! glyph {
    ($body:expr) => {{
        static IMAGE: LazyLock<Pixels> = LazyLock::new(|| raster($body));
        &*IMAGE
    }};
}

pub fn icon(name: &str, side: f32, color: Color) -> El {
    let pixels = match name {
        "brand" => glyph!(
            r#"<g stroke-width="1.3">
            <path d="M12 15.5Q8 11.6 3.8 11V19Q8.5 19 12 22Q15.5 19 20.2 19V11Q16 11.6 12 15.5V22"/>
            <path d="M1.3 13.1V21Q5 20.6 8.4 22M22.7 13.1V21Q19 20.6 15.6 22M4.4 5.5 6 7M19.6 5.5 18 7"/>
            <path fill="white" stroke="none" d="M12 .2Q12.8 6.5 17.7 7.1Q12.8 7.8 12 13.5Q11.2 7.8 6.3 7.1Q11.2 6.5 12 .2"/>
        </g>"#
        ),
        "search" => glyph!(r#"<circle cx="10.3" cy="10.3" r="7.3"/><path d="m16 16 5 5"/>"#),
        "favourite" => glyph!(FAVOURITE),
        "favourited" => glyph!(&format!(r#"<g fill="white">{FAVOURITE}</g>"#)),
        "recent" => glyph!(r#"<path d="M3 5v5h5M3 10a9 9 0 1 1 1.5 7M12 7v5l3.5 2"/>"#),
        "draw" => glyph!(
            r#"<path d="M7 19.5 3 18.4a1.6 1.6 0 0 1-1-2L5.5 4a1.6 1.6 0 0 1 2-1.1l1.1.3"/>
            <g transform="rotate(15 14 12)">
            <rect x="8" y="3.5" width="12.5" height="17" rx="1.8"/>
            <path fill="white" stroke="none" d="M14.25 6.5Q15 11.1 18.6 12Q15 12.9 14.25 17.5Q13.5 12.9 9.9 12Q13.5 11.1 14.25 6.5"/>
        </g>"#
        ),
        "copy" => glyph!(
            r#"<rect x="8.5" y="8" width="12.5" height="13.5" rx="2.2"/>
            <path d="M15.5 4.6a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v9.5a2 2 0 0 0 2 2"/>"#
        ),
        "check" => glyph!(r#"<path d="m3.5 12.5 5.7 5.7L21 5.8" stroke-width="2.3"/>"#),
        "left" => glyph!(r#"<path d="m15 5-7 7 7 7"/>"#),
        "right" => glyph!(r#"<path d="m9 5 7 7-7 7"/>"#),
        "loud" => glyph!(
            r#"<path d="M3 9h4l5-5v16l-5-5H3z M16 8a6 6 0 0 1 0 8 M19 5a10 10 0 0 1 0 14"/>"#
        ),
        "mute" => glyph!(r#"<path d="M3 9h4l5-5v16l-5-5H3z M16 9l6 6 M22 9l-6 6"/>"#),
        "music" => glyph!(
            r#"<path d="M9 17V6l12-3v11 M9 10l12-3"/><ellipse cx="6" cy="18" rx="3" ry="2.6"/><ellipse cx="18" cy="15" rx="3" ry="2.6"/>"#
        ),
        "plus" => glyph!(r#"<path d="M12 4v16M4 12h16"/>"#),
        "edit" => glyph!(r#"<path d="m4 15-1 6 6-1L21 8l-5-5Z M13 6l5 5"/>"#),
        "external" => glyph!(
            r#"<path d="M9 4H5a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2h13a2 2 0 0 0 2-2v-4M13 3h8v8M21 3 10 14"/>"#
        ),
        "Refactor" => glyph!(
            r#"<path d="M9 4Q10 12 16 13Q10 14 9 22Q8 14 2 13Q8 12 9 4Z"/>
            <path d="M18 2Q18.5 5.5 21.5 6Q18.5 6.5 18 10Q17.5 6.5 14.5 6Q17.5 5.5 18 2Z" fill="white" stroke-width="1"/>"#
        ),
        "Debug" => glyph!(
            r#"<path d="M12 2.7 22 20H2Z"/><circle cx="12" cy="13.6" r="1.3" fill="white"/>"#
        ),
        "Review" => glyph!(
            r#"<path d="M1.5 12Q6 4.5 12 4.5T22.5 12Q18 19.5 12 19.5T1.5 12Z"/>
            <circle cx="12" cy="12" r="3.4"/>"#
        ),
        "Write" => glyph!(
            r#"<path d="M5.7 17.8Q4.7 12 9 7.7Q13 3.7 21.7 2.3Q21 8 18.9 11L14 12.5H18Q14 19.5 5.7 17.8ZM2.5 21.5 15 9"/>"#
        ),
        "Design" => glyph!(r#"<path d="m12 2 9 5v10l-9 5-9-5V7ZM3 7l9 5 9-5M12 12v10"/>"#),
        "Explain" => glyph!(
            r#"<path d="M10 2.8A9.3 9.3 0 1 0 21.2 14 8.5 8.5 0 0 1 10 2.8Z"/>
            <path fill="white" stroke-width="1" d="M17.4 2Q18 6 21.4 6.5Q18 7 17.4 11Q16.8 7 13.4 6.5Q16.8 6 17.4 2Z"/>"#
        ),
        _ => glyph!(
            r#"<path fill="white" d="M12 2Q13.5 10.5 21.5 12Q13.5 13.5 12 22Q10.5 13.5 2.5 12Q10.5 10.5 12 2Z"/>"#
        ),
    };
    el().size(side, side).pixels(pixels).pixels_tint(color)
}
