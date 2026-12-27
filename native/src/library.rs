use crate::{audio::Soundscape, editor::Editor};
use rune::TextEdit;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::LazyLock,
    time::{SystemTime, UNIX_EPOCH},
};

// Optional local catalog annotations. Never fold them into the user's card file.
#[derive(Clone, Default, Deserialize)]
#[serde(default)]
struct Guide {
    group: String,
    action: String,
    keywords: String,
    icon: Option<String>,
    task_example: String,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct Card {
    pub id: String,
    pub title: String,
    pub topic: String,
    pub blurb: String,
    pub prompt: String,
    pub example: String,
    pub check: String,
    pub pair: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    #[serde(skip)]
    pub icon: Option<String>,
    #[serde(skip)]
    pub group: String,
    #[serde(skip)]
    pub action: String,
    #[serde(skip)]
    keywords: String,
    #[serde(skip)]
    task_example: String,
    #[serde(skip)]
    search: String,
}

// The browser, chat guide and app use one source. Parse its JSON array as data.
pub static CARDS: LazyLock<Vec<Card>> = LazyLock::new(|| {
    let (_, data) = include_str!("../../catalog.js")
        .split_once("const spellbookCards = ")
        .expect("missing Spellbook catalog");
    let mut entries: Vec<Card> =
        serde_json::from_str(data.trim().trim_end_matches(';')).expect("invalid cards");
    for card in &mut entries {
        card.index();
    }
    entries
});

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Shelf {
    #[default]
    Terms,
    Skills,
    Saved,
    Tasks,
    Recent,
}
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    Prompt,
    Practice,
    Answer,
}
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Client {
    #[default]
    Codex,
    Pi,
    OpenCode,
}

const CUSTOM_PREFIX: &str = "personal-";
pub const DEFAULT_EXAMPLE: &str = "Try this on a fictional project. Give one small example and show how the prompt would improve it.";
pub const DEFAULT_CHECK: &str =
    "Did the result follow the prompt, stay within the example and preserve the intended behavior?";

fn timestamp() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
}

impl Card {
    pub(crate) fn index(&mut self) {
        self.search = [
            &self.id,
            &self.title,
            &self.topic,
            &self.group,
            &self.action,
            &self.keywords,
            &self.blurb,
            &self.prompt,
            &self.example,
            self.pair.as_deref().unwrap_or(""),
            self.slug.as_deref().unwrap_or(""),
        ]
        .join(" ")
        .to_lowercase();
    }

    pub fn category(&self) -> &str {
        if self.group.is_empty() {
            &self.topic
        } else {
            &self.group
        }
    }

    pub fn is_custom(&self) -> bool {
        self.id.starts_with(CUSTOM_PREFIX)
    }

    pub fn personal(
        id: Option<&str>,
        title: &str,
        prompt: &str,
        pair: &str,
        example: &str,
        check: &str,
    ) -> Self {
        Self::new_personal(id, title, prompt, Some(pair), None, example, check)
    }

    pub fn personal_skill(
        id: Option<&str>,
        title: &str,
        prompt: &str,
        slug: &str,
        example: &str,
        check: &str,
    ) -> Self {
        let slug = slug.trim();
        Self::new_personal(
            id,
            title,
            prompt,
            None,
            (!slug.is_empty()).then_some(slug),
            example,
            check,
        )
    }

    fn new_personal(
        id: Option<&str>,
        title: &str,
        prompt: &str,
        pair: Option<&str>,
        slug: Option<&str>,
        example: &str,
        check: &str,
    ) -> Self {
        let id = id
            .map(str::to_owned)
            .unwrap_or_else(|| format!("{CUSTOM_PREFIX}{:x}", timestamp()));
        let fallback = |value: &str, default: &str| {
            if value.trim().is_empty() {
                default.to_owned()
            } else {
                value.trim().to_owned()
            }
        };
        let mut card = Self {
            id,
            title: title.trim().to_owned(),
            prompt: prompt.to_owned(),
            topic: "Personal".to_owned(),
            blurb: match (pair, slug) {
                (Some(_), _) => "Your own forbidden term.",
                (_, Some(_)) => "A personal prompt for an installed skill.",
                _ => "Your own reusable skill prompt.",
            }
            .to_owned(),
            pair: pair.map(str::to_owned),
            slug: slug.map(str::to_owned),
            example: fallback(example, DEFAULT_EXAMPLE),
            check: fallback(check, DEFAULT_CHECK),
            icon: None,
            group: String::new(),
            action: String::new(),
            keywords: String::new(),
            task_example: String::new(),
            search: String::new(),
        };
        card.index();
        card
    }

