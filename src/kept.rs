//! The mail kept on this Mac: each account's encrypted mail database
//! (`nimbra_core::mailstore`). Mailboxes open from it, page through it (the network only
//! past what it holds), follow the change feed in every mailbox at once, keep what was
//! opened, answer search offline, and fill in older mail in the background, back as far
//! as Settings says.

use super::*;
use nimbra_core::listing;
use nimbra_core::mailstore::{self, Backfill, MailStore, Pace, Window};

/// How often what is kept is trimmed to the window and the budget while Nimbra runs.
const UPKEEP_EVERY: Duration = Duration::from_secs(24 * 60 * 60);

/// A page of the store's rows asked for at once while scrolling.
const KEPT_PAGE: usize = 50;

/// Whether the server asked to slow down (too many requests, or the quota used up), after
/// the engine's own tries.
pub(super) fn is_busy(error: &anyhow::Error) -> bool {
    error.is::<mail::RateLimited>()
}

/// Whether a failed check is kept quiet (tried again at the next check): whenever the
/// server only asked to slow down, also for one the user asked for (Reload). A rate limit
/// passes by itself; Nimbra waits it out rather than saying so.
pub(super) fn quiet_failure(busy: bool) -> bool {
    busy
}

/// Marks a next-page token as the store's cursor rather than a server's page token. A
/// control character, which no server token has.
const KEPT_MARK: &str = "\u{1}kept:";

/// The store's cursor, as kept among the next-page tokens.
pub(super) fn kept_token(cursor: &str) -> String {
    format!("{KEPT_MARK}{cursor}")
}

/// The store's cursor in a next-page token, when it is one.
pub(super) fn as_kept(token: &str) -> Option<&str> {
    token.strip_prefix(KEPT_MARK)
}

/// Where the page after a store page starts, as a next-page token: none at the end.
pub(super) fn next_token(more: bool, cursor: Option<String>) -> Option<String> {
    cursor.filter(|_| more).map(|cursor| kept_token(&cursor))
}

/// The labels a change adds and takes off, as the store keeps them, so every kept mailbox
/// shows it before the change feed confirms it.
pub(super) fn relabeling(
    change: mail::Change,
) -> (&'static [&'static str], &'static [&'static str]) {
    use mail::Change::*;
    match change {
        Archive => (&[], &["INBOX"]),
        Unarchive => (&["INBOX"], &[]),
        Trash => (&["TRASH"], &["INBOX"]),
        Untrash => (&["INBOX"], &["TRASH"]),
        Star => (&["STARRED"], &[]),
        Unstar => (&[], &["STARRED"]),
        MarkRead => (&[], &["UNREAD"]),
        MarkUnread => (&["UNREAD"], &[]),
        Spam => (&["SPAM"], &["INBOX"]),
        NotSpam => (&["INBOX"], &["SPAM"]),
    }
}

/// A row read from the store, ready to draw (and marked with its account when the list
/// mixes accounts).
pub(super) fn kept_mail(row: crate::data::Row, account: Option<&str>) -> Mail {
    let mut mail = Mail::from(row);
    if let Some(account) = account {
        mail.account = Some(account.to_string());
    }
    mail.refresh_time();
    mail
}

/// The window in effect, from the setting.
pub(super) fn window_of(settings: &crate::settings::Settings) -> Window {
    settings.keep_mail
}

/// The Settings hint under "Keep mail on this Mac for": how far the fill has come.
pub(super) fn fill_hint(progress: &mailstore::Progress) -> Option<String> {
    if progress.done {
        let oldest = progress.oldest_ms?;
        let date = chrono::DateTime::from_timestamp_millis(oldest)?
            .with_timezone(&chrono::Local)
            .format("%B %Y");
        return Some(format!("Kept through {date}"));
    }
    if progress.running && progress.threads > 0 {
        return Some(format!(
            "Filling in: {} threads so far",
            grouped(progress.threads)
        ));
    }
    None
}

