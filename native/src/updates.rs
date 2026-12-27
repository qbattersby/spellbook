//! Sparkle runs only inside the packaged Mac app. Keep CLI diagnostics,
//! headless tests and Cargo builds independent of the network and Keychain.
use crate::library::Book;
use objc2_foundation::{NSBundle, NSString};
use rune::Tx;
use std::sync::LazyLock;

#[cfg(feature = "updates")]
use spellbook_updater as sparkle;

pub static VERSION: LazyLock<String> = LazyLock::new(|| {
    let info = |key| {
        NSBundle::mainBundle()
            .objectForInfoDictionaryKey(&NSString::from_str(key))?
            .downcast_ref::<NSString>()
            .map(ToString::to_string)
    };
    match (info("CFBundleShortVersionString"), info("CFBundleVersion")) {
        (Some(version), Some(build)) => format!("Version {version} (Build {build})"),
        _ => format!("Version {} (local build)", env!("CARGO_PKG_VERSION")),
    }
});

pub fn start() {
    #[cfg(feature = "updates")]
    sparkle::start();
}

pub fn editing(_active: bool) {
    #[cfg(feature = "updates")]
    sparkle::editing(_active);
}

pub fn daily() -> Option<bool> {
    #[cfg(feature = "updates")]
    if sparkle::status() != 5 {
        return Some(sparkle::daily());
    }
    None
}

pub fn toggle_daily(_: &mut Book, _: &mut Tx) {
    #[cfg(feature = "updates")]
    if let Some(enabled) = daily() {
        sparkle::set_daily(!enabled);
    }
}

pub fn status() -> &'static str {
    #[cfg(feature = "updates")]
    return match sparkle::status() {
        0 => "",
        1 => "Checking…",
        2 => "You’re up to date",
        3 => "Update available",
        4 => "Check failed",
        _ => "Manual download",
    };
    #[cfg(not(feature = "updates"))]
    "Manual download"
}

pub fn check(book: &mut Book, tx: &mut Tx) {
    if let Some(editor) = &mut book.editor {
        editor.update_warning();
        return;
    }
    #[cfg(feature = "updates")]
    if daily().is_some() {
        sparkle::check();
        return;
    }
    browse(
        book,
        tx,
        "https://github.com/qbattersby/spellbook/releases/latest",
    );
}

pub fn notes(book: &mut Book, tx: &mut Tx) {
    browse(
        book,
        tx,
        concat!(
            "https://github.com/qbattersby/spellbook/releases/tag/v",
            env!("CARGO_PKG_VERSION")
        ),
    );
}

fn browse(book: &mut Book, tx: &mut Tx, url: &str) {
    if tx.open_url(url).is_err() {
        if book.about {
            crate::about::close(book, tx);
        }
        book.notice = "Couldn’t open GitHub Releases";
    }
}
