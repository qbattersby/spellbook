//! Enamel miniatures in a common 204-unit setting. Only geometry enters the SVG.
use std::fmt::Write;

const MOUNT: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 320 320">
<defs>
  <linearGradient id="gold" gradientUnits="userSpaceOnUse" x1="-38" y1="-91" x2="43" y2="92">
    <stop stop-color="#fffbd1"/><stop offset=".2" stop-color="#ffe69b"/>
    <stop offset=".35" stop-color="#c58749"/><stop offset=".47" stop-color="#ffe8ab"/>
    <stop offset=".64" stop-color="#fff9c9"/><stop offset=".82" stop-color="#cb8343"/>
    <stop offset="1" stop-color="#ffe2a2"/>
  </linearGradient>
  <linearGradient id="ice" x2=".65" y2="1">
    <stop stop-color="#f6ffff"/><stop offset=".36" stop-color="#7ceaff"/>
    <stop offset=".41" stop-color="#bfffff"/><stop offset=".7" stop-color="#4d9aff"/>
    <stop offset="1" stop-color="#30319c"/>
  </linearGradient>
  <linearGradient id="iris" x2=".45" y2="1">
    <stop stop-color="#e6ebff"/><stop offset=".36" stop-color="#a799ff"/>
    <stop offset=".56" stop-color="#7057e6"/><stop offset=".86" stop-color="#422587"/>
    <stop offset="1" stop-color="#a089ff"/>
  </linearGradient>
  <linearGradient id="leaf" x1=".03" y1=".15" x2=".92" y2=".86">
    <stop stop-color="#ad6132"/><stop offset=".16" stop-color="#ffd772"/>
    <stop offset=".35" stop-color="#fff5bf"/><stop offset=".53" stop-color="#e4a354"/>
    <stop offset=".77" stop-color="#ffda8a"/><stop offset="1" stop-color="#a34d21"/>
  </linearGradient>
  <radialGradient id="sapphire" cx=".32" cy=".24" r=".8">
    <stop stop-color="#eefeff"/><stop offset=".21" stop-color="#64ddff"/>
    <stop offset=".67" stop-color="#394ddd"/><stop offset="1" stop-color="#211857"/>
  </radialGradient>
  <g id="stud" stroke="url(#gold)" stroke-width="3">
    <circle r="9" fill="url(#sapphire)"/><circle cx="-3" cy="-3" r="2.4" fill="white" stroke="none"/>
  </g>
  <g id="cut" stroke="url(#gold)" stroke-width="3">
    <path d="M0-19 15 0 0 19-15 0Z" fill="url(#iris)"/>
    <path d="M0-16-12 0 0-4 12 0Z" fill="#f2ffff" stroke="none"/>
    <path d="M0 16 12 0 0 5-12 0Z" fill="#32277e" stroke="none"/>
  </g>
  <g id="shine" fill="white" stroke="none">
    <path d="M0-14Q1-1 11 0Q1 1 0 14Q-1 1-11 0Q-1-1 0-14"/>
    <circle r="5" opacity=".36"/>
  </g>
</defs>
<g transform="translate(160 160)" fill="#191743" stroke="url(#gold)" stroke-width="4" stroke-linecap="round" stroke-linejoin="round">
"##;

const SCISSORS: &str = r##"
<g id="blade">
  <path d="M-59-86Q-67-51-18-2L22 34 33 24 5-10Z" fill="url(#ice)"/>
  <path d="M-55-75-17-13 17 17-5-12Z" fill="#f8fcff" stroke="none"/>
  <path d="M-40-39-3-4" fill="none" stroke="#37429b" stroke-width="2"/>
  <path fill="url(#leaf)" fill-rule="evenodd" d="M8 7Q19 16 36 19C80 17 80 75 48 84 24 92-3 62 17 36Q27 23 8 7ZM29 38C11 60 41 88 54 63 68 38 41 23 29 38Z"/>
  <path d="M31 29C61 14 83 57 51 77" fill="none" stroke="#84492f" stroke-width="2.3"/>
  <path d="M19 45Q29 16 48 29Q29 27 25 47Z" fill="url(#iris)" stroke-width="2"/>
  <path d="M60 34Q68 14 79 29Q82 37 74 37" fill="none"/>
</g>
<use xlink:href="#blade" transform="scale(-1 1)"/>
<circle r="15" fill="url(#leaf)"/><use xlink:href="#stud"/>
<use xlink:href="#shine" transform="translate(0 -53) scale(1.35)"/>
<use xlink:href="#shine" x="-49" y="28"/>
"##;