/// 4120 as "4,120".
fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// One account's next page in every account's mailbox: its id, the token it was asked
/// from, and its rows with where the page after starts.
pub(super) type MoreOf = (String, String, anyhow::Result<(Vec<Mail>, Option<String>)>);

/// The next page of every account in every account's mailbox, put in the list (`pages`:
/// each account's next-page token, moved on). An answer for a page no longer next is left
/// out. The first error, if any.
pub(super) fn more_of_every(
    list: &mut Vec<Mail>,
    known: &HashSet<ThreadKey>,
    pages: &mut HashMap<String, String>,
    results: Vec<MoreOf>,
) -> Option<anyhow::Error> {
    let mut first_error = None;
    for (id, page, result) in results {
        if pages.get(&id) != Some(&page) {
            continue;
        }
        match result {
            Ok((rows, next)) => {
                match next {
                    Some(next) => pages.insert(id.clone(), next),
                    None => pages.remove(&id),
                };
                list.extend(rows.into_iter().filter(|mail| {
                    let thread = mail.id.clone().unwrap_or_default();
                    !known.contains(&(thread, id.clone()))
                }));
            }
            Err(error) => {
                first_error.get_or_insert(error);
            }
        }
    }
    listing::sort_newest_first(list);
    first_error
}

impl Nimbra {
    /// An account's kept mail, once its database is open.
    pub(super) fn db_of(&self, account: &str) -> Option<Arc<MailStore>> {
        self.dbs.get(account).cloned()
    }

    /// The label a mailbox of the account shown is kept under (`None` inside for one that
    /// is not a label), or `None` when the store does not keep it: a search, Snoozed,
    /// every account's, a label not known yet.
    pub(super) fn kept_label(&self, view: View) -> Option<Option<String>> {
        let label = match view {
            View::Label(index) => Some(self.labels.get(index)?.id.clone()),
            _ => None,
        };
        mailstore::stored_name(view, label.as_deref())?;
        Some(label)
    }

    /// Whether the open mailbox lists from the store.
    pub(super) fn lists_kept(&self, view: View) -> bool {
        self.kept_label(view).is_some() && self.dbs.contains_key(&self.account_id)
    }

    /// Opens an account's mail database (first time: brings in what the record store kept),
    /// keeps it to the window chosen in Settings and trims it to that window and the
    /// engine's contents budget (1 GB). Blocking (disk): off the main thread.
    pub(super) fn open_db(store: &crate::store::Store, window: Window) -> Option<Arc<MailStore>> {
        match MailStore::for_store(store) {
            Ok(db) => {
                // A new window prunes by itself.
                let trimmed = match db.window() {
                    Ok(kept) if kept == window => db.prune(),
                    _ => db.set_window(window),
                };
                if trimmed.is_err() {
                    eprintln!("nimbra: could not trim the kept mail");
                }
                Some(db)
            }
            Err(_) => {
                // Never the error's text: it could name a path with the account in it.
                eprintln!("nimbra: kept mail unavailable; listing from the server");
                None
            }
        }
    }

    /// An account's database is open: it is used from now on.
    pub(super) fn db_opened(
        &mut self,
        account: String,
        db: Arc<MailStore>,
        cx: &mut Context<Self>,
    ) {
        if !self.keeps(&account) {
            return;
        }
        self.dbs.insert(account, db);
        self.tend_fills(cx);
    }

    /// An account signed out or removed: its database and its fill are let go (the
    /// engine closes the database before its folder is removed). Let go off the main
    /// thread: the last hold on a database waits for the writes handed to it.
    pub(super) fn forget_db(&mut self, account: &str) {
        if let Some(fill) = self.fills.remove(account) {
            fill.stop();
        }
        if let Some(db) = self.dbs.remove(account) {
            std::thread::spawn(move || drop(db));
        }
    }