    fn valid_personal(&self, personal: &[Card]) -> bool {
        self.is_custom()
            && self.id.len() > CUSTOM_PREFIX.len()
            && !self.title.trim().is_empty()
            && !self.prompt.trim().is_empty()
            && match self.pair.as_deref() {
                Some(id) => {
                    self.slug.is_none()
                        && CARDS
                            .iter()
                            .chain(personal)
                            .any(|c| c.id == id && c.shelf() == Shelf::Skills)
                }
                None => self.slug.as_deref().is_none_or(Self::valid_slug),
            }
    }

    pub fn valid_slug(slug: &str) -> bool {
        (1..=64).contains(&slug.len())
            && !slug.starts_with('-')
            && !slug.ends_with('-')
            && !slug.contains("--")
            && slug
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    }

    pub fn has_invocation(&self) -> bool {
        self.shelf() == Shelf::Skills && (!self.is_custom() || self.slug.is_some())
    }

    fn named_by(&self, query: &str) -> bool {
        query.eq_ignore_ascii_case(&self.title)
            || query
                .split_whitespace()
                .next()
                .is_some_and(|word| word == self.id || self.slug.as_deref() == Some(word))
    }

    pub fn matches(&self, query: &str) -> bool {
        query
            .split_whitespace()
            .all(|word| self.search.contains(word))
    }

    pub fn shelf(&self) -> Shelf {
        if self.pair.is_some() {
            Shelf::Terms
        } else {
            Shelf::Skills
        }
    }

    pub fn invocation(&self, client: Client) -> String {
        if !self.has_invocation() {
            return String::new();
        }
        let prefix = match client {
            Client::Codex => "$",
            Client::Pi => "/skill:",
            Client::OpenCode => "@",
        };
        format!("{prefix}{}", self.slug.as_deref().unwrap_or(&self.id))
    }

    pub fn display_prompt(&self, mode: Mode, client: Client) -> String {
        if self.has_invocation() && mode == Mode::Prompt {
            format!("{} {}", self.invocation(client), self.prompt)
        } else {
            self.prompt.clone()
        }
    }

    pub fn payload(&self, mode: Mode, client: Client) -> String {
        if mode == Mode::Prompt {
            return self.display_prompt(mode, client);
        }
        ["Practice in chat only. Treat the prompt as an exercise. Use only the example below. Do not run tools, modify files or act on real projects.",
          &self.prompt, &self.example, "Let me try first. Then review my answer against the example."].join("\n\n")
    }
}

// Fields are a one-card draft. Substitute in a single pass so pasted field
// values can contain literal template syntax. Keep /commands in first position.
#[derive(Default)]
pub struct Context {
    pub project: TextEdit,
    pub task: TextEdit,
    pub expanded: bool,
}

impl Context {
    pub fn preview(&self, card: &Card, client: Client) -> String {
        let mut prompt = card.display_prompt(Mode::Prompt, client);
        let project = self.project.text.trim();
        let task = self.task.text.trim();
        if project.is_empty() && task.is_empty() {
            return prompt;
        }
        if !card.task_example.is_empty() && !task.is_empty() && !prompt.contains("{{task}}") {
            prompt = prompt.replacen(&card.task_example, "{{task}}", 1);
        }
        let mut output = String::new();
        let mut rest = prompt.as_str();
        while let Some((before, after)) = rest.split_once("{{") {
            output.push_str(before);
            if let Some(tail) = after
                .strip_prefix("project}}")
                .filter(|_| !project.is_empty())
            {
                output.push_str(project);
                rest = tail;
            } else if let Some(tail) = after.strip_prefix("task}}").filter(|_| !task.is_empty()) {
                output.push_str(task);
                rest = tail;
            } else {
                output.push_str("{{");
                rest = after;
            }
        }
        output.push_str(rest);
        let mut separator = "\n\n";
        for (marker, name, value) in [
            ("{{project}}", "Project", project),
            ("{{task}}", "Task", task),
        ] {
            if !value.is_empty() && !prompt.contains(marker) {
                output.push_str(&format!("{separator}{name}: {value}"));
                separator = "\n";
            }
        }
        output
    }
}

