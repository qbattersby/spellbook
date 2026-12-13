//! Reachable from both the macOS app menu and the title-bar wordmark.
use crate::{
    audio::Cue,
    icons::icon,
    lettering,
    library::Book,
    seal,
    sky::ARCADE,
    ui::{
        LABEL, TITLEBAR, button, caption, clickable, ice, ink, muted, night, panel, rule, scroll,
        violet,
    },
};
use rune::{El, Gradient, Transition, Tx, col, el, row, spacer, text};

const CREDIT: &str = "https://battersby.ca/";

pub fn open(book: &mut Book, tx: &mut Tx) {
    if book.editor.is_some() || book.about {
        return;
    }
    book.picker = None;
    book.about = true;
    book.audio.cue(Cue::Open);
    tx.focus("about-close", true);
}

pub fn close(book: &mut Book, tx: &mut Tx) {
    book.about = false;
    tx.focus("about", true);
}

pub fn view() -> El {
    let banner = row()
        .w_full()
        .h(128.)
        .center_y()
        .px(28.)
        .radius(12.)
        .pixels(&ARCADE)
        .child(
            col()
                .gap(6.)
                .child(caption("ABOUT   /   FIELD NOTES", violet()))
                .child(
                    text("Spellbook")
                        .font(lettering::display(55.))
                        .role("heading")
                        .level(2)
                        .color(ink())
                        .text_gradient(Gradient::linear_deg(
                            105.,
                            [(0., ink()), (0.65, ice()), (1., violet())],
                        )),
                ),
        )
        .child(spacer())
        .child(seal::librarian(111.).key("librarian"))
        .child(el().w(44.));
    let mut story = col().key("story").w_full().gap(12.);
    for line in [
        "At 3:07 a.m. a tiny skull crawled out of the USB hub, dropped a warm penny on the desk and said, “Your checkout button works twice.”",
        "I told him the tests were green. He clicked twice. Two identical kayaks arrived on Thursday. I live nowhere near a lake.",
        "So I gave the little bastard a job. He keeps the skills in order, files the forbidden terms and rings a bell whenever you copy one. He’s on thin ice with the bell.",
        "Draw a card. Try the exercise. Write a spell of your own. If the skull ever says “ship it,” check how many kayaks are in the cart.",
    ] {
        story = story.child(
            text(line)
                .font(lettering::body(17., 23.))
                .color(ink())
                .w_full()
                .wrap()
                .selectable(true),
        );
    }
    let credit = clickable("author", "Visit Quinn Battersby at battersby.ca")
        .center_y()
        .gap(8.)
        .h(34.)
        .px(5.)
        .help(CREDIT)
        .child(
            text("Quinn Battersby")
                .font(lettering::inter(14., 610.))
                .color(ice()),
        )
        .child(text("battersby.ca").font(LABEL).color(muted()))
        .child(icon("external", 15., ice()))
        .on_press(|s: &mut Book, tx: &mut Tx| {
            if tx.open_url(CREDIT).is_err() {
                close(s, tx);
                s.notice = "Couldn’t open battersby.ca";
            }
        });
    let content = col()
        .w_full()
        .grow(1.)
        .min_h(0.)
        .px(21.)
        .py(14.)
        .gap(12.)
        .child(scroll("about-scroll").child(story))
        .child(rule())
        .child(
            row()
                .w_full()
                .center_y()
                .gap(6.)
                .child(icon("star", 15., violet()))
                .child(text("Bound by").font(LABEL).color(muted()))
                .child(credit)
                .child(spacer())
                .child(button("about-close", "Close").autofocus().on_press(close)),
        );
    let dialog = col()
        .key("about-dialog")
        .role("dialog")
        .label("About Spellbook")
        .w(680.)
        .h(496.)
        .padding(6.)
        .radius(17.)
        .fill(panel())
        .border(1., violet().alpha(0.54))
        .shadow(18., 48., night())
        .transition(Transition::scale(0.976).combined(Transition::opacity()))
        .modal_tx(true, close)
        .on_escape(close)
        .focus_return("about")
        .child(banner)
        .child(content);
    el().key("about-shade")
        .pin(Some(0.), Some(TITLEBAR), Some(0.), Some(0.))
        .center()
        .backdrop_blur(5.)
        .fill(night().alpha(0.70))
        .child(dialog)
}
