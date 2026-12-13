//! A selectable native reader. Only the presentation strips Markdown syntax.
use crate::{
    lettering::{self, inter},
    library::{Book, Card, Shelf},
    ui,
};
use rune::{El, Family, Link, Span, TextStyle, col, el, row, text};
use std::{env, fs, path::Path};

pub fn load(card: &Card) -> Option<String> {
    if !card.has_invocation() {
        return (card.is_custom() && card.shelf() == Shelf::Skills).then(|| card.prompt.clone());
    }
    let slug = if card.is_custom() {
        card.slug.as_deref()?
    } else {
        &card.id
    };
    let home = env::var_os("HOME").filter(|s| !s.is_empty())?;
    installed(Path::new(&home), slug)
}

fn installed(home: &Path, slug: &str) -> Option<String> {
    if !Card::valid_slug(slug) {
        return None;
    }
    [".agents/skills", ".codex/skills"]
        .into_iter()
        .find_map(|root| {
            let path = home.join(root).join(slug).join("SKILL.md");
            if !path.is_file() {
                return None;
            }
            fs::read_to_string(path)
                .ok()
                .filter(|raw| !raw.trim().is_empty())
        })
}

const BODY: TextStyle = inter(18., 400.).lh(28.);
const CODE: TextStyle = TextStyle::new(14.5, 400.)
    .family(Family::SystemMono)
    .lh(22.);

pub fn view(raw: &str, width: f32, card: &Card) -> El {
    let source = raw.to_owned();
    let mut page = col()
        .key("full-skill-text")
        .w_full()
        .selection_group(true)
        .selection_copy(move |selection| {
            selection
                .texts()
                .iter()
                .all(|t| t.is_whole())
                .then(|| source.clone())
        });
    let mut previous = None;
    for block in reader_blocks(raw, &card.title, &card.id) {
        let gap = match (&previous, &block) {
            (None, _) => 0.,
            (Some(Block::Heading(..)), _) => 10.,
            (_, Block::Heading(..)) => 24.,
            (Some(Block::Item(..)), Block::Item(..)) => 11.,
            _ => 15.,
        };
        if gap > 0. {
            page = page.child(el().h(gap));
        }
        let node = match &block {
            Block::Heading(level, label) => {
                let (font, tint) = match level {
                    1 => (lettering::display(37.).tracking(-1.0).lh(44.), ui::ink()),
                    2 => (lettering::display(26.).tracking(-0.55).lh(33.), ui::ice()),
                    3 => (inter(20., 640.).lh(28.), ui::violet()),
                    _ => (inter(18., 640.).lh(27.), ui::ink()),
                };
                prose(label)
                    .font(font)
                    .color(tint)
                    .role("heading")
                    .level(*level)
                    .w_full()
            }
            Block::Paragraph(body) => prose(body).w_full(),
            Block::Item(indent, marker, body) => {
                let marker_width = if marker.chars().count() > 2 { 40. } else { 26. };
                row()
                    .w_full()
                    .child(el().w((*indent as f32 * 9.).min(width * 0.24)))
                    .child(
                        text(marker.to_string())
                            .font(inter(17., 600.).lh(27.))
                            .color(ui::ice())
                            .w(marker_width),
                    )
                    .child(
                        prose(body)
                            .grow(1.)
                            .shrink()
                            .copy_prefix(format!("{marker} ")),
                    )
            }
            Block::Quote(body) => row()
                .w_full()
                .radius(6.)
                .fill(ui::violet().alpha(0.065))
                .child(el().w(3.).fill(ui::violet()))
                .child(prose(body).color(ui::ink()).padding(14.).grow(1.).shrink()),
            Block::Code(language, literal) => {
                let mut panel = col()
                    .w_full()
                    .gap(8.)
                    .padding(15.)
                    .radius(9.)
                    .fill(ui::night())
                    .border(1., ui::line());
                if !language.is_empty() {
                    panel = panel.child(
                        ui::caption(language.to_uppercase(), ui::muted())
                            .w_full()
                            .wrap_anywhere(),
                    );
                }
                panel.child(
                    text(literal.clone())
                        .font(CODE)
                        .color(ui::ink())
                        .w_full()
                        .wrap_anywhere()
                        .selectable(true),
                )
            }
            Block::Table(rows) => table(rows, width),
            Block::Rule => ui::rule(),
        };
        page = page.child(node);
        previous = Some(block);
    }
    page
}

