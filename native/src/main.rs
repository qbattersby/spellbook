#![forbid(unsafe_code)]

mod about;
mod announcer;
mod audio;
mod crests;
mod editor;
mod familiars;
mod full_skill;
mod icons;
mod lettering;
mod library;
mod monsters;
mod seal;
mod sigils;
mod sky;
mod ui;
mod updates;

use audio::Cue;
use library::{Book, Mode, Picker, Shelf};
use rune::{App, AppSpec, Chord, ColorScheme, KeyEvent, MenuItem, Tx, WindowOptions};

fn reveal(book: &Book, tx: &mut Tx) {
    tx.scroll_center_unless_visible_in("library", format!("card-{}", book.selection));
    tx.scroll_to_instant("page", 0., 0.);
}

fn focus_search(book: &mut Book, tx: &mut Tx) {
    book.search.set_selection(0, book.search.text.len());
    tx.focus("filter", true);
}

// Announce only a deliberate selection, never the text typed while searching.
fn announce(book: &Book) {
    let card = &book.cards[book.selection];
    book.audio.announce(Some(card));
}

fn draw(book: &mut Book, tx: &mut Tx) {
    let prior = book.selection;
    book.draw();
    if book.selection != prior {
        book.audio.cue(Cue::Draw);
        announce(book);
    }
    reveal(book, tx);
}

fn show_shelf(s: &mut Book, shelf: Shelf, tx: &mut Tx) {
    s.shelf = shelf;
    s.refresh();
    s.audio.announce(None);
    s.audio.cue(Cue::Shelf);
    reveal(s, tx);
}

fn step(s: &mut Book, delta: isize, tx: &mut Tx) {
    let prior = s.selection;
    s.step(delta);
    if s.selection != prior {
        s.audio.cue(Cue::Page);
        announce(s);
        if !s.search.focused {
            tx.focus(format!("card-{}", s.selection), true);
        }
    }
    reveal(s, tx);
}

fn bookmark(s: &mut Book, tx: &mut Tx) {
    s.toggle_saved();
    s.audio.cue(Cue::Bookmark);
    reveal(s, tx);
}

fn toggle_sound(s: &mut Book) {
    s.audio.toggle_sound();
    if s.audio.sound_on() {
        s.audio.cue(Cue::Open);
    }
}

fn toggle_music(s: &mut Book) {
    s.audio.toggle_music();
}

fn new_term(s: &mut Book, tx: &mut Tx) {
    start_card(s, tx, editor::open);
}

fn new_skill(s: &mut Book, tx: &mut Tx) {
    start_card(s, tx, editor::open_skill);
}

fn start_card(s: &mut Book, tx: &mut Tx, open: fn(&mut Book, &mut Tx)) {
    if s.editor.is_none() && !s.about && s.picker.is_none() {
        s.audio.announce(None);
        open(s, tx);
        s.audio.cue(Cue::Open);
    }
}

fn open_picker(book: &mut Book, tx: &mut Tx) {
    book.audio.announce(None);
    book.audio.cue(Cue::Open);
    book.picker = Some(Picker::default());
    tx.focus("lookup", true);
}

fn close_picker(book: &mut Book, tx: &mut Tx) {
    book.picker = None;
    tx.focus("quick", true);
}

fn accept(book: &mut Book, tx: &mut Tx) {
    let Some(picker) = &book.picker else { return };
    if let Some(&index) = picker.hits(&book.cards).get(picker.index) {
        book.picker = None;
        book.full_skill = None;
        // The picker previews the unfilled template, even for the current card.
        book.context = Default::default();
        book.jump(index);
        book.audio.cue(Cue::Page);
        announce(book);
        book.mode = Mode::Prompt;
        tx.focus("copy", true);
        reveal(book, tx);
    }
}

