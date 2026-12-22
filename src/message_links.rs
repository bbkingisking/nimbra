//! Links to an email (`nimbra://message/<Message-ID>`, `nimbra_core::links`; core's
//! `docs/links.md`): opening one that another app hands over, and Copy Nimbra link in the list's
//! and each message's menus.
//!
//! A link only ever opens its email, never acts on it: whoever made it can at most show
//! someone their own mail.

use super::*;
use nimbra_core::links::{self, Link};
use nimbra_core::listing::Row;
use nimbra_core::mailstore::MailStore;

/// Where to look for a linked email: each account on, in the accounts' order, its kept mail
/// and its connection (either may be missing).
type Places = Vec<(String, Option<Arc<MailStore>>, Option<Arc<mail::Client>>)>;

impl Nimbra {
    /// Opens the email `link` names in a window of its own, as Apple Mail opens a
    /// `message://` link, whatever mailbox is shown. Looked for in every account's kept mail
    /// first (disk only), then by asking each account's server (`Provider::find_message`,
    /// network). Not a link this version reads, or not found: a notice.
    pub(super) fn open_message_link(&mut self, link: &str, cx: &mut Context<Self>) {
        let Some(Link::Message(message_id)) = links::parse(link) else {
            self.tell_failure(t!("system-link-not-understood"));
            cx.notify();
            return;
        };
        let places: Places = self
            .settings
            .accounts
            .iter()
            .filter(|account| !self.settings.is_off(&account.id))
            .map(|account| {
                (
                    account.id.clone(),
                    self.db_of(&account.id),
                    self.client_for(Some(&account.id)),
                )
            })
            .collect();
        cx.spawn(async move |this, cx| {
            let found = cx
                .background_spawn(async move { find(&message_id, &places) })
                .await;
            this.update(cx, |this, cx| {
                match found {
                    Some(row) => this.open_mail_window(Mail::from(row), cx),
                    None => this.tell_failure(t!("system-link-not-found")),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Copies the link to the email with this Message-ID (`Row::message_id`, a header's)
    /// and says so. Nothing for one that is not a Message-ID.
    pub(super) fn copy_message_link(&mut self, message_id: &str, cx: &mut Context<Self>) {
        let Some(link) = links::message_link(message_id) else {
            return;
        };
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(link));
        self.tell(t!("actions-link-copied"));
        cx.notify();
    }
}

/// The conversation holding the email with this Message-ID, as a row of its account: the
/// first account whose kept mail has it, else the first whose server does. Blocking (disk,
/// then the network).
fn find(message_id: &str, places: &Places) -> Option<Row> {
    let with_account = |mut row: Row, account: &str| {
        row.account = Some(account.to_string());
        row
    };
    for (account, db, _) in places {
        if let Some(db) = db
            && let Ok(Some(thread)) = db.find_message(message_id)
            && let Ok(Some(row)) = db.thread(&thread)
        {
            return Some(with_account(row, account));
        }
    }
    for (account, _, client) in places {
        let Some(client) = client else {
            continue;
        };
        let Ok(Some(thread)) = client.find_message(message_id) else {
            continue;
        };
        if let Ok(summary) = client.summary(&thread, false) {
            return Some(with_account(Row::from_summary(summary), account));
        }
    }
    None
}
