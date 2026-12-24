# AGENTS.md: the Riemann Windows client

Read this before changing anything under `client/`. It is the contract for every contributor,
human or AI: how to set up, how to build and debug, where code goes, and the bar a change must
clear to be merged. The design and the reasons behind it are in [ARCHITECTURE.md](ARCHITECTURE.md).
The backend (a private Python/FastAPI service) has its own repository and rules; the client only
talks to it over HTTP.

## What the client is

A Windows overlay for League of Legends. It reads the running match (Live Client Data API),
watches the screen for augment offers, reads the card titles with Windows OCR, asks
the backend to rank them, and draws badges and a Build panel over the game. It is a Tauri 2 app:
Rust does all the work, and a Svelte 5 + TypeScript page renders what Rust decides.

```
client/
  crates/core      pure domain: API types, match parsing, rules, texts, view model, engine
  crates/vision    pixels only: panel detection, card crops, title signatures, OCR input
  crates/sources   the outside world: HTTP backend, Live Client, screen grab, Windows OCR,
                   Riot settings; `registry.rs` is the one place that names concrete sources
  crates/testdata  recorded frames and Live Client readings for tests (`recorded/`)
  app/src-tauri    the app: runtime threads, Win32 window tracking, settings, Tauri shell
  app/ui           the two pages (overlay.html, controls.html), Svelte 5 + TypeScript
  locales          one JSON file per language, embedded at build time
  scripts          maintenance scripts (recording backend fixtures)
```

Dependencies point one way: `vision` ← `core` ← `sources` ← `app`. `vision` knows nothing of
the game, `core` does no IO of its own and knows no OS, `sources` implements `core`'s traits,
and only `app` knows Tauri and Win32. Never add an edge against this direction.

### How a frame becomes a badge

1. The **tracker** thread (30 Hz) finds the League window, reads the game's language once per
   window, places the overlay over the client area, and hit-tests the cursor.
2. The **capture** thread grabs a thin band of the screen (4–8 Hz only while an offer can be on
   screen), and the full card area once the band says a panel is there; `vision` turns it into
   a `Panel`.
3. Every input becomes an `Event` on one bounded channel. The **engine** thread owns the only
   `Engine` and runs the pure reducer `handle(Event, now) -> Vec<Effect>`. It never does IO.
4. `Effect::Analyze(Work)` goes to a latest-wins slot. Two **analysis** workers resolve each
   card's title (catalog first, backend fuzzy match second) and ask the backend for rankings,
   in parallel, checking between steps whether the engine moved on.
5. The engine composes a semantic `View` (every text already rendered in Rust) and emits it
   only when it changed; the page lays it out. The page never decides anything.

Everything time-based in the engine takes `now` as an argument, so tests drive time by hand.

## Environment

| Need | Version | Notes |
|---|---|---|
| Windows | 10 21H2+ or 11, x64 | the client is Windows-only; `main.rs` refuses other targets |
| Rust | stable, MSRV 1.92 (edition 2024) | `rustup default stable`; developed on 1.99 |
| MSVC linker | [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) | the "Desktop development with C++" workload; Rust links with it |
| Node.js + npm | Node 22.18+ | the UI build, its tests (run as TypeScript) and the Tauri CLI |
| WebView2 | Evergreen runtime | ships with Windows 11; the installer bootstraps it elsewhere |
| OCR language pack | one per language you test | see "Windows OCR" below |
| Backend | a running Riemann backend | the hosted one or one on this machine |

No other C/C++ toolchain is needed. Installing the build tools takes admin rights; the client's
installer does not, it is per user.

### Windows OCR

Card titles are read by `Windows.Media.Ocr`, which needs the OCR capability of each language.
Check and add it from an admin PowerShell:

```powershell
Get-WindowsCapability -Online | Where-Object Name -like 'Language.OCR*'
Add-WindowsCapability -Online -Name 'Language.OCR~~~pt-BR~0.0.1.0'
```

Without it the Riemann window says which language is missing and the titles fall back to
another installed OCR language. The `windows_ocr` tests read the recorded titles in pt-BR and
fail on a machine without that pack, as the overlay would misread them.

## Commands

Run everything from `client/` unless the line says otherwise.

```powershell
cargo fmt --all                                         # format (rustfmt.toml: width 120)
cargo clippy --workspace --all-targets -- -D warnings   # lint; must be clean
cargo test --workspace                                  # all Rust tests
cd app; npm ci                                          # once, and after package.json changes
cd app; npm run check                                   # Svelte + TypeScript check
cd app; npm test                                        # the pages' logic and rendered components (node --test)
cd app; npm run gallery                                 # every screen of the overlay in a browser, without the game
cd app; npx tauri dev                                   # run the app with hot-reloaded pages
cd app; npx tauri build                                 # release build + NSIS installer
.\scripts\record-api-fixtures.ps1 -Backend <url> -Key <key>  # re-record backend fixtures
```

