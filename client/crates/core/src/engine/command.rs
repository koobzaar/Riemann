//! The player's commands from the controls window and the overlay.

use super::{Command, Engine, MAX_CHOSEN, Status, locked};
use crate::api::Unnamed;

impl Engine {
    pub(super) fn on_command(&mut self, command: Command) {
        match command {
            Command::Overlay(on) => {
                if self.overlay != on {
                    self.overlay = on;
                    self.refresh_display(true);
                    self.invalidate(true);
                }
            }
            Command::BackendChanged => {
                self.backends += 1;
                self.awaited = None;
                self.drop_catalog();
            }
            Command::TogglePanel => self.session.minimized = !self.session.minimized,
            Command::ConfirmMayhem(confirm) => self.confirm_mayhem = confirm,
            Command::Correct { card, text } => self.correct(card, text),
            Command::Chosen(texts) => self.choose(&texts),
            Command::Bind(text) => self.bind(&text),
            Command::SelectBuild(ids) if !ids.is_empty() => {
                self.session.picks.released = None;
                self.follow_build(Some(ids));
            }
            Command::SelectBuild(_) => {}
            Command::SwitchBuild => {
                let picks = &mut self.session.picks;
                let taken_back = picks.released.take();
                picks.released = picks.selected_core_build.take();
                if picks.released.is_some() || taken_back.is_some() {
                    self.follow_build(taken_back.filter(|_| self.session.picks.released.is_none()));
                }
            }
            Command::Want(item) => self.want(item),
            Command::Locale(locale) if locale != self.locale => {
                self.locale = locale;
                self.invalidate(false);
            }
            Command::Locale(_) => {}
        }
    }

    fn choose(&mut self, texts: &[String]) {
        if self.session.game.as_ref().is_some_and(|g| g.arena.is_some()) {
            return self.arena_chosen(texts);
        }
        let texts: Vec<&str> = texts.iter().map(|t| t.trim()).filter(|t| !t.is_empty()).collect();
        let named: Vec<Result<String, Unnamed>> = texts
            .iter()
            .map(|text| self.catalog.as_ref().map_or(Err(Unnamed::Unknown), |c| c.augment_named(text)))
            .collect();
        let unique: Vec<String> = named.iter().filter_map(|n| n.as_ref().ok().cloned()).collect();
        let mut chosen: Vec<String> = Vec::with_capacity(texts.len());
        for (text, named) in texts.into_iter().zip(named) {
            let id = match named {
                Ok(id) => id,
                // The controls show picks by their localized name, so a shared name sent back is
                // a pick already made that no other text in the list names.
                Err(Unnamed::Shared(ids)) => {
                    let kept = self
                        .session
                        .picks
                        .chosen
                        .iter()
                        .find(|id| ids.contains(id) && !unique.contains(id) && !chosen.contains(id));
                    let Some(id) = kept.cloned() else {
                        self.status = Status::SharedAugment(text.to_owned());
                        return;
                    };
                    id
                }
                Err(Unnamed::Unknown) => {
                    self.status = Status::NoAugment(text.to_owned());
                    return;
                }
            };
            if !chosen.contains(&id) {
                chosen.push(id);
            }
        }
        if chosen.len() > MAX_CHOSEN {
            return;
        }
        self.session.picks.chosen = chosen;
        self.session.picks.learned.clear();
        self.bind_first_legendary();
        self.invalidate(true);
    }

    fn bind(&mut self, text: &str) {
        let text = text.trim();
        self.session.picks.binding = if text.is_empty() {
            None
        } else {
            let Some(item) = self.catalog.as_ref().and_then(|c| c.legendary_named(text)) else {
                self.status = Status::NoLegendary(text.to_owned());
                return;
            };
            Some(locked(item))
        };
        self.invalidate(true);
    }
}