fn copy(book: &mut Book, tx: &mut Tx) {
    if book.picker.is_some() {
        accept(book, tx);
        if book.picker.is_some() {
            return;
        }
    }
    if book.results(book.shelf).is_empty() {
        return;
    }
    let card = &book.cards[book.selection];
    let id = card.id.clone();
    let value = match (&book.full_skill, book.mode) {
        (Some(raw), _) => raw.clone(),
        (None, Mode::Prompt) => book.context.preview(card, book.client),
        _ => card.payload(book.mode, book.client),
    };
    tx.copy_then(value, move |s: &mut Book, result, tx| {
        if result.is_ok() {
            s.audio.cue(Cue::Copy);
            s.notice = "Copied to clipboard";
            s.used(id);
            if s.shelf == Shelf::Recent {
                tx.scroll_to_instant("library", 0., 0.);
            }
        } else {
            s.notice = "Copy failed · select the text";
        }
    });
}

fn read_skill(book: &mut Book, tx: &mut Tx) {
    let card = &book.cards[book.selection];
    if card.shelf() != Shelf::Skills {
        return;
    }
    let Some(source) = full_skill::load(card) else {
        book.full_skill = None;
        book.notice = "Couldn’t open SKILL.md · check the installed skill name";
        return;
    };
    book.mode = Mode::Prompt;
    book.full_skill = Some(source);
    book.notice = "";
    book.audio.cue(Cue::Page);
    tx.scroll_to_instant("page", 0., 0.);
}

fn set_mode(book: &mut Book, mode: Mode, tx: &mut Tx) {
    if book.full_skill.take().is_some() || book.mode != mode {
        book.audio.cue(if mode == Mode::Answer {
            Cue::Check
        } else {
            Cue::Page
        });
    }
    book.mode = mode;
    book.notice = "";
    if mode == Mode::Answer {
        tx.scroll_into_view("answer");
    } else {
        tx.scroll_to_instant("page", 0., 0.);
    }
}

fn keys(s: &mut Book, ev: &KeyEvent, tx: &mut Tx) -> bool {
    let pressed = |keys: &str| {
        Chord::parse(keys)
            .expect("valid keyboard shortcut")
            .matches_tx(ev, tx)
    };
    // Always allow a quick mute, even while an editor or dialog has focus.
    if pressed("mod+shift+m") {
        toggle_sound(s);
    } else if pressed("mod+shift+b") {
        toggle_music(s);
    } else if s.about {
        if pressed("escape") {
            about::close(s, tx);
        } else {
            return false;
        }
    } else if s.editor.is_some() {
        return editor::keys(s, ev, tx);
    } else if pressed("mod+shift+c") {
        copy(s, tx);
    } else if let Some(p) = s.picker.as_mut() {
        if pressed("escape") || pressed("mod+k") {
            close_picker(s, tx)
        } else if pressed("enter") {
            accept(s, tx)
        } else if pressed("up") || pressed("down") {
            p.nudge(if pressed("up") { -1 } else { 1 }, &s.cards);
            s.audio.cue(Cue::Page);
            tx.scroll_into_view(format!("hit-{}", p.index));
        } else {
            return false;
        }
    } else if pressed("mod+shift+n") {
        new_skill(s, tx)
    } else if pressed("mod+n") {
        new_term(s, tx)
    } else if pressed("mod+e") && !s.results(s.shelf).is_empty() && s.cards[s.selection].is_custom()
    {
        editor::edit(s, tx)
    } else if pressed("mod+k") {
        open_picker(s, tx)
    } else if pressed("mod+f") {
        focus_search(s, tx)
    } else if pressed("mod+d") {
        draw(s, tx)
    } else if pressed("mod+b") && !s.results(s.shelf).is_empty() {
        bookmark(s, tx)
    } else if pressed("mod+p") && !s.results(s.shelf).is_empty() {
        let next = if s.mode == Mode::Prompt {
            Mode::Practice
        } else {
            Mode::Prompt
        };
        set_mode(s, next, tx);
    } else if pressed("mod+1")
        || pressed("mod+2")
        || pressed("mod+3")
        || pressed("mod+4")
        || pressed("mod+5")
    {
        let shelf = if pressed("mod+1") {
            Shelf::Skills
        } else if pressed("mod+2") {
            Shelf::Terms
        } else if pressed("mod+4") {
            Shelf::Tasks
        } else if pressed("mod+5") {
            Shelf::Recent
        } else {
            Shelf::Saved
        };
        show_shelf(s, shelf, tx);
    } else if s.context.task.focused || s.context.project.focused {
        if pressed("escape") {
            tx.focus("copy", true);
        } else {
            return false;
        }
    } else if pressed("escape") && !s.search.text.is_empty() {
        s.search.replace_text("");
        s.refresh();
        reveal(s, tx);
    } else if pressed("down") || pressed("up") {
        step(s, if pressed("up") { -1 } else { 1 }, tx);
    } else {
        return false;
    }
    true
}

