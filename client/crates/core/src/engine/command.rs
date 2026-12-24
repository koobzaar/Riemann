//! The player's commands from the controls window and the overlay.

use super::{Command, Engine, MAX_CHOSEN};
use crate::arena::MAX_AUGMENTS;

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
            Command::TogglePanel => self.session.minimized = !self.session.minimized,
            Command::Correct { card, text } => self.correct(card, text),
            Command::AddAugment(text) => self.add_augment(&text),
            Command::RemoveAugment(id) => self.remove_augment(&id),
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

    /// The player holds the augment `text` names.
    fn add_augment(&mut self, text: &str) {
        let text = text.trim();
        let (name, level) = text
            .rsplit_once(" +")
            .and_then(|(name, level)| Some((name, level.parse::<u8>().ok()?)))
            .unwrap_or((text, 1));
        let Some(catalog) = self.catalog.clone() else { return };
        let session = &mut self.session;
        let Some(game) = &mut session.game else { return };
        let id = match catalog.augment_named(name) {
            Ok(id) => id,
            Err(why) => {
                session.refused = Some((text.to_owned(), why));
                return;
            }
        };
        session.refused = None;
        let picks = &mut session.picks;
        if let Some(arena) = game.arena.as_deref_mut() {
            // The game never gives both.
            match id.as_str() {
                "adapt" => arena.augments.remove("escapade"),
                "escapade" => arena.augments.remove("adapt"),
                _ => None,
            };
            if arena.augments.len() >= MAX_AUGMENTS && !arena.augments.contains_key(&id) {
                return;
            }
            let most = catalog.augment_levels.get(&id).copied().unwrap_or(1);
            arena.augments.insert(id, level.clamp(1, most.max(1)));
            picks.chosen = arena.augments.keys().cloned().collect();
        } else {
            // What the player says stands, whatever the screen shows next.
            picks.learned.retain(|learned| *learned != id);
            if !picks.chosen.contains(&id) {
                if picks.chosen.len() >= MAX_CHOSEN {
                    return;
                }
                picks.chosen.push(id);
            }
        }
        self.bind_first_legendary();
        self.invalidate(true);
    }

    fn remove_augment(&mut self, id: &str) {
        let session = &mut self.session;
        session.refused = None;
        session.picks.chosen.retain(|held| held != id);
        session.picks.learned.retain(|held| held != id);
        if let Some(arena) = session.game.as_mut().and_then(|game| game.arena.as_deref_mut()) {
            arena.augments.remove(id);
        }
        self.invalidate(true);
    }
}
