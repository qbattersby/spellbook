//! Personal cards stay in the editor until the user saves a complete draft.
use crate::{
    audio::Cue,
    icons::icon,
    lettering::display,
    library::{Book, Card, DEFAULT_CHECK, DEFAULT_EXAMPLE, Shelf},
    reveal,
    ui::{
        BODY, LABEL, TITLEBAR, button, caption, clickable, ice, ink, line, muted, night, panel,
        rule, scroll, violet,
    },
};
use rune::{
    Chord, El, KeyEvent, TextEdit, Transition, Tx, col, el, hex, row, spacer, text, text_input,
};

const WIDTH: f32 = 624.;
const INSET: f32 = 22.;
const GUTTER: f32 = 14.;
const COLUMN: f32 = (WIDTH - 2. * INSET - GUTTER) / 2.;
const SKILL_WIDTH: f32 = 184.;

#[derive(Default, PartialEq)]
enum Page {
    #[default]
    Form,
    Skills,
    ConfirmDelete,
    ConfirmDiscard,
}

#[derive(Default)]
pub struct Editor {
    id: Option<String>,
    title: TextEdit,
    topic: TextEdit,
    blurb: TextEdit,
    prompt: TextEdit,
    example: TextEdit,
    check: TextEdit,
    pair: Option<String>,
    slug: TextEdit,
    page: Page,
    error: &'static str,
}

pub fn open(s: &mut Book, tx: &mut Tx) {
    let selected = &s.cards[s.selection];
    let pair = selected.pair.as_ref().unwrap_or(&selected.id).clone();
    s.editor = Some(Editor {
        pair: Some(pair),
        ..Editor::default()
    });
    crate::updates::editing(true);
    tx.focus("term-title", true);
}

pub fn open_skill(s: &mut Book, tx: &mut Tx) {
    s.editor = Some(Editor::default());
    crate::updates::editing(true);
    tx.focus("term-title", true);
}

pub fn edit(s: &mut Book, tx: &mut Tx) {
    let card = &s.cards[s.selection];
    if !card.is_custom() {
        return;
    }
    let practice =
        |value: &str, default: &str| TextEdit::new(if value == default { "" } else { value });
    s.editor = Some(Editor {
        id: Some(card.id.clone()),
        title: TextEdit::new(card.title.clone()),
        topic: TextEdit::new(card.topic.clone()),
        blurb: TextEdit::new(card.blurb.clone()),
        prompt: TextEdit::new(card.prompt.clone()),
        pair: card.pair.clone(),
        slug: TextEdit::new(card.slug.as_deref().unwrap_or("")),
        example: practice(&card.example, DEFAULT_EXAMPLE),
        check: practice(&card.check, DEFAULT_CHECK),
        ..Editor::default()
    });
    crate::updates::editing(true);
    tx.focus("term-title", true);
}

impl Editor {
    pub fn update_warning(&mut self) {
        self.page = Page::Form;
        self.error = "Save or close this card before updating.";
    }

    fn is_skill(&self) -> bool {
        self.pair.is_none()
    }

    fn card(&self, selected: &Card) -> Card {
        let make = if self.is_skill() {
            Card::personal_skill
        } else {
            Card::personal
        };
        let mut draft = make(
            self.id.as_deref(),
            &self.title.text,
            &self.prompt.text,
            self.pair.as_deref().unwrap_or(self.slug.text.trim()),
            &self.example.text,
            &self.check.text,
        );
        for (field, value) in [
            (&mut draft.topic, self.topic.text.trim()),
            (&mut draft.blurb, self.blurb.text.trim()),
        ] {
            if !value.is_empty() {
                *field = value.to_owned();
            }
        }

        // An edit owns only the visible fields. Preserve the original identity,
        // unedited text and any metadata supplied by the local library.
        if self.id.is_some() {
            let mut saved = selected.clone();
            saved.title = draft.title;
            saved.prompt = draft.prompt;
            saved.pair = draft.pair;
            saved.slug = draft.slug;
            for (field, input, normalized) in [
                (&mut saved.topic, &self.topic.text, draft.topic),
                (&mut saved.blurb, &self.blurb.text, draft.blurb),
                (&mut saved.example, &self.example.text, draft.example),
                (&mut saved.check, &self.check.text, draft.check),
            ] {
                if field != input {
                    *field = normalized;
                }
            }
            draft = saved;
        }
        draft.index();
        draft
    }