const ATOM: &str = r##"
<g id="orbit" fill="none">
  <ellipse rx="91" ry="34" stroke="#21184e" stroke-width="11"/>
  <ellipse rx="91" ry="34" stroke-width="6"/>
  <ellipse rx="91" ry="34" stroke="#fffade" stroke-width="1.7"/>
</g>
<use xlink:href="#orbit" transform="rotate(60)"/>
<use xlink:href="#orbit" transform="rotate(-60)"/>
<use xlink:href="#stud" transform="translate(-83 -14) scale(1.28)"/>
<use xlink:href="#stud" transform="translate(53 -76) scale(1.28)"/>
<use xlink:href="#stud" transform="translate(17 82) scale(1.28)"/>
<path d="M0-30 24-8 20 16 0 29-20 16-24-8Z" fill="url(#ice)"/>
<use xlink:href="#cut" transform="scale(1.12)"/>
<use xlink:href="#shine" x="-9" y="-14"/>
<use xlink:href="#shine" x="83" y="14"/>
"##;

const INTERFACE: &str = r##"
<g fill="none">
  <path d="M0-75V0M-68 41 0 0 68 41" stroke-width="15"/>
  <path d="M0-75V0M-68 41 0 0 68 41" stroke-width="8" stroke="#6d5adc"/>
  <path d="M0-75V0M-68 41 0 0 68 41" stroke-width="2" stroke="#c1efff"/>
</g>
<g id="port" transform="translate(0 -72)">
  <path d="M0-23 20-12V12L0 23-20 12V-12Z" fill="url(#iris)"/>
  <path d="M0 20V0L17-10V10Z" fill="#353282" stroke="none"/>
  <path d="M-20-12 0 0 20-12M0 0V23" fill="none" stroke-width="3"/>
  <path d="M-16-12 0-21 16-12 0-4Z" fill="url(#ice)" stroke="none"/>
</g>
<use xlink:href="#port" transform="rotate(120)"/>
<use xlink:href="#port" transform="rotate(-120)"/>
<path d="M0-47 42-23V25L0 49-42 25V-23Z" fill="url(#ice)"/>
<path d="M0 1 42-23V25L0 49Z" fill="url(#iris)"/>
<path d="M0 1-42-23V25L0 49Z" fill="#3544ad"/>
<path d="M-31-23 0-40 31-23 0-6Z" stroke-width="2" fill="url(#sapphire)"/>
<path d="M-32 18V-7L-11 5V30ZM31 18V-7L10 5V30Z" stroke-width="2" fill="url(#ice)"/>
<use xlink:href="#stud"/>
<use xlink:href="#shine" x="-40" y="-24"/>
"##;

const SCALES: &str = r##"
<path d="M0-79 11-51 6 46Q7 65 30 68H-30Q-7 65-6 46L-11-51Z" fill="url(#leaf)"/>
<path d="M0-35V51" stroke="#93512c" stroke-width="3"/>
<path d="M-48 83Q-47 69-31 67H31Q47 69 48 83Z" fill="url(#iris)"/>
<path d="M-45 78H45" stroke-width="3"/>
<g transform="rotate(-9)">
  <path d="M-65-34Q-27-63 0-48 27-63 65-34Q29-48 0-33-29-48-65-34Z" fill="url(#leaf)"/>
</g>
<defs><g id="bowl">
  <path d="M-31 59 0 0 31 59M0 0V59" fill="none" stroke-width="3"/>
  <path d="M-32 59H32Q25 81 0 82-25 81-32 59Z" fill="url(#ice)"/>
  <path d="M-26 66H26M-15 61Q-14 75 0 82 14 75 15 61" fill="none" stroke-width="2.4"/>
  <use xlink:href="#stud" transform="scale(.68)"/>
</g></defs>
<use xlink:href="#bowl" x="-59" y="-24"/>
<use xlink:href="#bowl" x="59" y="-44"/>
<use xlink:href="#cut" y="-74"/>
<use xlink:href="#stud" transform="translate(0 -41) scale(1.24)"/>
<use xlink:href="#shine" x="4" y="-78"/>
"##;

// Winged hourglass, with an open waist and a thin fall of gold sand.
const HOURGLASS: &str = r##"
<defs>
<g id="wing">
  <path d="M22 29Q53 39 66 19L52 15Q79 14 82-8L65-6Q95-18 96-57Q72-29 32-36Z" fill="url(#iris)"/>
  <path d="M36-13Q77-15 96-57Q72-29 32-36Z" fill="url(#ice)" stroke-width="3"/>
  <path d="M37 4Q66 2 82-8M34 18 52 15" fill="none" stroke-width="2.5"/>