fn table(rows: &[Vec<&str>], width: f32) -> El {
    let mut grid = col()
        .w_full()
        .radius(8.)
        .border(1., ui::line())
        .fill(ui::night().alpha(0.45));
    let columns = rows.iter().map(Vec::len).max().unwrap();
    let stacked = width / (columns as f32) < 178. && rows.len() > 1;
    let header = |s: &str| prose(s).font(inter(15., 620.).lh(22.)).color(ui::ice());
    let value = |s: &str| prose(s).font(inter(16., 400.).lh(24.));
    for (i, cells) in rows.iter().enumerate().skip(usize::from(stacked)) {
        if i > usize::from(stacked) {
            grid = grid.child(ui::rule());
        }
        let mut band = col().w_full().padding(12.).gap(9.);
        if i % 2 == 0 {
            band = band.fill(ui::ice().alpha(if i == 0 { 0.09 } else { 0.035 }));
        }
        if stacked {
            for (j, cell) in cells.iter().enumerate() {
                let label = rows[0].get(j).copied().unwrap_or("");
                band = band.child(
                    row()
                        .w_full()
                        .gap(10.)
                        .child(header(label).w(width * 0.31))
                        .child(value(cell).grow(1.).shrink()),
                );
            }
        } else {
            let cell_width = (width - 28. - 16. * (columns - 1) as f32) / columns as f32;
            let mut line = row().w_full().gap(16.);
            for cell in cells {
                let node = if i == 0 { header(cell) } else { value(cell) };
                line = line.child(node.w(cell_width.max(1.)));
            }
            band = band.child(line);
        }
        grid = grid.child(band);
    }
    grid
}

