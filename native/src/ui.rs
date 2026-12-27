use crate::library::{Book, Client, Mode, Shelf};
use crate::{
    about, announce, audio::Cue, bookmark, editor, lettering::inter, new_skill, new_term,
    show_shelf, step, toggle_music, toggle_sound,
};
use crate::{accept, close_picker, copy, draw, open_picker, reveal, seal, set_mode};
use crate::{
    icons::icon,
    lettering,
    sky::{ARCADE, THRONE},
};
use rune::{
    Color, Cursor, Cx, El, Family, ScrollSpec, TextStyle, Transition, Tx, col, el, hex, row,
    spacer, text, text_input,
};

pub const TITLEBAR: f32 = 48.;
pub(crate) const BODY: TextStyle = inter(15., 430.).lh(22.0);
pub(crate) const LABEL: TextStyle = inter(13., 510.);
const MICRO: TextStyle = TextStyle::new(12.0, 550.0)
    .family(Family::SystemMono)
    .tracking(0.9);

pub(crate) fn ink() -> Color {
    hex("#eef4fc").unwrap()
}
pub(crate) fn muted() -> Color {
    hex("#b2c2d9").unwrap()
}
pub(crate) fn ice() -> Color {
    hex("#7eecff").unwrap()
}
pub(crate) fn violet() -> Color {
    hex("#c4b9ff").unwrap()
}
pub(crate) fn night() -> Color {
    hex("#060a12").unwrap()
}
pub(crate) fn panel() -> Color {
    hex("#0f1828").unwrap()
}
pub(crate) fn line() -> Color {
    hex("#2a3b59").unwrap()
}

fn gold() -> Color {
    hex("#ffdb8b").unwrap()
}

pub(crate) fn caption(label: impl Into<String>, color: Color) -> El {
    text(label.into()).font(MICRO).color(color)
}

pub(crate) fn rule() -> El {
    el().w_full().h(1.0).fill(line())
}

pub(crate) fn clickable(key: impl Into<String>, label: impl Into<String>) -> El {
    row()
        .key(key.into())
        .role("button")
        .label(label.into())
        .focusable(true)
        .focus_on_press()
        .press_on_return()
        .cursor(Cursor::Pointer)
        .radius(7.0)
        .focus_border(ice())
        .hover_fill(ice().alpha(0.1))
        .press_fill(ice().alpha(0.18))
        .press_scale(0.975)
}

pub(crate) fn button(key: &str, label: &str) -> El {
    clickable(key, label)
        .h(34.0)
        .px(11.0)
        .center()
        .border(1.0, line())
        .child(text(label.to_owned()).color(ink()).font(LABEL))
}

pub(crate) fn tab(key: &str, label: &str, active: bool) -> El {
    clickable(key, label)
        .h(32.0)
        .px(10.0)
        .center()
        .fill(if active {
            ice().alpha(0.13)
        } else {
            Color::TRANSPARENT
        })
        .child(
            text(label.to_owned())
                .font(LABEL)
                .color(if active { ice() } else { muted() }),
        )
}

pub(crate) fn scroll(key: &str) -> El {
    col()
        .key(key.to_owned())
        .grow(1.0)
        .min_h(0.0)
        .w_full()
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
}