fn app() -> App<Book> {
    lettering::register();
    let spec: AppSpec<Book> = AppSpec {
        scenes: &[
            ("tasks", |s| {
                s.shelf = Shelf::Tasks;
                s.refresh();
            }),
            ("practice", |s| s.mode = Mode::Answer),
            ("terms", |s| s.jump(0)),
            ("about", |s| s.about = true),
            ("design", |s| {
                if let Some(index) = s.cards.iter().position(|c| c.id == "grotesk-misconduct") {
                    s.jump(index);
                }
            }),
            ("megacook", |s| {
                if let Some(index) = s.cards.iter().position(|c| c.id == "megacook") {
                    s.jump(index);
                }
            }),
            ("skills", |s| {
                s.shelf = Shelf::Skills;
                s.refresh();
            }),
            ("quick", |s| {
                let mut p = Picker::default();
                p.query.replace_text("cache");
                s.picker = Some(p);
            }),
        ],
        ..AppSpec::new("Spellbook", (1100.0, 770.0), Book::load, ui::view)
    };
    App::new(spec)
        .color_scheme(ColorScheme::Dark)
        .titlebar(rune::Titlebar::new(ui::TITLEBAR))
        .window_options(WindowOptions::default().min_size((860.0, 565.0)))
        .on_ready(|_| updates::start())
        .on_quit_request(editor::quit_request)
        .menu_item(MenuItem::about("About Spellbook", about::open).id("about"))
        .menu_item(MenuItem::new("Check for Updates…", updates::check).id("check-updates"))
        .menu_item(
            MenuItem::new("New Skill…", new_skill)
                .menu("File")
                .id("new-skill")
                .key_equivalent("cmd+shift+n".parse().unwrap()),
        )
        .menu_item(
            MenuItem::new("New Term…", new_term)
                .menu("File")
                .id("new-term")
                .key_equivalent("cmd+n".parse().unwrap()),
        )
        .menu_item(
            MenuItem::new("Mute or Unmute", |s, _| toggle_sound(s))
                .menu("Audio")
                .id("sound")
                .key_equivalent("cmd+shift+m".parse().unwrap()),
        )
        .menu_item(
            MenuItem::new("Toggle Music", |s, _| toggle_music(s))
                .menu("Audio")
                .id("music")
                .key_equivalent("cmd+shift+b".parse().unwrap()),
        )
        .menu_item(
            MenuItem::new("Toggle Skill and Term Announcements", |s: &mut Book, _| {
                s.audio.toggle_names();
                s.notice = if s.audio.names_on() {
                    "Announcements on"
                } else {
                    "Announcements off"
                };
            })
            .menu("Audio")
            .id("spoken-names"),
        )
        .on_focus(|s, focused, _| s.audio.focus(focused))
        .on_key_capture(keys)
}

fn main() {
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--check-voices")) {
        if !announcer::check_recordings() {
            std::process::exit(1);
        }
        return;
    }
    rune::prewarm_gpu();
    app().run();
}

#[cfg(test)]
mod interactions {
    use super::*;
    use crate::library::CARDS;
    use rune::{Env, Key, Mods, Runtime};
    fn press(rt: &mut Runtime<Book>, key: Key) {
        let mods = Mods {
            cmd: matches!(key, Key::Command(_)),
            ..Mods::default()
        };
        rt.key(KeyEvent { key, mods });
        rt.frame(1.0 / 60.0);
    }
    #[test]
    fn update_relaunch_never_discards_a_card_draft() {
        let mut rt = app()
            .init(Book::default)
            .headless_runtime((860., 565.), Env::new(true, 1.));
        rt.frame(0.);
        rt.click("new-skill");
        press(&mut rt, Key::Text("Still typing".into()));
        assert_eq!(
            rt.request_quit(rune::QuitReason::Update),
            rune::QuitResponse::Defer
        );
        rt.frame(1. / 60.);
        assert!(rt.state.editor.is_some());
        press(&mut rt, Key::Escape);
        assert!(rt.find("keep-editing").is_some());
    }