    fn changed(&self, selected: &Card) -> bool {
        if self.id.is_none() {
            return [
                &self.title,
                &self.topic,
                &self.blurb,
                &self.prompt,
                &self.example,
                &self.check,
                &self.slug,
            ]
            .iter()
            .any(|field| !field.text.is_empty());
        }
        let changed = |text: &str, saved: &str, default: &str| {
            text != if saved == default { "" } else { saved }
        };
        self.title.text != selected.title
            || self.topic.text != selected.topic
            || self.blurb.text != selected.blurb
            || self.prompt.text != selected.prompt
            || selected.pair != self.pair
            || self.slug.text != selected.slug.as_deref().unwrap_or("")
            || changed(&self.example.text, &selected.example, DEFAULT_EXAMPLE)
            || changed(&self.check.text, &selected.check, DEFAULT_CHECK)
    }
}

pub fn quit_request(s: &mut Book, tx: &mut Tx) -> rune::QuitResponse {
    if let Some(editor) = &mut s.editor
        && editor.changed(&s.cards[s.selection])
    {
        editor.page = Page::Form;
        editor.error = "Save or discard this draft before quitting.";
        tx.cancel_quit();
        return rune::QuitResponse::Defer;
    }
    rune::QuitResponse::Quit
}

fn discard(s: &mut Book, tx: &mut Tx) {
    if let Some(e) = s.editor.take() {
        crate::updates::editing(false);
        tx.focus(
            match (e.is_skill(), e.id.is_some()) {
                (true, true) => "edit-skill",
                (true, false) => "new-skill",
                (false, true) => "edit-term",
                (false, false) => "new-term",
            },
            true,
        );
    }
}

fn cancel(s: &mut Book, tx: &mut Tx) {
    let Some(editor) = s.editor.as_mut() else {
        return;
    };
    let target = match editor.page {
        Page::Skills => "term-pair",
        Page::ConfirmDelete => "term-delete",
        Page::ConfirmDiscard => "term-prompt",
        Page::Form if editor.changed(&s.cards[s.selection]) => {
            editor.page = Page::ConfirmDiscard;
            tx.focus("keep-editing", true);
            return;
        }
        Page::Form => return discard(s, tx),
    };
    editor.page = Page::Form;
    tx.focus(target, true);
}

fn complete(s: &mut Book, tx: &mut Tx, result: Result<(), &'static str>) {
    match result {
        Ok(()) => {
            s.editor = None;
            crate::updates::editing(false);
            s.audio.cue(Cue::Save);
            tx.focus("copy", true);
            reveal(s, tx);
        }
        Err(message) => {
            if let Some(editor) = &mut s.editor {
                editor.error = message;
            }
        }
    }
}

fn save(s: &mut Book, tx: &mut Tx) {
    let Some(editor) = &mut s.editor else { return };
    if editor.page != Page::Form {
        return;
    }
    for (value, key, error) in [
        (&editor.title.text, "term-title", "Enter a title."),
        (
            &editor.prompt.text,
            "term-prompt",
            "Write a prompt before saving.",
        ),
    ] {
        if value.trim().is_empty() {
            editor.error = error;
            tx.focus(key, true);
            return;
        }
    }
    let slug = editor.slug.text.trim();
    if !slug.is_empty() && !Card::valid_slug(slug) {
        editor.error = "Use a skill name like grill-me, without a prefix or spaces.";
        tx.focus("skill-slug", true);
        return;
    }
    let card = editor.card(&s.cards[s.selection]);
    let result = s.save_term(card);
    complete(s, tx, result);
}