fn sidebar(s: &Book, width: f32) -> El {
    let mut filter = row()
        .w_full()
        .center_y()
        .gap(8.0)
        .px(12.)
        .h(40.)
        .fill(panel())
        .border(1., line())
        .radius(9.)
        .child(icon("search", 16., muted()))
        .child(
            text_input(&s.search, BODY)
                .key("filter")
                .label("Find a term or skill")
                .single_line()
                .placeholder("Find a task or card", muted())
                .color(ink())
                .grow(1.0)
                .shrink()
                .h(30.)
                .py(5.)
                .focus_border(ice())
                .radius(5.)
                .on_edit(|s: &mut Book| &mut s.search)
                .on_input_change(|s: &mut Book, tx| {
                    s.audio.announce(None);
                    s.filter();
                    reveal(s, tx);
                })
                .on_submit(|s: &mut Book, tx: &mut Tx| {
                    if !s.results(s.shelf).is_empty() {
                        announce(s);
                        tx.focus("copy", true);
                        reveal(s, tx);
                    }
                }),
        );
    if s.search.text.is_empty() {
        filter = filter.child(caption("⌘F", muted()));
    } else {
        filter = filter.child(button("clear", "×").label("Clear search").on_press(
            |s: &mut Book, tx: &mut Tx| {
                s.search.replace_text("");
                s.refresh();
                tx.focus("filter", true);
                reveal(s, tx)
            },
        ));
    }

    let mut collections = row().w_full().gap(8.);
    for (shelf, key, name, glyph, tint, help) in [
        (
            Shelf::Saved,
            "Saved",
            "Everyday",
            "favourited",
            gold(),
            "Favourite cards  ⌘3",
        ),
        (
            Shelf::Recent,
            "Recent",
            "Recent",
            "recent",
            violet(),
            "Recently copied  ⌘5",
        ),
    ] {
        let active = s.shelf == shelf;
        let count = s.results(shelf).len();
        collections = collections.child(
            clickable(key, format!("{name}, {count} cards"))
                .help(help)
                .grow(1.)
                .h(38.)
                .center()
                .gap(7.)
                .border(1., if active { tint.alpha(0.56) } else { line() })
                .fill(if active { tint.alpha(0.13) } else { panel() })
                .child(icon(glyph, 16., tint))
                .child(
                    text(name)
                        .font(inter(14., 600.))
                        .color(if active { tint } else { ink() }),
                )
                .child(text(count.to_string()).font(LABEL).color(if active {
                    tint
                } else {
                    muted()
                }))
                .on_press(move |s: &mut Book, tx: &mut Tx| show_shelf(s, shelf, tx)),
        );
    }
    let mut shelves = row().w_full().justify_between().gap(2.);
    for (shelf, name, shortcut) in [
        (Shelf::Tasks, "By task", "Personal workflows by task  ⌘4"),
        (Shelf::Skills, "Skills", "All skills  ⌘1"),
        (Shelf::Terms, "Terms", "Forbidden terms  ⌘2"),
    ] {
        let label = format!("{}  {}", name, s.results(shelf).len());
        shelves = shelves.child(
            tab(name, &label, s.shelf == shelf)
                .px(7.)
                .help(shortcut)
                .on_press(move |s: &mut Book, tx: &mut Tx| show_shelf(s, shelf, tx)),
        );
    }
    let mut list = col()
        .key("cards")
        .role("listbox")
        .label("Cards")
        .focus_group()
        .w_full()
        .gap(3.0);
    let visible = s.results(s.shelf);
    if visible.is_empty() {
        let msg = match s.shelf {
            Shelf::Saved if s.search.text.is_empty() => "Star a card to keep it here.",
            Shelf::Recent if s.search.text.is_empty() => "Your last 12 copies appear here.",
            Shelf::Tasks if s.search.text.is_empty() => "Add a personal skill to get started.",
            _ => "No matches. Try another search.",
        };
        list = list.child(
            text(msg)
                .font(BODY)
                .color(muted())
                .wrap()
                .w_full()
                .padding(12.0),
        );
    }
    let mut last_group = None;
    for i in visible {
        let c = &s.cards[i];
        let selected = i == s.selection;
        let marked = s.saved.contains(&c.id);
        if s.shelf == Shelf::Tasks && last_group != Some(c.category()) {
            last_group = Some(c.category());
            list = list.child(
                row()
                    .center_y()
                    .gap(9.)
                    .w_full()
                    .px(6.)
                    .py(8.)
                    .child(
                        caption(c.category().to_uppercase(), violet())
                            .truncate()
                            .shrink(),
                    )
                    .child(el().grow(1.).h(1.).fill(line())),
            );
        }
        let mut name = col().grow(1.).shrink().gap(2.).child(
            text(c.title.clone())
                .font(inter(14., if selected { 620. } else { 500. }))
                .color(if selected {
                    ink()
                } else {
                    hex("#d4e2f6").unwrap()
                })
                .w_full()
                .wrap(),
        );
        let subtitle = if !c.action.is_empty() {
            Some(c.action.as_str())
        } else if matches!(s.shelf, Shelf::Saved | Shelf::Recent) {
            Some(c.category())
        } else {
            None
        };
        if let Some(label) = subtitle {
            name = name.child(
                text(label.to_owned())
                    .font(inter(12., 460.))
                    .color(if selected { ice() } else { muted() })
                    .truncate()
                    .w_full(),
            );
        }
        let item = clickable(format!("card-{i}"), c.title.clone())
            .role("option")
            .focus_selected(selected)
            .grow(1.)
            .shrink()
            .center_y()
            .gap(9.)
            .px(7.)
            .py(8.)
            .child(crate::sigils::badge(c, selected))
            .child(name)
            .on_press(move |s: &mut Book, tx: &mut Tx| {
                if i != s.selection {
                    s.audio.cue(Cue::Page);
                }
                s.choose(i);
                announce(s);
                reveal(s, tx);
            });
        let action = if marked {
            "Remove from Everyday"
        } else {
            "Add to Everyday"
        };
        let star = clickable(format!("star-{i}"), format!("{action} · {}", c.title))
            .help(action)
            .size(30., 32.)
            .center()
            .child(icon(
                if marked { "favourited" } else { "favourite" },
                16.,
                if marked { gold() } else { muted().alpha(0.72) },
            ))
            .on_press(move |s: &mut Book, tx: &mut Tx| {
                let current = s.selection;
                s.toggle_favourite(i);
                s.audio.cue(Cue::Bookmark);
                if s.selection != current {
                    reveal(s, tx);
                }
            });
        list = list.child(
            row()
                .w_full()
                .radius(9.)
                .center_y()
                .px(2.)
                .fill(if selected {
                    hex("#1b3055").unwrap()
                } else {
                    Color::TRANSPARENT
                })
                .border(
                    1.,
                    if selected {
                        hex("#4675b5").unwrap()
                    } else {
                        Color::TRANSPARENT
                    },
                )
                .child(item)
                .child(star),
        );
    }

    let mut rail = col()
        .key("sidebar")
        .w(width)
        .h_full()
        .min_h(0.0)
        .gap(10.)
        .child(filter)
        .child(collections)
        .child(shelves)
        .child(rule())
        .child(scroll("library").scroll_edge_fade(10.).child(list));
    if s.audio.music_failed {
        rail = rail.child(
            text("Music couldn’t start. Toggle Music to retry.")
                .key("music-warning")
                .role("alert")
                .font(LABEL)
                .color(violet())
                .w_full()
                .wrap(),
        );
    }
    if s.audio.save_failed {
        rail = rail.child(
            text("Audio changes only last until you quit.")
                .key("audio-warning")
                .role("alert")
                .font(LABEL)
                .color(violet())
                .w_full()
                .wrap(),
        );
    }
    rail
}

