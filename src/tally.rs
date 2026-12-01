//! The sidebar's counts kept in step with the lists. What the user does here moves them at
//! once, as it moves the rows (`moves`); a mailbox listed whole is counted from its rows
//! (`listed`); and the server's own numbers, which correct what changed elsewhere, are taken
//! only when they are newer than the last change made here (`Tally`).

use std::collections::HashMap;

use crate::data::Mail;
use crate::mail::Change;

/// The sidebar counts of one account, by label id: (unread threads in the inbox that carry
/// the label, every thread for Drafts).
pub type Counts = HashMap<String, (u32, u32)>;

/// When each account's counts were last changed here, so that an answer to a count asked
/// for before that is dropped: it is older than what the sidebar shows.
#[derive(Default)]
pub struct Tally {
    serial: u64,
    touched: HashMap<String, u64>,
}

impl Tally {
    /// Taken when the counts are asked for, and handed to `fresh` with the answer.
    pub fn stamp(&self) -> u64 {
        self.serial
    }

    /// `account`'s counts were changed here, or a change of its own was settled by the
    /// server: answers to counts asked for before now are old.
    pub fn touch(&mut self, account: &str) {
        self.serial += 1;
        self.touched.insert(account.to_string(), self.serial);
    }

    /// The account is gone (removed, signed out): its changes no longer hold answers up.
    pub fn forget(&mut self, account: &str) {
        self.touched.remove(account);
    }

    /// Whether an answer for `account` asked for at `stamp` may be taken.
    pub fn fresh(&self, account: &str, stamp: u64) -> bool {
        self.touched.get(account).is_none_or(|at| *at <= stamp)
    }
}

/// What `change` to a thread does to its account's counts: (label id, unread, total), each
/// +1 or -1. `inbox`: it is in the inbox now (before the change).
pub fn moves(
    labels: &[String],
    unread: bool,
    inbox: bool,
    change: Change,
) -> Vec<(String, i32, i32)> {
    let draft = labels.iter().any(|l| l == "DRAFT");
    let mut moves = Vec::new();
    // Every unread count is of the inbox, so a thread counts in its inbox and each of its
    // labels only while it is both unread and there.
    let unread_in = |delta: i32, moves: &mut Vec<(String, i32, i32)>| {
        moves.push(("INBOX".to_string(), delta, 0));
        for label in labels {
            if !matches!(label.as_str(), "INBOX" | "UNREAD" | "DRAFT") {
                moves.push((label.clone(), delta, 0));
            }
        }
    };
    match change {
        Change::Archive | Change::Trash | Change::Spam => {
            if unread && inbox {
                unread_in(-1, &mut moves);
            }
        }
        Change::Unarchive | Change::Untrash | Change::NotSpam => {
            // Back in the inbox: Unarchive puts it there, the others where it was.
            let back = change == Change::Unarchive || inbox;
            if unread && back {
                unread_in(1, &mut moves);
            }
        }
        Change::MarkRead if unread && inbox => unread_in(-1, &mut moves),
        Change::MarkUnread if !unread && inbox => unread_in(1, &mut moves),
        _ => {}
    }
    // Drafts counts every thread: in Trash or Spam it is not there.
    match change {
        Change::Trash | Change::Spam if draft => moves.push(("DRAFT".to_string(), 0, -1)),
        Change::Untrash | Change::NotSpam if draft => moves.push(("DRAFT".to_string(), 0, 1)),
        _ => {}
    }
    moves
}

/// An account's counts as the server found them (`found`, for the mailboxes asked about)
/// put where the sidebar reads them: the account shown's merged into `counts`, so its
/// labels' counts, not asked about, stay; another's in place of what it had. An empty
/// answer (it failed) changes nothing.
pub fn keep(
    shown: &str,
    account: &str,
    found: Counts,
    counts: &mut Counts,
    others: &mut HashMap<String, Counts>,
) {
    if found.is_empty() {
        return;
    }
    if account == shown {
        counts.extend(found);
    } else {
        others.insert(account.to_string(), found);
    }
}

/// Moves one count, never below zero. A count not known yet stays unknown.
pub fn shift(counts: &mut Counts, label: &str, unread: i32, total: i32) {
    if let Some((u, t)) = counts.get_mut(label) {
        *u = u.saturating_add_signed(unread);
        *t = t.saturating_add_signed(total);
    }
}

/// A mailbox listed whole, counted from its rows: every row for Drafts (`total`), else the
/// unread ones in the inbox (`in_inbox`: a label's list has archived threads too).
pub fn listed<'a>(rows: impl IntoIterator<Item = &'a Mail>, total: bool, in_inbox: bool) -> u32 {
    let count = rows
        .into_iter()
        .filter(|m| total || (m.unread && (!in_inbox || m.labels.iter().any(|l| l == "INBOX"))))
        .count();
    u32::try_from(count).unwrap_or(u32::MAX)
}

