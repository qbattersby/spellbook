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
    tx.focus("term-title", true);
}

pub fn open_skill(s: &mut Book, tx: &mut Tx) {
    s.editor = Some(Editor::default());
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
        prompt: TextEdit::new(card.prompt.clone()),
        pair: card.pair.clone(),
        slug: TextEdit::new(card.slug.as_deref().unwrap_or("")),
        example: practice(&card.example, DEFAULT_EXAMPLE),
        check: practice(&card.check, DEFAULT_CHECK),
        ..Editor::default()
    });
    tx.focus("term-title", true);
}

impl Editor {
    fn is_skill(&self) -> bool {
        self.pair.is_none()
    }

    fn changed(&self, selected: &Card) -> bool {
        if self.id.is_none() {
            return [
                &self.title,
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
            || self.prompt.text != selected.prompt
            || selected.pair != self.pair
            || self.slug.text != selected.slug.as_deref().unwrap_or("")
            || changed(&self.example.text, &selected.example, DEFAULT_EXAMPLE)
            || changed(&self.check.text, &selected.check, DEFAULT_CHECK)
    }
}

fn discard(s: &mut Book, tx: &mut Tx) {
    if let Some(e) = s.editor.take() {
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
    let make = if editor.is_skill() {
        Card::personal_skill
    } else {
        Card::personal
    };
    let link = editor.pair.as_deref().unwrap_or(slug);
    let card = make(
        editor.id.as_deref(),
        &editor.title.text,
        &editor.prompt.text,
        link,
        &editor.example.text,
        &editor.check.text,
    );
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
            let tint = if selected { ice() } else { muted() };
            let mut heading = row()
                .w_full()
                .center_y()
                .gap(9.)
                .child(icon(&card.topic, 16., tint))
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
                                .wrap()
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
    let input = if matches!(key, "term-title" | "skill-slug") {
        input
            .single_line()
            .required(key == "term-title")
            .on_submit(|_: &mut Book, tx: &mut Tx| tx.focus("term-prompt", true))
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

fn form(s: &Book, e: &Editor) -> El {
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
        .padding(INSET)
        .gap(13.)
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
            field(
                &e.prompt,
                "term-prompt",
                "Prompt",
                "What should the agent do?",
                106.,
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
                        82.,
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
                        82.,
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

pub fn view(s: &Book) -> El {
    let e = s.editor.as_ref().expect("editor is open");
    let dialog = match e.page {
        Page::Form => form(s, e),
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