fn reading_tabs(s: &Book) -> El {
    let card = &s.cards[s.selection];
    let practice = s.mode != Mode::Prompt;
    let full = s.full_skill.is_some();
    let mut modes = row().gap(5.0).w_full().center_y().child(
        tab("prompt", "Prompt", !practice && !full)
            .on_press(|s: &mut Book, tx: &mut Tx| set_mode(s, Mode::Prompt, tx)),
    );
    if card.shelf() == Shelf::Skills {
        modes = modes.child(
            tab("full-skill", "Full skill", full)
                .help("Read and copy all instructions")
                .on_press(crate::read_skill),
        );
    }
    modes = modes
        .child(
            tab("practice", "Practice", practice)
                .help("Toggle practice  ⌘P")
                .on_press(|s: &mut Book, tx: &mut Tx| set_mode(s, Mode::Practice, tx)),
        )
        .child(el().grow(1.).h(1.).fill(violet().alpha(0.21)))
        .child(icon("star", 12., violet()));
    if full {
        return modes.child(instrument(s, 46.)).child(actions(s, true));
    }
    if practice {
        modes = modes.child(
            button(
                "check",
                if s.mode == Mode::Answer {
                    "Hide check"
                } else {
                    "Check your answer"
                },
            )
            .on_press(|s: &mut Book, tx: &mut Tx| {
                set_mode(
                    s,
                    if s.mode == Mode::Answer {
                        Mode::Practice
                    } else {
                        Mode::Answer
                    },
                    tx,
                )
            }),
        );
    } else if card.has_invocation() && !full {
        for (client, name) in [
            (Client::Codex, "Codex"),
            (Client::Pi, "Pi"),
            (Client::OpenCode, "OpenCode"),
        ] {
            modes = modes.child(tab(name, name, s.client == client).on_press(
                move |s: &mut Book| {
                    if s.client != client {
                        s.audio.cue(Cue::Page);
                    }
                    s.client = client;
                    s.notice = "";
                },
            ));
        }
    }
    modes
}

fn prompt_fields(s: &Book) -> El {
    let mut fields = row().key("context").w_full().center_y().gap(8.);
    for (key, name, field, width) in [
        ("project", "Project", &s.context.project, 2.),
        ("task", "Task", &s.context.task, 3.),
    ] {
        let project = key == "project";
        let placeholder = if project {
            "Project or site"
        } else {
            "Task, ticket or request"
        };
        let input = text_input(field, BODY)
            .key(key)
            .label(format!("{name} for this copy"))
            .single_line()
            .placeholder(placeholder, muted())
            .help("Optional · used for this card only")
            .w(0.)
            .grow(width)
            .shrink()
            .h(37.)
            .py(8.)
            .px(11.)
            .radius(8.)
            .fill(night())
            .border(1., line())
            .focus_border(ice())
            .color(ink())
            .on_edit(move |s: &mut Book| {
                if project {
                    &mut s.context.project
                } else {
                    &mut s.context.task
                }
            })
            .on_input_change(|s: &mut Book, _| s.notice = "")
            .on_submit(move |_: &mut Book, tx: &mut Tx| {
                tx.focus(if project { "task" } else { "copy" }, true)
            });
        fields = fields.child(input);
    }
    if !s.context.project.text.is_empty() || !s.context.task.text.is_empty() {
        fields = fields.child(
            button("reset-fields", "Clear")
                .label("Clear prompt fields")
                .on_press(|s: &mut Book, tx: &mut Tx| {
                    s.context.project = Default::default();
                    s.context.task = Default::default();
                    s.notice = "";
                    tx.focus("project", true);
                }),
        );
    }
    fields
}

