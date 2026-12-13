//! Two stage backdrops. Render each once in points at 2x, under the live art.
use rune::Pixels;
use std::sync::LazyLock;

const WIDTH: usize = 730;
const HEIGHT: usize = 316;
const SCALE: usize = 2;
const CX: f32 = WIDTH as f32 * 0.78;
const CY: f32 = HEIGHT as f32 * 0.52;
type Ink = [f32; 3];

fn random(x: u32, y: u32) -> f32 {
    let mut n = x.wrapping_mul(0x68bc21eb) ^ y.wrapping_mul(0x02e5be93);
    n = (n ^ (n >> 16)).wrapping_mul(0x7feb352d);
    n = (n ^ (n >> 15)).wrapping_mul(0x846ca68b);
    (n ^ (n >> 16)) as f32 / u32::MAX as f32
}

fn mix(a: Ink, b: Ink, t: f32) -> Ink {
    let t = t.clamp(0., 1.);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

fn light(a: Ink, b: Ink, t: f32) -> Ink {
    std::array::from_fn(|i| a[i] + b[i] * t)
}

fn noise(x: f32, y: f32) -> f32 {
    let (i, j) = (x as u32, y as u32);
    let row = |k| random(i, k) * (1. - x.fract()) + random(i + 1, k) * x.fract();
    row(j) * (1. - y.fract()) + row(j + 1) * y.fract()
}

fn fade(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn render(base: Ink, paint: fn(f32, f32) -> Ink) -> Pixels {
    let (w, h) = (WIDTH * SCALE, HEIGHT * SCALE);
    let mut data = Vec::with_capacity(w * h * 4);
    for row in 0..h {
        let y = row as f32 / SCALE as f32;
        let top = fade((y - 21.) / 64.);
        for col in 0..w {
            let x = col as f32 / SCALE as f32;
            // Feather the art away from the toolbar and the title.
            let strength = top * fade((x - CX + 238.) / 132.);
            let haze = noise(x / 97., y / 51.) - 0.5;
            let mut ink = light(base, [9., 6., 13.], haze);
            if strength > 0. {
                ink = mix(ink, paint(x - CX, y), strength);
            }
            let grain = (random(col as u32, row as u32) - 0.5) * (5. + 7. * strength);
            data.extend(ink.map(|v| (v + grain) as u8));
            data.push(255);
        }
    }
    let pixels = Pixels::new();
    pixels.set(w as u32, h as u32, data);
    pixels
}

// A stepped main bolt and a finer splinter. Sample a jagged line at each height.
fn bolt(x: f32, y: f32, path: &[(f32, f32)]) -> f32 {
    for p in path.windows(2) {
        let [(x0, y0), (x1, y1)] = [p[0], p[1]];
        if y >= y0 && y < y1 {
            let slope = (x1 - x0) / (y1 - y0);
            let jitter = (noise(y / 3., 8.) - 0.5) * 5.;
            let d = (x - x0 - (y - y0) * slope - jitter).abs() / (1. + slope * slope).sqrt();
            return (0.9 - d).max(0.) + 0.44 / (1. + d * d * 0.14) + 0.15 / (1. + d * d * 0.008);
        }
    }
    0.
}

fn arcade(x: f32, y: f32) -> Ink {
    const HORIZON: f32 = 252.;
    const MOON: f32 = HEIGHT as f32 * 0.28;
    let u = x.abs();
    if y >= HORIZON {
        let z = y - HORIZON;
        let depth = z + 10.;
        let spacing = 1.3 * depth;
        let spoke = ((u + spacing * 0.5) % spacing - spacing * 0.5).abs();
        let row = (74. / depth - (74. / depth).round()).abs() * depth * depth / 74.;
        let d = spoke.min(row).min(z);
        let ink = mix([8., 9., 45.], [54., 30., 145.], (-z / 16.).exp());
        let grid = mix([56., 167., 255.], [154., 75., 255.], z / 60.);
        return light(
            ink,
            grid,
            (1. - d * 1.7).max(0.) * 0.78 + 0.24 / (1. + d * d),
        );
    }

    let distance = (x * x + (y - CY).powi(2)).sqrt();
    let mut ink = mix([7., 9., 40.], [43., 54., 172.], fade(y / 210.));
    ink = mix(ink, [102., 30., 184.], fade((y - 128.) / 127.));
    ink = light(
        ink,
        [17., 70., 136.],
        (-(distance - MOON).abs() / 27.).exp(),
    );
    if distance <= MOON {
        let stripe = (y - CY + 26.).max(0.);
        if stripe == 0. || stripe % 12. > stripe * 0.073 {
            ink = mix(
                [147., 237., 255.],
                [48., 150., 255.],
                (y - CY + MOON) / (MOON * 1.45),
            );
            ink = mix(ink, [192., 74., 255.], (y - CY) / MOON);
        }
    } else {
        let seed = random((x + 300.) as u32, y as u32);
        if seed > 0.993 {
            ink = light(ink, [221., 213., 255.], (seed - 0.993) * 130.);
        }
        if u > 90. {
            let v = if x < 0. { y } else { y - 19. };
            let spark = bolt(
                u,
                v,
                &[
                    (171., 1.),
                    (116., 100.),
                    (134., 106.),
                    (101., 147.),
                    (119., 151.),
                    (94., 198.),
                ],
            ) + 0.64
                * bolt(
                    u,
                    v,
                    &[(116., 100.), (145., 134.), (141., 145.), (168., 173.)],
                );
            ink = light(ink, [141., 191., 255.], spark);
        }
    }
    // Two banks of high-rises, each with a handful of lit windows.
    for (pitch, bottom, height, tint) in [
        (9., 243., 38., [34., 21., 96.]),
        (14., 251., 32., [11., 9., 49.]),
    ] {
        let k = ((x + 298.) / pitch).floor() as u32;
        let roof = bottom - random(k, pitch as u32).powi(2) * height - fade((u - 77.) / 65.) * 23.;
        if y >= roof {
            ink = tint;
            if (x + 298.) % pitch < pitch - 2.
                && x.rem_euclid(3.) < 1.
                && y % 4. < 1.
                && random(((x + 300.) / 3.) as u32, (y / 4.) as u32) > 0.78
            {
                ink = [137., 142., 255.];
            }
        }
    }
    ink
}

// Two meeting arcs rise from vertical jambs. Nested ribs frame the rose window.
fn arch(x: f32, y: f32, half: f32) -> f32 {
    ((x.abs() + half * 0.5).powi(2) + (197. - y).max(0.).powi(2)).sqrt() - half * 1.5
}

fn throne(x: f32, y: f32) -> Ink {
    let u = x.abs();
    let haze = noise((x + 300.) / 63., y / 31.) * 0.62
        + noise((x + 300.) / 19., y / 13.) * 0.26
        + noise((x + 300.) / 5., y / 5.) * 0.12;
    let rib = arch(u, y, 105.);
    let mut ink = mix([6., 10., 29.], [48., 84., 180.], haze * 0.68);
    if rib < 0. {
        let dy = y - 125.;
        let r = (x * x + dy * dy).sqrt();
        let pane = arch(u - 51., y, 49.).abs();
        let tracery = if r < 57. {
            let angle = dy.atan2(x);
            let spokes = (angle * 6.).sin().abs() * r / 6.;
            let petals = (r - 44. - 8. * (angle * 12.).cos()).abs();
            spokes.min(petals).min(57. - r)
        } else {
            pane.min((u - 51.).abs()).min(u)
        };
        let glass = mix([24., 46., 131.], [122., 167., 249.], haze);
        ink = mix([24., 10., 68.], glass, fade((tracery - 0.7) / 2.5) * 0.75);
    }
    for offset in [0., 9., 24., 34.] {
        let d = rib - offset;
        ink = mix(ink, [7., 7., 31.], fade((6. - d.abs()) / 3.));
        ink = light(ink, [147., 114., 253.], 0.94 / (1. + (d + 2.).powi(2)));
    }
    ink = mix(ink, [5., 9., 24.], fade((y - 195.) / 102.));
    for (cx, cy) in [(100., 241.), (117., 213.), (132., 232.), (148., 191.)] {
        let dx = u - cx;
        let dy = y - cy;
        let glow = 1. / (1. + (dx * dx + dy * dy) / 132.);
        ink = light(ink, [222., 157., 49.], glow * (0.59 + haze));
        if dy > 5. && dx.abs() < 3.6 {
            ink = mix(
                [39., 34., 53.],
                [248., 182., 74.],
                (-dy / 29.).exp() * (1. - dx / 7.),
            );
        }
        let flame = 1. - ((dx + dy * 0.12) / 2.6).powi(2) - (dy / 6.5).powi(2);
        ink = mix(ink, [255., 241., 166.], fade(flame * 2.));
    }
    ink
}

pub static ARCADE: LazyLock<Pixels> = LazyLock::new(|| render([12., 9., 39.], arcade));
pub static THRONE: LazyLock<Pixels> = LazyLock::new(|| render([8., 13., 31.], throne));