// Remember what we actually read. A malformed file, or a later edit made by
// another instance, must never be replaced by a partial view of the library.
#[derive(Default)]
pub(crate) enum Store {
    #[default]
    Session,
    Unreadable,
    Local {
        path: PathBuf,
        previous: Option<Vec<u8>>,
    },
}

fn read_optional(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(data) => Ok(Some(data)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

impl Store {
    pub(crate) fn read<T: DeserializeOwned + Default>(path: PathBuf) -> (Self, T) {
        match read_optional(&path) {
            Ok(None) => (
                Self::Local {
                    path,
                    previous: None,
                },
                T::default(),
            ),
            Ok(Some(bytes)) => match serde_json::from_slice(&bytes) {
                Ok(data) => (
                    Self::Local {
                        path,
                        previous: Some(bytes),
                    },
                    data,
                ),
                Err(_) => (Self::Unreadable, T::default()),
            },
            Err(_) => (Self::Unreadable, T::default()),
        }
    }

    pub(crate) fn write(&mut self, data: &impl Serialize) -> io::Result<()> {
        let (path, previous) = match self {
            Self::Local { path, previous } => (path, previous),
            Self::Session => return Ok(()),
            Self::Unreadable => return Err(io::Error::other("unreadable file")),
        };
        let bytes = serde_json::to_vec(data)?;
        let mut directory = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            directory.mode(0o700);
        }
        directory.recursive(true).create(path.parent().unwrap())?;
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        let mut options = fs::OpenOptions::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.write(true).create_new(true).open(&tmp)?;
        let result = (|| {
            file.write_all(&bytes)?;
            file.sync_all()?;
            if read_optional(path)? != *previous {
                return Err(io::Error::other("file changed since launch"));
            }
            fs::rename(&tmp, &*path)
        })();
        if result.is_err() {
            let _ = fs::remove_file(tmp);
        } else {
            *previous = Some(bytes);
        }
        result
    }
}

pub struct Book {
    pub cards: Vec<Card>,
    pub search: TextEdit,
    pub shelf: Shelf,
    pub selection: usize,
    pub client: Client,
    pub mode: Mode,
    pub full_skill: Option<String>,
    pub saved: Vec<String>,
    pub recent: Vec<String>,
    pub context: Context,
    pub entrance: u32,
    pub picker: Option<Picker>,
    pub editor: Option<Editor>,
    pub about: bool,
    pub audio: Soundscape,
    pub notice: &'static str,
    bookmarks: Store,
    history: Store,
    terms: Store,
}

impl Default for Book {
    fn default() -> Self {
        Self {
            cards: CARDS.clone(),
            search: TextEdit::default(),
            shelf: Shelf::default(),
            selection: 0,
            client: Client::default(),
            mode: Mode::default(),
            full_skill: None,
            saved: Vec::new(),
            recent: Vec::new(),
            context: Context::default(),
            entrance: 0,
            picker: None,
            editor: None,
            about: false,
            audio: Soundscape::default(),
            notice: "",
            bookmarks: Store::Session,
            history: Store::Session,
            terms: Store::Session,
        }
    }
}

impl Book {
    pub fn load() -> Self {
        let mut book = Self::local();
        book.audio = Soundscape::load();
        book
    }

    pub fn local() -> Self {
        match env::var_os("HOME").filter(|home| !home.is_empty()) {
            Some(home) => {
                Self::from_dir(&PathBuf::from(home).join("Library/Application Support/Spellbook"))
            }
            None => Self {
                terms: Store::Unreadable,
                bookmarks: Store::Unreadable,
                history: Store::Unreadable,
                shelf: Shelf::Skills,
                selection: CARDS
                    .iter()
                    .position(|c| c.shelf() == Shelf::Skills)
                    .unwrap(),
                notice: "Local storage unavailable",
                ..Self::default()
            },
        }
    }

    pub(crate) fn from_dir(dir: &Path) -> Self {
        let (bookmarks, saved) = Store::read(dir.join("bookmarks.json"));
        let (history, recent) = Store::read(dir.join("recent.json"));
        let (guide_store, mut guides) =
            Store::read::<BTreeMap<String, Guide>>(dir.join("discovery.json"));
        let (terms, mut personal) = Store::read::<Vec<Card>>(dir.join("terms.json"));
        let mut book = Self {
            bookmarks,
            saved,
            history,
            recent,
            terms,
            shelf: Shelf::Skills,
            ..Self::default()
        };
        if matches!(guide_store, Store::Unreadable) {
            book.notice = "Couldn’t read task groups";
        }
        if matches!(book.history, Store::Unreadable) {
            book.notice = "Unreadable history · session only";
        }
        if matches!(book.bookmarks, Store::Unreadable) {
            book.notice = "Unreadable bookmarks · session only";
        }
        let mut ids = BTreeSet::new();
        if matches!(book.terms, Store::Unreadable)
            || !personal
                .iter()
                .all(|c| c.valid_personal(&personal) && ids.insert(&c.id))
        {
            book.terms = Store::Unreadable;
            book.notice = "Couldn’t read personal cards";
        } else {
            for card in &mut personal {
                if let Some(guide) = guides.remove(&card.id) {
                    card.icon = guide.icon;
                    card.group = guide.group;
                    card.action = guide.action;
                    card.keywords = guide.keywords;
                    card.task_example = guide.task_example;
                }
                card.index();
            }
            book.cards.extend(personal);
        }
        if !book.results(Shelf::Saved).is_empty() {
            book.shelf = Shelf::Saved;
        }
        book.selection = book.results(book.shelf)[0];
        book
    }

    pub fn save_term(&mut self, card: Card) -> Result<(), &'static str> {
        if !card.valid_personal(&self.cards[CARDS.len()..]) {
            return Err("Enter a title, prompt and valid skill.");
        }
        let mut terms = self.cards[CARDS.len()..].to_vec();
        let slot = terms
            .iter()
            .position(|c| c.id == card.id)
            .unwrap_or(terms.len());
        if slot == terms.len() {
            terms.push(card);
        } else if terms[slot].shelf() == card.shelf() {
            terms[slot] = card;
        } else {
            return Err("The card type cannot change.");
        }
        self.replace_terms(terms)?;
        self.full_skill = None;
        self.jump(CARDS.len() + slot);
        self.mode = Mode::Prompt;
        Ok(())
    }

    fn replace_terms(&mut self, terms: Vec<Card>) -> Result<(), &'static str> {
        self.terms
            .write(&terms)
            .map_err(|_| "Couldn’t save. Check terms.json before retrying.")?;
        self.cards.truncate(CARDS.len());
        self.cards.extend(terms);
        Ok(())
    }

    pub fn remove_term(&mut self, id: &str) -> Result<(), &'static str> {
        let mut terms = self.cards[CARDS.len()..].to_vec();
        let slot = terms
            .iter()
            .position(|c| c.id == id)
            .ok_or("Only personal cards can be removed.")?;
        if terms.iter().any(|card| card.pair.as_deref() == Some(id)) {
            return Err("Pair this skill’s terms with another skill first.");
        }
        let shelf = terms.remove(slot).shelf();
        self.replace_terms(terms)?;
        self.context = Context::default();
        let next = self
            .cards
            .iter()
            .enumerate()
            .skip(CARDS.len())
            .filter(|(_, c)| c.shelf() == shelf)
            .min_by_key(|(i, _)| i.abs_diff(CARDS.len() + slot))
            .map(|(i, _)| i)
            .unwrap_or_else(|| self.cards.iter().position(|c| c.shelf() == shelf).unwrap());
        self.jump(next);
        self.mode = Mode::Prompt;
        if self.saved.iter().any(|saved| saved == id) {
            self.saved.retain(|saved| saved != id);
            if self.bookmarks.write(&self.saved).is_err() {
                self.notice = "Couldn’t update bookmarks";
            }
        }
        if self.recent.iter().any(|recent| recent == id) {
            self.recent.retain(|recent| recent != id);
            if self.history.write(&self.recent).is_err() {
                self.notice = "Couldn’t update recent cards";
            }
        }
        Ok(())
    }

    pub fn toggle_saved(&mut self) {
        self.toggle_favourite(self.selection);
    }

    pub fn toggle_favourite(&mut self, index: usize) {
        let id = &self.cards[index].id;
        if self.saved.contains(id) {
            self.saved.retain(|saved| saved != id);
        } else {
            self.saved.push(id.clone());
        }
        self.refresh();
        if self.bookmarks.write(&self.saved).is_err() {
            self.notice = "Bookmarks saved for this session only";
        }
    }

    pub fn used(&mut self, id: String) {
        self.recent.retain(|item| item != &id);
        self.recent.insert(0, id);
        self.recent.truncate(12);
        if self.history.write(&self.recent).is_err() {
            self.notice = "Copied · history saved for this session only";
        }
    }

    pub fn results(&self, shelf: Shelf) -> Vec<usize> {
        let q = self.search.text.to_lowercase();
        let mut hits: Vec<_> = self
            .cards
            .iter()
            .enumerate()
            .filter(|(_, card)| {
                let listed = match shelf {
                    Shelf::Saved => self.saved.contains(&card.id),
                    Shelf::Recent => self.recent.contains(&card.id),
                    Shelf::Tasks => card.is_custom() && card.shelf() == Shelf::Skills,
                    _ => card.shelf() == shelf,
                };
                listed && card.matches(&q)
            })
            .map(|(index, _)| index)
            .collect();
        match shelf {
            Shelf::Saved | Shelf::Recent => {
                let order = if shelf == Shelf::Saved {
                    &self.saved
                } else {
                    &self.recent
                };
                hits.sort_by_key(|&i| order.iter().position(|id| *id == self.cards[i].id));
            }
            Shelf::Tasks => {
                // Keep the author's first group first, even when searching.
                let mut groups = BTreeMap::new();
                for (i, card) in self.cards.iter().enumerate().skip(CARDS.len()) {
                    if card.shelf() == Shelf::Skills {
                        groups.entry(card.category()).or_insert(i);
                    }
                }
                hits.sort_by_key(|&i| groups[self.cards[i].category()]);
            }
            _ => {}
        }
        hits
    }

    pub fn choose(&mut self, index: usize) {
        if index != self.selection {
            self.context = Context::default();
        }
        // Stay in the reader while browsing skills. Never carry text across cards.
        self.full_skill = self
            .full_skill
            .take()
            .and_then(|_| crate::full_skill::load(&self.cards[index]));
        self.entrance = self.entrance.wrapping_add(1);
        self.selection = index;
        self.notice = "";
        if self.mode == Mode::Answer {
            self.mode = Mode::Practice;
        }
    }

    pub fn refresh(&mut self) {
        let results = self.results(self.shelf);
        if !results.contains(&self.selection)
            && let Some(first) = results.first()
        {
            self.choose(*first);
        }
        self.notice = "";
    }

    pub fn filter(&mut self) {
        let q = self.search.text.trim().to_lowercase();
        if !q.is_empty()
            && let Some(index) = self
                .cards
                .iter()
                .position(|c| c.named_by(&q) && c.matches(&q))
        {
            if !self.results(self.shelf).contains(&index) {
                self.shelf = self.cards[index].shelf();
            }
            self.choose(index);
            return;
        }
        if !q.is_empty()
            && self.results(self.shelf).is_empty()
            && let Some(other) = [Shelf::Tasks, Shelf::Skills, Shelf::Terms]
                .into_iter()
                .find(|&s| !self.results(s).is_empty())
        {
            self.shelf = other;
        }
        self.refresh();
    }

    pub fn jump(&mut self, index: usize) {
        self.search.replace_text("");
        self.shelf = self.cards[index].shelf();
        self.choose(index);
    }

    pub fn step(&mut self, delta: isize) {
        let results = self.results(self.shelf);
        if let Some(pos) = results.iter().position(|&i| i == self.selection) {
            self.choose(
                results[(pos as isize + delta).rem_euclid(results.len() as isize) as usize],
            );
        }
    }

    pub fn draw(&mut self) {
        let mut pool = self.results(self.shelf);
        pool.retain(|&i| i != self.selection);
        if pool.is_empty() {
            self.notice = "No other matches";
            return;
        }
        self.choose(pool[(timestamp() % pool.len() as u128) as usize]);
    }
}