fn reading(s: &Book, layout: &Layout) -> El {
    let short = layout.short;
    if let Some(raw) = &s.full_skill {
        let width = layout.stage_width - 2. * layout.pad() - 14.;
        return col()
            .key("reading")
            .w_full()
            .py(10.)
            .child(crate::full_skill::view(raw, width, &s.cards[s.selection]).w(width));
    }
    let card = &s.cards[s.selection];
    let practice = s.mode != Mode::Prompt;
    let mut content = col().key("reading").gap(10.).w_full();
    if !practice && (card.is_custom() || s.context.expanded) {
        content = content.child(prompt_fields(s));
    }
    if !short || s.mode != Mode::Answer {
        content = content.child(
            text(if practice {
                card.display_prompt(s.mode, s.client)
            } else {
                s.context.preview(card, s.client)
            })
            .color(ink())
            .key(format!("quote-{}", s.selection))
            .transition(arrival())
            .font(if practice || short || card.prompt.len() > 400 {
                lettering::body(17., 25.)
            } else {
                lettering::body(19., 29.)
            })
            .w_full()
            .wrap()
            .selectable(true),
        );
    }
    if practice {
        let mut exercise = col()
            .key("exercise")
            .border(1., line())
            .w_full()
            .gap(9.)
            .padding(if short { 10. } else { 14. })
            .radius(9.)
            .fill(night());
        if !short {
            exercise = exercise.child(caption("TRY THIS IN CHAT", violet()));
        }
        exercise = exercise.child(
            text(card.example.clone())
                .color(ink())
                .font(
                    if card.example.contains("function ") && card.example.contains('\n') {
                        TextStyle::new(14., 400.).family(Family::SystemMono).lh(19.)
                    } else {
                        BODY
                    },
                )
                .w_full()
                .wrap()
                .selectable(true),
        );
        if s.mode == Mode::Answer {
            exercise = exercise.child(
                text(card.check.clone())
                    .key("answer")
                    .w_full()
                    .font(BODY)
                    .color(ice())
                    .wrap()
                    .selectable(true),
            );
        }
        content = content.child(exercise);
    }
    content
}

fn arrival() -> Transition {
    Transition::asymmetric(
        Transition::offset(0., 9.).combined(Transition::opacity()),
        Transition::none(),
    )
}

struct Layout {
    stage_width: f32,
    compact: bool,
    short: bool,
}
impl Layout {
    fn pad(&self) -> f32 {
        if self.compact { 18. } else { 28. }
    }
    fn gap(&self) -> f32 {
        if self.short { 9. } else { 16. }
    }
}

fn instrument(s: &Book, side: f32) -> El {
    seal::portrait(&s.cards[s.selection], s.entrance, side)
        .role("button")
        .label("Draw another card")
        .help("Draw a card  ⌘D")
        .focusable(true)
        .press_on_return()
        .cursor(Cursor::Pointer)
        .radius(side / 2.)
        .focus_border(ice())
        .hover_scale(1.035)
        .press_scale(0.94)
        .on_press(draw)
}

fn actions(s: &Book, small: bool) -> El {
    let marked = s.saved.contains(&s.cards[s.selection].id);
    let bar = row().center_y().gap(9.).child(
        clickable(
            "save",
            if marked {
                "Remove from Everyday"
            } else {
                "Add to Everyday"
            },
        )
        .help("Toggle Everyday favourite  ⌘B")
        .size(34., 34.)
        .center()
        .fill(night().alpha(0.74))
        .border(1., violet().alpha(0.33))
        .child(icon(
            if marked { "favourited" } else { "favourite" },
            18.,
            if marked { gold() } else { muted() },
        ))
        .on_press(bookmark),
    );
    let draw_button = clickable("draw", "Draw a card")
        .h(34.)
        .px(12.)
        .center()
        .gap(7.)
        .fill(night().alpha(0.78))
        .border(1., violet().alpha(0.49))
        .child(icon("draw", 17., violet()));
    if small {
        return bar.child(draw_button.help("Draw a card  ⌘D").on_press(draw));
    }
    bar.child(
        draw_button
            .child(text("Draw a card").color(ink()).font(LABEL))
            .child(text("⌘D").color(violet()).font(LABEL))
            .on_press(draw),
    )
}