    #[test]
    fn picker_copy_never_reuses_hidden_field_values() {
        let mut rt = app()
            .init(Book::default)
            .headless_runtime((860., 565.), Env::new(true, 1.));
        let clipboard = rune::clipboard::memory();
        rt.use_clipboard(&clipboard);
        rt.frame(0.);
        rt.click("fill");
        press(&mut rt, Key::Text("Hidden value".into()));
        press(&mut rt, Key::Command('k'));
        press(&mut rt, Key::Text(CARDS[0].title.clone()));
        rt.key(KeyEvent {
            key: Key::Command('c'),
            mods: Mods {
                cmd: true,
                shift: true,
                ..Mods::default()
            },
        });
        rt.frame(1. / 60.);
        assert_eq!(clipboard.text().unwrap().as_str(), CARDS[0].prompt);
        assert!(rt.state.context.project.text.is_empty());
    }

    #[test]
    fn stars_and_keyboard_follow_the_visible_card() {
        let mut rt = app()
            .init(Book::default)
            .headless_runtime((860., 565.), Env::new(true, 1.));
        rt.frame(0.);
        rt.click("star-0");
        press(&mut rt, Key::Down);
        press(&mut rt, Key::Enter);
        assert_eq!(rt.state.selection, 1);
        assert_eq!(rt.state.saved, [CARDS[0].id.clone()]);
        press(&mut rt, Key::Command('f'));
        press(&mut rt, Key::Text("pennies".into()));
        rt.click("Saved");
        assert_eq!(rt.state.search.text, "pennies");
        assert_eq!(rt.state.results(Shelf::Saved), [0]);
    }

    #[test]
    fn favourite_and_recent_navigation_follows_actual_copies() {
        let mut rt = app()
            .init(Book::default)
            .headless_runtime((860., 565.), Env::new(true, 1.));
        let clipboard = rune::clipboard::memory();
        rt.use_clipboard(&clipboard);
        rt.frame(0.);
        rt.click("star-1");
        assert_eq!(rt.state.selection, 0);
        assert_eq!(rt.state.saved, [CARDS[1].id.clone()]);
        press(&mut rt, Key::Command('3'));
        assert_eq!(rt.state.selection, 1);
        assert!(rt.state.recent.is_empty());
        rt.click("fill");
        press(&mut rt, Key::Text("Shop".into()));
        press(&mut rt, Key::Enter);
        press(&mut rt, Key::Text("Cart".into()));
        rt.click("copy");
        assert_eq!(
            clipboard.text().unwrap().as_str(),
            format!("{}\n\nProject: Shop\nTask: Cart", CARDS[1].prompt)
        );
        rt.click("practice");
        rt.click("copy");
        assert!(!clipboard.text().unwrap().contains("Project: Shop"));
        rt.click("prompt");
        rt.click("reset-fields");
        rt.click("copy");
        assert_eq!(clipboard.text().unwrap().as_str(), CARDS[1].prompt);
        rt.click("star-1");
        assert!(rt.find("copy").is_none());
        press(&mut rt, Key::Command('5'));
        assert_eq!(rt.state.shelf, Shelf::Recent);
        assert_eq!(rt.state.results(Shelf::Recent), [1]);
        assert_eq!(rt.state.selection, 1);
    }

    #[test]
    fn a_personal_workflow_is_fillable_without_changing_the_original() {
        let mut rt = app()
            .init(Book::default)
            .headless_runtime((1100., 770.), Env::new(true, 1.));
        let clipboard = rune::clipboard::memory();
        rt.use_clipboard(&clipboard);
        rt.frame(0.);
        rt.click("new-skill");
        press(&mut rt, Key::Text("Inspect".into()));
        press(&mut rt, Key::Enter);
        let raw = "Review {{project}} and {{task}}.";
        press(&mut rt, Key::Text(raw.into()));
        rt.click("term-save");
        press(&mut rt, Key::Command('4'));
        assert_eq!(rt.state.shelf, Shelf::Tasks);
        rt.click("project");
        press(&mut rt, Key::Text("Inbox".into()));
        rt.click("task");
        press(&mut rt, Key::Text("sort".into()));
        rt.click("copy");
        assert_eq!(clipboard.text().unwrap().as_str(), "Review Inbox and sort.");
        rt.click("full-skill");
        rt.click("copy");
        assert_eq!(clipboard.text().unwrap().as_str(), raw);
        rt.click("prompt");
        rt.click("Terms");
        assert!(rt.state.context.task.text.is_empty());
        assert!(rt.state.context.project.text.is_empty());
        assert_eq!(rt.state.cards.last().unwrap().prompt, raw);
    }