/// Sets a count found from a list. Whether it changed.
pub fn set(counts: &mut Counts, label: &str, total: bool, value: u32) -> bool {
    let entry = counts.entry(label.to_string()).or_insert((0, 0));
    let slot = if total { &mut entry.1 } else { &mut entry.0 };
    let changed = *slot != value;
    *slot = value;
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|s| s.to_string()).collect()
    }

    fn row(unread: bool, ids: &[&str]) -> Mail {
        Mail {
            row: crate::data::Row {
                unread,
                labels: labels(ids),
                ..Default::default()
            },
            ..Default::default()
        }
    }

    #[test]
    fn an_answer_asked_for_before_a_change_here_is_dropped() {
        let mut tally = Tally::default();
        let before = tally.stamp();
        assert!(tally.fresh("a", before));
        tally.touch("a");
        // Asked before the change: older than the sidebar.
        assert!(!tally.fresh("a", before));
        // Another account's answer is not held up by it.
        assert!(tally.fresh("b", before));
        // Asked after it: taken.
        let after = tally.stamp();
        assert!(tally.fresh("a", after));
        tally.touch("b");
        assert!(tally.fresh("a", after));
        assert!(!tally.fresh("b", after));
    }

    #[test]
    fn trashing_a_draft_takes_it_off_drafts_and_undo_puts_it_back() {
        let draft = labels(&["DRAFT"]);
        let out = moves(&draft, false, false, Change::Trash);
        assert_eq!(out, vec![("DRAFT".to_string(), 0, -1)]);
        let back = moves(&draft, false, false, Change::Untrash);
        assert_eq!(back, vec![("DRAFT".to_string(), 0, 1)]);
        let mut counts = Counts::from([("DRAFT".to_string(), (0, 2))]);
        for _ in 0..2 {
            for (label, u, t) in &out {
                shift(&mut counts, label, *u, *t);
            }
        }
        assert_eq!(counts["DRAFT"], (0, 0));
        // Never below zero.
        for (label, u, t) in &out {
            shift(&mut counts, label, *u, *t);
        }
        assert_eq!(counts["DRAFT"], (0, 0));
        for (label, u, t) in &back {
            shift(&mut counts, label, *u, *t);
        }
        assert_eq!(counts["DRAFT"], (0, 1));
    }

    #[test]
    fn an_unread_inbox_thread_leaving_takes_its_labels_counts_down() {
        let ids = labels(&["INBOX", "UNREAD", "CATEGORY_UPDATES", "Label_7"]);
        let out = moves(&ids, true, true, Change::Archive);
        assert_eq!(
            out,
            vec![
                ("INBOX".to_string(), -1, 0),
                ("CATEGORY_UPDATES".to_string(), -1, 0),
                ("Label_7".to_string(), -1, 0),
            ]
        );
        // Undo is the same, the other way.
        let back = moves(&ids, true, true, Change::Unarchive);
        assert!(
            back.iter()
                .zip(&out)
                .all(|(b, o)| b.0 == o.0 && b.1 == -o.1)
        );
        // Read already, or not in the inbox: no unread count moves.
        assert!(moves(&ids, false, true, Change::Archive).is_empty());
        assert!(moves(&labels(&["Label_7"]), true, false, Change::Trash).is_empty());
        // Marking read and unread.
        assert_eq!(moves(&ids, true, true, Change::MarkRead).len(), 3);
        assert!(moves(&ids, false, true, Change::MarkRead).is_empty());
        assert_eq!(moves(&ids, false, true, Change::MarkUnread)[0].1, 1);
        // Starring changes no count.
        assert!(moves(&ids, true, true, Change::Star).is_empty());
    }

    #[test]
    fn the_shown_accounts_counts_are_merged_and_anothers_replaced() {
        let mut counts = Counts::from([
            ("DRAFT".to_string(), (0, 1)),
            ("Label_1".to_string(), (3, 0)),
        ]);
        let mut others = HashMap::from([(
            "b".to_string(),
            Counts::from([
                ("DRAFT".to_string(), (0, 5)),
                ("Label_9".to_string(), (1, 0)),
            ]),
        )]);
        // The shown account's stale Drafts count corrected; its label's count stays.
        let found = Counts::from([("DRAFT".to_string(), (0, 0))]);
        keep("a", "a", found, &mut counts, &mut others);
        assert_eq!(counts["DRAFT"], (0, 0));
        assert_eq!(counts["Label_1"], (3, 0));
        // Another account's: replaced, the shown one's left alone.
        let found = Counts::from([("DRAFT".to_string(), (0, 2))]);
        keep("a", "b", found, &mut counts, &mut others);
        assert_eq!(others["b"], Counts::from([("DRAFT".to_string(), (0, 2))]));
        assert_eq!(counts.len(), 2);
        // A failed answer changes nothing.
        keep("a", "a", Counts::new(), &mut counts, &mut others);
        keep("a", "b", Counts::new(), &mut counts, &mut others);
        assert_eq!(counts["DRAFT"], (0, 0));
        assert_eq!(others["b"]["DRAFT"], (0, 2));
    }

    #[test]
    fn an_unknown_count_stays_unknown() {
        let mut counts = Counts::new();
        shift(&mut counts, "DRAFT", 0, -1);
        assert!(counts.is_empty());
    }

    #[test]
    fn a_mailbox_listed_whole_is_counted_from_its_rows() {
        let rows = [
            row(true, &["INBOX", "Label_7"]),
            row(true, &["Label_7"]),
            row(false, &["INBOX", "Label_7"]),
        ];
        // Drafts: every row.
        assert_eq!(listed(&rows, true, false), 3);
        // The inbox and its tabs: the unread rows.
        assert_eq!(listed(&rows, false, false), 2);
        // A label: the unread rows still in the inbox.
        assert_eq!(listed(&rows, false, true), 1);
        let mut counts = Counts::from([("DRAFT".to_string(), (0, 2))]);
        assert!(set(&mut counts, "DRAFT", true, 0));
        assert!(!set(&mut counts, "DRAFT", true, 0));
        assert_eq!(counts["DRAFT"], (0, 0));
        assert!(set(&mut counts, "INBOX", false, 4));
        assert_eq!(counts["INBOX"], (4, 0));
    }
}