fn panorama(s: &Book, layout: &Layout) -> El {
    let card = &s.cards[s.selection];
    let kind = if card.pair.is_some() {
        "FORBIDDEN TERM"
    } else if card.is_custom() {
        "WORKFLOW"
    } else {
        "AGENT SKILL"
    };
    let practice = s.mode != Mode::Prompt;
    let condensed = layout.short || practice;
    let actions = actions(s, layout.compact);
    if layout.short && practice {
        // A single-row banner leaves room for multiline code and its answer.
        let width = layout.stage_width * 0.43;
        return row()
            .key("panorama")
            .h(78.)
            .w_full()
            .center_y()
            .px(layout.pad())
            .radius(12.)
            .linear_gradient(
                1.57,
                [(0., hex("#14153a").unwrap()), (1., hex("#21265c").unwrap())],
            )
            .child(
                col()
                    .key("heading")
                    .w(width)
                    .child(lettering::masthead(card, width - 4., 58.)),
            )
            .child(spacer())
            .child(instrument(s, 64.))
            .child(spacer())
            .child(actions);
    }
    let toolbar = row()
        .w_full()
        .paint_order(1)
        .center_y()
        .gap(9.)
        .child(icon(&card.topic, 16., violet()))
        .child(
            caption(
                format!("{}  /  {}", kind, card.category().to_uppercase()),
                violet(),
            )
            .shrink()
            .truncate(),
        )
        .child(spacer())
        .child(actions);
    let term = card.shelf() == Shelf::Terms;
    let height = if practice {
        133.
    } else if card.is_custom() && layout.short {
        157.
    } else if card.is_custom() {
        252.
    } else if layout.short {
        184.
    } else {
        308.
    };
    let side = if practice {
        80.
    } else if card.is_custom() && layout.short {
        100.
    } else if card.is_custom() {
        174.
    } else if layout.short {
        126.
    } else if layout.compact {
        176.
    } else {
        211.
    };
    let gutter = layout.pad();
    let width = layout.stage_width * 0.56 - gutter;
    let mut title = col()
        .key(format!("title-{}", s.selection))
        .transition(arrival())
        .w(width)
        .gap(15.)
        .child(lettering::masthead(
            card,
            width - 5.,
            if practice {
                64.
            } else if card.is_custom() && layout.short {
                88.
            } else if card.is_custom() {
                102.
            } else if layout.short {
                106.
            } else {
                139.
            },
        ));
    if !condensed {
        title = title.child(
            text(card.blurb.clone())
                .key("description")
                .max_lines(3)
                .font(lettering::body(16., 21.))
                .color(ink())
                .text_shadow(0., 1., 3., night())
                .w_full()
                .wrap(),
        );
    }
    let hero = row()
        .key("heading")
        .w_full()
        .center_y()
        .child(title)
        .child(spacer())
        .child(instrument(s, side))
        .child(el().w((layout.stage_width * 0.22 - side / 2. - gutter).max(0.)));
    col()
        .key("panorama")
        .w_full()
        .h(height)
        .px(gutter)
        .py(if layout.short || practice { 8. } else { 15. })
        .radius(12.)
        .clip_rounded(12.)
        .pixels(if term { &ARCADE } else { &THRONE })
        .child(toolbar)
        .child(spacer())
        .child(hero)
        .child(spacer())
        .child(el().h(if condensed { 0. } else { 12. }))
}