</g>
</defs>
<use xlink:href="#wing"/><use xlink:href="#wing" transform="scale(-1 1)"/>
<path d="M-40-70Q-40-26-7-4V4Q-40 26-40 70H40Q40 26 7 4V-4Q40-26 40-70Z" fill="url(#sapphire)"/>
<path d="M-30-42Q-17-53 4-44L28-43Q17-22 0-13-17-22-30-42ZM-34 64Q0 30 34 64Z" fill="url(#leaf)" stroke-width="2"/>
<path d="M0-15V46" stroke-dasharray="3 7" stroke-width="4"/>
<path d="M-31-59Q-29-32-11-20M-30 46Q-27 32-14 21" stroke="white" stroke-width="3" fill="none"/>
<rect id="cap" x="-49" y="-81" width="98" height="14" rx="7" fill="url(#leaf)"/>
<use xlink:href="#cap" transform="scale(1 -1)"/>
<use xlink:href="#cut" transform="translate(0 -74) scale(.78)"/>
<use xlink:href="#shine" x="-32" y="-63"/>
"##;

const BRIEF: &str = r##"
<g transform="rotate(6)">
  <path d="M-54-81H50Q72-81 71-56H37Z" fill="url(#iris)"/>
  <path d="M-54-81H54Q39-75 39-57V62Q39 79 21 79H-58V-54H-73Q-75-81-54-81Z" fill="url(#ice)"/>
  <path d="M-47-65H30V48H-47Z" stroke-width="2.7" fill="#292567"/>
  <path d="M-69-55H-53Q-48-67-58-68M-68 55H13Q13 77 30 79H-53Q-72 78-68 55Z" fill="url(#leaf)"/>
  <path d="M-30 27V-42M-30 15C-30-9 11 5 11-31" stroke-width="6" fill="none"/>
  <use xlink:href="#stud" x="-30" y="-43"/><use xlink:href="#stud" x="-30" y="26"/>
  <use xlink:href="#stud" x="11" y="-30"/>
</g>
<path d="M24 35 12 87 32 73 43 91 51 50 73 82 74 62 91 66 61 28Z" fill="url(#iris)" stroke-width="3"/>
<circle cx="44" cy="26" r="30" fill="url(#leaf)"/>
<circle cx="44" cy="26" r="23" fill="url(#sapphire)" stroke="#783b26" stroke-width="2"/>
<path d="m31 26 9 9 17-20" fill="none" stroke-width="6"/>
<use xlink:href="#shine" x="62" y="4"/>
"##;

const ELIXIR: &str = r##"
<path d="M-25-91H25L20-59H-20Z" fill="url(#leaf)"/>
<path d="M-22-58H22V-35C95-10 82 85 16 90H-16C-82 85-95-10-22-35Z" fill="url(#sapphire)"/>
<path d="M-60 14Q-26-5 6 9T61 7C76 49 37 83 7 81H-9Q-65 76-60 14Z" fill="url(#iris)" stroke-width="3"/>
<path d="M-48 18Q-37-9-19-16M-49 32Q-48 45-38 55" stroke="#e3ffff" stroke-width="5" fill="none"/>
<path d="M14-38-26 22H-3L-17 65 31 5H8Z" fill="url(#leaf)" stroke="#fff4b0" stroke-width="3"/>
<path d="M8-21-17 17H2" stroke="white" fill="none" stroke-width="2"/>
<rect x="-33" y="-69" width="66" height="17" rx="8" fill="url(#ice)"/>
<path d="M-22-46 20-40 47-55" fill="none" stroke-width="3"/>
<use xlink:href="#cut" transform="translate(54 -50) rotate(-16) scale(.76)"/>
<use xlink:href="#shine" transform="translate(-52 -33) scale(1.4)"/>
<use xlink:href="#shine" x="41" y="39"/>
<g fill="#c9caff" stroke="none"><circle cx="-32" cy="36" r="4"/><circle cx="42" cy="20" r="6"/><circle cx="22" cy="58" r="3"/></g>
"##;

