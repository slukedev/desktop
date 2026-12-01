//! What you do to a thread: done, trash, star, read and unread, snooze, delete for ever, and
//! undoing it. Also picking several threads to act on at once.

use super::*;

// A thread put away until later, kept with its account: the engine's, as both apps keep it.
pub(super) use nimbra_core::snooze::Snooze;

/// One choice in the snooze palette.
#[derive(Clone)]
pub(super) struct SnoozeChoice {
    pub(super) icon: &'static str,
    pub(super) label: String,
    pub(super) hint: String,
    pub(super) header: Option<&'static str>,
    pub(super) until_ms: i64,
    pub(super) no_reply: bool,
}

impl Nimbra {
    /// The thread left the undo history by itself (back with a newer message, or Gmail
    /// refused the change).
    pub(super) fn forget_cleared(&mut self, position: usize, cx: &mut Context<Self>) {
        // The Undo pill is for the last one: it must not undo the one before instead.
        if position + 1 == self.history.len() {
            self.close_undo(cx);
        }
        crate::listing::forget(&mut self.history, &mut self.history_groups, position);
    }

    /// The threads in these rows, by (thread id, account), for `delete_forever`.
    pub(super) fn delete_keys(&self, rows: &[usize]) -> Vec<(String, String)> {
        rows.iter()
            .filter_map(|i| {
                let mail = self.mails.get(*i)?;
                Some((mail.id.clone()?, self.account_of(mail).to_string()))
            })
            .collect()
    }