fn controls(s: &Book, layout: &Layout) -> El {
    let label = if s.full_skill.is_some() {
        "Copy full skill"
    } else if s.mode == Mode::Prompt {
        "Copy prompt"
    } else {
        "Copy exercise"
    };
    let copied = s.notice == "Copied to clipboard";
    let results = s.results(s.shelf);
    let mut bar = row().w_full().center_y().gap(10.).child(
        clickable("copy", label)
            .center()
            .gap(10.)
            .h(43.)
            .px(16.)
            .linear_gradient(
                1.57,
                [(0., hex("#82dbff").unwrap()), (1., hex("#adafff").unwrap())],
            )
            .hover_fill(ice().brightness(1.10))
            .press_fill(ice().brightness(0.86))
            .shadow(3., 13., ice().alpha(0.09))
            .child(icon(if copied { "check" } else { "copy" }, 17., night()))
            .child(
                text(if copied { "Copied" } else { label })
                    .font(inter(14., 600.))
                    .color(night()),
            )
            .child(text("⇧⌘C").font(LABEL).color(night().alpha(0.67)))
            .on_press(copy),
    );
    if s.mode == Mode::Prompt && s.full_skill.is_none() && !s.cards[s.selection].is_custom() {
        bar = bar.child(
            tab(
                "fill",
                if s.context.expanded {
                    "Clear fields"
                } else {
                    "Add fields"
                },
                s.context.expanded,
            )
            .help("Add a project and task to the prompt")
            .on_press(|s: &mut Book, tx: &mut Tx| {
                if s.context.expanded {
                    s.context = Default::default();
                } else {
                    s.context.expanded = true;
                    tx.focus("project", true);
                }
                s.notice = "";
                tx.scroll_to_instant("page", 0., 0.);
            }),
        );
    }
    bar = bar.child(spacer());
    if let Some(pos) = results.iter().position(|&i| i == s.selection) {
        bar = bar.child(caption(
            format!("{:02}  /  {:02}", pos + 1, results.len()),
            muted(),
        ));
    }
    for (key, direction, name, help) in [
        ("previous", -1, "left", "Previous card  ↑"),
        ("next", 1, "right", "Next card  ↓"),
    ] {
        bar = bar.child(
            clickable(key, help)
                .help(help)
                .size(36., 36.)
                .center()
                .border(1., line())
                .child(icon(name, 18., ink()))
                .on_press(move |s: &mut Book, tx: &mut Tx| {
                    step(s, direction, tx);
                }),
        );
    }
    let card = &s.cards[s.selection];
    if s.full_skill.is_some() && !card.is_custom() && (s.notice.is_empty() || copied) {
        return col().w_full().gap(layout.gap()).child(rule()).child(bar);
    }
    let mut links = row().center_y().gap(7.).w_full();
    if !s.notice.is_empty() && !copied {
        links = links.child(
            text(s.notice)
                .role("status")
                .font(LABEL)
                .color(violet())
                .shrink()
                .wrap(),
        );
    } else if let Some(index) = card
        .pair
        .as_ref()
        .and_then(|id| s.cards.iter().position(|c| c.id == *id))
    {
        links = links
            .child(text("Pairs with").font(LABEL).color(muted()))
            .child(
                clickable("pair", s.cards[index].title.clone())
                    .h(26.)
                    .px(4.)
                    .center_y()
                    .gap(6.)
                    .child(text(s.cards[index].title.clone()).font(LABEL).color(ice()))
                    .child(icon("right", 15., ice()))
                    .on_press(move |s: &mut Book, tx: &mut Tx| {
                        s.audio.cue(Cue::Shelf);
                        s.jump(index);
                        announce(s);
                        reveal(s, tx);
                    }),
            );
    } else if card.has_invocation() {
        links = links.child(caption(card.invocation(s.client), ice()));
    } else {
        links = links.child(caption("PERSONAL SKILL", ice()));
    }
    if card.is_custom() {
        let (key, label) = if card.shelf() == Shelf::Skills {
            ("edit-skill", "Edit skill")
        } else {
            ("edit-term", "Edit term")
        };
        links = links.child(spacer()).child(
            clickable(key, label)
                .help("Edit this card  ⌘E")
                .h(26.)
                .px(5.)
                .center_y()
                .gap(7.)
                .child(icon("edit", 15., violet()))
                .child(text(label).font(LABEL).color(violet()))
                .on_press(editor::edit),
        );
    }
    col()
        .w_full()
        .gap(layout.gap())
        .child(bar)
        .child(rule())
        .child(links)
}

fn detail(s: &Book, layout: &Layout) -> El {
    if s.results(s.shelf).is_empty() {
        let (glyph, heading, message) = match s.shelf {
            Shelf::Saved if s.search.text.is_empty() => (
                "favourite",
                "Your everyday favourites",
                "Press ⌘B on a card to add it here.",
            ),
            Shelf::Recent if s.search.text.is_empty() => (
                "recent",
                "No recent cards yet",
                "Copy a prompt to start your history.",
            ),
            Shelf::Tasks if s.search.text.is_empty() => (
                "brand",
                "Your personal workflows",
                "Create a skill with ⇧⌘N to start a collection.",
            ),
            _ => (
                "search",
                "No matching cards",
                "Try a shorter phrase or search all cards with ⌘K.",
            ),
        };
        return col()
            .grow(1.)
            .shrink()
            .h_full()
            .radius(16.)
            .fill(panel())
            .border(1., line())
            .center()
            .gap(18.)
            .child(icon(glyph, 32., violet()))
            .child(text(heading).font(lettering::display(30.)).color(ink()))
            .child(
                text(if !s.notice.is_empty() {
                    s.notice
                } else {
                    message
                })
                .key("empty-message")
                .role("status")
                .font(BODY)
                .color(muted()),
            )
            .child(
                button("browse", "Browse skills").on_press(|s: &mut Book, tx: &mut Tx| {
                    s.search.replace_text("");
                    show_shelf(s, Shelf::Skills, tx);
                }),
            );
    }
    let full = s.full_skill.is_some();
    let page = scroll("page").scroll_edge_fade(16.);
    let content = col()
        .w_full()
        .grow(1.)
        .min_h(0.)
        .px(layout.pad())
        .py(layout.gap())
        .gap(layout.gap())
        .child(reading_tabs(s))
        .child(page.child(reading(s, layout)))
        .child(controls(s, layout));
    let detail = col()
        .key("detail")
        .grow(1.)
        .shrink()
        .h_full()
        .min_h(0.)
        .radius(16.)
        .linear_gradient(
            1.56,
            [(0., hex("#111b31").unwrap()), (1., hex("#0c1122").unwrap())],
        )
        .border(1., hex("#334064").unwrap())
        .padding(5.);
    let detail = if full {
        detail
    } else {
        detail.child(panorama(s, layout))
    };
    detail.child(content)
}