    #[test]
    fn browse_find_draw_and_preview() {
        let mut rt = app()
            .init(Book::default)
            .headless_runtime((1080., 730.), Env::new(true, 1.));
        rt.frame(0.);
        rt.click("next");
        assert_eq!(CARDS[rt.state.selection].id, "illegal");
        rt.click("previous");
        assert_eq!(rt.state.selection, 0);
        rt.click("practice");
        assert!(rt.state.mode == Mode::Practice);
        rt.click("prompt");
        rt.click("pair");
        assert_eq!(CARDS[rt.state.selection].id, "simplify");
        rt.click("Pi");
        assert!(rt.state.client == library::Client::Pi);
        let before = rt.state.entrance;
        press(&mut rt, Key::Command('d'));
        assert_eq!(rt.state.entrance, before + 1);
        assert_ne!(CARDS[rt.state.selection].id, "simplify");
        press(&mut rt, Key::Command('k'));
        assert!(rt.state.picker.is_some());
        press(&mut rt, Key::Text("cache".to_string()));
        press(&mut rt, Key::Enter);
        assert!(rt.state.picker.is_none());
        assert_eq!(CARDS[rt.state.selection].id, "boof-the-cache");
        press(&mut rt, Key::Command('f'));
        press(&mut rt, Key::Text("pennies".to_string()));
        assert_eq!(rt.state.selection, 0);
        press(&mut rt, Key::Escape);
        assert!(rt.state.search.text.is_empty());
    }

    #[test]
    fn all_card_titles_and_seals_fit() {
        for size in [
            (860., 565.),
            (860., 730.),
            (1000., 700.),
            (1000., 723.),
            (1100., 770.),
            (1440., 900.),
        ] {
            let mut rt = app()
                .init(Book::default)
                .headless_runtime(size, Env::new(true, 1.));
            rt.frame(0.);
            for (i, card) in CARDS.iter().enumerate() {
                if i > 0 && CARDS[i - 1].shelf() != card.shelf() {
                    rt.click("Skills");
                }
                assert_eq!(rt.state.selection, i);
                let nodes = rt.elements();
                let rect = |name: &str| {
                    nodes
                        .iter()
                        .find(|n| !n.exiting && n.key.as_deref() == Some(name))
                        .unwrap()
                        .target
                };
                let [_, top, _, height] = rect("panorama");
                assert_eq!(rect("titlebar")[3], ui::TITLEBAR);
                for key in ["filter", "detail"] {
                    assert!(
                        rect(key)[1] >= ui::TITLEBAR + 14.,
                        "{key} too close to title bar"
                    );
                }
                let [sx, _, _, _] = rect("seal");
                for el in nodes.iter().filter(|e| {
                    !e.exiting
                        && e.key
                            .as_deref()
                            .is_some_and(|k| k.starts_with("lettering-"))
                }) {
                    let [x, y, w, h] = el.target;
                    assert!(
                        x + w < sx && y >= top && y + h <= top + height,
                        "{} {size:?} heading overlaps artwork",
                        card.id
                    );
                }
                let [_, qy, _, qh] = rect(&format!("quote-{i}"));
                let [_, py, _, ph] = rect("page");
                assert!(
                    qy + qh <= py + ph + 1.,
                    "{} {size:?} prompt needs {qh} of {ph}",
                    card.id
                );
                for key in ["heading", "seal"] {
                    let [_, y, _, h] = rect(key);
                    assert!(
                        y >= top && y + h <= top + height + 1.,
                        "{} {size:?} {key} outside artwork: {y} + {h} > {}",
                        card.id,
                        top + height
                    );
                }
                rt.click("next");
            }
        }
    }