#[derive(Debug, PartialEq)]
enum Block<'a> {
    Heading(u32, &'a str),
    Paragraph(String),
    Item(usize, &'a str, String),
    Quote(String),
    Code(&'a str, String),
    Table(Vec<Vec<&'a str>>),
    Rule,
}

fn reader_blocks<'a>(raw: &'a str, title: &'a str, id: &str) -> Vec<Block<'a>> {
    let mut content = blocks(raw, title);
    // The original Swarm byline stays in the source and clipboard, like frontmatter.
    if id == "swarm"
        && matches!(content.get(1), Some(Block::Paragraph(p))
            if p.starts_with("Adapted from [")
                && p.ends_with("](https://skills.kitlangton.com/?skill=swarm) for clients with different delegation tools."))
    {
        content.remove(1);
    }
    content
}

// Only hide a complete frontmatter header. An initial rule or an unfinished
// personal draft must not swallow the rest of the document.
fn body<'s, 'a>(lines: &'s [&'a str]) -> &'s [&'a str] {
    if lines.first() == Some(&"---")
        && let Some(end) = lines[1..]
            .iter()
            .position(|s| matches!(s.trim_end(), "---" | "..."))
        && let Some((key, _)) = lines[1..=end]
            .iter()
            .find(|s| !s.trim().is_empty() && !s.starts_with('#'))
            .and_then(|s| s.split_once(':'))
        && !key.is_empty()
        && key
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
    {
        &lines[end + 2..]
    } else {
        lines
    }
}

fn heading(line: &str) -> Option<(u32, &str)> {
    let label = line.trim_start_matches('#');
    let level = line.len() - label.len();
    if (1..=6).contains(&level) && label.starts_with(' ') {
        let title = label.trim();
        let trimmed = title.trim_end_matches('#');
        return Some((
            level as u32,
            if trimmed.ends_with(' ') {
                trimmed.trim_end()
            } else {
                title
            },
        ));
    }
    None
}

fn item(line: &str) -> Option<(&str, &str)> {
    let (marker, rest) = line.split_once(char::is_whitespace)?;
    let marker = match marker {
        "*" | "-" | "+" => "•",
        _ if marker.len() > 1
            && marker.ends_with(['.', ')'])
            && marker[..marker.len() - 1]
                .bytes()
                .all(|c| c.is_ascii_digit()) =>
        {
            marker
        }
        _ => return None,
    };
    Some((marker, rest.trim_start()))
}

fn cells(line: &str) -> Vec<&str> {
    let line = line.trim();
    let line = line.strip_prefix('|').unwrap_or(line);
    let line = line.strip_suffix('|').unwrap_or(line);
    let mut cells = Vec::new();
    let mut start = 0;
    let mut code = false;
    for (pos, c) in line.char_indices() {
        if c == '`' {
            code = !code;
        } else if c == '|' && !code && !line[..pos].ends_with('\\') {
            cells.push(line[start..pos].trim());
            start = pos + 1;
        }
    }
    cells.push(line[start..].trim());
    cells
}

fn is_table(line: &str, next: &str) -> bool {
    if !line.contains('|') || !next.contains('|') {
        return false;
    }
    let divider = cells(next);
    divider.len() == cells(line).len()
        && divider.iter().all(|s| {
            let dashes = s.trim_matches(':');
            !dashes.is_empty() && dashes.bytes().all(|b| b == b'-')
        })
}

fn blocks<'a>(raw: &'a str, title: &'a str) -> Vec<Block<'a>> {
    let source: Vec<_> = raw.trim_start_matches('\u{feff}').lines().collect();
    let lines = body(&source);
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let original = lines[i];
        let line = original.trim();
        i += 1;
        if line.is_empty() {
            continue;
        }
        if let Some((level, label)) = heading(line) {
            out.push(Block::Heading(level, label));
        } else if line.starts_with("```") || line.starts_with("~~~") {
            let first = line.as_bytes()[0];
            let count = line.bytes().take_while(|&b| b == first).count();
            let lang = line[count..].split_whitespace().next().unwrap_or("");
            let start = i;
            // A four-backtick Markdown example may contain literal three-backtick fences.
            while i < lines.len() {
                let close = lines[i].trim();
                if close.len() >= count && close.bytes().all(|b| b == first) {
                    break;
                }
                i += 1;
            }
            out.push(Block::Code(lang, lines[start..i].join("\n")));
            i += 1;
        } else if is_table(line, lines.get(i).copied().unwrap_or("")) {
            let mut rows = vec![cells(line)];
            i += 1;
            while i < lines.len() && lines[i].contains('|') {
                rows.push(cells(lines[i]));
                i += 1;
            }
            out.push(Block::Table(rows));
        } else if matches!(line, "---" | "***" | "___") {
            out.push(Block::Rule);
        } else if line.starts_with('>') {
            let start = i - 1;
            while i < lines.len() && lines[i].trim_start().starts_with('>') {
                i += 1;
            }
            out.push(Block::Quote(
                lines[start..i]
                    .iter()
                    .map(|s| s.trim_start()[1..].trim_start())
                    .collect::<Vec<_>>()
                    .join("\n"),
            ));
        } else if let Some((marker, text)) = item(line) {
            out.push(Block::Item(
                original.len() - original.trim_start().len(),
                marker,
                text.to_owned(),
            ));
        } else {
            let continued = i > 1 && !lines[i - 2].trim().is_empty();
            match out.last_mut() {
                Some(Block::Paragraph(p)) if continued => {
                    p.push('\n');
                    p.push_str(line);
                }
                Some(Block::Item(_, _, p))
                    if continued && original.starts_with(char::is_whitespace) =>
                {
                    p.push(' ');
                    p.push_str(line);
                }
                _ => out.push(Block::Paragraph(line.to_owned())),
            }
        }
    }
    if !matches!(out.first(), Some(Block::Heading(1, _))) {
        out.insert(0, Block::Heading(1, title));
    }
    out
}