fn audio_switch(
    key: &str,
    glyph: &str,
    label: &str,
    help: &str,
    active: bool,
    action: fn(&mut Book),
) -> El {
    let tint = if active { ice() } else { muted() };
    clickable(key, label)
        .help(help)
        .h(32.)
        .px(9.)
        .center_y()
        .gap(7.)
        .fill(if active {
            ice().alpha(0.09)
        } else {
            Color::TRANSPARENT
        })
        .child(icon(glyph, 17., tint))
        .child(text(label.to_owned()).font(LABEL).color(tint))
        .on_press(action)
}

fn titlebar(s: &Book, insets: rune::ChromeInsets) -> El {
    // Reserve the native window controls and balance the two wings around the wordmark.
    let offset = insets.leading.max(110.);
    let side = offset + 205.;
    let sound = s.audio.sound_on();
    let music = s.audio.music_on();
    let audio = row()
        .w(side)
        .center_y()
        .gap(4.)
        .child(el().w(offset))
        .child(audio_switch(
            "sound",
            if sound { "loud" } else { "mute" },
            if sound { "Sound on" } else { "Muted" },
            if sound {
                "Mute all audio  ⇧⌘M"
            } else {
                "Unmute Spellbook  ⇧⌘M"
            },
            sound,
            toggle_sound,
        ))
        .child(audio_switch(
            "music",
            "music",
            match (sound, music) {
                (_, false) => "Music off",
                (true, true) => "Music on",
                _ => "Paused",
            },
            "Toggle background music  ⇧⌘B",
            sound && music,
            toggle_music,
        ));
    let brand = clickable("about", "About Spellbook")
        .help("About Spellbook")
        .center_y()
        .h(38.)
        .px(9.)
        .gap(8.)
        .child(icon("brand", 26., ice()))
        .child(
            text("Spellbook")
                .role("heading")
                .level(1)
                .font(lettering::display(25.))
                .color(ink())
                .text_gradient(rune::Gradient::linear_deg(
                    105.,
                    [(0., ink()), (0.62, hex("#b6e7ff").unwrap()), (1., violet())],
                )),
        )
        .on_press(about::open);
    let tools = row()
        .w(side)
        .center_y()
        .gap(8.)
        .child(spacer())
        .child(
            clickable("new-skill", "New skill")
                .help("Add your own skill  ⇧⌘N")
                .h(32.)
                .px(9.)
                .center_y()
                .gap(5.)
                .fill(ice().alpha(0.10))
                .child(icon("plus", 16., ice()))
                .child(text("New skill").font(LABEL).color(ink()))
                .on_press(new_skill),
        )
        .child(
            clickable("new-term", "New term")
                .help("Add your own term  ⌘N")
                .h(32.)
                .px(9.)
                .center_y()
                .gap(5.)
                .fill(violet().alpha(0.11))
                .child(icon("plus", 16., violet()))
                .child(text("New term").font(LABEL).color(ink()))
                .on_press(new_term),
        )
        .child(
            clickable("quick", "Quick picker")
                .help("Search all cards  ⌘K")
                .h(32.)
                .px(9.)
                .center_y()
                .gap(8.)
                .child(icon("search", 15., muted()))
                .child(caption("⌘K", ice()))
                .on_press(open_picker),
        )
        .child(el().w(5.));
    row()
        .key("titlebar")
        .w_full()
        .h(TITLEBAR)
        .window_drag()
        .center_y()
        .child(audio)
        .child(spacer())
        .child(brand)
        .child(spacer())
        .child(tools)
}

