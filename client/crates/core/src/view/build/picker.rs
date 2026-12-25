//! Before the first Legendary: the builds to pick from.

use super::{
    super::{
        against,
        panel::{BuildCard, First, Mark, Note, Picker},
        piece::{Place, of},
    },
    Panel,
};
use crate::{
    analysis::{BuildOption, TEAR_ID},
    api::BuildSource,
    why::{Points, Tone},
};

impl Panel<'_> {
    pub(super) fn picker(&self) -> Picker {
        let l = self.pen.l;
        let items = self.items;
        // A chosen augment asks for this item (an upgrade, Weapon of Destiny's class item): it
        // comes before picking a build. With a finished item owned the shopping goes on without one.
        let under_way = items.path.iter().any(|row| row.owned);
        let asked = items.shop.first().filter(|first| first.required || under_way);
        let tear = items.builds.iter().flat_map(|build| &build.starters).find(|row| row.id == TEAR_ID);
        Picker {
            text: l.t("panel.pick_text").to_owned(),
            first: asked.map(|row| First {
                slot: self.slot(row),
                title: l.t("panel.buy_first").to_owned(),
                name: row.name.clone(),
                text: self.reason(row),
            }),
            notes: tear
                .map(|row| Note {
                    piece: Some(of(row)),
                    mark: Mark::Plain,
                    title: l.t("panel.start_with_tear").to_owned(),
                    text: l.t("panel.tear_coin").to_owned(),
                    action: None,
                })
                .into_iter()
                .collect(),
            builds: items.builds.iter().enumerate().map(|(rank, build)| self.build_card(rank, build)).collect(),
            boots: self.boots(),
            tiles: items.matchup.as_ref().map(|matchup| against::defense(matchup, self.pen)),
        }
    }

    fn build_card(&self, rank: usize, build: &BuildOption) -> BuildCard {
        let l = self.pen.l;
        let games = || l.games(f64::from(build.games));
        let augment = build.items.first().and_then(|row| row.augment.as_deref()).filter(|_| build.fits);
        let detail = match (build.source, augment) {
            (BuildSource::Riemann, _) if build.games == 0 => l.t("panel.build.riemann_new").to_owned(),
            (BuildSource::Riemann, _) => l.tf("panel.build.riemann", &[("games", &games())]),
            (BuildSource::Popular, _) if rank == 0 => l.tf("panel.build.most", &[("games", &games())]),
            (BuildSource::Popular, Some(augment)) => {
                l.tf("panel.build.fits", &[("augment", &self.pen.augment(augment).name), ("games", &games())])
            }
            (BuildSource::Popular, None) => l.tf("panel.build.other", &[("games", &games())]),
        };
        BuildCard {
            ids: build.items.iter().map(|row| row.id.clone()).collect(),
            name: build.items.first().map(|row| row.name.clone()).unwrap_or_default(),
            detail,
            value: build.gain.map(|gain| gain.text(l)).unwrap_or_default(),
            tone: build.gain.map_or(Tone::Zero, Points::tone),
            slots: build
                .items
                .iter()
                .enumerate()
                .map(|(place, row)| self.pen.slot(row, if place == 0 { Place::Next } else { Place::Later }, None))
                .collect(),
        }
    }
}
