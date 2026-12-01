//! Apple Contacts, read through the Contacts framework and handed to the engine
//! (`nimbra_core::system_contacts`). Only macOS has them; elsewhere access reads as
//! restricted and there is nothing to read.
//!
//! Opt-in: nothing here runs until the user turns Apple Contacts on in Settings, and access
//! is only asked for then (`request_access`). What is read stays on this Mac.
//!
//! Nothing here touches GPUI. `request_access` and `observe_changes` call back off the
//! main thread as a rule, and `read_all` blocks, so callers run it on the background
//! executor and bring results back to the app through a channel.

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, PoisonError, RwLock};
use std::time::{Duration, Instant};

use nimbra_core::system_contacts::{
    Email, MAX_CONTACTS, MAX_EMAILS, MAX_THUMBNAIL, MAX_THUMBNAILS_BYTES,
};

pub use nimbra_core::system_contacts::{SystemBook, SystemContact};

/// The engine's book of Apple Contacts, once opened (`set_book`): what suggestions, search,
/// sender pictures and account pictures read from. Opened only while Apple Contacts is on,
/// so with it off nothing is read from it and nothing asks the Keychain for its key.
static BOOK: RwLock<Option<Arc<SystemBook>>> = RwLock::new(None);

/// The book of Apple Contacts, if it was opened. Memory only.
pub fn book() -> Option<Arc<SystemBook>> {
    BOOK.read().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Keeps `book` as the one everything reads from.
pub fn set_book(book: Arc<SystemBook>) {
    *BOOK.write().unwrap_or_else(PoisonError::into_inner) = Some(book);
}

/// The cards that match what is typed, best first, at most `limit`, for suggestions and
/// search: none while the book is not open. Memory only.
pub fn matches(query: &str, limit: usize) -> Vec<nimbra_core::system_contacts::Match> {
    book().map_or_else(Vec::new, |book| book.matches(query, limit))
}

/// The photo on the user's own card when it lists `address`, for an account's picture:
/// none while the book is not open. Blocking (disk).
pub fn my_photo(address: &str) -> Option<Vec<u8>> {
    book()?.my_photo(&[address.to_string()])
}

#[cfg(target_os = "macos")]
#[path = "system_contacts_macos.rs"]
mod platform;

#[cfg(not(target_os = "macos"))]
mod platform {
    use super::{Access, Signal, SystemContact};

    pub(super) fn status() -> Access {
        Access::Restricted
    }

    pub(super) fn request_access(done: impl FnOnce(Access) + Send + 'static) {
        done(Access::Restricted);
    }

    pub(super) fn read_all() -> anyhow::Result<Vec<SystemContact>> {
        Ok(Vec::new())
    }

    pub(super) struct Observer;

    pub(super) fn observe(_: Signal) -> Observer {
        Observer
    }

    pub(super) fn open_privacy_settings() {}
}

/// Whether Nimbra may read Contacts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    /// Never asked: `request_access` shows the system prompt.
    NotDetermined,
    Authorized,
    /// The user said no: only System Settings can change it (`open_privacy_settings`).
    Denied,
    /// Not allowed on this Mac (a device policy), or not available in this build.
    Restricted,
}

impl Access {
    /// Maps `CNAuthorizationStatus`. Limited access (an iOS subset) still reads what it
    /// allows, and a status a later system adds is treated as a refusal the user can review.
    fn from_status(raw: isize) -> Access {
        match raw {
            0 => Access::NotDetermined,
            1 => Access::Restricted,
            3 | 4 => Access::Authorized,
            _ => Access::Denied,
        }
    }
}

/// How long Contacts stays quiet before a change is reported, and the longest a stream of
/// changes can hold one back.
pub const SETTLE: Debounce = Debounce {
    quiet: Duration::from_secs(2),
    longest: Duration::from_secs(10),
};

/// Whether Nimbra may read Contacts now. Fast and safe on any thread.
pub fn status() -> Access {
    platform::status()
}

/// Asks for access (the system prompt shows only while `NotDetermined`) and calls `done`
/// with the access that follows, on any thread and possibly before this returns.
pub fn request_access(done: impl FnOnce(Access) + Send + 'static) {
    platform::request_access(done);
}