pub fn view(s: &Book, cx: &mut Cx<Book>) -> El {
    // Spellbook always runs its brief entrance sequence, scoped to this window.
    cx.reduced_motion(false);
    let width = cx.window_width().min(1320.);
    let compact = width < 1000.;
    let short = cx.window_height() < 723.;
    let margin = if compact || short { 14. } else { 20. };
    let rail = if compact { 263. } else { 300. };
    let layout = Layout {
        compact,
        short,
        stage_width: width - rail - 3. * margin - 10.,
    };
    let body = row()
        .key("workspace")
        .w(width)
        .grow(1.)
        .min_h(0.)
        .padding(margin)
        .gap(margin)
        .child(sidebar(s, rail))
        .child(detail(s, &layout));
    let mut root = col()
        .key("spellbook")
        .w_full()
        .h_full()
        .center()
        .fill(night())
        .child(titlebar(s, cx.chrome_insets()))
        .child(rule())
        .child(body);
    if s.about {
        root = root.child(about::view());
    } else if s.editor.is_some() {
        root = root.child(editor::view(s, cx.window_height()));
    } else if let Some(p) = s.picker.as_ref() {
        root = root.child(palette(s, p));
    }
    root
}

fn palette(s: &Book, p: &crate::library::Picker) -> El {
    let hits = p.hits(&s.cards);
    let mut list = col().w_full().gap(3.);
    for (pos, &id) in hits.iter().enumerate() {
        let card = &s.cards[id];
        list = list.child(
            clickable(format!("hit-{pos}"), card.title.clone())
                .px(12.)
                .h(35.)
                .w_full()
                .gap(12.)
                .center_y()
                .fill(if pos == p.index {
                    ice().alpha(0.14)
                } else {
                    Color::TRANSPARENT
                })
                .child(crate::sigils::badge(card, pos == p.index))
                .child(
                    text(card.title.clone())
                        .font(BODY)
                        .color(ink())
                        .grow(1.)
                        .shrink()
                        .truncate(),
                )
                .child(
                    caption(
                        if !card.action.is_empty() {
                            card.action.to_uppercase()
                        } else if card.pair.is_some() || card.is_custom() {
                            card.category().to_uppercase()
                        } else {
                            "SKILL".to_owned()
                        },
                        muted(),
                    )
                    .shrink()
                    .truncate(),
                )
                .on_press(move |s: &mut Book, tx: &mut Tx| {
                    if let Some(p) = &mut s.picker {
                        p.index = pos;
                    }
                    accept(s, tx);
                }),
        );
    }
    let preview = hits
        .get(p.index)
        .map(|&i| s.cards[i].display_prompt(Mode::Prompt, s.client))
        .unwrap_or_else(|| "No matching cards. Try another word.".into());
    let dialog = col()
        .key("palette")
        .transition(Transition::scale(0.976).combined(Transition::opacity()))
        .role("dialog")
        .label("Quick picker")
        .w(616.)
        .h(225. + hits.len().min(6) as f32 * 38.)
        .padding(20.)
        .gap(14.)
        .radius(16.)
        .fill(panel())
        .border(1., violet().alpha(0.65))
        .shadow(18., 48., night())
        .modal_tx(true, close_picker)
        .on_escape(close_picker)
        .focus_return("quick")
        .child(
            row()
                .center_y()
                .w_full()
                .child(caption("QUICK PICKER", violet()))
                .child(spacer())
                .child(caption(
                    "↑ ↓   PREVIEW     ↵   OPEN     ⇧⌘C   COPY",
                    muted(),
                )),
        )
        .child(
            text_input(&p.query, BODY)
                .key("lookup")
                .single_line()
                .autofocus()
                .placeholder("Search by task, skill or term…", muted())
                .color(ink())
                .label("Quick search")
                .w_full()
                .h(42.)
                .py(10.)
                .px(12.)
                .radius(8.)
                .fill(night())
                .focus_border(ice())
                .on_edit_opt(|s: &mut Book| s.picker.as_mut().map(|p| &mut p.query))
                .on_input_change(|s: &mut Book, tx| {
                    tx.scroll_to_instant("suggestions", 0., 0.);
                    if let Some(p) = &mut s.picker {
                        p.index = 0;
                    }
                })
                .on_submit(accept),
        )
        .child(scroll("suggestions").child(list))
        .child(rule())
        .child(
            text(preview)
                .max_lines(3)
                .w_full()
                .font(lettering::body(17., 24.))
                .color(ink())
                .wrap(),
        );
    el().key("shade")
        .transition(Transition::opacity())
        .pin(Some(0.), Some(TITLEBAR), Some(0.), Some(0.))
        .center()
        .backdrop_blur(5.)
        .fill(night().alpha(0.6))
        .child(col().w(616.).h(456.).child(dialog))
}