    /// Starts, pauses or resumes each account's background fill. It runs once a mailbox
    /// was checked from the store this session, and waits while a page is loading or a
    /// message is being sent, so it never stands in the way.
    pub(super) fn tend_fills(&mut self, _cx: &mut Context<Self>) {
        if !self.fill_ready {
            return;
        }
        let busy = self.loading_more || !self.sends.is_empty();
        let accounts: Vec<String> = self.dbs.keys().cloned().collect();
        self.fills.retain(|account, fill| {
            let keep = accounts.contains(account);
            if !keep {
                fill.stop();
            }
            keep
        });
        for account in accounts {
            let Some(client) = self.client_for(Some(&account)) else {
                continue;
            };
            let Some(db) = self.db_of(&account) else {
                continue;
            };
            let fill = self
                .fills
                .entry(account)
                .or_insert_with(|| Backfill::start(client, db, Pace::default()));
            if busy {
                fill.pause();
            } else {
                fill.resume();
            }
        }
    }

    /// A page of the list did not load. When the server asked to slow down, it is tried
    /// again quietly after a pause, longer each time (a rate limit passes), and never said.
    /// Any other failure is said at once.
    pub(super) fn page_failed(&mut self, view: View, error: anyhow::Error, cx: &mut Context<Self>) {
        let waits = is_busy(&error);
        self.page_failures += 1;
        // A rate limit: tried again quietly, waiting longer each time, never said.
        if waits {
            let wait = first_sync::busy_wait(self.page_failures);
            // Never the error's text: it is the server's.
            eprintln!(
                "nimbra: a page did not load; trying again in {} s",
                wait.as_secs()
            );
            // Held as loading meanwhile, so drawing does not ask at once, and the fills wait.
            self.loading_more = true;
            self.pause_fills();
            let generation = self.account_gen;
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(wait).await;
                this.update(cx, |this, cx| {
                    if this.account_gen == generation {
                        this.loading_more = false;
                        this.tend_fills(cx);
                        cx.notify(); // drawing asks again
                    }
                })
                .ok();
            })
            .detach();
            return;
        }
        self.page_failures = 0;
        self.more_failed.insert(view);
        self.fail(error, cx);
    }

    /// A check failed. One the server asked to slow down is tried again at the next check,
    /// without a word. Any other failure is said.
    pub(super) fn check_failed(
        &mut self,
        _shown: bool,
        error: anyhow::Error,
        cx: &mut Context<Self>,
    ) {
        let busy = is_busy(&error);
        if busy {
            self.check_failures += 1;
        }
        if quiet_failure(busy) {
            eprintln!("nimbra: the server asked to slow down; checking again next time");
            self.sync_owed = true;
            cx.notify();
            return;
        }
        self.check_failures = 0;
        self.fail(error, cx);
    }

    /// Holds every fill after the page under way (a page of the list is wanted).
    pub(super) fn pause_fills(&mut self) {
        for fill in self.fills.values() {
            fill.pause();
        }
    }

    /// Settings › Keep mail on this Mac for: the fills start again with the new window,
    /// and what is older goes.
    pub(super) fn set_keep_mail(&mut self, window: Window, cx: &mut Context<Self>) {
        if self.settings.keep_mail == window {
            return;
        }
        self.settings.keep_mail = window;
        self.save_settings(cx);
        // Each account's database keeps its window (shorter: what is older goes now), then
        // its fill starts again with it.
        for (_, fill) in self.fills.drain() {
            fill.stop();
        }
        let dbs: Vec<Arc<MailStore>> = self.dbs.values().cloned().collect();
        cx.spawn(async move |this, cx| {
            cx.background_spawn(async move {
                for db in dbs {
                    if db.set_window(window).is_err() {
                        eprintln!("nimbra: could not change how long mail is kept");
                    }
                }
            })
            .await;
            this.update(cx, |this, cx| {
                this.tend_fills(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    /// Trims every account's kept mail to the window and the contents budget.
    pub(super) fn prune_kept(&mut self, cx: &mut Context<Self>) {
        let dbs: Vec<Arc<MailStore>> = self.dbs.values().cloned().collect();
        cx.background_spawn(async move {
            for db in dbs {
                if db.prune().is_err() {
                    eprintln!("nimbra: could not trim the kept mail");
                }
            }
        })
        .detach();
    }

    /// Trims what is kept once a day while Nimbra stays open (it is trimmed at launch as
    /// each database opens).
    pub(super) fn watch_upkeep(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(UPKEEP_EVERY).await;
                if this.update(cx, |this, cx| this.prune_kept(cx)).is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    /// The fill's progress for Settings: the shown account's.
    pub(super) fn kept_hint(&self) -> Option<String> {
        fill_hint(&self.fills.get(&self.account_id)?.progress())
    }

    /// Quitting: the fills stop and what was handed to each database's writer is written.
    pub(super) fn close_kept(&mut self, deadline: std::time::Instant) {
        for (_, fill) in self.fills.drain() {
            fill.stop();
        }
        for db in self.dbs.values() {
            if !db.flush(deadline) {
                eprintln!("nimbra: some of the kept mail may not be saved");
            }
        }
    }

    /// A change made here, in every kept mailbox of its account at once. In the order
    /// made (the database's writer takes them in turn), without waiting.
    pub(super) fn relabel_kept(&self, account: &str, id: &str, change: mail::Change) {
        let Some(db) = self.db_of(account) else {
            return;
        };
        let (add, remove) = relabeling(change);
        let labels = |labels: &[&str]| labels.iter().map(|l| l.to_string()).collect();
        db.relabel_soon(id, labels(add), labels(remove));
    }

    /// A thread deleted for good (or gone from the server) leaves the store.
    pub(super) fn forget_kept(&self, account: &str, id: &str, cx: &mut Context<Self>) {
        let Some(db) = self.db_of(account) else {
            return;
        };
        let id = id.to_string();
        cx.background_spawn(async move {
            db.forget_thread(&id).ok();
        })
        .detach();
    }

    /// Keeps the messages of a thread just loaded, so it opens at once later, offline
    /// too. Without waiting.
    pub(super) fn keep_loaded(&self, account: &str, row: crate::data::Row) {
        if let Some(db) = self.db_of(account) {
            db.keep_content_soon(row);
        }
    }

    /// Checks one thread of `account` again in its kept mail (`mailstore::recheck`), when
    /// the server just said its row is out of date, then brings the open mailbox up to date
    /// if it shows that account's kept mail (its own, or every account's): a row the server
    /// no longer lists there goes.
    pub(super) fn recheck_kept(
        &mut self,
        account: &str,
        client: Arc<mail::Client>,
        thread_id: String,
        cx: &mut Context<Self>,
    ) {
        let Some(db) = self.db_of(account) else {
            return;
        };
        let account = account.to_string();
        let generation = self.account_gen;
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { mailstore::recheck(&*client, &db, &thread_id) })
                .await;
            this.update(cx, |this, cx| {
                if this.account_gen != generation {
                    return;
                }
                if result.is_err() {
                    // Never log subjects or addresses.
                    eprintln!("nimbra: a thread could not be checked again");
                    return;
                }
                let shown = this.mailbox.is_every()
                    || (account == this.account_id && this.lists_kept(this.mailbox));
                if shown {
                    this.refresh(cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// Brings the open mailbox up to date from its account's kept mail: the change feed
    /// applied to every kept mailbox at once (`mailstore::sync`), then its rows read again
    /// from the top, as deep as it is listed (a mailbox never listed is listed from the
    /// server and kept). False when the store does not keep it, so the caller asks the
    /// server as before.
    pub(super) fn refresh_stored(&mut self, cx: &mut Context<Self>) -> bool {
        let view = self.mailbox;
        let Some(label) = self.kept_label(view) else {
            return false;
        };
        let (Some(client), Some(db)) = (self.connection.clone(), self.db_of(&self.account_id))
        else {
            return false;
        };
        if self.fetching() {
            return true;
        }
        // The loading screen is only for a mailbox never listed before.
        if self.mails.is_empty() && !self.cache.contains_key(&view) {
            self.status = Status::Loading;
        }
        let check = self.checks.start(view, &self.query);
        let asked = Asked::now(self.changes_seen());
        // The account's address once a session per mailbox, as a first listing asks it.
        let first = !self.paged.contains(&view);
        let need_labels = self.labels.is_empty();
        let count = need_labels
            || self
                .counted
                .is_none_or(|at| !at.stands(self.changes_seen()));
        let known_ids = listing::count_ids(self.labels.iter().map(|l| l.id.as_str()));
        let depth = self.listed().len().clamp(listing::PAGE, 500);
        let generation = self.account_gen;
        let stamp = self.tally.stamp();
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = within(cx.background_executor(), async move {
                let email = if first {
                    Some(client.profile()?.0)
                } else {
                    None
                };
                let labels = need_labels.then(|| client.labels().unwrap_or_default());
                let ids = match &labels {
                    Some(labels) => listing::count_ids(labels.iter().map(|l| l.id.as_str())),
                    None => known_ids,
                };
                let wanted: &[String] = if count { &ids } else { &[] };
                let synced = mailstore::sync(&*client, &db, wanted)?;
                let page = mailstore::page(&*client, &db, view, label.as_deref(), None, depth)?;
                let counts = match synced.counts {
                    Some(counts) => counts,
                    None if count && (need_labels || page.fetched) => client.counts(&ids),
                    None => HashMap::new(),
                };
                let rows: Vec<Mail> = page
                    .rows
                    .into_iter()
                    .map(|row| kept_mail(row, None))
                    .collect();
                let changed = synced.changed.len() + synced.gone.len();
                anyhow::Ok((
                    email,
                    labels,
                    counts,
                    rows,
                    next_token(page.more, page.cursor),
                    changed,
                ))
            })
            .await;
            this.update(cx, |this, cx| {
                if this.account_gen != generation {
                    return;
                }
                let shown = this.shows_checking();
                if !this.finish_check(check, cx) {
                    return;
                }
                match result {
                    Ok((email, labels, counts, rows, next, changed)) => {
                        this.check_failures = 0;
                        this.checked.insert(this.record_for(view), asked);
                        this.paged.insert(view);
                        if !this.writes.any() {
                            this.shifted.remove(&view);
                        }
                        match next {
                            Some(next) => this.next_pages.insert(view, next),
                            None => this.next_pages.remove(&view),
                        };
                        this.take_counts(counts, stamp, asked);
                        if let Some(labels) = labels {
                            this.labels = labels;
                        }
                        // Count only; never log subjects or addresses.
                        eprintln!(
                            "nimbra: {view:?} from the kept mail ({changed} changed threads)"
                        );
                        match email {
                            Some(email) => this.show_inbox(email, rows, cx),
                            None => this.install(rows, cx),
                        }
                        this.fill_ready = true;
                        this.tend_fills(cx);
                        // A change seen while this was loading may have come after it.
                        this.keep_up(cx);
                    }
                    Err(error) => this.check_failed(shown, error, cx),
                }
            })
            .ok();
        })
        .detach();
        true
    }

    /// The next page of the open mailbox from the store (the server past what it holds),
    /// from its cursor. Rows already listed are not listed twice.
    pub(super) fn load_more_kept(&mut self, token: String, cx: &mut Context<Self>) -> bool {
        let Some(cursor) = as_kept(&token).map(str::to_string) else {
            return false;
        };
        let view = self.mailbox;
        let (Some(label), Some(db)) = (self.kept_label(view), self.db_of(&self.account_id)) else {
            return false;
        };
        let Some(client) = self.connection.clone() else {
            return false;
        };
        self.loading_more = true;
        self.pause_fills();
        cx.notify();
        let generation = self.account_gen;
        cx.spawn(async move |this, cx| {
            let result = within(cx.background_executor(), async move {
                let page = mailstore::page(
                    &*client,
                    &db,
                    view,
                    label.as_deref(),
                    Some(&cursor),
                    KEPT_PAGE,
                )?;
                let rows: Vec<Mail> = page
                    .rows
                    .into_iter()
                    .map(|row| kept_mail(row, None))
                    .collect();
                anyhow::Ok((rows, next_token(page.more, page.cursor)))
            })
            .await;
            this.update(cx, |this, cx| {
                if this.account_gen != generation {
                    return;
                }
                this.loading_more = false;
                this.tend_fills(cx);
                if this.mailbox != view {
                    cx.notify();
                    return;
                }
                if this.next_pages.get(&view) != Some(&token) {
                    cx.notify(); // drawing asks again, from where the next page starts now
                    return;
                }
                match result {
                    Ok((rows, next)) => {
                        this.page_failures = 0;
                        match next {
                            Some(next) => this.next_pages.insert(view, next),
                            None => this.next_pages.remove(&view),
                        };
                        let known: HashSet<String> =
                            this.mails.iter().filter_map(|m| m.id.clone()).collect();
                        let fresh: Vec<Mail> = rows
                            .into_iter()
                            .filter(|m| m.id.as_ref().is_none_or(|id| !known.contains(id)))
                            .collect();
                        this.done.extend(std::iter::repeat_n(false, fresh.len()));
                        this.mails.extend(fresh);
                        this.cache.insert(this.mailbox, this.listed());
                    }
                    Err(error) => this.page_failed(view, error, cx),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        true
    }

    /// The finder's results from every kept mail in scope, put in at their dates (`add_hits`):
    /// what was kept months ago is found offline too.
    pub(super) fn kept_hits(&mut self, query: &str, generation: u64, cx: &mut Context<Self>) {
        if search_words(query).is_empty() {
            return;
        }
        let scope = self.scope();
        let asked: Vec<(String, Arc<MailStore>)> = self
            .dbs
            .iter()
            .filter(|(id, _)| match &scope {
                Scope::All => true,
                Scope::Account(account) => *id == account,
            })
            .map(|(id, db)| (id.clone(), db.clone()))
            .collect();
        if asked.is_empty() {
            return;
        }
        self.finder_coming.kept = true;
        let shown = self.account_id.clone();
        let query = query.to_string();
        cx.spawn(async move |this, cx| {
            let found = cx
                .background_spawn(async move {
                    let mut mails: Vec<Mail> = Vec::new();
                    for (account, db) in asked {
                        let Ok(rows) = db.search(&query, FINDER_HITS) else {
                            continue;
                        };
                        let mark = (account != shown).then_some(account.as_str());
                        mails.extend(rows.into_iter().map(|row| kept_mail(row, mark)));
                    }
                    mails.sort_by_key(|mail| std::cmp::Reverse(mail.timestamp_ms));
                    mails
                })
                .await;
            this.update(cx, |this, cx| {
                if this.finder_gen != generation {
                    return;
                }
                this.finder_coming.kept = false;
                this.add_hits(found.iter().map(Hit::from_mail).collect());
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kept_cursor_is_told_apart_from_a_server_token() {
        let token = kept_token("1700000000000:42");
        assert_eq!(as_kept(&token), Some("1700000000000:42"));
        assert_eq!(as_kept("08123456789"), None);
        assert_eq!(as_kept(""), None);
    }

    #[test]
    fn there_is_a_next_page_only_when_there_is_more() {
        assert_eq!(
            next_token(true, Some("c".into()))
                .as_deref()
                .and_then(as_kept),
            Some("c")
        );
        assert_eq!(next_token(false, Some("c".into())), None);
        assert_eq!(next_token(true, None), None);
    }

    #[test]
    fn each_change_relabels_the_kept_thread_and_undo_reverses_it() {
        use mail::Change::*;
        for change in [
            Archive, Unarchive, Trash, Untrash, Star, Unstar, MarkRead, MarkUnread, Spam, NotSpam,
        ] {
            let (add, remove) = relabeling(change);
            assert!(!add.is_empty() || !remove.is_empty());
            assert!(add.iter().all(|l| !remove.contains(l)));
            if let Some(undo) = change.inverse() {
                let (undo_add, undo_remove) = relabeling(undo);
                assert_eq!(undo_add, remove, "{change:?}");
                assert_eq!(undo_remove, add, "{change:?}");
            }
        }
        assert_eq!(relabeling(MarkRead), (&[][..], &["UNREAD"][..]));
    }

    #[test]
    fn the_hint_says_how_far_the_fill_has_come() {
        let filling = mailstore::Progress {
            threads: 4120,
            running: true,
            ..Default::default()
        };
        assert_eq!(
            fill_hint(&filling).as_deref(),
            Some("Filling in: 4,120 threads so far")
        );
        let done = mailstore::Progress {
            threads: 9000,
            done: true,
            // Mid-March 2025, far from a month's edge in any time zone.
            oldest_ms: Some(1_742_000_000_000),
            ..Default::default()
        };
        assert_eq!(fill_hint(&done).as_deref(), Some("Kept through March 2025"));
        assert_eq!(fill_hint(&mailstore::Progress::default()), None);
    }

    #[test]
    fn a_rate_limit_is_never_said() {
        assert!(quiet_failure(true));
        // Any other failure: said, as before.
        assert!(!quiet_failure(false));
        assert!(is_busy(&anyhow::Error::new(mail::RateLimited)));
        // The words alone are not the server asking to slow down.
        assert!(!is_busy(&anyhow::anyhow!("too many requests")));
    }

    #[test]
    fn large_numbers_are_grouped_by_thousands() {
        assert_eq!(grouped(7), "7");
        assert_eq!(grouped(999), "999");
        assert_eq!(grouped(1000), "1,000");
        assert_eq!(grouped(1_234_567), "1,234,567");
    }

    fn row(id: &str, account: &str, timestamp_ms: i64) -> Mail {
        let mut row = crate::data::Row::from_summary(mail::Summary {
            id: id.into(),
            sender: String::new(),
            sender_address: String::new(),
            brand_domain: None,
            authenticity: mail::Authenticity::Unknown,
            subject: String::new(),
            snippet: String::new(),
            timestamp_ms,
            message_count: 1,
            unread: false,
            starred: false,
            labels: Vec::new(),
            message_labels: Vec::new(),
            senders: Vec::new(),
            has_attachments: None,
            people: Vec::new(),
        });
        row.account = Some(account.into());
        Mail::from(row)
    }

    #[test]
    fn every_accounts_next_pages_merge_newest_first_and_skip_what_is_listed() {
        let mut list = vec![row("a1", "a", 100)];
        let known: HashSet<ThreadKey> = [("a1".to_string(), "a".to_string())].into();
        let mut pages: HashMap<String, String> =
            [("a".into(), "pa".into()), ("b".into(), "pb".into())].into();
        let results = vec![
            (
                "a".to_string(),
                "pa".to_string(),
                Ok((vec![row("a1", "a", 100), row("a2", "a", 50)], None)),
            ),
            (
                "b".to_string(),
                "pb".to_string(),
                Ok((vec![row("b1", "b", 80)], Some("pb2".into()))),
            ),
        ];
        assert!(more_of_every(&mut list, &known, &mut pages, results).is_none());
        let ids: Vec<_> = list.iter().map(|m| m.id.clone().unwrap()).collect();
        assert_eq!(ids, ["a1", "b1", "a2"]);
        assert_eq!(pages.get("a"), None);
        assert_eq!(pages.get("b").map(String::as_str), Some("pb2"));
    }

    #[test]
    fn a_page_no_longer_next_is_left_out() {
        let mut list = Vec::new();
        let mut pages: HashMap<String, String> = [("a".into(), "now".into())].into();
        let results = vec![(
            "a".to_string(),
            "before".to_string(),
            Ok((vec![row("x", "a", 1)], None)),
        )];
        more_of_every(&mut list, &HashSet::new(), &mut pages, results);
        assert!(list.is_empty());
        assert_eq!(pages.get("a").map(String::as_str), Some("now"));
    }
}
