//! Paperclips on Gmail rows. Whether a thread has files attached is not in Gmail's rows: it
//! is asked apart from them (`mailstore::attachment_flags`, one `has:attachment` list of the
//! same mailbox), in the background once they are shown, so a list never waits for it and
//! the paperclips appear a moment after the rows. The answers are kept with the rows in the
//! account's store. IMAP rows say it as they are listed: nothing to ask.

use super::*;
use nimbra_core::mailstore;

/// Rows asked about at once: a run of the list as shown, as Gmail's own list reads it.
const RUN: usize = 50;

/// A row asked about: its account, thread and date. A thread that changes (a new message)
/// comes back not known, with a new date, and is asked about again.
pub(super) type FilesAsked = (String, String, i64);

/// A row of an account in the list: its thread, its date, and whether it does not say.
type Shown = (String, i64, bool);

/// The next run of an account's rows (in the order shown) to ask about: the first of `RUN`
/// with a row that does not say and was not asked about at its date (`asked`).
fn next_run(rows: &[Shown], asked: impl Fn(&str, i64) -> bool) -> Option<&[Shown]> {
    rows.chunks(RUN).find(|run| {
        run.iter()
            .any(|(id, at, unknown)| *unknown && !asked(id, *at))
    })
}

impl Nimbra {
    /// Whether an account's rows need asking: Gmail's (an account with its own servers is
    /// IMAP, whose rows say).
    fn asks_files(&self, account: &str) -> bool {
        self.settings
            .accounts
            .iter()
            .any(|a| a.id == account && a.servers.is_none())
    }

    /// Asks, in the background, whether the rows shown that do not say have files attached:
    /// each Gmail account's rows in the list, in runs of `RUN` as they are listed (with the
    /// rows around the ones that do not know, which Gmail's list needs), each run once per
    /// thread and date, top first, one run at a time for an account (the next once it is
    /// answered), so a launch with a long list does not crowd what is opened. Called on
    /// every change, so it costs nothing when all is asked.
    pub(super) fn ask_attachment_flags(&mut self, cx: &mut Context<Self>) {
        if self.is_demo() || self.mails.is_empty() {
            return;
        }
        let view = self.mailbox;
        let label = match view {
            View::Label(index) => self.labels.get(index).map(|label| label.id.clone()),
            View::Search => Some(self.query.clone()),
            _ => None,
        };
        if matches!(view, View::Label(_)) && label.is_none() {
            return;
        }
        // Each account's rows, in the order shown (All inboxes mixes them).
        let mut accounts: Vec<(String, Vec<Shown>)> = Vec::new();
        for mail in &self.mails {
            let Some(id) = mail
                .id
                .as_deref()
                .filter(|id| !super::composer::made_up(id))
            else {
                continue;
            };
            let account = self.account_of(mail);
            let row = (
                id.to_string(),
                mail.timestamp_ms,
                mail.has_attachments.is_none(),
            );
            match accounts.iter_mut().find(|(a, _)| a == account) {
                Some((_, rows)) => rows.push(row),
                None => accounts.push((account.to_string(), vec![row])),
            }
        }
        for (account, rows) in accounts {
            if self.files_asking.contains(&account) {
                continue;
            }
            let asked = |id: &str, at: i64| {
                self.files_asked
                    .contains(&(account.clone(), id.to_string(), at))
            };
            let Some(run) = next_run(&rows, asked) else {
                continue;
            };
            for (id, at, _) in run {
                self.files_asked.insert((account.clone(), id.clone(), *at));
            }
            let ids: Vec<String> = run.iter().map(|(id, _, _)| id.clone()).collect();
            let newest = run.iter().map(|(_, at, _)| *at).max().unwrap_or(0);
            self.ask_files(account.clone(), view, label.clone(), ids, newest, cx);
        }
    }

    /// One run of an account's rows (`ask_attachment_flags`, and the search panel's
    /// results): asked at the background's pace, so it gives way to what is opened, and set
    /// on the rows shown when it answers. Failing leaves them without a paperclip.
    pub(super) fn ask_files(
        &mut self,
        account: String,
        view: View,
        label: Option<String>,
        ids: Vec<String>,
        newest_ms: i64,
        cx: &mut Context<Self>,
    ) {
        if !self.asks_files(&account) {
            return;
        }
        let Some(client) = self.client_for(Some(&account)) else {
            return;
        };
        let db = self.db_of(&account);
        self.files_asking.insert(account.clone());
        cx.spawn(async move |this, cx| {
            let answer = cx
                .background_executor()
                .spawn(async move {
                    nimbra_core::quota::background(|| {
                        mailstore::attachment_flags(
                            &*client,
                            db.as_deref(),
                            view,
                            label.as_deref(),
                            &ids,
                            newest_ms,
                        )
                    })
                    .map(|flags| (ids, flags))
                })
                .await;
            this.update(cx, |this, cx| {
                this.files_asking.remove(&account);
                if let Ok((ids, flags)) = answer {
                    this.take_attachment_flags(&account, &ids, &flags);
                }
                // Also with nothing new: the account's next run is asked on this change.
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Sets what was found on the rows shown that do not know, in the list and the search
    /// panel.
    fn take_attachment_flags(&mut self, account: &str, ids: &[String], flags: &[Option<bool>]) {
        let found: HashMap<&str, bool> = ids
            .iter()
            .zip(flags)
            .filter_map(|(id, has)| Some((id.as_str(), (*has)?)))
            .collect();
        if found.is_empty() {
            return;
        }
        let shown = self.account_id.clone();
        for mail in &mut self.mails {
            let of = mail.account.as_deref().unwrap_or(&shown);
            if of == account
                && mail.has_attachments.is_none()
                && let Some(has) = mail.id.as_deref().and_then(|id| found.get(id))
            {
                mail.has_attachments = Some(*has);
            }
        }
        self.take_hit_flags(account, &found);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_next_run_is_the_first_with_a_row_not_asked_about_at_its_date() {
        let rows: Vec<Shown> = (0..120)
            .map(|n| (format!("t{n}"), 1_000 - n as i64, n == 70 || n == 110))
            .collect();
        // Rows 70 and 110 do not say: the second run (50 to 99), then the third.
        let run = next_run(&rows, |_, _| false).unwrap();
        assert_eq!((run[0].0.as_str(), run.len()), ("t50", 50));
        let run = next_run(&rows, |id, _| id == "t70").unwrap();
        assert_eq!((run[0].0.as_str(), run.len()), ("t100", 20));
        assert!(next_run(&rows, |id, _| id == "t70" || id == "t110").is_none());
        // Asked about at an older date (the thread changed since): asked again.
        let run = next_run(&rows, |id, at| id == "t70" && at == 1).unwrap();
        assert_eq!(run[0].0, "t50");
        // Every row says: nothing to ask.
        let known: Vec<Shown> = rows
            .iter()
            .map(|(id, at, _)| (id.clone(), *at, false))
            .collect();
        assert!(next_run(&known, |_, _| false).is_none());
    }
}