fn delete(s: &mut Book, tx: &mut Tx) {
    let Some(editor) = &mut s.editor else { return };
    if editor.page == Page::Form {
        editor.page = Page::ConfirmDelete;
        editor.error = "";
        tx.focus("term-keep", true);
    } else if editor.page == Page::ConfirmDelete
        && let Some(id) = editor.id.clone()
    {
        let result = s.remove_term(&id);
        complete(s, tx, result);
    }
}

pub fn keys(s: &mut Book, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if Chord::parse("escape").unwrap().matches_tx(ev, tx) {
        cancel(s, tx);
    } else if Chord::parse("mod+enter").unwrap().matches_tx(ev, tx) {
        save(s, tx);
    } else {
        return false;
    }
    true
}

fn choose_skill(s: &mut Book, tx: &mut Tx) {
    if let Some(e) = &mut s.editor
        && let Some(id) = &e.pair
    {
        e.page = Page::Skills;
        let key = format!("pair-{id}");
        tx.focus(key.clone(), true);
        tx.scroll_center_unless_visible_in("skill-choices", key);
    }
}

fn chooser(s: &Book, e: &Editor) -> El {
    let dialog = col()
        .key("term-skills")
        .h(478.)
        .role("dialog")
        .label("Choose a skill")
        .modal_tx(false, cancel)
        .w(WIDTH)
        .padding(INSET)
        .gap(GUTTER)
        .child(
            row()
                .w_full()
                .center_y()
                .child(text("Choose a skill").font(display(28.)).color(ink()))
                .child(spacer())
                .child(button("pair-cancel", "Cancel").on_press(cancel)),
        );
    let skills: Vec<_> = s
        .cards
        .iter()
        .filter(|c| c.shelf() == Shelf::Skills)
        .collect();
    let mut list = col().w_full().gap(GUTTER);
    for pair in skills.chunks(2) {
        let mut choices = row().w_full().gap(GUTTER);
        for card in pair {
            let id = card.id.clone();
            let selected = Some(&id) == e.pair.as_ref();
            let mut heading = row()
                .w_full()
                .center_y()
                .gap(9.)
                .child(crate::sigils::badge(card, selected))
                .child(
                    text(card.title.clone())
                        .font(BODY)
                        .color(ink())
                        .shrink()
                        .truncate(),
                );
            if selected {
                heading = heading.child(spacer()).child(icon("check", 16., ice()));
            }
            choices = choices.child(
                clickable(format!("pair-{id}"), card.title.clone())
                    .checked(selected)
                    .help(card.blurb.clone())
                    .w(COLUMN)
                    .h(84.)
                    .px(12.)
                    .center_y()
                    .fill(if selected { ice().alpha(0.07) } else { night() })
                    .border(1., if selected { ice() } else { line() })
                    .child(
                        col().w_full().gap(5.).child(heading).child(
                            text(card.blurb.clone())
                                .font(LABEL)
                                .color(muted())
                                .max_lines(2)
                                .w_full(),
                        ),
                    )
                    .on_press(move |s: &mut Book, tx: &mut Tx| {
                        if let Some(draft) = &mut s.editor {
                            draft.pair = Some(id.clone());
                            cancel(s, tx);
                        }
                    }),
            );
        }
        list = list.child(choices);
    }
    dialog.child(scroll("skill-choices").child(list))
}

