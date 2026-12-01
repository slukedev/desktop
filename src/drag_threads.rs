//! Conversations dragged from the list onto the sidebar: the inbox (one account's, every
//! account's, or an account's row) brings them back, Done archives, Trash and Spam move them
//! there, Starred stars them, Snoozed opens the snooze picker, and a label adds it. What
//! they do is what the same keys and buttons do, with the same Undo.

use super::*;

/// Conversations on their way to the sidebar, and the card that follows the pointer.
#[derive(Clone)]
pub(super) struct DraggedThreads {
    /// Found again by their threads at the drop: rows may have moved meanwhile.
    pub(super) threads: Vec<ThreadKey>,
    pub(super) title: String,
    pub(super) dark: bool,
}

impl Render for DraggedThreads {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let t = if self.dark {
            Theme::dark()
        } else {
            Theme::light()
        };
        let count = self.threads.len();
        div()
            .flex()
            .items_center()
            .gap(dp(8.))
            .max_w(dp(280.))
            .px(dp(12.))
            .py(dp(7.))
            .rounded(dp(10.))
            .bg(t.raised)
            .border_1()
            .border_color(t.border_strong)
            .shadow(vec![shadow(t.shadow, 8., 24., -6.)])
            .font_family(crate::theme::SANS)
            .text_size(dp(13.))
            .text_color(t.text)
            .cursor(gpui::CursorStyle::ClosedHand)
            .child(icon("mail", 14., t.text2))
            .child(div().min_w(dp(0.)).truncate().child(if count > 1 {
                format!("{count} conversations")
            } else {
                self.title.clone()
            }))
    }
}

/// Whether conversations can be dropped on the sidebar's `view`.
pub(super) fn accepts(view: View) -> bool {
    match view.base() {
        View::Inbox | View::Done | View::Trash | View::Spam | View::Starred | View::Snoozed => true,
        // A label of the account shown (every account's labels are by name only).
        View::Label(_) => !view.is_every(),
        _ => false,
    }
}

impl Nimbra {
    /// What row `i` drags: the picked rows when it is one of them, else itself.
    pub(super) fn dragged_threads(&self, i: usize, dark: bool) -> Option<DraggedThreads> {
        let mail = self.mails.get(i)?;
        let rows = if self.picked.len() >= 2 && self.picked.contains(&i) {
            self.targets()
        } else {
            vec![i]
        };
        let threads = rows
            .iter()
            .filter_map(|&r| Some(self.thread_key(self.mails.get(r)?)))
            .collect();
        Some(DraggedThreads {
            threads,
            title: short(&mail.subject, 40).to_string(),
            dark,
        })
    }

    /// Dropped onto the sidebar's `onto` (`account`: onto that account's own row, its inbox).
    pub(super) fn drop_threads(
        &mut self,
        dragged: &DraggedThreads,
        onto: View,
        account: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.in_scheduled() {
            return;
        }
        let rows: Vec<usize> = dragged
            .threads
            .iter()
            .filter_map(|(key, owner)| self.row_of(key, owner))
            .filter(|i| self.visible().contains(i))
            .collect();
        if rows.is_empty() {
            self.list_changed(cx);
            return;
        }
        // An account's row takes only its own conversations.
        if let Some(account) = account
            && rows
                .iter()
                .any(|&i| self.account_of(&self.mails[i]) != account)
        {
            self.notice = Some("Those conversations belong to another account.".into());
            cx.notify();
            return;
        }
        // The dragged rows are what the action applies to, as if picked.
        if rows.len() >= 2 {
            self.picked = rows.iter().copied().collect();
            self.pick_end = rows.last().copied();
        } else {
            self.picked.clear();
            if self.selected != rows[0] {
                self.selected = rows[0];
                self.load_selected(cx);
            }
        }
        let here = self.mailbox.base();
        match onto.base() {
            View::Inbox => {
                if inbox_like(here) {
                    self.notice = Some("Already in the inbox.".into());
                    cx.notify();
                } else {
                    self.remove_selected(nimbra_core::listing::to_inbox(self.mailbox), cx);
                }
            }
            View::Done => {
                if here == View::Done {
                    return;
                }
                self.mark_done(cx);
            }
            View::Trash if here != View::Trash => self.trash(cx),
            View::Spam if here != View::Spam => self.remove_selected(mail::Change::Spam, cx),
            View::Starred => {
                for i in self.targets() {
                    if !self.mails[i].starred {
                        self.mails[i].starred = true;
                        self.sync(i, mail::Change::Star, false, cx);
                    }
                }
                cx.notify();
            }
            View::Snoozed => {
                self.leave_sidebar(cx);
                self.open_snooze(None, window, cx);
            }
            View::Label(index) if !onto.is_every() => {
                if let Some(id) = self.labels.get(index).map(|l| l.id.clone()) {
                    self.apply_label(id, cx);
                }
            }
            _ => {}
        }
    }
}