    /// Deletes threads for good (after a yes), each through its own account (every
    /// account's Trash mixes them). If the account shown's sign-in cannot do that yet, asks
    /// to give Nimbra that permission first; another account's is opened to do that.
    pub(super) fn delete_forever(&mut self, ids: Vec<(String, String)>, cx: &mut Context<Self>) {
        let mut by_account: Vec<(String, Arc<mail::Client>, Vec<String>)> = Vec::new();
        for (id, account) in &ids {
            match by_account.iter_mut().find(|(a, _, _)| a == account) {
                Some((_, _, list)) => list.push(id.clone()),
                None => {
                    let Some(client) = self.client_for(Some(account)) else {
                        continue; // not connected: left as it is
                    };
                    by_account.push((account.clone(), client, vec![id.clone()]));
                }
            }
        }
        if by_account.is_empty() {
            return;
        }
        // Out of the list now; there is no undo for this.
        for index in 0..self.mails.len() {
            let mail = &self.mails[index];
            let account = self.account_of(mail);
            if mail
                .id
                .as_ref()
                .is_some_and(|id| ids.iter().any(|(i, a)| i == id && a == account))
            {
                self.done[index] = true;
            }
        }
        // Asked from a message window, it need not be what is picked or shown here.
        self.picked.retain(|i| !self.done[*i]);
        if self.picked.len() < 2 {
            self.picked.clear();
        }
        let visible = self.visible();
        if !visible.contains(&self.selected) {
            self.selected = visible.first().copied().unwrap_or(0);
        }
        self.load_selected(cx);
        cx.notify();
        let working = self.writes.begin();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    let _working = working;
                    let mut deleted = 0;
                    for (account, client, list) in &by_account {
                        for id in list {
                            match client.delete_thread(id) {
                                // Already gone from the server: deleted all the same.
                                Err(error) if !mail::is_gone(&error) => {
                                    return Err((deleted, account.clone(), error));
                                }
                                _ => {}
                            }
                            deleted += 1;
                        }
                    }
                    Ok(deleted)
                })
                .await;
            this.update(cx, |this, cx| {
                match result {
                    Ok(deleted) => {
                        this.notice = Some(
                            format!(
                                "Deleted {deleted} conversation{} permanently.",
                                if deleted == 1 { "" } else { "s" }
                            )
                            .into(),
                        );
                        for (id, account) in &ids {
                            this.forget_kept(account, id, cx);
                        }
                        this.persist(cx);
                    }
                    Err((_, account, error)) => {
                        // Put back what was not deleted.
                        this.refresh(cx);
                        if !error.is::<gmail::NeedsFullAccess>() {
                            this.fail(error, cx);
                        } else if account == this.account_id {
                            let shown: Vec<(String, String)> =
                                ids.into_iter().filter(|(_, a)| *a == account).collect();
                            this.confirm = Some(Ask::GrantFullAccess(shown));
                        } else {
                            let email = this.email_of(&account).unwrap_or_default();
                            this.notice = Some(
                                format!(
                                    "To delete permanently from {email}, open that account and \
                                     delete there once."
                                )
                                .into(),
                            );
                        }
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// A click on a row: plain opens it, a double-click opens it in its own window; ⌘ adds or
    /// removes it from the picked rows; Shift picks everything from the open row to this one.
    pub(super) fn click_row(
        &mut self,
        i: usize,
        modifiers: gpui::Modifiers,
        clicks: usize,
        cx: &mut Context<Self>,
    ) {
        // A draft being saved does not open until its save is answered.
        if self.mails.get(i).is_some_and(|m| self.draft_saving(m)) {
            return;
        }
        // A row chosen: a thread asked for earlier does not take over when it is listed.
        self.open_when_listed = None;
        if clicks >= 2 && !modifiers.platform && !modifiers.shift && !modifiers.control {
            self.picked.clear();
            self.open(i);
            self.open_selected(cx);
            // A draft opens to be written, in a window of its own; any other thread to be
            // read there.
            if self.mailbox.base() == View::Drafts && !self.is_demo() {
                self.open_draft(i, true, cx);
            } else {
                self.open_message_window(i, cx);
            }
            return;
        }
        if modifiers.platform || modifiers.control {
            if self.picked.is_empty() && self.visible().contains(&self.selected) {
                self.picked.insert(self.selected);
            }
            if !self.picked.remove(&i) {
                self.picked.insert(i);
            }
            if self.picked.len() == 1 {
                let only = *self.picked.iter().next().unwrap_or(&i);
                self.picked.clear();
                self.open(only);
                self.open_selected(cx);
            }
        } else if modifiers.shift {
            let visible = self.visible();
            let (Some(a), Some(b)) = (
                visible.iter().position(|x| *x == self.selected),
                visible.iter().position(|x| *x == i),
            ) else {
                return;
            };
            self.picked = visible[a.min(b)..=a.max(b)].iter().copied().collect();
        } else {
            self.picked.clear();
            self.open(i);
            self.open_selected(cx);
        }
        cx.notify();
    }

    /// Takes every picked thread out of the list at once; one Undo brings them all back.
    fn remove_picked(&mut self, change: mail::Change, cx: &mut Context<Self>) {
        let targets = self.targets();
        if targets.is_empty() {
            return;
        }
        for &index in &targets {
            self.recount(index, change);
            self.done[index] = true;
            self.history.push(index);
            if let Some(id) = self.mails[index].id.clone() {
                self.removed_by.insert(id, change);
            }
            self.sync(index, change, true, cx);
        }
        self.history_groups.push(targets.len());
        self.undo_in_place = None;
        self.picked.clear();
        self.selected = self.visible().first().copied().unwrap_or(0);
        self.open_selected(cx);
        self.offer_undo(
            match change {
                mail::Change::Trash => "Moved to trash",
                mail::Change::Unarchive | mail::Change::NotSpam => "Moved to inbox",
                mail::Change::Spam => "Reported as spam",
                mail::Change::Untrash => "Restored",
                _ => "Marked done",
            },
            cx,
        );
        cx.notify();
    }

    /// The times offered when snoozing (`snooze::menu_times`), as the menu shows them.
    pub(super) fn snooze_choices() -> Vec<SnoozeChoice> {
        use nimbra_core::snooze::MenuTime;
        let label = |when: chrono::DateTime<chrono::Local>| {
            crate::when::local(when, crate::when::WEEKDAY_DAY_TIME)
        };
        nimbra_core::snooze::menu_times(chrono::Local::now())
            .into_iter()
            .map(|(kind, when)| {
                let (icon, name, header) = match kind {
                    MenuTime::LaterToday => ("clock", "Later today", Some("SNOOZE")),
                    MenuTime::InThreeHours => ("clock", "In three hours", Some("SNOOZE")),
                    MenuTime::TomorrowMorning => ("clock", "Tomorrow morning", None),
                    MenuTime::ThisWeekend => ("calendar", "This weekend", None),
                    MenuTime::NextWeek => ("calendar", "Next week", None),
                    MenuTime::NoReplyInThreeDays => {
                        ("bell", "Remind me if no reply in 3 days", Some("REMINDER"))
                    }
                    MenuTime::NoReplyInAWeek => ("bell", "Remind me if no reply in a week", None),
                };
                SnoozeChoice {
                    icon,
                    label: name.to_string(),
                    hint: label(when),
                    header,
                    until_ms: when.timestamp_millis(),
                    no_reply: kind.no_reply(),
                }
            })
            .collect()
    }

    /// Snoozes the open (or picked) threads: out of the inbox now, back at the chosen time,
    /// unread and with a notification. A reminder only comes back if nobody has replied.
    /// Each is kept with its own account (a thread snoozed from All inboxes may be another's).
    pub(super) fn snooze(&mut self, choice: SnoozeChoice, cx: &mut Context<Self>) {
        if self.connection.is_some() && self.store.is_none() {
            // It would leave the Inbox with nothing to bring it back.
            self.notice = Some(STORE_UNAVAILABLE.into());
            cx.notify();
            return;
        }
        let targets = self.targets();
        let mut new: Vec<(String, Snooze)> = Vec::new();
        for &index in &targets {
            let mail = &self.mails[index];
            if mail.id.is_none() {
                continue;
            }
            new.push((
                self.account_of(mail).to_string(),
                Snooze::new(&mail.row, choice.until_ms, choice.no_reply),
            ));
        }
        let owners: std::collections::BTreeSet<String> =
            new.iter().map(|(owner, _)| owner.clone()).collect();
        for owner in owners {
            let theirs: Vec<Snooze> = new
                .iter()
                .filter(|(o, _)| *o == owner)
                .map(|(_, snooze)| snooze.clone())
                .collect();
            // Its own account's list, or the shown one's until that one's store is open
            // (`refile_snoozes` moves it there then).
            let keeper = self.keeper_of(&owner);
            let kept_by = keeper.clone();
            self.change_snoozed_in(&keeper, move |list| put_owned(list, &kept_by, &theirs));
        }
        self.watch_schedule(cx);
        let said = if choice.no_reply {
            format!("I’ll bring it back on {} if nobody replies", choice.hint)
        } else {
            format!("Snoozed until {}", choice.hint)
        };
        if inbox_like(self.mailbox) {
            self.remove_selected(mail::Change::Archive, cx);
            // It left the inbox by being snoozed, not marked done: the Undo pill says so,
            // and Undo cancels the snooze.
            self.offer_undo(said, cx);
            cx.notify();
            return;
        } else {
            let resnoozed = matches!(self.mailbox.base(), View::Snoozed | View::Reminders);
            let mut in_place = Vec::new();
            for &index in &targets {
                // Snoozed from another mailbox: it still leaves the inbox, and stays listed
                // here, its inbox's unread count going down at once as Done's does.
                let inbox = self.mails[index].labels.iter().any(|l| l == "INBOX");
                if inbox {
                    self.recount(index, mail::Change::Archive);
                    self.mails[index].labels.retain(|l| l != "INBOX");
                    self.sync(index, mail::Change::Archive, false, cx);
                }
                if !resnoozed && let Some(id) = self.mails[index].id.clone() {
                    in_place.push(InPlace {
                        account: self.account_of(&self.mails[index]).to_string(),
                        id,
                        inbox,
                        mail: self.mails[index].clone(),
                    });
                }
                // Snoozed again from Snoozed or Reminders: the new time, or off to the other.
                if matches!(self.mailbox.base(), View::Snoozed | View::Reminders) {
                    if (self.mailbox.base() == View::Reminders) == choice.no_reply {
                        self.mails[index].time = snooze_time(choice.until_ms);
                    } else {
                        self.done[index] = true;
                    }
                }
            }
            self.picked.clear();
            if self.done.get(self.selected) == Some(&true) {
                self.selected = self.visible().first().copied().unwrap_or(0);
                self.open_selected(cx);
            }
            // Undo cancels the snooze and puts back in the inbox what was there.
            if !in_place.is_empty() {
                self.undo_in_place = Some(in_place);
                self.offer_undo(said, cx);
                cx.notify();
                return;
            }
        }
        self.notice = Some(format!("{said}.").into());
        cx.notify();
    }

    /// Undo for threads snoozed where they stay listed (`undo_in_place`): the snooze is
    /// cancelled, and each that was in its inbox goes back there.
    fn undo_snooze_in_place(&mut self, list: Vec<InPlace>, cx: &mut Context<Self>) {
        let threads: Vec<(String, String)> = list
            .iter()
            .map(|t| (t.account.clone(), t.id.clone()))
            .collect();
        self.forget_snoozes_of(&threads);
        self.watch_schedule(cx);
        for thread in list.into_iter().filter(|t| t.inbox) {
            let row = self.mails.iter().position(|m| {
                m.id.as_deref() == Some(thread.id.as_str()) && self.account_of(m) == thread.account
            });
            match row {
                Some(index) => {
                    if !self.mails[index].labels.iter().any(|l| l == "INBOX") {
                        self.recount(index, mail::Change::Unarchive);
                        self.mails[index].labels.push("INBOX".into());
                    }
                    self.sync(index, mail::Change::Unarchive, false, cx);
                }
                None => {
                    self.change_unlisted(
                        &thread.mail,
                        &thread.account,
                        mail::Change::Unarchive,
                        cx,
                    );
                }
            }
        }
        cx.notify();
    }

    /// Changes the snoozed list here and in the store, each as it is: saving this copy
    /// could undo what a background check just took out.
    fn change_snoozed(&mut self, change: impl Fn(&mut Vec<Snooze>) + Send + Sync + 'static) {
        change(&mut self.snoozed);
        if let Some(store) = &self.store {
            drop(store.update_soon(nimbra_core::snooze::LIST, move |kept| change(kept)));
        }
    }

    /// Whose list keeps `account`'s snoozes: its own, once its store is open; until then
    /// the shown account's, which brings them back all the same (each snooze names its
    /// account), and `refile_snoozes` moves them to their own list once that is open.
    pub(super) fn keeper_of(&self, account: &str) -> String {
        if account == self.account_id || self.other_stores.contains_key(account) {
            account.to_string()
        } else {
            self.account_id.clone()
        }
    }

    /// The same for the list `keeper` keeps: the shown account's as above, another's in its
    /// own store.
    fn change_snoozed_in(
        &mut self,
        keeper: &str,
        change: impl Fn(&mut Vec<Snooze>) + Send + Sync + 'static,
    ) {
        if keeper == self.account_id {
            self.change_snoozed(change);
            return;
        }
        let Some(store) = self.other_stores.get(keeper) else {
            return;
        };
        let (changes, list) = self.snoozed_away.entry(keeper.to_string()).or_default();
        *changes += 1;
        change(list);
        drop(store.update_soon(nimbra_core::snooze::LIST, move |kept| change(kept)));
        self.read_snoozed_elsewhere();
    }

    /// Snoozes kept in another account's list than their own (snoozed from All inboxes
    /// before their own account's store had opened, here or by an earlier version) move to
    /// their own list once its store is open. Called when a store opens.
    pub(super) fn refile_snoozes(&mut self) {
        let shown = self.account_id.clone();
        let mut lists: Vec<(String, Vec<Snooze>)> = Vec::new();
        if self.store.is_some() {
            lists.push((shown.clone(), self.snoozed.clone()));
        }
        for (keeper, (_, list)) in &self.snoozed_away {
            if *keeper != shown && self.other_stores.contains_key(keeper) {
                lists.push((keeper.clone(), list.clone()));
            }
        }
        let open = |account: &str| {
            (account == shown && self.store.is_some()) || self.other_stores.contains_key(account)
        };
        let moves: Vec<(String, Vec<(String, Snooze)>)> = lists
            .iter()
            .map(|(keeper, list)| (keeper.clone(), misfiled(list, keeper, open)))
            .filter(|(_, moving)| !moving.is_empty())
            .collect();
        for (keeper, moving) in moves {
            let owners: std::collections::BTreeSet<String> =
                moving.iter().map(|(owner, _)| owner.clone()).collect();
            for owner in owners {
                let theirs: Vec<Snooze> = moving
                    .iter()
                    .filter(|(o, _)| *o == owner)
                    .map(|(_, s)| s.clone())
                    .collect();
                let kept_by = owner.clone();
                self.change_snoozed_in(&owner, move |list| put_owned(list, &kept_by, &theirs));
            }
            let gone: Vec<(String, String)> = moving
                .into_iter()
                .map(|(owner, s)| (owner, s.thread_id))
                .collect();
            let kept_by = keeper.clone();
            self.change_snoozed_in(&keeper, move |list| {
                list.retain(|s| !gone.iter().any(|(a, id)| is_snooze_of(s, &kept_by, a, id)))
            });
        }
    }

    /// Takes another account's snoozed list as its store has it now, unless it was changed
    /// here meanwhile.
    pub(super) fn reread_snoozed_of(&mut self, account: String, cx: &mut Context<Self>) {
        let Some(store) = self.other_stores.get(&account).cloned() else {
            return;
        };
        let changes = self.snoozed_away.get(&account).map_or(0, |(n, _)| *n);
        cx.spawn(async move |this, cx| {
            let reading = store.clone();
            let list: Vec<Snooze> = cx
                .background_executor()
                .spawn(async move { reading.load(nimbra_core::snooze::LIST).unwrap_or_default() })
                .await;
            this.update(cx, |this, cx| {
                let same_store = this
                    .other_stores
                    .get(&account)
                    .is_some_and(|now| Arc::ptr_eq(now, &store));
                let unchanged = this.snoozed_away.get(&account).map_or(0, |(n, _)| *n) == changes;
                if same_store && unchanged {
                    this.snoozed_away.insert(account, (changes, list));
                    this.read_snoozed_elsewhere();
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Forgets the snoozes of these threads (account, thread id), whichever account's list
    /// keeps them: each thread's own, and any other that has one of them (snoozed from All
    /// inboxes before its store had opened). Only that account's: two accounts' threads can
    /// have the same id.
    pub(super) fn forget_snoozes_of(&mut self, threads: &[(String, String)]) {
        let shown = self.account_id.clone();
        let keepers: Vec<String> = std::iter::once(shown.clone())
            .chain(self.other_stores.keys().filter(|k| **k != shown).cloned())
            .collect();
        for keeper in keepers {
            let list: &[Snooze] = if keeper == shown {
                &self.snoozed
            } else {
                self.snoozed_away
                    .get(&keeper)
                    .map_or(&[], |(_, list)| list.as_slice())
            };
            // Its own account's list may have it although the copy here does not yet.
            let theirs: Vec<(String, String)> = threads
                .iter()
                .filter(|(account, id)| {
                    self.keeper_of(account) == keeper
                        || list.iter().any(|s| is_snooze_of(s, &keeper, account, id))
                })
                .cloned()
                .collect();
            if theirs.is_empty() {
                continue;
            }
            let kept_by = keeper.clone();
            self.change_snoozed_in(&keeper, move |list| {
                list.retain(|s| {
                    !theirs
                        .iter()
                        .any(|(account, id)| is_snooze_of(s, &kept_by, account, id))
                })
            });
        }
    }

    /// The shown account's snoozes (or reminders) as rows of Snoozed (or Reminders), with
    /// the time they come back where the time they arrived would be.
    pub(super) fn snoozed_rows(&mut self, reminders: bool) -> Vec<Mail> {
        let shown = self.account_id.as_str();
        let mut seen = std::collections::HashSet::new();
        // Every account's, each once: the shown account's list (with any other account's
        // kept there until its own store opens) and the other accounts' lists.
        self.snoozed
            .iter()
            .chain(&self.snoozed_elsewhere)
            .filter(|s| s.no_reply == reminders)
            .filter(|s| seen.insert((owner_of(s, shown).to_string(), s.thread_id.clone())))
            .map(|s| {
                let mut mail = Mail::from(s.mail.clone());
                mail.time = snooze_time(s.until_ms);
                mail
            })
            .collect()
    }

    /// The other signed-in accounts' snoozes, from their lists as last read, each marked
    /// with its account so its row acts there.
    pub(super) fn read_snoozed_elsewhere(&mut self) {
        let mut found = Vec::new();
        for account in self.other_stores.keys() {
            if *account == self.account_id || !self.others.contains_key(account) {
                continue;
            }
            let Some((_, list)) = self.snoozed_away.get(account) else {
                continue;
            };
            for snooze in list {
                // Its own, or another account's kept there (each names its account).
                let mut snooze = snooze.clone();
                snooze.mail.account.get_or_insert_with(|| account.clone());
                found.push(snooze);
            }
        }
        self.snoozed_elsewhere = found;
    }

    /// A reply came in while a thread was snoozed: it is back in the inbox by itself (as
    /// Gmail does), so it is not brought back again later. `fresh` is an inbox's listing.
    pub(super) fn unsnooze_answered(&mut self, fresh: &[Mail]) {
        let shown = self.account_id.as_str();
        // Every list kept here, by whose it is: a row matches only its own account's
        // snoozes, as two accounts' threads can have the same id.
        let lists: Vec<(&str, &[Snooze])> = std::iter::once((shown, self.snoozed.as_slice()))
            .chain(
                self.snoozed_away
                    .iter()
                    .filter(|(keeper, _)| keeper.as_str() != shown)
                    .map(|(keeper, (_, list))| (keeper.as_str(), list.as_slice())),
            )
            .collect();
        let answered: Vec<(String, String)> = fresh
            .iter()
            .filter_map(|mail| {
                let id = mail.id.as_ref()?;
                let account = self.account_of(mail);
                lists
                    .iter()
                    .any(|(keeper, list)| {
                        list.iter().any(|s| {
                            owner_of(s, keeper) == account
                                && nimbra_core::snooze::is_answered(s, &mail.row)
                        })
                    })
                    .then(|| (account.to_string(), id.clone()))
            })
            .collect();
        if !answered.is_empty() {
            self.forget_snoozes_of(&answered);
        }
    }

    /// Brings back snoozed threads whose time has come (checked with the send-later list).
    /// One that could not be woken (offline, the server refusing) is tried again later
    /// and later (`wake_backoff`), not at every check.
    pub(super) fn wake_due(&mut self, cx: &mut Context<Self>) {
        if self.connection.is_none() {
            return;
        }
        let now = chrono::Utc::now().timestamp_millis();
        let keeper = self.account_id.clone();
        let due: Vec<Snooze> = self
            .snoozed
            .iter()
            .filter(|s| s.until_ms <= now)
            .filter(|s| {
                let key = (s.thread_id.clone(), owner_of(s, &keeper).to_string());
                !self.waking.contains(&key)
                    && self
                        .wake_failures
                        .get(&key)
                        .is_none_or(|(_, again)| *again <= std::time::Instant::now())
            })
            .cloned()
            .collect();
        for item in due {
            let whose = owner_of(&item, &keeper).to_string();
            // Woken in its own account (a snooze set from All inboxes may be another one's).
            let Some(client) = self.client_for(Some(&whose)) else {
                continue;
            };
            let key = (item.thread_id.clone(), whose.clone());
            self.waking.insert(key.clone());
            let (keeper, store) = (keeper.clone(), self.store.clone());
            let working = self.writes.begin();
            cx.spawn(async move |this, cx| {
                let kept = item.clone();
                let (kept_by, account) = (keeper.clone(), whose.clone());
                let result = cx
                    .background_executor()
                    .spawn(async move {
                        let _working = working;
                        let woken = wake(&*client, &kept.thread_id, kept.since_ms, kept.no_reply);
                        // Out of its list here, whichever account is shown by now, once it
                        // is done with: only that snooze, of that account, at that time.
                        if woken.as_ref().map_or_else(mail::is_gone, |_| true)
                            && let Some(store) = &store
                            && store
                                .update(nimbra_core::snooze::LIST, |list: &mut Vec<Snooze>| {
                                    list.retain(|s| {
                                        !is_snooze_of(s, &kept_by, &account, &kept.thread_id)
                                            || s.until_ms != kept.until_ms
                                    })
                                })
                                .is_err()
                        {
                            eprintln!("nimbra: could not save the snoozed list");
                        }
                        woken
                    })
                    .await;
                this.update(cx, |this, cx| {
                    this.waking.remove(&key);
                    let done = match &result {
                        Ok(back) => {
                            if *back {
                                let title = if item.no_reply {
                                    "No reply yet"
                                } else {
                                    "Back from snooze"
                                };
                                // In its inbox at once, before the notification shows.
                                this.woke(&whose, &item, cx);
                                if this.settings.notifications {
                                    // Its own account's, as Archive and Open act on it there.
                                    crate::notify::show(
                                        &format!("acct:{whose}:{}", item.thread_id),
                                        title,
                                        &item.mail.subject,
                                        this.settings.notify_sound,
                                    );
                                }
                                this.notice = Some(
                                    format!("{title}: {}", short(&item.mail.subject, 50)).into(),
                                );
                                if inbox_like(this.mailbox)
                                    || matches!(
                                        this.mailbox.base(),
                                        View::Snoozed | View::Reminders
                                    )
                                {
                                    this.refresh(cx);
                                }
                            }
                            true
                        }
                        Err(error) => mail::is_gone(error),
                    };
                    if done {
                        this.wake_failures.remove(&key);
                        if this.account_id == keeper {
                            this.snoozed.retain(|s| {
                                !is_snooze_of(s, &keeper, &whose, &item.thread_id)
                                    || s.until_ms != item.until_ms
                            });
                        }
                    } else {
                        let failures = this.wake_failures.get(&key).map_or(0, |(n, _)| *n) + 1;
                        let again = std::time::Instant::now() + wake_backoff(failures);
                        this.wake_failures.insert(key, (failures, again));
                    }
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
    }

    /// A change to a thread the open mailbox's list does not have (a message window's,
    /// while the main window shows another list): sent by the thread's id and account, and
    /// shown at once in the mailboxes kept in memory (`reflect`). With no row, there is
    /// nothing for Undo to put back.
    pub(super) fn change_unlisted(
        &mut self,
        mail: &Mail,
        account: &str,
        change: mail::Change,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(id) = mail.id.clone() else {
            return false;
        };
        let Some(client) = self.client_for(Some(account)) else {
            self.notice = Some("This account is not connected right now.".into());
            cx.notify();
            return false;
        };
        self.recount_mail(mail, change);
        self.reflect(account, mail, change);
        let removed = matches!(
            change,
            mail::Change::Archive | mail::Change::Trash | mail::Change::Spam
        );
        self.sync_thread(client, account.to_string(), id, change, removed, cx);
        cx.notify();
        true
    }

    /// The same, for acting on it: it has to still be listed, or a notice says why not.
    /// Whatever a message window does starts here, not from `selected`, which is only what
    /// the main window shows.
    pub(super) fn row_to_act_on(
        &mut self,
        key: &str,
        account: &str,
        cx: &mut Context<Self>,
    ) -> Option<usize> {
        let row = self.row_of(key, account).filter(|i| !self.done[*i]);
        if row.is_none() {
            self.notice = Some("This conversation is no longer in the open mailbox.".into());
            cx.notify();
        }
        row
    }

    /// `U`, or "Mark as unread" in a menu: the open thread goes back to unread.
    pub(super) fn mark_unread(&mut self, cx: &mut Context<Self>) {
        self.menu = None;
        self.set_unread(self.selected, true, cx);
    }

    /// The toolbar button and `U`: flips the open thread between unread and read.
    pub(super) fn toggle_unread(&mut self, cx: &mut Context<Self>) {
        if self.in_scheduled() {
            return;
        }
        if self.picked.len() >= 2 {
            let targets = self.targets();
            let unread = !targets.iter().all(|i| self.mails[*i].unread);
            for index in targets {
                self.set_unread(index, unread, cx);
            }
            return;
        }
        let index = self.selected;
        if let Some(unread) = self.mails.get(index).map(|m| m.unread) {
            self.set_unread(index, !unread, cx);
        }
    }

    /// Moves the sidebar's counts (and the Dock badge) at once for `change` to the thread in
    /// this row, as its row moves, before Gmail's own numbers come back with the next check.
    /// Called before the row itself changes.
    pub(super) fn recount(&mut self, index: usize, change: mail::Change) {
        if let Some(mail) = self.mails.get(index).cloned() {
            self.recount_mail(&mail, change);
        }
    }

    /// The same for a thread by its row's copy, listed or not (a message window's).
    pub(super) fn recount_mail(&mut self, mail: &Mail, change: mail::Change) {
        let inbox = mail.labels.iter().any(|l| l == "INBOX")
            || (mail.labels.is_empty() && inbox_like(self.mailbox));
        let mut labels = mail.labels.clone();
        // Every row in Drafts is a draft, whatever its labels say.
        if self.mailbox.base() == View::Drafts && !labels.iter().any(|l| l == "DRAFT") {
            labels.push("DRAFT".into());
        }
        let moves = crate::tally::moves(&labels, mail.unread, inbox, change);
        let account = self.account_of(mail).to_string();
        self.shift_counts(&account, &moves);
    }

    /// Moves `account`'s counts by (label id, unread, total), in every place they are kept:
    /// `counts` for the account shown, the others' inbox number and the counts their last
    /// listing in every account's mailboxes found. A count asked for before this is older.
    pub(super) fn shift_counts(&mut self, account: &str, moves: &[(String, i32, i32)]) {
        if moves.is_empty() {
            return;
        }
        self.tally.touch(account);
        if account == self.account_id {
            for (label, unread, total) in moves {
                crate::tally::shift(&mut self.counts, label, *unread, *total);
            }
            return;
        }
        if let Some(count) = self.account_unread.get_mut(account) {
            for (_, unread, _) in moves.iter().filter(|(label, _, _)| label == "INBOX") {
                *count = count.saturating_add_signed(*unread);
            }
        }
        if let Some(counts) = self.account_counts.get_mut(account) {
            for (label, unread, total) in moves {
                crate::tally::shift(counts, label, *unread, *total);
            }
        }
    }

    /// Marks a thread read or unread, here and in Gmail.
    pub(super) fn set_unread(&mut self, index: usize, unread: bool, cx: &mut Context<Self>) {
        if index == self.selected {
            self.kept_unread = if unread {
                self.mails.get(index).and_then(|m| m.id.clone())
            } else {
                None
            };
        }
        if self.visible().contains(&index) && self.mails[index].unread != unread {
            let change = if unread {
                mail::Change::MarkUnread
            } else {
                mail::Change::MarkRead
            };
            self.recount(index, change);
            self.mails[index].unread = unread;
            self.sync(index, change, false, cx);
        }
        cx.notify();
    }

    pub(super) fn open_in_gmail(&mut self, cx: &mut Context<Self>) {
        self.menu = None;
        self.open_in_gmail_at(self.selected, cx);
    }

    /// Whether the thread in that row is a Gmail account's (so Gmail can open it), whichever
    /// account is shown: in All inboxes, threads are from every account.
    pub(super) fn gmail_at(&self, row: usize) -> bool {
        self.mails
            .get(row)
            .is_some_and(|mail| self.servers_of(self.account_of(mail)).is_none())
    }

    /// The thread in that row in Gmail, in the browser.
    pub(super) fn open_in_gmail_at(&mut self, row: usize, cx: &mut Context<Self>) {
        if self.in_scheduled() {
            return;
        }
        if !self.gmail_at(row) {
            return;
        }
        // Thread ids are validated as plain alphanumerics before they get here.
        if let Some(mail) = self.mails.get(row)
            && let Some(id) = mail.id.as_ref()
            && id.chars().all(|c| c.is_ascii_alphanumeric())
        {
            // In the browser's sign-in for the thread's own account, not just the first one.
            let account = self
                .email_of(self.account_of(mail))
                .filter(|email| {
                    email.chars().all(|c| {
                        c.is_ascii_alphanumeric() || matches!(c, '@' | '.' | '-' | '_' | '+')
                    })
                })
                .map(|email| {
                    format!(
                        "?authuser={}",
                        email.replace('@', "%40").replace('+', "%2B")
                    )
                })
                .unwrap_or_default();
            cx.open_url(&format!("https://mail.google.com/mail/{account}#all/{id}"));
        }
        cx.notify();
    }

    /// X: the open thread in or out of the picked ones.
    pub(super) fn pick_thread(&mut self, cx: &mut Context<Self>) {
        if self.palette || !self.visible().contains(&self.selected) {
            return;
        }
        if !self.picked.remove(&self.selected) {
            self.picked.insert(self.selected);
        }
        self.pick_end = None;
        cx.notify();
    }

    /// Shift with Up or Down: picks from the open thread to one further along.
    pub(super) fn pick_more(&mut self, delta: isize, cx: &mut Context<Self>) {
        if self.palette || self.pane == Pane::Sidebar {
            return;
        }
        let visible = self.visible();
        let Some(open) = visible.iter().position(|i| *i == self.selected) else {
            return;
        };
        let end = self
            .pick_end
            .filter(|end| self.picked.contains(end))
            .and_then(|end| visible.iter().position(|i| *i == end))
            .unwrap_or(open);
        let (end, picked) = keyboard::extend(open, end, delta, visible.len());
        self.picked = picked.into_iter().map(|p| visible[p]).collect();
        self.pick_end = Some(visible[end]);
        self.reveal_row.set(true);
        cx.notify();
    }

    /// `E`: archive from the inbox, or move back to the inbox from Done.
    pub(super) fn mark_done(&mut self, cx: &mut Context<Self>) {
        // A scheduled message is not a thread: Send now, Change time or Cancel schedule.
        if self.in_scheduled() {
            return;
        }
        let Some(change) = self.done_change() else {
            self.done_in_place(&self.targets(), cx);
            return;
        };
        if matches!(self.mailbox.base(), View::Snoozed | View::Reminders) {
            self.forget_snoozes(&self.targets());
        }
        self.remove_selected(change, cx);
    }

    /// Done from a message window. Whether it was done.
    pub(super) fn done_thread(&mut self, index: usize, cx: &mut Context<Self>) -> bool {
        if self.in_scheduled() {
            return false;
        }
        let Some(change) = self.done_change() else {
            return self.done_in_place(&[index], cx);
        };
        if matches!(self.mailbox.base(), View::Snoozed | View::Reminders) {
            self.forget_snoozes(&[index]);
        }
        self.remove_thread(index, change, cx);
        true
    }

    /// Done in a mailbox that also lists what is done (All Mail, Starred, a label, search
    /// results, every account's mailboxes): each of `rows` still in its inbox is archived in
    /// its own account and stays listed here. True when any was; otherwise a notice says
    /// they are done already.
    fn done_in_place(&mut self, rows: &[usize], cx: &mut Context<Self>) -> bool {
        let mut any = false;
        for &index in rows {
            let Some(mail) = self.mails.get(index) else {
                continue;
            };
            if !mail.labels.iter().any(|l| l == "INBOX") {
                continue;
            }
            self.recount(index, mail::Change::Archive);
            self.mails[index].labels.retain(|l| l != "INBOX");
            self.sync(index, mail::Change::Archive, false, cx);
            any = true;
        }
        self.notice = Some(if any {
            "Marked done.".into()
        } else if rows.len() > 1 {
            "These conversations are done already.".into()
        } else {
            "This conversation is done already.".into()
        });
        cx.notify();
        any
    }

    /// Whether Done does something to row `index`: the open mailbox has a meaning for it
    /// (`done_change`), or the thread is still in its inbox (`done_in_place`).
    pub(super) fn can_mark_done(&self, index: usize) -> bool {
        self.done_change().is_some()
            || self
                .mails
                .get(index)
                .is_some_and(|m| m.labels.iter().any(|l| l == "INBOX"))
    }

    /// What Done does in the open mailbox.
    pub(super) fn done_change(&self) -> Option<mail::Change> {
        Some(match self.mailbox.base() {
            view if inbox_like(view) => mail::Change::Archive,
            View::Done => mail::Change::Unarchive,
            View::Spam => mail::Change::NotSpam,
            View::Trash => mail::Change::Untrash,
            // Back to the inbox now, instead of at the snooze time.
            View::Snoozed | View::Reminders => mail::Change::Unarchive,
            _ => return None,
        })
    }

    fn forget_snoozes(&mut self, rows: &[usize]) {
        let threads: Vec<(String, String)> = rows
            .iter()
            .filter_map(|i| {
                let mail = &self.mails[*i];
                Some((self.account_of(mail).to_string(), mail.id.clone()?))
            })
            .collect();
        self.forget_snoozes_of(&threads);
    }

    /// Trash from a message window (in Trash: asks before deleting forever). Whether it
    /// was taken on.
    pub(super) fn trash_thread(&mut self, index: usize, cx: &mut Context<Self>) -> bool {
        if self.in_scheduled() {
            return false;
        }
        if self.mailbox.base() != View::Trash {
            self.remove_thread(index, mail::Change::Trash, cx);
            return true;
        }
        let ids = self.delete_keys(&[index]);
        if ids.is_empty() {
            return false;
        }
        self.confirm = Some(Ask::DeleteForever(ids));
        cx.notify();
        true
    }

    /// Moves the open thread to Gmail's trash (kept for 30 days, and undoable with `Z`).
    /// Moves the open (or picked) threads to Trash; in Trash itself, offers to delete them
    /// permanently.
    pub(super) fn trash(&mut self, cx: &mut Context<Self>) {
        // In Scheduled, the trash key cancels the schedule (the draft stays in Drafts).
        if self.in_scheduled() {
            self.cancel_schedule(cx);
            return;
        }
        if self.mailbox.base() == View::Trash {
            let ids = self.delete_keys(&self.targets());
            if !ids.is_empty() {
                self.confirm = Some(Ask::DeleteForever(ids));
                cx.notify();
            }
            return;
        }
        self.remove_selected(mail::Change::Trash, cx);
    }

    /// Takes the open thread out of the list and applies `change` to it in Gmail.
    pub(super) fn remove_selected(&mut self, change: mail::Change, cx: &mut Context<Self>) {
        if self.in_scheduled() {
            return;
        }
        if self.picked.len() >= 2 {
            self.remove_picked(change, cx);
            return;
        }
        self.picked.clear();
        if !self.visible().contains(&self.selected) {
            return;
        }
        self.remove_row(self.selected, change, cx);
        self.open_selected(cx);
    }

    /// The same from a message window. The main window keeps what it shows and what is
    /// picked; only if it showed this thread does it move on, and the thread it moves to is
    /// not marked read, as nobody opened it.
    pub(super) fn remove_thread(
        &mut self,
        index: usize,
        change: mail::Change,
        cx: &mut Context<Self>,
    ) {
        let shown = index == self.selected;
        self.remove_row(index, change, cx);
        if shown {
            self.load_selected(cx);
        }
    }

    /// Takes one thread off the list and sends the change. Opens nothing.
    fn remove_row(&mut self, index: usize, change: mail::Change, cx: &mut Context<Self>) {
        let visible = self.visible();
        self.recount(index, change);
        self.done[index] = true;
        self.history.push(index);
        self.history_groups.push(1);
        self.undo_in_place = None;
        if let Some(id) = self.mails[index].id.clone() {
            self.removed_by.insert(id, change);
        }
        if index == self.selected
            && let Some(pos) = visible.iter().position(|i| *i == index)
            && let Some(next) = visible
                .get(pos + 1)
                .or(pos.checked_sub(1).map(|p| &visible[p]))
        {
            self.selected = *next;
        }
        self.picked.remove(&index);
        if self.picked.len() < 2 {
            self.picked.clear();
        }
        self.sync(index, change, true, cx);
        self.offer_undo(
            match change {
                mail::Change::Trash => "Moved to trash",
                mail::Change::Unarchive | mail::Change::NotSpam => "Moved to inbox",
                mail::Change::Spam => "Reported as spam",
                mail::Change::Untrash => "Restored",
                _ => "Marked done",
            },
            cx,
        );
        cx.notify();
    }

    /// The message being sent or the discarded draft that `Z` would bring back.
    fn held_back(&self) -> Option<u64> {
        if self.compose.is_some() {
            return None;
        }
        self.parked
            .iter()
            .rev()
            .find(|(kind, _)| matches!(kind, Parked::Sending | Parked::Discarded))
            .map(|(_, c)| c.serial)
    }

    /// Pressing `Z` in the main window now would bring something back.
    pub(super) fn can_undo(&self) -> bool {
        // With the composer in this window, Z is a letter.
        let typing = self.compose.is_some() && self.compose_host.is_none();
        !typing
            && (self.held_back().is_some()
                || self.undo_unscheduled.is_some()
                || self.undo_in_place.is_some()
                || !self.history.is_empty())
    }

    /// `Z`: brings back the last thread that was archived, moved or trashed.
    pub(super) fn undo(&mut self, cx: &mut Context<Self>) {
        // A schedule just cancelled is scheduled again.
        if self.held_back().is_none() && self.undo_cancel_schedule(cx) {
            self.close_undo(cx);
            return;
        }
        self.close_undo(cx);
        // A message being sent or a discarded draft comes back first.
        if let Some(serial) = self.held_back() {
            if let Some(at) = self.sends.iter().position(|j| j.composer == Some(serial)) {
                self.sends.remove(at).forget();
            }
            if let Some(composer) = self.composer_mut(serial) {
                composer.error = None;
            }
            self.unpark(serial, cx);
            return;
        }
        // Threads snoozed where they stay listed: the snooze is cancelled.
        if let Some(list) = self.undo_in_place.take() {
            self.undo_snooze_in_place(list, cx);
            return;
        }
        // A batch (several threads at once) comes back together.
        let group = self
            .history_groups
            .pop()
            .unwrap_or(1)
            .clamp(1, self.history.len().max(1));
        for _ in 1..group {
            if let Some(index) = self.history.pop() {
                self.undo_one(index, cx);
            }
        }
        let Some(index) = self.history.pop() else {
            return;
        };
        self.undo_one(index, cx);
        self.selected = index;
        self.load_selected(cx);
        cx.notify();
    }

    /// Puts one removed thread back.
    fn undo_one(&mut self, index: usize, cx: &mut Context<Self>) {
        if index >= self.mails.len() {
            return;
        }
        self.done[index] = false;
        let change = self.mails[index]
            .id
            .as_ref()
            .and_then(|id| self.removed_by.remove(id))
            .unwrap_or(mail::Change::Archive);
        // Undoing a snooze cancels it.
        self.forget_snoozes(&[index]);
        // The label it was moved to comes off first: going back to its mailbox (`sync`
        // below) shows it there at once as it is now, so without its label.
        if let Some(thread) = self.mails[index].id.clone()
            && let Some(label) = self.moved.remove(&thread)
        {
            self.undo_block(index, &label, cx);
            self.mails[index].labels.retain(|id| *id != label);
            // The thread's own account: in All inboxes it may be another than the one shown.
            if let Some(client) = self.client_at(index) {
                let working = self.writes.begin();
                cx.background_executor()
                    .spawn(async move {
                        let _working = working;
                        let _ = client.remove_label(&thread, &label);
                    })
                    .detach();
            }
        }
        // Counted back once the label it was moved to is off again, as it was before.
        if let Some(inverse) = change.inverse() {
            self.recount(index, inverse);
            self.sync(index, inverse, false, cx);
        }
    }

    pub(super) fn toggle_star(&mut self, cx: &mut Context<Self>) {
        if self.in_scheduled() {
            return;
        }
        if self.picked.len() >= 2 {
            let targets = self.targets();
            let starred = !targets.iter().all(|i| self.mails[*i].starred);
            for index in targets {
                if self.mails[index].starred != starred {
                    self.mails[index].starred = starred;
                    let change = if starred {
                        mail::Change::Star
                    } else {
                        mail::Change::Unstar
                    };
                    self.sync(index, change, false, cx);
                }
            }
            cx.notify();
            return;
        }
        let index = self.selected;
        if !self.visible().contains(&index) {
            return;
        }
        let starred = !self.mails[index].starred;
        self.mails[index].starred = starred;
        let change = if starred {
            mail::Change::Star
        } else {
            mail::Change::Unstar
        };
        self.sync(index, change, false, cx);
        cx.notify();
    }

    pub(super) fn set_unread_only(&mut self, unread_only: bool, cx: &mut Context<Self>) {
        if self.unread_only != unread_only {
            self.filter_gen += 1;
            self.filter_switched = Some(std::time::Instant::now());
        }
        self.unread_only = unread_only;
        if !self.visible().contains(&self.selected) {
            self.selected = self.visible().first().copied().unwrap_or(0);
        }
        self.load_selected(cx);
        cx.notify();
    }
}

/// When a snoozed thread comes back, as its row shows it: the weekday and time within the
/// week, the date after that.
pub(super) fn snooze_time(until_ms: i64) -> SharedString {
    let Some(when) = chrono::DateTime::from_timestamp_millis(until_ms) else {
        return SharedString::default();
    };
    let when = when.with_timezone(&chrono::Local);
    let soon = when - chrono::Local::now() < chrono::Duration::days(6);
    when.format(if soon { "%a %H:%M" } else { "%-d %b" })
        .to_string()
        .into()
}

/// A snoozed thread's chip: a clock (a bell for a reminder) and when it comes back, in amber.
pub(super) fn snooze_chip(t: &Theme, name: &'static str, when: SharedString) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(dp(4.))
        .px(dp(6.))
        .h(dp(18.))
        .rounded(dp(5.))
        .bg(t.amber.opacity(0.14))
        .child(icon(name, 11., t.amber))
        .child(mono(when, t.amber))
}

/// The snooze of the thread with this id in `account`, if one is kept here: its chip's icon
/// and text. `shown` is the account a snooze that names none is kept by.
pub(super) fn snooze_of<'a>(
    list: impl IntoIterator<Item = &'a Snooze>,
    shown: &str,
    account: &str,
    id: Option<&str>,
) -> Option<(&'static str, SharedString)> {
    let id = id?;
    list.into_iter()
        .find(|s| is_snooze_of(s, shown, account, id))
        .map(|s| {
            (
                if s.no_reply { "bell" } else { "clock" },
                snooze_day(s.until_ms),
            )
        })
}

/// The day a snoozed thread comes back, for its row's chip: the time if that is today,
/// else the date ("Nov 26").
pub(super) fn snooze_day(until_ms: i64) -> SharedString {
    let Some(when) = chrono::DateTime::from_timestamp_millis(until_ms) else {
        return SharedString::default();
    };
    let when = when.with_timezone(&chrono::Local);
    let today = when.date_naive() == chrono::Local::now().date_naive();
    when.format(if today { "%-I:%M %p" } else { "%b %-d" })
        .to_string()
        .into()
}

// `wake` moved to the core, with the snoozes the iOS app keeps.
pub(super) use nimbra_core::snooze::wake;

/// A thread snoozed where it stays listed (`Nimbra::undo_in_place`): Undo cancels its
/// snooze and, if it was in its inbox, puts it back there.
#[derive(Clone)]
pub(super) struct InPlace {
    pub(super) account: String,
    pub(super) id: String,
    /// It was in its inbox, and snoozing took it out.
    pub(super) inbox: bool,
    /// The thread as it was, for when the list no longer has it.
    pub(super) mail: Mail,
}

/// The account a kept snooze is for: the one its row names, else the account whose list
/// keeps it (`keeper`).
pub(super) fn owner_of<'a>(snooze: &'a Snooze, keeper: &'a str) -> &'a str {
    snooze.mail.account.as_deref().unwrap_or(keeper)
}

/// Whether a snooze kept in `keeper`'s list is for thread `id` of `account`. By both: two
/// accounts' threads can have the same id (an IMAP thread's is its first Message-ID's).
pub(super) fn is_snooze_of(snooze: &Snooze, keeper: &str, account: &str, id: &str) -> bool {
    snooze.thread_id == id && owner_of(snooze, keeper) == account
}

/// Adds snoozes to the list `keeper` keeps, each replacing an earlier one of the same
/// thread of the same account (`snooze::put`, by account too).
pub(super) fn put_owned(list: &mut Vec<Snooze>, keeper: &str, new: &[Snooze]) {
    list.retain(|kept| {
        !new.iter()
            .any(|s| s.thread_id == kept.thread_id && owner_of(s, keeper) == owner_of(kept, keeper))
    });
    list.extend(new.iter().cloned());
}

/// The snoozes in `keeper`'s list that are another account's whose own list is open
/// (`open`), each with that account: they belong there.
pub(super) fn misfiled(
    list: &[Snooze],
    keeper: &str,
    open: impl Fn(&str) -> bool,
) -> Vec<(String, Snooze)> {
    list.iter()
        .filter_map(|s| {
            let owner = owner_of(s, keeper);
            (owner != keeper && open(owner)).then(|| (owner.to_string(), s.clone()))
        })
        .collect()
}

/// How long a snooze that could not be woken waits before the next try, after `failures`
/// tries in a row: 20 seconds (the checks' pace), doubling, at most 10 minutes.
pub(super) fn wake_backoff(failures: u32) -> std::time::Duration {
    const FIRST: u64 = 20;
    const MOST: u64 = 600;
    let doubled = FIRST.saturating_mul(1u64 << failures.saturating_sub(1).min(16));
    std::time::Duration::from_secs(doubled.min(MOST))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snoozed(id: &str, account: Option<&str>, until: i64) -> Snooze {
        let row = crate::data::Row {
            id: Some(id.into()),
            account: account.map(Into::into),
            timestamp_ms: 5,
            ..Default::default()
        };
        Snooze::new(&row, until, false)
    }

    #[test]
    fn a_snooze_is_matched_by_its_account_and_its_thread() {
        // Kept by A: one of A's own (no account named) and one of B's with the same id.
        let own = snoozed("t1", None, 10);
        let other = snoozed("t1", Some("b"), 20);
        assert_eq!(owner_of(&own, "a"), "a");
        assert_eq!(owner_of(&other, "a"), "b");
        assert!(is_snooze_of(&own, "a", "a", "t1"));
        assert!(!is_snooze_of(&own, "a", "b", "t1"));
        assert!(is_snooze_of(&other, "a", "b", "t1"));
        assert!(!is_snooze_of(&other, "a", "a", "t1"));
        assert!(!is_snooze_of(&own, "a", "a", "t2"));
        // Snoozing B's again replaces B's only.
        let mut list = vec![own.clone(), other];
        put_owned(&mut list, "a", &[snoozed("t1", Some("b"), 30)]);
        assert_eq!(list.len(), 2);
        let times = |list: &[Snooze], account: &str| {
            list.iter()
                .filter(|s| owner_of(s, "a") == account)
                .map(|s| s.until_ms)
                .collect::<Vec<_>>()
        };
        assert_eq!((times(&list, "a"), times(&list, "b")), (vec![10], vec![30]));
        // A's own named with its account is A's all the same.
        put_owned(&mut list, "a", &[snoozed("t1", Some("a"), 40)]);
        assert_eq!((times(&list, "a"), times(&list, "b")), (vec![40], vec![30]));
    }

    #[test]
    fn a_snooze_kept_for_another_account_moves_once_its_list_is_open() {
        let list = vec![
            snoozed("t1", None, 10),
            snoozed("t2", Some("a"), 10),
            snoozed("t3", Some("b"), 10),
            snoozed("t4", Some("c"), 10),
        ];
        // B's store is open, C's is not: only B's moves, C's waits here.
        let moving = misfiled(&list, "a", |account| account == "b");
        let moved: Vec<(&str, &str)> = moving
            .iter()
            .map(|(owner, s)| (owner.as_str(), s.thread_id.as_str()))
            .collect();
        assert_eq!(moved, [("b", "t3")]);
        assert!(misfiled(&list, "a", |_| false).is_empty());
    }

    #[test]
    fn a_wake_that_fails_waits_longer_each_time() {
        let secs = |n| wake_backoff(n).as_secs();
        assert_eq!(secs(0), 20);
        assert_eq!(secs(1), 20);
        assert_eq!(secs(2), 40);
        assert_eq!(secs(3), 80);
        assert_eq!(secs(5), 320);
        assert_eq!(secs(6), 600);
        assert_eq!(secs(40), 600);
        assert_eq!(secs(u32::MAX), 600);
    }

    #[test]
    fn a_snooze_chip_shows_the_day_or_todays_time() {
        let at =
            |days: i64| (chrono::Local::now() + chrono::Duration::days(days)).timestamp_millis();
        let later = snooze_day(at(3));
        assert!(
            !later.contains(':') && later.split(' ').count() == 2,
            "{later}"
        );
        let soon = (chrono::Local::now() + chrono::Duration::minutes(1)).timestamp_millis();
        // Today (unless that minute is already tomorrow): a time.
        let today = snooze_day(soon);
        assert!(
            today.contains(':') || today.split(' ').count() == 2,
            "{today}"
        );
    }

    #[test]
    fn a_snooze_shows_its_weekday_soon_and_its_date_later() {
        let at =
            |days: i64| (chrono::Local::now() + chrono::Duration::days(days)).timestamp_millis();
        let soon = snooze_time(at(2));
        assert!(soon.contains(':'), "{soon}");
        let later = snooze_time(at(20));
        assert!(!later.contains(':'), "{later}");
    }
}
