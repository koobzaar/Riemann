// The shapes Rust serializes (crates/core/src/view, engine/output.rs, src-tauri/src/shell).

export type Tone = "up" | "down" | "zero" | "tie" | "muted" | "plain";

export interface DesignPoint {
  x: number;
  y: number;
}

export interface DesignRect {
  left: number;
  top: number;
  right: number;
  bottom: number;
}

/** An item is square, a Tear or a champion round, an augment line art on a disc. */
export type Shape = "square" | "round" | "glyph";

export interface Piece {
  id: string;
  name: string;
  icon: string | null;
  /** Drawn in place of a missing icon. */
  letter: string;
  shape: Shape;
}

export interface Coin {
  piece: Piece;
  state: "buy" | "stacking" | "waiting" | "augment";
}

export interface Slot {
  piece: Piece | null;
  place: "owned" | "next" | "later" | "out" | "empty";
  /** The share of its price the player holds, in percent. */
  ring: number | null;
  coin: Coin | null;
}

/** A number and its likely range, as shares of the width of a scale. */
export interface Spread {
  low: number;
  high: number;
  at: number;
}

export interface GoldLine {
  text: string;
  ready: boolean;
}

export interface Action {
  label: string;
  /** `null` goes back to the backend's item. */
  item: string | null;
}

export interface Note {
  piece: Piece | null;
  mark: "plain" | "refused" | "waiting";
  title: string;
  text: string;
  action: Action | null;
}

export interface Strip {
  slot: Slot | null;
  title: string;
  detail: string;
  ready: boolean;
  chip: [label: string, value: string] | null;
  note: Note | null;
}

export interface First {
  slot: Slot;
  title: string;
  name: string;
  text: string;
}

export interface Hero {
  slot: Slot;
  /** Empty when nothing backs a number. */
  value: string;
  tone: Tone;
  unit: string;
  gold: GoldLine | null;
  reason: string;
  tie: string | null;
}

export interface Sale {
  sell: Piece;
  buy: Slot;
  value: string;
  tone: Tone;
  title: string;
  text: string;
  gold: GoldLine | null;
}

export interface Anvils {
  title: string;
  text: string;
  done: number;
  target: number;
  count: string;
  detail: string;
}

export type Main =
  | ({ kind: "buy" } & Hero)
  | ({ kind: "sale" } & Sale)
  | ({ kind: "anvils" } & Anvils)
  | { kind: "rest"; title: string; text: string };

export interface Rival {
  piece: Piece;
  coin: Coin | null;
  detail: string;
  value: string;
  /** What the value counts, where the rows of the list count different things. */
  unit: string;
  tone: Tone;
  spread: Spread | null;
}

export interface Axis {
  zero: number;
  best: number;
  label: string;
}

export interface Rivals {
  title: string;
  axis: Axis | null;
  rows: Rival[];
  /** Clicking one makes it the next to buy. */
  pickable: boolean;
}

export interface Step {
  piece: Piece;
  coin: Coin | null;
  detail: string;
}

export interface Steps {
  title: string;
  rows: Step[];
  pickable: boolean;
}

export interface Tiles {
  title: string;
  tiles: { label: string; value: string; best: boolean }[];
  text: string;
}

export interface Held {
  text: string;
  pieces: [piece: Piece, level: string][];
  note: string | null;
}

export interface Track {
  slots: Slot[];
  record: string | null;
  notes: Note[];
  first: First | null;
  main: Main;
  rivals: Rivals[];
  sales: Sale[];
  later: Steps | null;
  boots: Step[];
  tiles: Tiles | null;
  held: Held | null;
}

export interface BuildCard {
  ids: string[];
  name: string;
  detail: string;
  value: string;
  tone: Tone;
  slots: Slot[];
}

export interface Picker {
  text: string;
  first: First | null;
  notes: Note[];
  builds: BuildCard[];
  boots: Step[];
  tiles: Tiles | null;
}

export type Body =
  | ({ layout: "strip" } & Strip)
  | ({ layout: "picker" } & Picker)
  | ({ layout: "track" } & Track)
  | { layout: "empty"; text: string };

export interface WhyRow {
  piece: Piece | null;
  text: string;
  detail: string;
  points: string;
  tone: Tone;
  damage: string;
  /** Where the bar starts and how wide it is, as shares of the column. */
  bar: [start: number, width: number];
}

export interface Versus {
  text: string;
  tie: string | null;
  zero: number;
  lines: [name: string, spread: Spread][];
}

export interface WhyCard {
  piece: Piece;
  title: string;
  /** The heads of the two number columns; the second is empty without damage. */
  columns: [string, string];
  rows: WhyRow[];
  /** The same total in few rows; empty when `rows` are few. */
  brief: WhyRow[];
  total: WhyRow | null;
  versus: Versus | null;
  facts: { label: string; value: string; tone: Tone }[];
  notes: { text: string; tone: Tone }[];
}

