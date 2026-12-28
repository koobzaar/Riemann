//! Test doubles shared by the analysis and engine tests: a backend answering with responses
//! recorded from the real one (`scripts/record-api-fixtures.ps1`), the same with some answers
//! rewritten, and a title reader.

use std::sync::{
    Mutex, OnceLock,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};

use riemann_vision::Gray;
use serde_json::{Value, json};

use crate::{
    api::{
        AugmentsRequest, AugmentsResponse, Candidate, GameMode, Health, ItemPool, ItemsRequest, ItemsResponse,
        LiveMapping, ResolveRequest, Resolved, Score,
    },
    source::{Backend, SourceError, TitleReader},
};

pub fn fixture<T: serde::de::DeserializeOwned>(name: &str) -> T {
    let path = format!("{}/tests/fixtures/api/{name}.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).expect("recorded fixture")).expect("matches the contract")
}

/// Gives the catalog of Mayhem the stat shards as the backend names them: the ones of Arena, whose
/// recording has them. The recording of Mayhem is from before the backend sent any.
pub fn with_shards(mapping: &mut LiveMapping) {
    mapping.shard_names = fixture::<LiveMapping>("live_mapping_arena").shard_names;
}

/// The answers were recorded ranked by power. By win rate, as the client asks, the backend sorts
/// them so.
pub fn by_win_rate<T>(ranked: &mut [T], score: impl Fn(&T) -> &Score) {
    ranked.sort_by(|a, b| score(b).composite_score.total_cmp(&score(a).composite_score));
}

/// The backend continues past the core by its own count, which has Rite of Ruin in it.
pub fn past_core(request: &ItemsRequest<'_>) -> bool {
    static CATALOG: OnceLock<LiveMapping> = OnceLock::new();
    let catalog = CATALOG.get_or_init(|| fixture("live_mapping_aram_mayhem"));
    let finished = |id: &&String| catalog.is_legendary(id) || id.as_str() == "rite_of_ruin";
    request.continue_after_core && request.context.current_items.iter().filter(finished).count() >= 3
}

#[derive(Default)]
pub struct Recorded {
    pub items: Mutex<Vec<Value>>,
    pub offers: Mutex<Vec<Value>>,
    pub mapping_calls: AtomicUsize,
    pub resolve_calls: AtomicUsize,
    /// Answers item requests for another catalog snapshot (a backend re-sync mid-analysis).
    pub resynced: bool,
    /// What an Arena offer says about rerolling the cards that lose.
    pub reroll_others: Option<f64>,
    /// The level that the first Arena card is offered at.
    pub level: Option<u8>,
}

impl Recorded {
    pub fn requests(&self) -> Vec<Value> {
        self.items.lock().expect("unpoisoned").clone()
    }
}

impl Backend for Recorded {
    fn health(&self) -> Result<Health, SourceError> {
        Ok(fixture("health"))
    }

    fn mapping(&self, mode: GameMode) -> Result<LiveMapping, SourceError> {
        self.mapping_calls.fetch_add(1, Ordering::SeqCst);
        Ok(fixture(&format!("live_mapping_{}", mode.as_str())))
    }

    /// A card titled `?` came to nothing.
    fn arena(&self, request: &crate::arena::Request) -> Result<crate::arena::Decision, SourceError> {
        let body = serde_json::to_value(request).expect("serializable");
        self.items.lock().expect("unpoisoned").push(body);
        let cards = request.offer.as_deref().unwrap_or_default();
        let mut decision: crate::arena::Decision = fixture(match cards.first().map(|card| card.title.as_str()) {
            Some("Armor Shard +18") => "arena_stat",
            Some("ADAPt") => "arena_augment",
            Some(_) if request.removal => "arena_removal",
            Some("Aprimoramentos de nível") => "arena_event",
            Some(_) => "arena_offer",
            None => "arena_preparation",
        });
        decision.reroll_others = self.reroll_others;
        if let Some(first) = decision.ranked.iter_mut().find(|choice| choice.index == Some(0)) {
            first.level = self.level.or(first.level);
        }
        decision.unreadable = (0..cards.len()).filter(|index| cards[*index].title == "?").collect();
        decision.ranked.retain(|choice| choice.index.is_none_or(|index| !decision.unreadable.contains(&index)));
        Ok(decision)
    }

    fn resolve_augment(&self, request: &ResolveRequest<'_>) -> Result<Resolved, SourceError> {
        self.resolve_calls.fetch_add(1, Ordering::SeqCst);
        Ok(resolved_in(&fixture("live_mapping_aram_mayhem"), request))
    }

    fn items(&self, request: &ItemsRequest<'_>) -> Result<ItemsResponse, SourceError> {
        let body = serde_json::to_value(request).expect("serializable");
        self.items.lock().expect("unpoisoned").push(body);
        let name = match request.item_pool {
            ItemPool::Boots => "items_boots",
            ItemPool::Shop if past_core(request) => "items_post_core",
            ItemPool::Shop => "items_opening",
            ItemPool::All => {
                return Err(SourceError::Unavailable("not recorded".into()));
            }
        };
        let mut response: ItemsResponse = fixture(name);
        by_win_rate(&mut response.recommendations, |rec| &rec.score);
        if self.resynced {
            response.snapshot_id = "snap_newer".into();
        }
        Ok(response)
    }

    fn augments(&self, request: &AugmentsRequest<'_>) -> Result<AugmentsResponse, SourceError> {
        self.offers.lock().expect("unpoisoned").push(serde_json::to_value(request).expect("serializable"));
        let mut response: AugmentsResponse = fixture("augments");
        by_win_rate(&mut response.recommendations, |rec| &rec.score);
        Ok(response)
    }
}

/// What the backend answers with `mapping` for a catalog: an augment named exactly, in the
/// request's language only (every language for `auto`). Of augments that share the name it says
/// that it cannot tell which, and names them all as close as each other.
fn resolved_in(mapping: &LiveMapping, request: &ResolveRequest<'_>) -> Resolved {
    let named = match request.locale {
        "auto" => {
            let id = mapping.augment_named(request.text).ok();
            id.map(|id| (id, request.text.to_owned())).into_iter().collect()
        }
        locale => mapping.augments_titled(locale, request.text),
    };
    let mut resolved: Resolved = fixture("resolve_augment_unresolved");
    match <[_; 1]>::try_from(named) {
        Ok([(id, name)]) => {
            resolved.display_name = Some(name);
            resolved.canonical_id = Some(id);
            resolved.resolved = true;
        }
        Err(named) if named.is_empty() => {}
        Err(named) => {
            let candidate = |(canonical_id, display_name)| Candidate { canonical_id, display_name, confidence: 1.0 };
            resolved.reason = "ambiguous_match".into();
            resolved.candidates = named.into_iter().map(candidate).collect();
        }
    }
    resolved
}

pub type ItemsAnswer = Box<dyn Fn(&ItemsRequest<'_>) -> Option<Result<ItemsResponse, SourceError>> + Send + Sync>;

/// The recorded backend with its catalog rewritten by `mapping` and some item answers rewritten
/// by `items` (`None` keeps the recorded one).
pub struct Rewritten {
    pub recorded: Recorded,
    pub mapping: fn(&mut LiveMapping),
    pub items: ItemsAnswer,
    /// Titles the catalog does not name exactly time out.
    pub resolve_down: bool,
    /// Texts any resolve refuses with a 422, as the backend refuses a request it cannot take.
    pub refused: &'static [&'static str],
    /// Health names a newer snapshot: the backend synced since.
    pub synced: AtomicBool,
}

impl Rewritten {
    pub fn items(items: ItemsAnswer) -> Self {
        Self {
            recorded: Recorded::default(),
            mapping: |_| {},
            items,
            resolve_down: false,
            refused: &[],
            synced: AtomicBool::new(false),
        }
    }
}

impl Backend for Rewritten {
    fn arena(&self, request: &crate::arena::Request) -> Result<crate::arena::Decision, SourceError> {
        self.recorded.arena(request)
    }
    fn health(&self) -> Result<Health, SourceError> {
        if self.synced.load(Ordering::SeqCst) {
            return Ok(Health { snapshot_id: Some("snap_newer".into()), ..self.recorded.health()? });
        }
        self.recorded.health()
    }

    fn mapping(&self, mode: GameMode) -> Result<LiveMapping, SourceError> {
        let mut mapping = self.recorded.mapping(mode)?;
        (self.mapping)(&mut mapping);
        Ok(mapping)
    }

    fn resolve_augment(&self, request: &ResolveRequest<'_>) -> Result<Resolved, SourceError> {
        if self.refused.contains(&request.text) {
            self.recorded.resolve_calls.fetch_add(1, Ordering::SeqCst);
            return Err(SourceError::Status(422));
        }
        if self.resolve_down {
            return Err(SourceError::Timeout);
        }
        self.recorded.resolve_calls.fetch_add(1, Ordering::SeqCst);
        Ok(resolved_in(&self.mapping(request.mode)?, request))
    }

    fn items(&self, request: &ItemsRequest<'_>) -> Result<ItemsResponse, SourceError> {
        (self.items)(request).unwrap_or_else(|| self.recorded.items(request))
    }

    /// The recorded ranking of the augments asked for.
    fn augments(&self, request: &AugmentsRequest<'_>) -> Result<AugmentsResponse, SourceError> {
        let mut ranked = self.recorded.augments(request)?;
        ranked.recommendations.retain(|r| request.offered_augments.contains(&r.canonical_id));
        Ok(ranked)
    }
}

/// Reads every card as the same text and counts the reads.
#[derive(Default)]
pub struct Reader {
    pub text: String,
    pub reads: AtomicUsize,
}

impl Reader {
    pub fn reads(&self) -> usize {
        self.reads.load(Ordering::SeqCst)
    }
}

impl TitleReader for Reader {
    fn read(&self, _: &Gray) -> Result<String, SourceError> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        Ok(self.text.clone())
    }
}