    #[test]
    fn a_fast_run_through_both_shelves_restarts_the_art_and_then_settles() {
        let mut rt = app()
            .init(Book::default)
            .headless_runtime((1100., 770.), Env::new(true, 1.));
        rt.set_system_reduced_motion(true);
        rt.frame(0.);
        assert!(!rt.reduced_motion());
        for key in [
            "next", "next", "Skills", "card-48", "previous", "seal", "Terms",
        ] {
            let before = rt.state.entrance;
            rt.click(key);
            rt.frame(1. / 60.);
            assert!(rt.state.entrance > before, "{key}");
            assert!(rt.animating(), "{key}");
        }
        for _ in 0..135 {
            rt.frame(1. / 60.);
        }
        assert!(!rt.animating());
        assert!(rt.find("seal").is_some());
        assert!(rt.find("copy").is_some());
    }

    #[test]
    fn practice_controls_stay_visible_at_minimum_size() {
        let mut rt = app()
            .init(Book::default)
            .headless_runtime((860., 565.), Env::new(true, 1.));
        rt.frame(0.);
        rt.click("practice");
        for (i, card) in CARDS.iter().enumerate() {
            if i > 0 && card.shelf() != CARDS[i - 1].shelf() {
                rt.click("Skills");
            }
            rt.click("check");
            assert!(rt.state.mode == Mode::Answer);
            let nodes = rt.elements();
            let bounds = |k: &str| {
                nodes
                    .iter()
                    .find(|n| !n.exiting && n.key.as_deref() == Some(k))
                    .unwrap()
                    .target
            };
            let [_, y, _, h] = bounds("exercise");
            let [_, top, _, height] = bounds("page");
            assert!(
                y + h <= top + height + 1.,
                "{} check needs {h} of {height}",
                card.id
            );
            rt.click("check");
            assert!(rt.state.mode == Mode::Practice);
            rt.click("next");
        }
        rt.click("prompt");
        assert!(rt.state.mode == Mode::Prompt);
    }

    #[test]
    fn seal_draws_and_empty_results_hide_the_previous_card() {
        let mut rt = app()
            .init(Book::default)
            .headless_runtime((860., 565.), Env::new(true, 1.));
        rt.frame(0.);
        rt.click("seal");
        assert_eq!(rt.state.entrance, 1);
        assert_ne!(rt.state.selection, 0);
        rt.click("Saved");
        assert!(rt.find("copy").is_none());
        rt.click("browse");
        assert!(rt.find("copy").is_some());
    }

    #[test]
    fn quick_picker_can_be_dismissed_without_changing_selection() {
        let mut rt = app()
            .init(Book::default)
            .headless_runtime((860., 565.), Env::new(true, 2.));
        rt.frame(0.);
        rt.click("quick");
        press(&mut rt, Key::Down);
        assert_eq!(rt.state.picker.as_ref().unwrap().index, 1);
        press(&mut rt, Key::Escape);
        assert!(rt.state.picker.is_none());
        assert_eq!(rt.state.selection, 0);
    }

    #[test]
    fn speech_music_and_mute_do_not_interfere_with_the_library() {
        let mut rt = app()
            .init(Book::default)
            .headless_runtime((860., 565.), Env::new(true, 1.));
        rt.frame(0.);
        rt.click("sound");
        assert!(rt.state.audio.sound_on());
        rt.click("music");
        assert!(rt.state.audio.music_on());
        press(&mut rt, Key::Command('1'));
        assert_eq!(rt.state.shelf, Shelf::Skills);
        assert_eq!(rt.state.cards[rt.state.selection].id, "simplify");
        rt.click("about");
        assert!(rt.state.about);
        assert!(rt.find("author").is_some());
        for key in ["version", "check-updates", "release-notes"] {
            assert!(rt.find(key).is_some(), "About is missing {key}");
        }
        let rect = |key: &str| {
            rt.elements()
                .into_iter()
                .find(|n| n.key.as_deref() == Some(key))
                .unwrap()
                .target
        };
        assert!(rect("about-dialog")[1] >= ui::TITLEBAR);
        assert!(rect("story")[3] <= rect("about-scroll")[3] + 1.);
        press(&mut rt, Key::Escape);
        assert!(!rt.state.about);
        press(&mut rt, Key::Command('2'));
        assert_eq!(rt.state.shelf, Shelf::Terms);
        rt.click("sound");
        assert!(!rt.state.audio.sound_on() && rt.state.audio.music_on());
        assert!(rt.find("source").is_none());
    }

