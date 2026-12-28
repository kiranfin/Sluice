//! The keys of the SSH agents, and the choice of one in the form.

use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    SharedString, Styled as _, Window, base::TestSupportExt as _, div, px,
};
use sluice_core::{AgentKey, key_kind};
use sluice_remote::ssh::HeldKey;

use super::{Servers, draft::LoginChoice};
use crate::{
    components::{Choice, form_row},
    strings, theme,
};

/// What is known of the keys.
enum Keys {
    /// Not asked for yet.
    Unread,
    Reading,
    Read(Vec<HeldKey>),
    /// Why the agents could not be asked.
    Failed(SharedString),
}

/// The keys of the agents and the select over them.
pub(super) struct AgentKeys {
    keys: Keys,
    /// Holds the fingerprint of the chosen key, `None` for any.
    choice: Choice<Option<String>>,
    /// Counts the readings, so that only the latest one is shown.
    round: u64,
}

impl AgentKeys {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Servers>) -> Self {
        Self {
            keys: Keys::Unread,
            choice: select(&Keys::Unread, None, window, cx),
            round: 0,
        }
    }
}

/// The select over the keys that are known, with the chosen one even if it is not held.
fn select(
    keys: &Keys,
    chosen: Option<&AgentKey>,
    window: &mut Window,
    cx: &mut Context<Servers>,
) -> Choice<Option<String>> {
    let held: &[HeldKey] = match keys {
        Keys::Read(held) => held,
        _ => &[],
    };
    let mut options = vec![(None, strings::AUTOMATIC_KEY.into())];
    options.extend(held.iter().map(|held| {
        let key = &held.key;
        let label = strings::agent_key_label(
            &key.comment,
            key_kind(&held.algorithm),
            &key.short_fingerprint(),
        );
        (Some(key.fingerprint.clone()), label)
    }));
    if let Some(chosen) = chosen
        && !holds(held, chosen)
    {
        let name = match chosen.comment.as_str() {
            "" => chosen.short_fingerprint(),
            comment => comment.to_owned(),
        };
        let label = if matches!(keys, Keys::Read(_)) {
            strings::absent_key_label(&name)
        } else {
            name
        };
        options.push((Some(chosen.fingerprint.clone()), label));
    }
    let fingerprint = chosen.map(|key| key.fingerprint.clone());
    let choice = Choice::new(&options, &fingerprint, Servers::pick_agent_key, window, cx);
    choice.full_width()
}

fn holds(held: &[HeldKey], key: &AgentKey) -> bool {
    held.iter()
        .any(|held| held.key.fingerprint == key.fingerprint)
}

impl Servers {
    /// Reads the keys anew, if the form logs in with one of the agent.
    pub(super) fn refresh_agent_keys(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.form.login != LoginChoice::Agent {
            return;
        }
        self.form.agent.round += 1;
        let round = self.form.agent.round;
        self.show_agent_keys(Keys::Reading, window, cx);
        let keys = self.services.connector.agent_keys();
        cx.spawn_in(window, async move |this, cx| {
            let keys = keys.await;
            // The dialog is gone when the window closes.
            this.update_in(cx, |this, window, cx| {
                if this.form.agent.round != round {
                    return;
                }
                let keys = match keys {
                    Ok(held) => Keys::Read(held),
                    Err(error) => {
                        tracing::warn!(%error, "reading the keys of the SSH agent failed");
                        Keys::Failed(strings::remote_error(&error))
                    }
                };
                this.show_agent_keys(keys, window, cx);
            })
            .ok();
        })
        .detach();
    }

    /// Writes the list of keys anew, for another language.
    pub(super) fn renew_agent_keys(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let chosen = self.form.agent_key.as_ref();
        self.form.agent.choice = select(&self.form.agent.keys, chosen, window, cx);
    }

    fn show_agent_keys(&mut self, keys: Keys, window: &mut Window, cx: &mut Context<Self>) {
        self.form.agent.choice = select(&keys, self.form.agent_key.as_ref(), window, cx);
        self.form.agent.keys = keys;
        cx.notify();
    }

    fn pick_agent_key(
        &mut self,
        fingerprint: Option<String>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A key that is not held stays as it was saved.
        let saved = self.form.agent_key.clone();
        let held = match &self.form.agent.keys {
            Keys::Read(held) => held.as_slice(),
            _ => &[],
        };
        self.form.agent_key = fingerprint.and_then(|fingerprint| {
            let mut known = held.iter().map(|held| held.key.clone()).chain(saved);
            known.find(|key| key.fingerprint == fingerprint)
        });
        cx.notify();
    }

    /// The choice of the key, with a line below that says what will happen.
    pub(super) fn agent_rows(&self, cx: &mut Context<Self>) -> AnyElement {
        let agent = &self.form.agent;
        let chosen = self.form.agent_key.as_ref();
        let (note, bad): (SharedString, bool) = match &agent.keys {
            Keys::Unread | Keys::Reading => (strings::READING_KEYS.into(), false),
            Keys::Failed(why) => (why.clone(), true),
            Keys::Read(held) if held.is_empty() => (strings::AGENT_EMPTY.into(), true),
            Keys::Read(held) => match chosen {
                None => (strings::AUTOMATIC_KEY_NOTE.into(), false),
                Some(key) if holds(held, key) => (strings::ONLY_THIS_KEY.into(), false),
                Some(_) => (strings::KEY_ABSENT.into(), true),
            },
        };
        let colors = &theme::current(cx).colors;
        let color = if bad { colors.bad } else { colors.muted };
        let note = div()
            .id("agent-note")
            .test_support()
            .text_color(color)
            .child(note);
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(4.))
            .child(form_row(
                strings::FIELD_AGENT_KEY,
                agent.choice.element("agent-key", strings::FIELD_AGENT_KEY),
            ))
            .child(form_row("", note))
            .into_any_element()
    }
}