/// The same rolls for the same seed (SplitMix64).
pub struct Dice(pub u64);

impl Dice {
    pub fn roll(&mut self, sides: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((mixed ^ (mixed >> 31)) % sides as u64) as usize
    }
}

/// Where every value of `answer` is, itself left out.
fn places(at: &str, answer: &Value, found: &mut Vec<String>) {
    let inside: Vec<(String, &Value)> = match answer {
        Value::Array(values) => {
            values.iter().enumerate().map(|(index, value)| (format!("{at}/{index}"), value)).collect()
        }
        Value::Object(fields) => fields.iter().map(|(name, value)| (format!("{at}/{name}"), value)).collect(),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => Vec::new(),
    };
    for (at, value) in inside {
        places(&at, value, found);
        found.push(at);
    }
}

/// Puts something else, of any kind and size, in one place of `answer`.
pub fn damage(answer: &mut Value, dice: &mut Dice) {
    let mut found = Vec::new();
    places("", answer, &mut found);
    let place = &found[dice.roll(found.len())];
    let value = answer.pointer_mut(place).expect("a place of the answer");
    *value = match (dice.roll(4), value.take()) {
        (0, Value::Array(mut values)) => {
            values.reverse();
            values.into()
        }
        (1, Value::Array(mut values)) => {
            values.extend(values.clone());
            values.into()
        }
        (2, Value::Array(_)) => json!([]),
        (_, Value::Number(_)) => {
            [json!(0), json!(-1), json!(1e308), json!(-1e308), json!(9e8), json!(0.000_1)][dice.roll(6)].clone()
        }
        (_, Value::String(text)) => {
            [json!(""), json!("W".repeat(200)), json!("unheard_of"), json!(format!("{text} {text}"))][dice.roll(4)]
                .clone()
        }
        (_, Value::Bool(yes)) => json!(!yes),
        (_, _) => Value::Null,
    };
}