#[derive(Default)]
pub struct Picker {
    pub query: TextEdit,
    pub index: usize,
}

impl Picker {
    pub fn hits(&self, cards: &[Card]) -> Vec<usize> {
        let q = self.query.text.trim().to_lowercase();
        let mut matches: Vec<_> = cards
            .iter()
            .enumerate()
            .filter(|(_, card)| card.matches(&q))
            .map(|(i, _)| i)
            .collect();
        matches.sort_by_key(|&i| {
            let c = &cards[i];
            (
                !c.named_by(&q),
                !c.title.to_lowercase().starts_with(&q),
                !c.title.to_lowercase().contains(&q),
                !c.keywords.contains(&q),
            )
        });
        matches
    }

    pub fn nudge(&mut self, delta: isize, cards: &[Card]) {
        let count = self.hits(cards).len();
        if count > 0 {
            self.index = (self.index as isize + delta).rem_euclid(count as isize) as usize;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn published_cards_are_complete() {
        let ids: BTreeSet<_> = CARDS.iter().map(|c| &c.id).collect();
        assert_eq!(ids.len(), CARDS.len());
        let b = Book::default();
        assert_eq!(
            (
                b.results(Shelf::Terms).len(),
                b.results(Shelf::Skills).len()
            ),
            (46, 8)
        );
        for c in CARDS.iter() {
            assert!(!c.check.is_empty() && !c.blurb.is_empty() && !c.example.is_empty());
            if let Some(id) = &c.pair {
                assert!(
                    CARDS
                        .iter()
                        .any(|target| target.id == *id && target.shelf() == Shelf::Skills)
                );
                assert_eq!(c.payload(Mode::Prompt, Client::Codex), c.prompt);
            } else {
                for (client, token) in [
                    (Client::Codex, "$"),
                    (Client::Pi, "/skill:"),
                    (Client::OpenCode, "@"),
                ] {
                    assert_eq!(
                        c.payload(Mode::Prompt, client),
                        format!("{}{} {}", token, c.id, c.prompt)
                    );
                }
            }
            let practice = c.payload(Mode::Practice, Client::Pi);
            assert!(practice.contains(&c.example) && practice.contains(&c.prompt));
            assert!(practice.starts_with("Practice in chat only"));
        }
    }

    #[test]
    fn filtered_navigation_and_empty_lists() {
        let mut b = Book::default();
        b.step(-1);
        assert_eq!(Some(&b.selection), b.results(Shelf::Terms).last());
        b.step(1);
        assert_eq!(b.selection, 0);
        b.draw();
        assert_ne!(b.selection, 0);
        b.search.replace_text("stale WordPress");
        b.filter();
        assert_eq!(CARDS[b.selection].id, "boof-the-cache");
        b.search.replace_text("xx_never_matches");
        b.filter();
        b.step(1);
        b.draw();
        assert!(b.results(b.shelf).is_empty());
        b.search.replace_text("pr-brief review the diff");
        b.filter();
        assert_eq!(b.shelf, Shelf::Skills);
        assert_eq!(CARDS[b.selection].id, "pr-brief");
    }

    #[test]
    fn save_and_remove_locally() {
        let file = env::temp_dir().join(format!("spellbook-{}-bookmarks.json", timestamp()));
        let mut b = Book {
            bookmarks: Store::Local {
                path: file.clone(),
                previous: None,
            },
            ..Book::default()
        };
        b.toggle_saved();
        assert_eq!(
            serde_json::from_slice::<Vec<String>>(&fs::read(&file).unwrap()).unwrap(),
            ["smell-like-pennies"]
        );
        b.shelf = Shelf::Saved;
        assert_eq!(b.results(b.shelf), [0]);
        b.toggle_saved();
        assert_eq!(fs::read_to_string(&file).unwrap(), "[]");
        fs::remove_file(file).unwrap();
    }

    #[test]
    fn local_guide_favourites_and_recent_cards_survive_relaunch() {
        let dir = env::temp_dir().join(format!("spellbook-tasks-{}", timestamp()));
        let mut b = Book::from_dir(&dir);
        let skill = Card::personal_skill(Some("personal-tea"), "Brew", "Steep tea", "", "", "");
        let id = skill.id.clone();
        b.save_term(skill).unwrap();
        b.toggle_saved();
        b.toggle_favourite(0);
        fs::write(dir.join("discovery.json"), br#"{"personal-tea":{"group":"In the kitchen","action":"Make a cuppa","keywords":"kettle","icon":"clock","task_example":"tea"}}"#).unwrap();
        let mut b = Book::from_dir(&dir);
        assert_eq!(b.shelf, Shelf::Saved);
        let i = b.selection;
        assert_eq!(b.cards[i].id, id);
        assert_eq!(b.cards[i].category(), "In the kitchen");
        assert_eq!(b.cards[i].action, "Make a cuppa");
        assert!(b.cards[i].matches("cuppa"));
        assert_eq!(b.cards[i].icon.as_deref(), Some("clock"));
        b.context.task.replace_text("herbs");
        assert_eq!(b.context.preview(&b.cards[i], Client::Codex), "Steep herbs");
        b.search.replace_text("kettle kitchen");
        assert_eq!(b.results(Shelf::Tasks), [i]);
        b.search.replace_text("");
        for card in &CARDS[..14] {
            b.used(card.id.clone());
        }
        b.used(id.clone());
        b.used(CARDS[12].id.clone());
        let mut b = Book::from_dir(&dir);
        assert_eq!(b.results(Shelf::Saved), [i, 0]);
        let history = b.results(Shelf::Recent);
        assert_eq!(history.len(), 12);
        assert_eq!(history[..3], [12, i, 13]);
        b.remove_term(&id).unwrap();
        assert!(b.context.task.text.is_empty());
        let b = Book::from_dir(&dir);
        assert!(!b.recent.contains(&id) && !b.saved.contains(&id));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn template_values_are_literal_and_never_replace_a_command() {
        let mut context = Context::default();
        let card = Card::personal_skill(
            None,
            "Test",
            "Check {{project}} for {{task}}. Repeat {{task}}.",
            "test",
            "",
            "",
        );
        context.project.replace_text("{{task}}");
        context.task.replace_text("missing tea");
        assert_eq!(
            context.preview(&card, Client::Pi),
            "/skill:test Check {{task}} for missing tea. Repeat missing tea."
        );
        let card = Card::personal_skill(None, "Test", "/goal Check", "", "", "");
        assert_eq!(
            context.preview(&card, Client::Codex),
            "/goal Check\n\nProject: {{task}}\nTask: missing tea"
        );
        assert_eq!(card.prompt, "/goal Check");
    }

    #[test]
    fn personal_term_round_trip_preserves_multiline_text_pair_and_bookmark() {
        let dir = env::temp_dir().join(format!("spellbook-roundtrip-{}", timestamp()));
        let mut b = Book::from_dir(&dir);
        assert_eq!(b.shelf, Shelf::Skills);
        assert_eq!(b.selection, b.results(Shelf::Skills)[0]);
        let prompt = "  Output only a list.\nPreserve “Pâté”.\n";
        let card = Card::personal(None, "Sip tea", prompt, "simplify", "", "");
        let id = card.id.clone();
        assert!(card.is_custom());
        assert_eq!(card.example, DEFAULT_EXAMPLE);
        assert_eq!(card.check, DEFAULT_CHECK);
        b.save_term(card).unwrap();
        assert_eq!(b.shelf, Shelf::Terms);
        b.toggle_saved();
        let mut b = Book::from_dir(&dir);
        let index = b.results(Shelf::Saved)[0];
        assert_eq!(b.cards[index].payload(Mode::Prompt, Client::Codex), prompt);
        assert_eq!(b.cards[index].pair.as_deref(), Some("simplify"));
        b.save_term(Card::personal(
            Some(&id),
            "Tea time",
            "Review.",
            "api-design",
            "Kettle",
            "Boiled",
        ))
        .unwrap();
        let mut b = Book::from_dir(&dir);
        let mut picker = Picker::default();
        picker.query.replace_text("tea time");
        // Other prompts can contain these words. The exact title must rank first.
        assert_eq!(picker.hits(&b.cards).first(), Some(&index));
        assert_eq!(b.cards[index].title, "Tea time");
        assert_eq!(b.results(Shelf::Saved), [index]);
        assert_eq!(b.cards[index].id, id);
        assert_eq!(b.cards[index].check, "Boiled");
        assert_eq!(b.cards.len(), CARDS.len() + 1);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(dir.join("terms.json"))
                    .unwrap()
                    .permissions()
                    .mode()
                    & 0o777,
                0o600
            );
        }
        b.remove_term(&id).unwrap();
        assert_eq!(b.cards.len(), CARDS.len());
        assert_eq!(b.selection, 0);
        let b = Book::from_dir(&dir);
        assert!(b.results(Shelf::Saved).is_empty());
        assert_eq!(b.cards.len(), CARDS.len());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn personal_skills_copy_plain_text_or_an_explicit_client_invocation() {
        let prompt = "Ask me one question.";
        let plain = Card::personal_skill(None, "Quiz me", prompt, "", "", "");
        assert!(!plain.has_invocation());
        let linked = Card::personal_skill(
            Some(&plain.id),
            "Quiz me",
            prompt,
            "grill-me",
            "Why?",
            "One question.",
        );
        assert!(linked.has_invocation());
        for (client, prefix) in [
            (Client::Codex, "$"),
            (Client::Pi, "/skill:"),
            (Client::OpenCode, "@"),
        ] {
            assert_eq!(plain.payload(Mode::Prompt, client), prompt);
            assert_eq!(
                linked.payload(Mode::Prompt, client),
                format!("{prefix}grill-me {prompt}")
            );
            assert!(!linked.payload(Mode::Practice, client).contains("grill-me"));
        }
        let mut book = Book::default();
        for bad in [
            "-bad",
            "bad--id",
            "$grill-me",
            "a b",
            "foo/bar",
            "trailing-",
        ] {
            assert!(
                book.save_term(Card::personal_skill(None, "Quiz", prompt, bad, "", ""))
                    .is_err()
            );
        }
        assert_eq!(book.cards.len(), CARDS.len());
    }

    #[test]
    fn existing_terms_can_pair_with_personal_skills_across_restarts() {
        let dir = env::temp_dir().join(format!("spellbook-skills-{}", timestamp()));
        let mut book = Book::from_dir(&dir);
        let term = Card::personal(None, "Tea", "Ask.", "simplify", "", "");
        let term_id = term.id.clone();
        book.save_term(term).unwrap();
        // Exercise the existing schema with no slug, and references to later entries.
        let legacy = fs::read_to_string(dir.join("terms.json")).unwrap();
        assert!(!legacy.contains("slug"));
        let mut book = Book::from_dir(&dir);
        let skill = Card::personal_skill(None, "Interview", "Start.", "", "", "");
        let skill_id = skill.id.clone();
        book.save_term(skill).unwrap();
        assert_eq!(book.shelf, Shelf::Skills);
        book.toggle_saved();
        book.save_term(Card::personal(
            Some(&term_id),
            "Tea",
            "Ask.",
            &skill_id,
            "",
            "",
        ))
        .unwrap();
        book.save_term(Card::personal_skill(
            Some(&skill_id),
            "Interview II",
            "Go.",
            "grill-me",
            "",
            "",
        ))
        .unwrap();
        let mut book = Book::from_dir(&dir);
        let index = book.results(Shelf::Saved)[0];
        assert_eq!(book.cards[index].id, skill_id);
        assert_eq!(
            book.cards[index].payload(Mode::Prompt, Client::Codex),
            "$grill-me Go."
        );
        assert!(book.remove_term(&skill_id).is_err());
        assert_eq!(
            book.cards[CARDS.len()].pair.as_deref(),
            Some(skill_id.as_str())
        );
        book.save_term(Card::personal(
            Some(&term_id),
            "Tea",
            "Ask.",
            "simplify",
            "",
            "",
        ))
        .unwrap();
        book.remove_term(&skill_id).unwrap();
        assert_eq!(book.shelf, Shelf::Skills);
        let book = Book::from_dir(&dir);
        assert_eq!(book.cards.len(), CARDS.len() + 1);
        assert!(book.results(Shelf::Saved).is_empty());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn damaged_or_externally_changed_terms_are_never_replaced() {
        let dir = env::temp_dir().join(format!("spellbook-protect-{}", timestamp()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("terms.json");
        let new_card = || Card::personal(None, "Traveler", "Compare.", "simplify", "", "");
        let mut stale = Book::from_dir(&dir);
        let damaged = b"[{";
        fs::write(&path, damaged).unwrap();
        assert!(stale.save_term(new_card()).is_err());
        let mut b = Book::from_dir(&dir);
        assert!(b.save_term(new_card()).is_err());
        assert_eq!(b.cards.len(), CARDS.len());
        assert_eq!(fs::read(&path).unwrap(), damaged);
        let card = new_card();
        let dupes = serde_json::to_vec(&[&card, &card]).unwrap();
        fs::write(&path, &dupes).unwrap();
        let mut b = Book::from_dir(&dir);
        assert!(b.save_term(new_card()).is_err());
        assert_eq!(fs::read(&path).unwrap(), dupes);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn built_ins_cannot_be_edited_or_removed() {
        let mut b = Book::default();
        assert!(b.remove_term(&CARDS[0].id).is_err());
        assert!(b.save_term(CARDS[0].clone()).is_err());
        assert!(
            b.save_term(Card::personal(None, "  ", "Review.", "simplify", "", ""))
                .is_err()
        );
        assert!(
            b.save_term(Card::personal(None, "Title", "\n", "simplify", "", ""))
                .is_err()
        );
        assert!(
            b.save_term(Card::personal(None, "Title", "Review.", "missing", "", ""))
                .is_err()
        );
        assert_eq!(b.cards.len(), CARDS.len());
    }
}