/// Every card with an address to write to, the user's own card marked, ready for
/// `SystemBook::set`. Blocks on disk for as long as Contacts takes, so never call it on
/// the main thread (it refuses to run there).
pub fn read_all() -> anyhow::Result<Vec<SystemContact>> {
    platform::read_all()
}

/// Calls `changed` on a background thread once Contacts has changed and settled
/// (`SETTLE`), until the returned watch is dropped.
pub fn observe_changes(changed: impl Fn() + Send + 'static) -> ChangeWatch {
    observe_with(SETTLE, changed)
}

/// Opens the Contacts list in System Settings › Privacy & Security.
pub fn open_privacy_settings() {
    platform::open_privacy_settings();
}

/// The Contacts privacy pane, in the order tried: the System Settings pane of macOS 13 and
/// later, then the System Preferences anchor older releases kept accepting.
const PRIVACY_CONTACTS: [&str; 2] = [
    "x-apple.systempreferences:com.apple.settings.PrivacySecurity.extension?Privacy_Contacts",
    "x-apple.systempreferences:com.apple.preference.security?Privacy_Contacts",
];

/// Watches Contacts for changes while it lives.
pub struct ChangeWatch {
    signal: Signal,
    _observer: platform::Observer,
}

impl Drop for ChangeWatch {
    fn drop(&mut self) {
        self.signal.close();
    }
}

fn observe_with(timing: Debounce, changed: impl Fn() + Send + 'static) -> ChangeWatch {
    let (events, received) = mpsc::channel();
    std::thread::Builder::new()
        .name("contacts-changes".into())
        .spawn(move || settle(&received, timing, changed))
        .ok();
    let signal = Signal(Arc::new(Mutex::new(Some(events))));
    ChangeWatch {
        _observer: platform::observe(signal.clone()),
        signal,
    }
}

/// The notification side of a watch: a ping per change until the watch closes it.
#[derive(Clone)]
pub(crate) struct Signal(Arc<Mutex<Option<Sender<()>>>>);

impl Signal {
    pub(crate) fn ping(&self) {
        if let Some(events) = &*self.0.lock().unwrap_or_else(PoisonError::into_inner) {
            events.send(()).ok();
        }
    }

    fn close(&self) {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).take();
    }
}

/// When a burst of changes is reported.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Debounce {
    pub quiet: Duration,
    pub longest: Duration,
}

impl Debounce {
    /// When a burst that began at `first` and was last heard at `last` is reported.
    fn due(self, first: Instant, last: Instant) -> Instant {
        (last + self.quiet).min(first + self.longest)
    }
}