// Track offsets in the rendered UTF-8 buffer. Nested spans inherit the
// surrounding emphasis, including inline code within a bold list lead-in.
#[derive(Default)]
struct Inline {
    plain: String,
    spans: Vec<Span>,
    links: Vec<Link>,
}

impl Inline {
    fn push(&mut self, literal: &str, style: &Span) {
        let start = self.plain.len();
        self.plain.push_str(literal);
        if !literal.is_empty() && style != &Span::default() {
            self.spans.push(Span {
                start: start as u32,
                end: self.plain.len() as u32,
                ..style.clone()
            });
        }
    }

    fn parse(&mut self, src: &str, style: Span, depth: u8) {
        if depth >= 6 {
            self.push(src, &style);
            return;
        }
        let mut pos = 0;
        let mut start = 0;
        while let Some(offset) = src[pos..].find(['`', '*', '_', '[', '\\']) {
            pos += offset;
            let rest = &src[pos..];
            let ch = rest.as_bytes()[0];
            let after = &rest[1..];
            if ch == b'\\' && after.starts_with(['*', '_', '[', ']', '`', '|', '\\']) {
                self.push(&src[start..pos], &style);
                pos += 2;
                start = pos - 1;
                continue;
            }
            if ch == b'['
                && let Some((label, tail)) = after.split_once("](")
                && !label.contains(['[', ']', '\n'])
                && let Some((dest, _)) = tail.split_once(')')
                && !dest.is_empty()
                && !dest.contains('\n')
            {
                self.push(&src[start..pos], &style);
                let left = self.plain.len();
                if dest.starts_with("https://") || dest.starts_with("http://") {
                    self.parse(
                        if label.is_empty() { dest } else { label },
                        style.clone().color(ui::ice()).underline(ui::ice()),
                        depth + 1,
                    );
                    self.links.push(
                        Link::new(left..self.plain.len(), dest)
                            .href(dest)
                            .help(dest),
                    );
                } else {
                    // Local references stay selectable and never launch arbitrary files.
                    self.push(label, &style.clone().color(ui::violet()));
                    if label != dest {
                        self.push(&format!(" ({dest})"), &style);
                    }
                }
                pos += label.len() + dest.len() + 4;
                start = pos;
                continue;
            }
            let n = match ch {
                b'`' => rest.bytes().take_while(|b| *b == ch).count(),
                b'*' | b'_' if ch != b'_' || !src[..pos].ends_with(char::is_alphanumeric) => {
                    rest.bytes().take_while(|b| *b == ch).take(3).count()
                }
                _ => {
                    pos += 1;
                    continue;
                }
            };
            let delim = &rest[..n];
            let tail = &rest[n..];
            let Some(end) = tail.find(delim) else {
                pos += n;
                continue;
            };
            let inner = &tail[..end];
            if inner.is_empty() || (ch != b'`' && inner.trim() != inner) {
                pos += n;
                continue;
            }
            self.push(&src[start..pos], &style);
            let mut nested = style.clone();
            if ch == b'`' {
                self.push(
                    inner,
                    &nested
                        .mono()
                        .size(15.)
                        .color(ui::violet())
                        .bg(ui::violet().alpha(0.09), 1.),
                );
            } else {
                if n >= 2 {
                    nested = nested.weight(660.).color(ui::ink());
                }
                if n != 2 {
                    nested = nested.italic();
                }
                self.parse(inner, nested, depth + 1);
            }
            pos += 2 * n + end;
            start = pos;
        }
        self.push(&src[start..], &style);
    }
}