fn field(
    value: &TextEdit,
    key: &str,
    label: &str,
    hint: &str,
    height: f32,
    lens: fn(&mut Editor) -> &mut TextEdit,
) -> El {
    let input = text_input(value, BODY)
        .key(key.to_owned())
        .label(label.to_owned())
        .placeholder(hint.to_owned(), muted())
        .color(ink())
        .h(height)
        .w_full()
        .py(8.)
        .px(11.)
        .radius(8.)
        .border(1., line())
        .fill(night())
        .focus_border(ice())
        .on_edit_opt(move |s: &mut Book| s.editor.as_mut().map(lens))
        .on_input_change(|s: &mut Book, _| {
            if let Some(editor) = &mut s.editor {
                editor.error = "";
            }
        });
    let input = if matches!(
        key,
        "term-title" | "skill-slug" | "term-topic" | "term-blurb"
    ) {
        let next = if key == "term-topic" {
            "term-blurb"
        } else {
            "term-prompt"
        };
        input
            .single_line()
            .required(key == "term-title")
            .on_submit(move |_: &mut Book, tx: &mut Tx| tx.focus(next, true))
    } else {
        input
            .return_inserts_newline(true)
            .required(key == "term-prompt")
    };
    labeled(label, input)
}

fn labeled(label: &str, input: El) -> El {
    col()
        .gap(6.)
        .child(text(label.to_owned()).font(LABEL).color(muted()))
        .child(input)
}

fn form(s: &Book, e: &Editor, height: f32) -> El {
    let compact = height < 635.;
    let practice_height = if compact { 62. } else { 82. };
    let (title, save_label, hint) = match (e.is_skill(), e.id.is_some()) {
        (true, true) => ("Edit skill", "Save skill", "Name your skill"),
        (true, false) => ("New skill", "Save skill", "Name your skill"),
        (false, true) => ("Edit term", "Save term", "Name your term"),
        (false, false) => ("New term", "Save term", "Name your term"),
    };
    let link = if let Some(id) = &e.pair {
        let paired = s.cards.iter().find(|c| c.id == *id).expect("known skill");
        let pair = clickable(
            "term-pair",
            format!("Paired skill, {}. Change skill", paired.title),
        )
        .help("Choose a paired skill")
        .w_full()
        .h(40.)
        .px(11.)
        .center_y()
        .fill(violet().alpha(0.08))
        .border(1., line())
        .child(
            text(paired.title.clone())
                .font(LABEL)
                .color(violet())
                .shrink()
                .truncate(),
        )
        .child(spacer())
        .child(icon("right", 15., violet()))
        .on_press(choose_skill);
        labeled("Paired skill", pair)
    } else {
        field(&e.slug, "skill-slug", "Skill slug · optional", "e.g. grill-me", 40., |e| &mut e.slug)
        .help("Enter an installed skill’s name to copy its invocation. Leave blank to copy only the prompt.")
    };
    let mut actions = row().w_full().center_y().gap(10.);
    if e.id.is_some() {
        actions = actions.child(button("term-delete", "Delete…").on_press(delete));
    }
    actions = actions
        .child(spacer())
        .child(button("term-cancel", "Cancel").on_press(cancel))
        .child(
            clickable("term-save", save_label)
                .h(36.)
                .px(16.)
                .gap(12.)
                .center_y()
                .fill(ice())
                .hover_fill(violet())
                .press_fill(ink())
                .child(text(save_label).font(LABEL).color(night()))
                .child(text("⌘↵").font(LABEL).color(night()))
                .on_press(save),
        );

    col()
        .key("term-editor")
        .role("dialog")
        .label(title)
        .modal_tx(false, cancel)
        .w(WIDTH)
        .px(INSET)
        .py(if compact { 14. } else { INSET })
        .gap(if compact { 9. } else { 13. })
        .child(
            row()
                .w_full()
                .center_y()
                .child(
                    text(title)
                        .role("heading")
                        .level(2)
                        .font(display(28.))
                        .color(ink()),
                )
                .child(spacer())
                .child(caption("ON THIS MAC", violet())),
        )
        .child(
            row()
                .w_full()
                .gap(GUTTER)
                .child(
                    field(&e.title, "term-title", "Title", hint, 40., |e| &mut e.title)
                        .w(COLUMN * 2. - SKILL_WIDTH),
                )
                .child(link.w(SKILL_WIDTH)),
        )
        .child(
            row()
                .w_full()
                .gap(GUTTER)
                .child(
                    field(
                        &e.topic,
                        "term-topic",
                        "Topic · optional",
                        "Personal",
                        40.,
                        |e| &mut e.topic,
                    )
                    .w(SKILL_WIDTH),
                )
                .child(
                    field(
                        &e.blurb,
                        "term-blurb",
                        "When to use · optional",
                        "Describe the task this helps with",
                        40.,
                        |e| &mut e.blurb,
                    )
                    .w(COLUMN * 2. - SKILL_WIDTH),
                ),
        )
        .child(
            field(
                &e.prompt,
                "term-prompt",
                "Prompt",
                "What should the agent do?",
                if compact { 84. } else { 106. },
                |e| &mut e.prompt,
            )
            .w_full(),
        )
        .child(
            row()
                .w_full()
                .gap(GUTTER)
                .child(
                    field(
                        &e.example,
                        "term-example",
                        "Practice example · optional",
                        "Give it a small scenario",
                        practice_height,
                        |e| &mut e.example,
                    )
                    .w(COLUMN),
                )
                .child(
                    field(
                        &e.check,
                        "term-check",
                        "Answer check · optional",
                        "What makes a good answer?",
                        practice_height,
                        |e| &mut e.check,
                    )
                    .w(COLUMN),
                ),
        )
        .child(if e.error.is_empty() {
            rule()
        } else {
            error_label(e.error)
        })
        .child(actions)
}