    #[test]
    fn create_find_edit_and_delete_a_personal_term() {
        let mut rt = app()
            .init(Book::default)
            .headless_runtime((860., 565.), Env::new(true, 1.));
        rt.frame(0.);
        press(&mut rt, Key::Command('n'));
        rt.click("term-save");
        assert!(rt.state.editor.is_some());
        let panel = rt
            .elements()
            .into_iter()
            .find(|n| n.key.as_deref() == Some("term-editor"))
            .unwrap()
            .target;
        assert!(panel[1] >= ui::TITLEBAR && panel[1] + panel[3] <= 565.);
        press(&mut rt, Key::Text("Kayak Insurance".into()));
        press(&mut rt, Key::Enter);
        press(&mut rt, Key::Text("Find the duplicate order.".into()));
        rt.click("term-pair");
        press(&mut rt, Key::Escape);
        assert!(rt.find("term-title").is_some());
        rt.click("term-pair");
        rt.click("pair-decisions");
        rt.click("term-save");
        assert!(rt.state.editor.is_none());
        let selected = &rt.state.cards[rt.state.selection];
        assert_eq!(selected.title, "Kayak Insurance");
        assert_eq!(selected.prompt, "Find the duplicate order.");
        assert_eq!(selected.pair.as_deref(), Some("decisions"));
        let id = selected.id.clone();
        rt.click("save");
        rt.click("previous");
        press(&mut rt, Key::Command('k'));
        press(&mut rt, Key::Text("Kayak Insurance".into()));
        press(&mut rt, Key::Enter);
        assert_eq!(rt.state.cards[rt.state.selection].id, id);
        press(&mut rt, Key::Command('e'));
        rt.click("term-pair");
        rt.click("pair-simplify");
        rt.click("term-save");
        assert_eq!(
            rt.state.cards[rt.state.selection].pair.as_deref(),
            Some("simplify")
        );
        assert!(rt.state.saved.contains(&id));
        rt.click("edit-term");
        rt.click("term-delete");
        rt.click("term-keep");
        assert_eq!(rt.state.cards.len(), CARDS.len() + 1);
        rt.click("term-delete");
        rt.click("term-confirm-delete");
        assert!(rt.state.editor.is_none());
        assert_eq!(rt.state.cards.len(), CARDS.len());
        assert!(!rt.state.saved.contains(&id));
        assert!(rt.find("edit-term").is_none());
    }

    #[test]
    fn escape_preserves_the_draft_until_discard_is_confirmed() {
        let mut rt = app()
            .init(Book::default)
            .headless_runtime((860., 565.), Env::new(true, 1.));
        rt.frame(0.);
        rt.click("new-term");
        press(&mut rt, Key::Escape);
        assert!(rt.state.editor.is_none());
        rt.click("new-term");
        press(&mut rt, Key::Text("Glitter Emergency".into()));
        press(&mut rt, Key::Escape);
        assert!(rt.find("discard-draft").is_some());
        rt.click("keep-editing");
        assert!(rt.find("term-prompt").is_some());
        rt.click("term-prompt");
        press(&mut rt, Key::Text("Fix it".into()));
        rt.click("term-save");
        assert_eq!(
            rt.state.cards[rt.state.selection].title,
            "Glitter Emergency"
        );
        rt.click("edit-term");
        rt.click("term-cancel");
        assert!(rt.state.editor.is_none());
        rt.click("new-term");
        press(&mut rt, Key::Text("Never saved".into()));
        rt.click("term-cancel");
        rt.click("discard-term");
        assert!(rt.state.editor.is_none());
        assert_eq!(rt.state.cards.len(), CARDS.len() + 1);
    }