export interface Alert {
  piece: Piece | null;
  title: string;
  text: string;
  tone: Tone;
}

export interface Against {
  title: string;
  sure: string;
  faces: { piece: Piece; detail: string; alert: boolean }[];
  foes: { piece: Piece; detail: string; items: Piece[] }[];
  mix: { label: string; percent: number }[];
  worth: { label: string; before: string; after: string }[];
  alerts: Alert[];
  note: string | null;
}

export interface PanelView {
  title: string;
  switch_build: string | null;
  body: Body;
  /** On the tab of the reasons and the enemies. Empty in the strip. */
  details: string;
  /** Why each item of the panel, the one it leads with first. Empty in the strip. */
  why: WhyCard[];
  against: Against | null;
}

export interface BadgeView {
  card: DesignRect;
  /** What the card offers; empty when it could not be read. */
  id: string;
  best: boolean;
  tag: string;
  tag_tone: Tone;
  piece: Piece | null;
  line: string;
  extra: string;
  value: string;
  /** What the value counts, where it is not what the badges always show. */
  unit: string;
  tone: Tone;
}

export interface Effect {
  id: string;
  title: string;
  text: string;
  slots: Slot[];
  changes: { piece: Piece; detail: string; value: string; tone: Tone }[];
  trio: { pieces: [piece: Piece, held: boolean][]; title: string; text: string } | null;
  place: string;
}

export interface Table {
  columns: string[];
  /** Where the zero of the spreads is; `null` without spreads. */
  zero: number | null;
  rows: { id: string; name: string; detail: string; spread: Spread | null; values: [text: string, tone: Tone][] }[];
}

export interface OfferView {
  notice: { title: string; text: string } | null;
  effects: Effect[];
  table: Table | null;
  why: WhyCard[];
  held: Held | null;
}

export interface Offline {
  title: string;
  text: string;
}

export interface View {
  /** The game's own screen under the overlay. */
  mode: GameMode | null;
  /** The cards on offer, with a badge or without. */
  cards: DesignRect[];
  badges: BadgeView[];
  offer: OfferView | null;
  panel: PanelView | null;
  offline: Offline | null;
}

export type GameMode = "aram_mayhem" | "arena";

export interface Controls {
  overlay: boolean;
  /** `null` outside a match. */
  champion: Piece | null;
  mode: GameMode | null;
  /** `null` while a match goes well. `wrong`: something keeps Riemann from working. */
  message: { text: string; wrong: boolean } | null;
  cards: AskedCard[];
  /** The augments the player holds; `level` is 1 to 3 in Arena. */
  chosen: { piece: Piece; level: number }[];
  /** The player can hold one more. */
  room: boolean;
  /** Why what the player typed adds none. */
  refused: string | null;
  /** The game patch the recommendations come from. */
  patch: string | null;
}

/** A card on offer that the player has to name. */
export interface AskedCard {
  /** The card's identity on screen; a new card has a new one. */
  card: string;
  /** From 1 on the left. */
  position: number;
  /** What was read or typed on it. */
  text: string;
  /** `unknown`: the player's text for it names nothing. `twice`: another card reads the same.
   *  `held`: it reads as an augment the player has. */
  why: "unread" | "unknown" | "twice" | "held";
}

export type Theme = "dark" | "light";

/** Where the player put the blocks of the overlay, and how large they are. */
export interface Layout {
  /** The top left corner of the build, open or folded; `null`: the default spot. */
  bar: DesignPoint | null;
  /** That of the details; `null`: beside the shop. */
  details: DesignPoint | null;
  /** They stay open. Folded they show only for the item under the cursor. */
  details_open: boolean;
  /** Times the default size. */
  size: number;
}

export interface Info {
  version: string;
  locale: string;
  /** The player left the language to Windows. */
  auto_locale: boolean;
  locales: { code: string; name: string }[];
  theme: Theme;
  layout: Layout;
  problems: string[];
}

export type Ocr =
  | { state: "loading"; wanted: string }
  | { state: "ready"; wanted: string; fallback: string | null }
  | { state: "failed"; wanted: string; error: string };

export interface Snapshot {
  view: View | null;
  controls: Controls | null;
  info: Info | null;
  ocr: Ocr | null;
}

/** What `send` takes; mirrors `UiCommand` in src-tauri/src/shell/commands.rs. */
export type UiCommand =
  | { kind: "overlay"; on: boolean }
  | { kind: "toggle_panel" }
  | { kind: "correct"; card: string; text: string }
  | { kind: "add_augment"; text: string }
  | { kind: "remove_augment"; id: string }
  | { kind: "select_build"; ids: string[] }
  | { kind: "switch_build" }
  | { kind: "want"; item: string | null }
  | { kind: "locale"; code: string }
  | { kind: "theme"; theme: Theme }
  | ({ kind: "layout" } & Layout)
  | { kind: "quit" };