const QUEEN: &str = r##"
<g id="hive-wing">
 <path d="M14-14C46-74 96-72 95-37Q91-10 55-7C89 1 79 46 52 40Q22 33 14-14Z" fill="url(#ice)"/>
 <path d="M18-9 56-7Q92 3 68 31Q45 42 18-9Z" fill="url(#iris)" stroke-width="2.8"/>
 <path d="M19-8Q53-25 83-46M55-7 53-28 44-40M34 6Q56 7 70 23" fill="none" stroke-width="2.5"/>
 <path d="M58-49Q79-63 86-46" fill="none" stroke="white" stroke-width="3"/>
 <path d="M21 21Q36 24 39 51L48 59M12-45Q28-77 48-75" fill="none"/>
 <circle cx="48" cy="-75" r="4" fill="url(#leaf)"/>
</g>
<use xlink:href="#hive-wing" transform="scale(-1 1)"/>
<path d="M0 94C-47 56-34-4 0-5 34-4 47 56 0 94Z" fill="url(#leaf)"/>
<path d="M-28 28Q0 44 28 28L28 44Q0 59-28 44ZM-24 58Q0 71 24 58L15 74Q0 81-15 74Z" stroke="none" fill="#261b59"/>
<ellipse cy="-36" rx="24" ry="21" fill="#292366"/>
<path d="M-22-51-27-81-10-70 0-94 10-70 27-81 22-51Z" fill="url(#leaf)" stroke-width="3"/>
<path d="M-14-37-8-33M14-37 8-33" stroke="#b7f6ff" stroke-width="5"/>
<circle cy="1" r="27" fill="url(#sapphire)"/>
<use xlink:href="#cut" y="1"/>
<use xlink:href="#shine" x="-22" y="-73"/>
"##;

// A personal bindrune. The seed chooses six cuts, their lengths and the enamel.
fn bindrune(out: &mut String, seed: u64) {
    let bits = (seed ^ seed.rotate_left(29)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let enamel = if seed & 1 == 0 { "ice" } else { "iris" };
    let mut path = String::from("M0-78V78");
    for i in 0..6 {
        let code = bits.rotate_right(i * 10);
        let sign = if i % 2 == 0 { -1 } else { 1 };
        let y = (i as i64 / 2 - 1) * 44;
        let x = sign * (42 + (code & 31) as i64);
        let rise = if code & 32 == 0 { -1 } else { 1 };
        let tip = y + rise * (17 + ((code >> 6) & 15) as i64);
        write!(path, "M0 {y}L{x} {tip}v{}", -rise * 19).unwrap();
        write!(out, r##"<use xlink:href="#stud" x="{x}" y="{tip}"/>"##).unwrap();
    }
    write!(
        out,
        r##"
      <path d="{path}" fill="none" stroke-width="12"/>
      <path d="{path}" fill="none" stroke="url(#{enamel})" stroke-width="6"/>
      <use xlink:href="#cut" y="-77"/><use xlink:href="#cut" y="77"/>
      <use xlink:href="#stud" transform="scale(1.65)"/>
      <use xlink:href="#shine" x="-4" y="-5"/>"##
    )
    .unwrap();
}

pub fn svg(id: &str, seed: u64) -> String {
    let mut out = String::from(MOUNT);
    let art = match id {
        "simplify" => SCISSORS,
        "first-principles" => ATOM,
        "api-design" => INTERFACE,
        "decisions" => SCALES,
        "catch-up" => HOURGLASS,
        "pr-brief" => BRIEF,
        "effect" => ELIXIR,
        "swarm" => QUEEN,
        _ => {
            bindrune(&mut out, seed);
            ""
        }
    };
    out.push_str(art);
    out.push_str("</g></svg>");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enamel_fits_the_setting_and_personal_ids_never_become_markup() {
        let unknown = "<script>not an asset</script>";
        assert_eq!(svg(unknown, 42), svg("personal", 42));
        assert_ne!(svg("personal", 41), svg("personal", 42));
        let mut unique = std::collections::HashSet::new();
        for id in [
            "simplify",
            "first-principles",
            "api-design",
            "decisions",
            "catch-up",
            "pr-brief",
            "effect",
            "swarm",
            unknown,
        ] {
            let source = svg(id, 42);
            let pixels = rune::image::svg_rgba_cover(source.as_bytes(), 320).expect(id);
            let mut area = 0;
            for (i, pixel) in pixels.chunks_exact(4).enumerate() {
                if pixel[3] == 0 {
                    continue;
                }
                assert!(
                    (58..262).contains(&(i % 320)) && (58..262).contains(&(i / 320)),
                    "{id} at {}, {}",
                    i % 320,
                    i / 320
                );
                area += 1;
            }
            assert!(area > 2_500 && unique.insert(pixels), "{id}");
        }
    }
}