The client asks the backend at `http://127.0.0.1:8000`, or at the address in
`RIEMANN_DEFAULT_BACKEND` when it is built. The player has no setting for it.

## Debugging

- **Logs.** `log::info!`, `warn!` and `error!` go to `%LOCALAPPDATA%\Riemann\riemann.log`, and in
  debug builds to the terminal that runs `npx tauri dev` too. Panics and errors in the pages'
  scripts land there. Never log a key or a player's name; problems the player must see go to the
  Riemann window.
- **Overlay.** `npm run gallery` runs the real overlay page over an outline of the game, with the
  views `crates/core/src/view/tests.rs` draws: pick a situation, a language and a screen size. It is
  the first place to look at a change of layout, and the pictures in the README come from it.
- **Pages.** In debug builds, right-click the Riemann window and choose Inspect. The in-game overlay blocks the context menu. Every
  output is also kept for the `snapshot` command, so a reloaded page shows the current state.
- **Settings** live in `%LOCALAPPDATA%\Riemann\settings.json`. Delete it to start fresh.
- **Recorded match.** Point the game source at a recorded `allgamedata` document:
  `"game": { "kind": "fixture", "path": "C:\\path\\to\\allgamedata.json" }` in the settings.
  The file is read on every poll, so edit it while the app runs. It replaces only the Live Client:
  capture and analysis still follow a focused League window, so without one only the Riemann
  window shows the match. The engine tests drive the whole flow without a game.
- **Vision.** The recorded frames in `crates/testdata/recorded` are real matches;
  a vision change is checked against all of them by `crates/vision/tests/recorded.rs`.
- **Backend contract.** `crates/core/tests/fixtures/api/*.json` are real backend responses. When
  the backend's contract changes, re-record them and let the contract tests fail first.
- **Threads** are named (`engine`, `analysis-0`, `capture`, `tracker`, `ocr-load`, ...): a
  debugger or Process Explorer shows which one is busy.

## Rules that block a merge

Each of these is a blocker, with or without a written reason.

1. **No `unsafe`.** Every crate carries `#![forbid(unsafe_code)]`; the workspace lints forbid it
   too. No FFI declared by us. OS access goes through crates that expose safe APIs (`windows`
   WinRT projections, `winsafe`, `xcap`, Tauri). A dependency added only to do unsafe work for
   us is the same violation.
2. **No silencing.** No `#[allow(...)]` or `#[expect(...)]`, no `let _ = x;` to quiet the
   compiler, no ignored `Result`, no `unwrap`/`expect` on data from outside (game, network,
   files, the player). `expect` is fine on invariants the code itself guarantees, with a message
   that names the invariant.
3. **No workarounds.** No placeholder functions, dead parameters, sleeps used to synchronize,
   magic retries, or catch-all `_ =>` arms that would swallow a new variant. Fix the cause.
4. **Bounded resources.** Every cache, channel and queue has a bound. Threads are named and
   live for the app's life, end with their channel, or end with the scope that started them
   (`analysis::spawn`, a few per analysis), and a refused thread is an error, never a panic. No
   lock held across IO or across another lock. `Arc<Mutex<_>>` only where ownership cannot
   express the sharing.
5. **The engine thread never blocks.** No IO, no waiting on a lock another thread holds while
   doing IO, no synchronous call into the UI. Hand work to a thread with a slot or channel.
6. **Dependencies from known publishers only.** Prefer the standard library. A new crate or npm
   package needs a reason in the PR, a well-known maintainer, an active release history and no
   advisories. npm versions are pinned exactly; `npm audit` must report 0 vulnerabilities.
7. **Same outcome for the player.** Recommendations, texts and when panels appear must not
   change unless the change is the point of the PR and says so.
8. **Never commit `specs/`, secrets, or generated folders** (`target/`, `node_modules/`, `dist/`,
   `app/src-tauri/gen/`).

## Writing code that gets accepted

The bar is code a newcomer can change safely a year from now.

### Shape

- **One responsibility per module and per function**, named for what it does. A file past
  ~300 lines usually holds two ideas: split it along the seam (see `api/`, `why/`, `engine/`).
- **Smallest visibility that works.** `pub(crate)`/`pub(super)` by default; `pub` is API.
- **Types that make invalid states unrepresentable.** An enum over a struct of optional fields;
  a constructor that checks sizes over public fields (see `vision::Title::new`).
- **Errors that carry meaning.** `thiserror` enums whose variants a caller handles differently.
  `SourceError` has a fixed meaning: `Unavailable` is retried silently, `Timeout`, `Status` and
  `Invalid` are faults. Map external errors into it at the source, once.
- **No needless abstraction.** A trait exists because there are two implementations or a test
  double; a generic exists because there are two types. Otherwise write the concrete thing.
- **Idiomatic and plain.** Iterators, borrowing, `Option`/`Result` combinators, `let else`;
  nothing clever that needs a comment to follow.

### Comments