/// Reports each settled burst of `events` until the sender is gone; a burst still
/// settling then is dropped with it.
fn settle(events: &Receiver<()>, timing: Debounce, changed: impl Fn()) {
    while events.recv().is_ok() {
        let first = Instant::now();
        let mut last = first;
        loop {
            let wait = timing
                .due(first, last)
                .saturating_duration_since(Instant::now());
            match events.recv_timeout(wait) {
                Ok(()) => last = Instant::now(),
                Err(RecvTimeoutError::Timeout) => break,
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
        changed();
    }
}

/// The longest name, organisation or label taken from a card, in characters.
const MAX_TEXT: usize = 256;

fn clip(text: String) -> String {
    match text.char_indices().nth(MAX_TEXT) {
        Some((end, _)) => text[..end].to_owned(),
        None => text,
    }
}

/// A label as the user sees it: the system's localized name for a built-in label such as
/// `_$!<Work>!$_`, else the label the user typed.
fn label_text(raw: Option<&str>, localized: Option<&str>) -> String {
    let localized = localized.map(str::trim).filter(|text| !text.is_empty());
    if let Some(text) = localized.filter(|text| built_in(text).is_none()) {
        return clip(text.to_owned());
    }
    let raw = raw.map(str::trim).unwrap_or_default();
    clip(built_in(raw).unwrap_or(raw).trim().to_owned())
}

fn built_in(label: &str) -> Option<&str> {
    label.strip_prefix("_$!<")?.strip_suffix(">!$_")
}

/// Adds an address of a card unless it is blank, repeated or one too many.
fn push_email(emails: &mut Vec<Email>, address: &str, label: String) {
    let address = address.trim();
    if emails.len() >= MAX_EMAILS
        || !address.contains('@')
        || emails
            .iter()
            .any(|e| e.address.eq_ignore_ascii_case(address))
    {
        return;
    }
    emails.push(Email {
        address: clip(address.to_owned()),
        label,
    });
}

/// Gathers the cards read, within the engine's limits so a huge address book never takes
/// more memory than the engine would keep.
struct Collector {
    contacts: Vec<SystemContact>,
    me: Option<SystemContact>,
    thumbnail_bytes: usize,
}

impl Collector {
    fn new(me: Option<SystemContact>) -> Collector {
        Collector {
            contacts: Vec::new(),
            me: me.filter(|card| !card.emails.is_empty()),
            thumbnail_bytes: 0,
        }
    }

    /// Whether a thumbnail of `bytes` is worth copying out of Contacts.
    fn wants_thumbnail(&self, bytes: usize) -> bool {
        bytes > 0
            && bytes <= MAX_THUMBNAIL
            && self.thumbnail_bytes.saturating_add(bytes) <= MAX_THUMBNAILS_BYTES
    }

    /// Takes a card unless it has no address. False once no more fit.
    fn add(&mut self, mut card: SystemContact) -> bool {
        if self.contacts.len() >= self.room() {
            return false;
        }
        if card.emails.is_empty() {
            return true;
        }
        if self
            .me
            .as_ref()
            .is_some_and(|me| me.identifier == card.identifier)
        {
            self.me = None;
            card.is_me = true;
        }
        self.count_thumbnail(&mut card);
        self.contacts.push(card);
        self.contacts.len() < self.room()
    }

    /// Whether no more cards fit.
    fn full(&self) -> bool {
        self.contacts.len() >= self.room()
    }

    /// Room for the cards read, keeping a place for the user's own card until it is seen.
    fn room(&self) -> usize {
        MAX_CONTACTS - usize::from(self.me.is_some())
    }

    fn count_thumbnail(&mut self, card: &mut SystemContact) {
        let bytes = card.thumbnail.as_ref().map_or(0, Vec::len);
        if card.thumbnail.is_some() && !self.wants_thumbnail(bytes) {
            card.thumbnail = None;
        }
        self.thumbnail_bytes += card.thumbnail.as_ref().map_or(0, Vec::len);
    }

    /// Whether an enumeration that returned `finished`, with `failed` set when Contacts gave
    /// an error, read what it should: one this collector stopped once full reports itself
    /// unfinished without an error.
    fn read_whole(&self, finished: bool, failed: bool) -> bool {
        finished || (!failed && self.full())
    }

    /// The cards, with the user's own card first if the enumeration never reached it.
    fn finish(mut self) -> Vec<SystemContact> {
        if let Some(mut me) = self.me.take() {
            me.is_me = true;
            self.count_thumbnail(&mut me);
            self.contacts.insert(0, me);
        }
        self.contacts
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn card(identifier: &str, emails: &[&str]) -> SystemContact {
        let mut card = SystemContact {
            identifier: identifier.into(),
            name: format!("Person {identifier}"),
            ..SystemContact::default()
        };
        for address in emails {
            push_email(&mut card.emails, address, String::new());
        }
        card
    }

    #[test]
    fn statuses_map_to_access() {
        assert_eq!(Access::from_status(0), Access::NotDetermined);
        assert_eq!(Access::from_status(1), Access::Restricted);
        assert_eq!(Access::from_status(2), Access::Denied);
        assert_eq!(Access::from_status(3), Access::Authorized);
        assert_eq!(Access::from_status(4), Access::Authorized);
        assert_eq!(Access::from_status(5), Access::Denied);
        assert_eq!(Access::from_status(-1), Access::Denied);
    }

    #[test]
    fn a_burst_is_due_after_quiet_but_never_past_the_longest_wait() {
        let timing = Debounce {
            quiet: Duration::from_secs(2),
            longest: Duration::from_secs(10),
        };
        let first = Instant::now();
        assert_eq!(timing.due(first, first), first + Duration::from_secs(2));
        let later = first + Duration::from_secs(5);
        assert_eq!(timing.due(first, later), later + Duration::from_secs(2));
        let much_later = first + Duration::from_secs(9);
        assert_eq!(
            timing.due(first, much_later),
            first + Duration::from_secs(10)
        );
    }

    #[test]
    fn a_burst_queued_at_once_is_reported_once() {
        let (events, received) = mpsc::channel();
        for _ in 0..3 {
            events.send(()).unwrap();
        }
        let (reported, reports) = mpsc::channel();
        let calls = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&calls);
        let worker = std::thread::spawn(move || {
            let timing = Debounce {
                quiet: Duration::ZERO,
                longest: Duration::from_secs(60),
            };
            settle(&received, timing, move || {
                counted.fetch_add(1, Ordering::SeqCst);
                reported.send(()).unwrap();
            });
        });
        reports.recv_timeout(Duration::from_secs(10)).unwrap();
        drop(events);
        worker.join().unwrap();
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn a_burst_still_settling_when_the_watch_ends_is_dropped() {
        let (events, received) = mpsc::channel();
        events.send(()).unwrap();
        events.send(()).unwrap();
        drop(events);
        let calls = AtomicUsize::new(0);
        settle(&received, SETTLE, || {
            calls.fetch_add(1, Ordering::SeqCst);
        });
        assert_eq!(calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn a_closed_signal_sends_nothing() {
        let (events, received) = mpsc::channel();
        let signal = Signal(Arc::new(Mutex::new(Some(events))));
        signal.ping();
        signal.clone().close();
        signal.ping();
        assert_eq!(received.try_iter().count(), 1);
        assert!(received.recv().is_err());
    }

    #[test]
    fn dropping_a_watch_ends_its_thread() {
        let (finished, done) = mpsc::channel::<()>();
        let watch = observe_with(SETTLE, move || {
            let _ = &finished;
        });
        drop(watch);
        assert_eq!(
            done.recv_timeout(Duration::from_secs(10)),
            Err(RecvTimeoutError::Disconnected)
        );
    }

    #[test]
    fn built_in_labels_read_as_the_system_names_them() {
        assert_eq!(label_text(Some("_$!<Work>!$_"), Some("work")), "work");
        assert_eq!(label_text(Some("_$!<Home>!$_"), Some("Privat")), "Privat");
        assert_eq!(label_text(Some("_$!<Other>!$_"), None), "Other");
        assert_eq!(
            label_text(Some("_$!<Other>!$_"), Some("_$!<Other>!$_")),
            "Other"
        );
        assert_eq!(label_text(Some("iCloud"), Some("iCloud")), "iCloud");
    }

    #[test]
    fn typed_labels_are_kept_and_missing_ones_are_blank() {
        assert_eq!(label_text(Some("  Club  "), Some("  ")), "Club");
        assert_eq!(label_text(None, None), "");
        assert_eq!(label_text(Some("_$!<>!$_"), None), "");
        assert_eq!(
            label_text(Some(&"x".repeat(1000)), None).chars().count(),
            MAX_TEXT
        );
        assert_eq!(
            label_text(Some(&"é".repeat(300)), None).chars().count(),
            MAX_TEXT
        );
    }

    #[test]
    fn addresses_are_trimmed_deduplicated_and_capped() {
        let mut emails = Vec::new();
        push_email(&mut emails, " ada@example.com ", "work".into());
        push_email(&mut emails, "ADA@example.com", "home".into());
        push_email(&mut emails, "", String::new());
        push_email(&mut emails, "not an address", String::new());
        assert_eq!(
            emails,
            [Email {
                address: "ada@example.com".into(),
                label: "work".into()
            }]
        );
        for n in 0..MAX_EMAILS * 2 {
            push_email(&mut emails, &format!("a{n}@example.com"), String::new());
        }
        assert_eq!(emails.len(), MAX_EMAILS);
    }

    #[test]
    fn cards_without_an_address_are_skipped() {
        let mut collector = Collector::new(None);
        assert!(collector.add(card("1", &[])));
        assert!(collector.add(card("2", &["b@example.com"])));
        let ids: Vec<_> = collector
            .finish()
            .into_iter()
            .map(|c| c.identifier)
            .collect();
        assert_eq!(ids, ["2"]);
    }

    #[test]
    fn the_own_card_is_marked_where_it_is_read() {
        let mut collector = Collector::new(Some(card("me", &["me@example.com"])));
        collector.add(card("1", &["a@example.com"]));
        collector.add(card("me", &["me@example.com"]));
        let cards = collector.finish();
        let marked: Vec<_> = cards
            .iter()
            .map(|c| (c.identifier.as_str(), c.is_me))
            .collect();
        assert_eq!(marked, [("1", false), ("me", true)]);
    }

    #[test]
    fn an_own_card_never_reached_goes_first() {
        let mut collector = Collector::new(Some(card("me", &["me@example.com"])));
        collector.add(card("1", &["a@example.com"]));
        let cards = collector.finish();
        assert_eq!(cards[0].identifier, "me");
        assert!(cards[0].is_me);
        assert_eq!(cards.len(), 2);
    }

    #[test]
    fn a_read_stopped_once_full_is_whole_and_an_error_never_is() {
        let mut collector = Collector::new(None);
        assert!(collector.read_whole(true, false));
        assert!(!collector.read_whole(false, false));
        while collector.add(card("1", &["a@example.com"])) {}
        assert!(collector.read_whole(false, false));
        assert!(!collector.read_whole(false, true));
    }

    #[test]
    fn an_own_card_without_an_address_is_left_out() {
        let collector = Collector::new(Some(card("me", &[])));
        assert!(collector.finish().is_empty());
    }

    #[test]
    fn reading_stops_at_the_engine_limit_with_room_for_the_own_card() {
        let mut collector = Collector::new(Some(card("me", &["me@example.com"])));
        let mut read = 0;
        while collector.add(card(&read.to_string(), &["a@example.com"])) {
            read += 1;
            assert!(read < MAX_CONTACTS, "never stopped");
        }
        assert!(!collector.add(card("late", &["late@example.com"])));
        let cards = collector.finish();
        assert_eq!(cards.len(), MAX_CONTACTS);
        assert!(cards[0].is_me);
    }

    #[test]
    fn thumbnails_too_large_or_past_the_total_are_left_out() {
        let mut collector = Collector::new(None);
        assert!(!collector.wants_thumbnail(0));
        assert!(!collector.wants_thumbnail(MAX_THUMBNAIL + 1));
        assert!(collector.wants_thumbnail(MAX_THUMBNAIL));
        let mut big = card("big", &["big@example.com"]);
        big.thumbnail = Some(vec![0; MAX_THUMBNAIL + 1]);
        collector.add(big);
        assert_eq!(collector.contacts[0].thumbnail, None);
        collector.thumbnail_bytes = MAX_THUMBNAILS_BYTES - 10;
        assert!(collector.wants_thumbnail(10));
        assert!(!collector.wants_thumbnail(11));
        let mut late = card("late", &["late@example.com"]);
        late.thumbnail = Some(vec![0; 11]);
        collector.add(late);
        assert_eq!(collector.contacts[1].thumbnail, None);
        assert_eq!(collector.thumbnail_bytes, MAX_THUMBNAILS_BYTES - 10);
    }

    #[test]
    fn the_engine_keeps_every_card_collected() {
        let mut collector = Collector::new(Some(card("me", &["me@example.com"])));
        let mut ada = card("1", &[" Ada@Example.com ", "ada@example.org"]);
        ada.emails[0].label = label_text(Some("_$!<Work>!$_"), Some("work"));
        ada.name = clip("Ada Lovelace ".repeat(100));
        collector.add(ada);
        collector.add(card("2", &[]));
        collector.add(card("3", &["b@example.com"]));
        let book = nimbra_core::system_contacts::SystemBook::open(Arc::new(
            nimbra_core::store::Store::temp(),
        ));
        let taken = book.set(collector.finish()).unwrap();
        assert_eq!((taken.contacts, taken.left_out), (3, 0));
        assert!(
            book.name_of("ada@example.com")
                .unwrap()
                .starts_with("Ada Lovelace")
        );
        assert!(book.name_of("me@example.com").is_some());
    }

    #[test]
    #[cfg(not(target_os = "macos"))]
    fn elsewhere_contacts_are_restricted_and_empty() {
        assert_eq!(status(), Access::Restricted);
        assert!(read_all().unwrap().is_empty());
        let (sent, got) = mpsc::channel();
        request_access(move |access| sent.send(access).unwrap());
        assert_eq!(
            got.recv_timeout(Duration::from_secs(10)),
            Ok(Access::Restricted)
        );
    }
}