fn error_label(message: &str) -> El {
    text(message.to_owned())
        .role("alert")
        .font(LABEL)
        .color(hex("#ffabb3").unwrap())
}

fn confirm_discard() -> El {
    col()
        .key("discard-draft")
        .role("alertdialog")
        .label("Discard changes?")
        .modal_tx(false, cancel)
        .w(432.)
        .padding(24.)
        .gap(16.)
        .child(text("Discard changes?").font(display(26.)).color(ink()))
        .child(
            text("Your latest edits haven’t been saved.")
                .font(BODY)
                .color(muted()),
        )
        .child(
            row()
                .w_full()
                .gap(10.)
                .child(spacer())
                .child(button("discard-term", "Discard").on_press(discard))
                .child(
                    button("keep-editing", "Keep editing")
                        .fill(violet().alpha(0.18))
                        .on_press(cancel),
                ),
        )
}

fn confirmation(e: &Editor, saved: &Card) -> El {
    let (title, keep, remove) = if e.is_skill() {
        ("Delete this skill?", "Keep skill", "Delete skill")
    } else {
        ("Delete this term?", "Keep term", "Delete term")
    };
    let mut dialog = col()
        .key("term-confirm")
        .role("alertdialog")
        .label(title)
        .modal_tx(false, cancel)
        .w(444.)
        .padding(24.)
        .gap(16.)
        .child(text(title).font(display(26.)).color(ink()))
        .child(
            text(saved.title.clone())
                .font(BODY)
                .color(violet())
                .truncate()
                .w_full(),
        )
        .child(
            text("This removes the card and its bookmark from this Mac.")
                .font(BODY)
                .color(muted())
                .wrap()
                .w_full(),
        );
    if !e.error.is_empty() {
        dialog = dialog.child(error_label(e.error));
    }
    dialog.child(
        row()
            .w_full()
            .gap(10.)
            .child(spacer())
            .child(button("term-keep", keep).on_press(cancel))
            .child(
                button("term-confirm-delete", remove)
                    .fill(hex("#91364e").unwrap())
                    .on_press(delete),
            ),
    )
}