Write a comment only where the code is ambiguous or a decision needs its reason: a threshold
measured on recorded data, a Windows quirk, a deliberate difference from the old client. Never
restate what the code says; a doc comment that repeats the function name is deleted in review.
Module doc comments (`//!`) say what the module is for, in one to three lines.

### Performance: the slowest 1%

The overlay runs beside a game; a stutter matters more than the average. On every hot path
(capture 4–8 Hz, inspection, OCR, rendering):

- no allocation per frame where a buffer can be reused, no PNG or JSON encode/decode;
- no O(n²) over pixels or catalogs; build an index once per catalog (see `api/titles.rs`);
- every network call has a timeout, and work whose result is already stale stops at its next
  check instead of finishing;
- outputs are sent only when they changed;
- first-use costs (OCR engine, HTTP agent, TLS) are paid at startup or when a game is found,
  not on the first offer.

Say in the PR what a hot-path change costs and how you measured it.

### Adding things

| You want to... | Touch |
|---|---|
| add a data source (another game API, another OCR) | implement the trait in `core::source`, add a file in `crates/sources`, a variant in `registry.rs` |
| add a player command | `UiCommand` in `app/src-tauri/src/shell/commands.rs`, `engine::Command`, the handler in `Engine::on_command`, then the page |
| add a rule or recommendation text | `core::rules` or `core::why`, its strings in every `locales/*.json`, a test on recorded data |
| change what the overlay shows | `core::view` (what) and `app/ui` (how it looks); keep the current modern, clean look |
| add a language | one `locales/<code>.json` with a full `_meta` block; `build.rs` validates it at build time |
| support another game mode | `api::GameMode`, its vision `Profile`, its rules; the engine stays mode-agnostic |

### Texts and languages

Every player-visible string lives in `locales/<code>.json` (flat keys, `{name}` placeholders);
Rust renders dynamic text through `core::i18n` and the page gets static labels from the
`strings` command. No literal player-facing text in Rust or Svelte.

Two languages exist on purpose: the **player's** (settings, else Windows), used for every text
the client writes, and the **game's** (`globals.locale` in the Riot client settings next to the
game), used to read and resolve card titles. Keep them apart.

### The UI

Svelte 5 with runes and TypeScript, two pages: the overlay (`overlay/`) and the Riemann window
(`controls/`), which has as few settings as possible. The overlay lays out on a design stage of at least
1920 × 1080 pixels, scaled to the window (`design_scale` in Rust and `stageOf` in the page are the
same rule), and keeps clear of what the game draws, measured in
`crates/testdata/recorded/geometry.md`. A page receives `view`, `controls`, `info`, `ocr`, `cursor` and `pulse` events, and
calls the commands in `shell/commands.rs`. It holds no game logic and makes no network calls. It must
answer every `pulse`: a page that goes quiet is loaded again. The overlay is click-through except
over the regions the page reports, so any new clickable element must be in `regions`
(`{@attach clickable}`, or `hoverable` for one that only answers the cursor). The colours of both
pages are the variables of `lib/theme.css`, in every theme; the dark one is the default. Nothing in it moves for long: an endless
animation draws the whole window again and again beside the game.

## Tests

Keep only tests that would catch a real bug:

- behavior on recorded data: real frames, real backend responses, real Live Client documents;
- edge cases: empty, huge, malformed and hostile input, odd resolutions, time going backwards;
- a regression test for every bug fixed, named for the behavior it protects.

Do not test getters, serde derives, constants, or how something is implemented. Name tests as
sentences about behavior (`a_covered_title_keeps_the_badges_for_a_moment`). A test whose data
is missing must fail, not pass. The engine is tested through `handle` with a hand-driven
clock; analysis against `core::testing::Recorded`; vision against the recorded frames. The
pages keep their geometry in pure modules (`app/ui/src/overlay/layout.ts`) tested with `node --test`.

What the overlay can show is one list of situations (`every` in `crates/core/src/view/tests.rs`), kept
as a file that the page's tests render too: every text the core writes must be on the page. A new
thing to show is a new situation there. `npm run gallery` writes the file again; look at the screens
it changes.

## Before opening a pull request

- [ ] `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` and
      `cargo test --workspace` are clean; `npm run check` and `npm test` too if the UI changed.
- [ ] No rule from "Rules that block a merge" is broken.
- [ ] New behavior has a test that fails without the change.
- [ ] Player-visible strings are in every locale file.
- [ ] Hot-path changes say their cost.
- [ ] Ran the app (`npx tauri dev`) if the change touches the shell, the runtime or the UI.

Commits and PR titles follow Conventional Commits (`feat(client): ...`, `fix(vision): ...`,
`refactor(core): ...`), one logical change each, in English.

Reviewers check four things, in this order: the blocking rules; the slowest 1% (allocations,
locks, timeouts, stale work); edge cases; function quality and tests. Findings come back with
a file:line and a concrete fix.