fn prose(source: &str) -> El {
    let mut inline = Inline::default();
    inline.parse(source, Span::default(), 0);
    let mut node = text(inline.plain)
        .font(BODY)
        .color(ui::ink().alpha(0.92))
        .spans(inline.spans)
        .wrap_anywhere()
        .selectable(true);
    if !inline.links.is_empty() {
        for link in inline.links {
            node = node.link(link);
        }
        node = node.on_link(|s: &mut Book, target, tx| {
            if tx.open_url(target).is_err() {
                s.notice = "Couldn’t open the link";
            }
        });
    }
    node
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_builtin_swarm_byline_is_presentation_metadata() {
        let raw = "# Swarm\n\nAdapted from [Swarm](https://skills.kitlangton.com/?skill=swarm) for clients with different delegation tools.\n\n## Pick the tracks";
        assert_eq!(
            reader_blocks(raw, "Swarm", "swarm"),
            vec![
                Block::Heading(1, "Swarm"),
                Block::Heading(2, "Pick the tracks")
            ]
        );
        assert_eq!(
            reader_blocks(raw, "Swarm", "personal-123"),
            blocks(raw, "Swarm")
        );
    }

    #[test]
    fn installed_source_keeps_frontmatter_and_prefers_shared_skills() {
        let home = env::temp_dir().join(format!("spellbook-source-{}", std::process::id()));
        fs::create_dir(&home).unwrap();
        let raw = "---\r\nname: demo\r\n---\r\n# Café\r\n\r\n   Keep these spaces.  \r\n";
        for (base, contents) in [(".codex", "fallback"), (".agents", raw)] {
            let skill = home.join(base).join("skills/demo");
            fs::create_dir_all(&skill).unwrap();
            fs::write(skill.join("SKILL.md"), contents).unwrap();
            assert_eq!(installed(&home, "demo").as_deref(), Some(contents));
        }
        assert!(installed(&home, "../skills/demo").is_none());
        assert!(installed(&home, "unknown").is_none());
        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn unlinked_skill_uses_its_original_prompt() {
        let raw = "  Keep 🧙 intact.\n";
        let card = Card::personal_skill(None, "Mine", raw, "", "", "");
        assert_eq!(load(&card).as_deref(), Some(raw));
        assert!(load(&Card::personal(None, "Term", raw, "demo", "", "")).is_none());
    }

    #[test]
    fn headings_and_nested_fences_do_not_compete() {
        let raw = "---\r\nname: x\r\n---\r\n# Café\r\n````markdown\n```sh\n# comment\n```\n````\n## Voilà";
        assert_eq!(
            blocks(raw, "Fallback"),
            vec![
                Block::Heading(1, "Café"),
                Block::Code("markdown", "```sh\n# comment\n```".into()),
                Block::Heading(2, "Voilà"),
            ]
        );
        let draft = blocks("---\nname: unfinished\nKeep this", "My skill");
        assert_eq!(draft[0], Block::Heading(1, "My skill"));
        assert_eq!(
            draft[2],
            Block::Paragraph("name: unfinished\nKeep this".into())
        );
    }

    #[test]
    fn inline_offsets_follow_rendered_unicode_and_preserve_code() {
        let mut inline = Inline::default();
        inline.parse(
            "**Café `a_b`** *été* 💫 [docs](https://example.org) [A.md](A.md)",
            Span::default(),
            0,
        );
        assert_eq!(inline.plain, "Café a_b été 💫 docs A.md");
        let code = inline.spans.iter().find(|span| span.mono).unwrap();
        assert_eq!(&inline.plain[code.start as usize..code.end as usize], "a_b");
        assert!(code.weight.is_some());
        assert!(inline.spans.iter().any(|span| span.italic));
        assert_eq!(inline.links.len(), 1);
    }

    #[test]
    fn lists_quotes_and_tables_preserve_content() {
        let raw = "1. One\n   - Two\n     continued\n\n> Three\n> Four\n\n| A | B |\n| :--- | ---: |\n| `x | y` | Café |";
        assert_eq!(
            blocks(raw, "Study"),
            vec![
                Block::Heading(1, "Study"),
                Block::Item(0, "1.", "One".into()),
                Block::Item(3, "•", "Two continued".into()),
                Block::Quote("Three\nFour".into()),
                Block::Table(vec![vec!["A", "B"], vec!["`x | y`", "Café"]])
            ]
        );
    }
}
