// The shapes Rust serializes (crates/core/src/view, engine/output.rs, src-tauri/src/shell).

export type Tone = "up" | "down" | "zero" | "tie" | "muted" | "plain" | "gold" | "bright" | "silver";
export type Toned = [text: string, tone: Tone];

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

export interface WhyLine {
  text: string;
  value: string;
  tone: Tone;
  icon_url: string | null;
  letter: string;
  code: string;
}

export interface WhySection {
  title: string;
  total: string;
  lines: WhyLine[];
}

export interface Ledger {
  score: string;
  sections: WhySection[];
}

export type Titled = [title: string, ledger: Ledger];

export type Step = "owned" | "next" | "future";

export interface Tile {
  id: string;
  name: string;
  icon: string | null;
  letter: string;
  coin: boolean;
  reason: string;
  delta: number | null;
  step: Step | null;
  ring: Tone | null;
  ledger: Titled | null;
}

export interface BadgeView {
  name: string;
  icon?: string;
  power_ranked?: boolean;
  evidence: {
    standing: string | null;
    games: string | null;
    interval: string | null;
    interval_bounds?: [number, number] | null;
    chance: string | null;
    margin: string | null;
    item: [string, string | null] | null;
    power: [number, string] | null;
    synergy_summary?: string | null;
    synergies?: WhyLine[];
    power_breakdown?: WhyLine[];
  };
  card: DesignRect;
  first: boolean;
  trap: boolean;
  rank: Toned | null;
  close_call: string | null;
  value: Toned;
  fill: number | null;
  stats: Toned | null;
  /** The statistic's label when it is not the win rate (Arena: top 4). */
  stats_label?: string;
  why: WhyLine[];
}

export interface Choice {
  tile: Tile;
  stat: Toned | null;
}

export interface BootsLine {
  tile: Tile;
  title: string;
  reason: string;
}

export type Boots =
  | { kind: "none" }
  | { kind: "named"; label: string; tile: Tile }
  | { kind: "compact"; label: string; tile: Tile }
  | { kind: "split"; lines: BootsLine[] };

export interface DefenseChip {
  tile: Tile;
  ratio: string;
  best: boolean;
}

export interface DefenseRow {
  context: string;
  label: string;
  chips: DefenseChip[];
  ledger: Titled;
}

export interface Footer {
  or_label: string;
  choices: Choice[];
  boots: Boots;
  defense: DefenseRow | null;
}

export interface Labeled {
  label: string;
  tile: Tile;
}

export interface Hero {
  label: string;
  tile: Tile;
  stat: Toned | null;
  games: string | null;
  tie: [Labeled, string | null] | null;
}

export interface BuildCard {
  name: string;
  tag: Toned;
  starters: Tile[];
  items: Tile[];
  ids: string[];
}

export interface SwapRow {
  sell: Tile;
  buy: Tile;
  headline: string;
  detail: Toned;
  ready: boolean;
}

export interface Track {
  hero: Hero | null;
  heading: Toned;
  count: string;
  target: number;
  steps: Tile[];
  open_slots: number;
  tear_for: string | null;
  tear_next: [label: string, name: string] | null;
  swaps: [Toned, SwapRow[]] | null;
  footer: Footer;
}

export type Body =
  | { layout: "picker"; required: Labeled | null; heading: string; hint: string; builds: BuildCard[]; footer: Footer }
  | { layout: "core_complete"; heading: string; count: string; choices: [Tile, string][]; footer: Footer | null }
  | ({ layout: "track" } & Track)
  | ({ layout: "footer" } & Footer)
  | ({ layout: "arena" } & ArenaBody)
  | { layout: "empty"; text: string };

export interface ArenaBody {
  champion: Labeled | null;
  phase: string;
  opponent: { label: string; champions: Tile[]; seen: { champion: Tile; augments: Tile[] }[] } | null;
  mix: string;
  penetration: string | null;
  partial: string | null;
  run: string | null;
  notice: string | null;
  hero: Hero | null;
  route: { heading: Toned; count: string; steps: Tile[]; detail: string } | null;
  or_label: string;
  choices: Choice[];
  boots: Boots;
  swap: SwapRow | null;
  augments_label: string;
  augments: Tile[];
  augments_note: string | null;
}

export interface PanelView {
  bar: string;
  minimized: boolean;
  preview: Tile | null;
  switch_build: string | null;
  /** Said on the bar while the backend does not answer. */
  offline?: string;
  body: Body | null;
}

export interface View {
  /** The cards on offer, with a badge or without. */
  cards: DesignRect[];
  badges: BadgeView[];
  panel: PanelView | null;
}

export type GameMode = "aram_mayhem" | "arena";

export interface Controls {
  status: string;
  mode: GameMode | null;
  champion: string | null;
  cards: OfferedCard[];
  chosen: string[];
  weapon: string | null;
  overlay: boolean;
  confirm_mayhem: boolean;
  locale: string;
}

export interface OfferedCard {
  /** The card's identity on screen; a new card has a new one. */
  card: string;
  /** `null` needs a correction. */
  name: string | null;
  /** What was read or typed on it when it resolved to nothing. */
  read: string | null;
}

export interface Info {
  version: string;
  backend: string;
  backend_key: string;
  locale: string;
  /** The player left the language to Windows. */
  auto_locale: boolean;
  locales: { code: string; name: string }[];
  bar: DesignPoint | null;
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
  | { kind: "confirm_mayhem"; on: boolean }
  | { kind: "correct"; card: string; text: string }
  | { kind: "chosen"; texts: string[] }
  | { kind: "bind"; text: string }
  | { kind: "select_build"; ids: string[] }
  | { kind: "switch_build" }
  | { kind: "locale"; code: string }
  | { kind: "backend"; url: string; key: string }
  | { kind: "bar"; x: number; y: number };