    fn scroll_reader(rt: &mut Runtime<Book>) {
        let height = rt.scroll_max_f64("page").unwrap().1;
        assert!(height > 0.);
        for _ in 0..(height / 240.).ceil() as usize + 3 {
            if rt.scroll_at_bottom("page") == Some(true) {
                break;
            }
            rt.wheel(545., 249., -350.);
            for _ in 0..10 {
                rt.frame(1. / 60.);
            }
        }
        for _ in 0..60 {
            rt.frame(1. / 60.);
        }
        assert_eq!(
            rt.scroll_at_bottom("page"),
            Some(true),
            "max {height}, position {:?}",
            rt.scroll_offset_f64("page")
        );
    }

    #[test]
    fn create_read_copy_and_edit_a_personal_skill() {
        let mut rt = app()
            .init(Book::default)
            .headless_runtime((860., 565.), Env::new(true, 1.));
        let clipboard = rune::clipboard::memory();
        rt.use_clipboard(&clipboard);
        rt.frame(0.);
        rt.click("new-skill");
        assert!(rt.find("skill-slug").is_some());
        press(&mut rt, Key::Text("The Inquisitor".into()));
        press(&mut rt, Key::Enter);
        let raw = "## Ask me\nWhich assumption ruins this plan?\n\n".repeat(24);
        press(&mut rt, Key::Text(raw.clone()));
        rt.click("term-save");
        assert!(rt.state.editor.is_none());
        assert_eq!(rt.state.shelf, Shelf::Skills);
        assert!(rt.find("Codex").is_none());
        rt.click("full-skill");
        assert_eq!(rt.state.full_skill.as_deref(), Some(raw.as_str()));
        assert!(rt.find("full-skill-text").is_some());
        assert!(rt.scroll_max_f64("page").unwrap().1 > 400.);
        scroll_reader(&mut rt);
        rt.click("copy");
        assert_eq!(clipboard.text().unwrap().as_str(), raw.as_str());
        rt.click("practice");
        assert!(rt.find("full-skill-text").is_none());
        rt.click("edit-skill");
        rt.click("skill-slug");
        press(&mut rt, Key::Text("grill-me".into()));
        rt.click("term-save");
        assert!(rt.find("Codex").is_some());
        rt.click("copy");
        assert!(clipboard.text().unwrap().starts_with("$grill-me "));
        rt.click("Terms");
        assert!(rt.find("full-skill").is_none());
        assert!(rt.find("full-skill-text").is_none());
    }

    #[test]
    #[ignore = "requires all eight installed shared skills"]
    fn installed_skills_scroll_and_copy_verbatim() {
        let mut rt = app()
            .init(Book::default)
            .headless_runtime((860., 565.), Env::new(true, 1.));
        let clipboard = rune::clipboard::memory();
        rt.use_clipboard(&clipboard);
        rt.frame(0.);
        rt.click("Skills");
        rt.click("full-skill");
        for card in CARDS.iter().filter(|c| c.shelf() == Shelf::Skills) {
            let path = std::path::PathBuf::from(std::env::var_os("HOME").unwrap())
                .join(".agents/skills")
                .join(&card.id)
                .join("SKILL.md");
            let raw = std::fs::read_to_string(path).unwrap();
            assert_eq!(rt.state.cards[rt.state.selection].id, card.id);
            assert_eq!(rt.state.full_skill.as_ref(), Some(&raw));
            assert!(rt.scroll_max_f64("page").unwrap().1 > 0.);
            scroll_reader(&mut rt);
            rt.click("copy");
            assert_eq!(clipboard.text().unwrap().as_str(), raw.as_str());
            rt.click("next");
        }
        rt.click("Terms");
        assert!(rt.state.full_skill.is_none());
    }

    #[test]
    fn warnings_survive_an_empty_shelf() {
        let mut rt = app()
            .init(Book::default)
            .headless_runtime((860., 565.), Env::new(true, 1.));
        rt.state.audio.save_failed = true;
        rt.state.audio.music_failed = true;
        rt.state.shelf = Shelf::Saved;
        rt.state.notice = "Bookmarks saved for this session only";
        rt.frame(0.);
        assert!(rt.find("audio-warning").is_some());
        assert!(rt.find("music-warning").is_some());
        assert!(rt.find("empty-message").is_some());
    }
}