pub fn view(s: &Book, height: f32) -> El {
    let e = s.editor.as_ref().expect("editor is open");
    let dialog = match e.page {
        Page::Form => form(s, e, height),
        Page::Skills => chooser(s, e),
        Page::ConfirmDelete => confirmation(e, &s.cards[s.selection]),
        Page::ConfirmDiscard => confirm_discard(),
    };
    el().key("term-shade")
        .transition(Transition::opacity())
        .pin(Some(0.), Some(TITLEBAR), Some(0.), Some(0.))
        .center()
        .backdrop_blur(5.)
        .fill(night().alpha(0.7))
        .child(
            dialog
                .radius(16.)
                .fill(panel())
                .border(1., violet().alpha(0.65))
                .shadow(18., 48., night()),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Key, Mods, Runtime};

    fn type_text(rt: &mut Runtime<Book>, text: &str) {
        rt.key(KeyEvent {
            key: Key::Text(text.into()),
            mods: Mods::default(),
        });
        rt.frame(1. / 60.);
    }

    #[test]
    fn personal_metadata_survives_edits_and_is_searchable() {
        for (new, edit) in [("new-term", "edit-term"), ("new-skill", "edit-skill")] {
            let mut rt = crate::app()
                .init(Book::default)
                .headless_runtime((1100., 770.), Env::new(true, 1.));
            rt.frame(0.);
            rt.click(new);
            type_text(&mut rt, "Private card");
            rt.click("term-topic");
            type_text(&mut rt, "Triage");
            rt.click("term-blurb");
            type_text(&mut rt, "Investigate a blocked queue");
            rt.click("term-prompt");
            type_text(&mut rt, "Summarize it.");
            rt.click("term-save");
            let index = rt.state.selection;
            let original = &mut rt.state.cards[index];
            assert_eq!(original.topic, "Triage");
            assert_eq!(original.blurb, "Investigate a blocked queue");
            assert!(original.matches("triage queue"));
            original.icon = Some("star".into());
            original.group = "Notes".into();
            let id = original.id.clone();
            rt.click(edit);
            let draft = rt.state.editor.as_mut().unwrap();
            assert_eq!(draft.topic.text, "Triage");
            assert_eq!(draft.blurb.text, "Investigate a blocked queue");
            draft.prompt.replace_text("A different prompt.");
            rt.click("term-save");
            let revised = &rt.state.cards[index];
            assert_eq!(revised.id, id);
            assert_eq!(revised.prompt, "A different prompt.");
            assert_eq!(revised.icon.as_deref(), Some("star"));
            assert_eq!(revised.group, "Notes");
            assert!(revised.matches("notes"));
            assert_eq!(revised.topic, "Triage");
            assert_eq!(revised.blurb, "Investigate a blocked queue");
            rt.click(edit);
            let draft = rt.state.editor.as_mut().unwrap();
            draft.blurb.replace_text("Inspect the inbox");
            rt.click("term-cancel");
            assert!(rt.find("discard-draft").is_some());
            rt.click("keep-editing");
            rt.state.editor.as_mut().unwrap().topic.replace_text("Mail");
            rt.click("term-save");
            assert!(rt.state.cards[index].matches("mail inbox"));
            assert!(!rt.state.cards[index].matches("triage"));
        }
    }

    #[test]
    fn editor_and_validation_fit_the_window() {
        for size in [(860., 565.), (860., 635.), (1100., 770.)] {
            let mut rt = crate::app()
                .init(Book::default)
                .headless_runtime(size, Env::new(true, 1.));
            rt.frame(0.);
            rt.click("new-term");
            rt.click("term-save");
            let nodes = rt.elements();
            let rect = |key: &str| {
                nodes
                    .iter()
                    .find(|n| !n.exiting && n.key.as_deref() == Some(key))
                    .unwrap()
                    .target
            };
            let [_, y, _, h] = rect("term-editor");
            assert!(y >= TITLEBAR && y + h <= size.1, "{size:?}: {y} + {h}");
            let mut bottom = y;
            for key in [
                "term-title",
                "term-blurb",
                "term-prompt",
                "term-example",
                "term-save",
            ] {
                let [_, top, _, height] = rect(key);
                assert!(top > bottom && height >= 36., "{size:?} {key}");
                bottom = top + height;
            }
            assert!(bottom < y + h);
        }
    }
}
