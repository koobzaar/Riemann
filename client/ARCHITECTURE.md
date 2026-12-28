# Architecture of the Riemann Windows client

How the client is built and why. [AGENTS.md](AGENTS.md) has the rules, the commands and the
setup; this file has the design. The backend (a private Python/FastAPI service) is a separate
program that the client reaches over HTTP only.

## What it does

During a League of Legends match the client reads the game state from the Live Client Data API,
watches the screen for an augment offer, reads the card titles with Windows OCR, asks
the backend to rank the cards and the next items, and draws the answer over the game: a verdict on
each card with the reasons beside them, and what to buy next. Everything the player sees is decided
in Rust; two web pages only lay it out.

## Crates

```
vision  ←  core  ←  sources  ←  app
```

| Crate | Owns | Never does |
| --- | --- | --- |
| `riemann-vision` | pixels: the card profiles of each mode, the probe band, panel inspection, title crops and their signatures, the OCR input image | know about the game or do IO |
| `riemann-core` | the domain: backend API types, match parsing, rules, i18n, the "why" texts, the view model, the engine and the analysis over the source traits | IO of its own, OS calls |
| `riemann-sources` | the outside world behind `core::source` traits: HTTP backend, Live Client, screen grab, Windows OCR, the game's language from its settings file | decide anything |
| `riemann-app` | the Tauri app: runtime threads, Win32 window tracking, settings, the overlay and controls windows, the tray | game rules |
| `riemann-testdata` | frames and Live Client readings recorded in real matches, for the other crates' tests | ship |

`core` and `vision` are pure, so every rule is tested with plain values: the engine is driven by
hand-made events and a hand-driven clock, the analysis by recorded backend responses, vision by
recorded frames.

## Sources are plug-ins

`core::source` has one small synchronous trait per input:

| Trait | Job | Implementations |
| --- | --- | --- |
| `GameSource` | the Live Client `allgamedata` document | `LiveClient` (`https://127.0.0.1:2999`, Riot's CA embedded), `FixtureGame` (a JSON file, read on every poll) |
| `FrameSource` | an RGBA region of the screen, in physical virtual-desktop pixels | `Screen` (GDI through `xcap`) |
| `TitleReader` | a card title image to text | `WindowsOcr` (`Windows.Media.Ocr`, in process) |
| `Backend` | the recommender HTTP API | `HttpBackend` (one keep-alive agent) |

`sources::registry` is the only code that names a concrete source. Adding one is a file and a
variant there; removing one deletes both.

## Threads

Each input runs on its own named thread and turns what it sees into an `Event` on one bounded
channel. One engine thread owns all state.

| Thread | Rate | Work |
| --- | --- | --- |
| `tracker` | 30 Hz | finds the League window, places the overlay on its client area, reads the game's language once per window, hit-tests the cursor against the page's regions |
| `game` | 1 s in a match, 2 s otherwise | reads the Live Client |
| `capture` | off, 4 Hz, 8 Hz while a panel is up | grabs the probe band, then the card area once the band shows a panel; discards a grab when the window moved, lost focus or was covered |
| `engine` | per event, 10 Hz tick | `Engine::handle(Event, now) -> Vec<Effect>`, a pure reducer |
| `analysis-0`, `analysis-1` | per `Work` | resolve titles and ask the backend for rankings |
| `health` | every 30 s while something is shown, and from the start until the first answer | the backend's catalog snapshot |
| `ocr-load` | at start, when the titles' language changes, every 30 s after a failure | builds and warms the OCR reader for it |
| `settings` | per change | saves the settings file, then tells the engine and the pages |
| `match` | per change | saves what was picked in the match |
| `pulse` | every 3 s | asks the overlay page for a sign of life |
| `log` | per line | writes the log file |

The engine never waits: work goes to the analysis workers through a latest-wins slot (a new
`Work` replaces one nobody started, and the replaced one is answered as stale), and the other
effects go to slots, a non-blocking send or the pages' bridge. Every `Work`
carries the engine's revision; the app stores the current revision in an atomic after every
event, the analysis checks it between steps and stops early, and an answer for an old revision
is dropped. Two analyses can run at once, so a new state never waits behind a stale one stuck
on the network.

## From a frame to a badge

1. `capture` sends `Capture::Seen { client, panel }`, where `panel` is what `vision` found: an
   offer with its cards, the cards with some or all of them hidden (`Panel::Partial`: a tooltip,
   a reroll, the closing animation), a blocked state (an item selection), or nothing.
2. `vision::stabilize` follows the offer from frame to frame. A card stays itself, and keeps its
   title and badge, while its title only flickers and while it is hidden. A title the player
   corrected stays with that card, not its position.
3. On a new card the engine emits `Effect::Analyze(Work)`. The analysis reads each unread title
   (OCR takes ~3 ms a title), resolves it from the cached catalog when it is exactly one name,
   else through `/v1/resolve/augment` or `/v1/resolve/item`, and asks `/v1/recommend/augments` and `/v1/recommend/items` in
   parallel. In Arena one request carries the three titles, each without the heading the game
   writes over some names. A title that came to nothing is read again after 0.25 s, then at
   growing intervals up to 4 s. The first reading often catches the cards moving, so a ranking
   that misses one of them is not shown before the second.
   A title proposes every augment it may name, and what else is seen decides between them: the
   color of the card's frame, the augments held and the other cards of the offer
   (`analysis/cards.rs`). No name is treated apart. A card of a stat anvil of Mayhem names a stat
   shard, which the catalog lists and nothing ranks: it gets no badge and the player is not asked.
4. `engine::shown` keeps what is on the overlay and the cards it ranked. Only those cards have a
   badge, so a reroll takes one away and leaves the others. See "Badges hold".
5. The engine composes a `View`: where the offered cards are, their badges and what stands beside
   them, or the Build panel, every text already written in the player's language, every rectangle
   in design pixels. It emits the view only when it changed.
6. The overlay page lays the view out. It holds no game logic.

### What a view shows

One thing at a time, for the moment the player is in:

| Moment | On screen |
| --- | --- |
| cards on offer | a badge over each card, the best one framed; at their sides what it changes in the build, its reasons and the comparison of all of them |
| dead, in the shop, or an Arena preparation | the Build panel; the reasons of its item and the enemy team are in a second block, "Details", at the other side of the shop, folded until the player opens it |
| the start of a Mayhem match | the panel with the builds to choose from |
| fighting | a strip with the next item and whether the gold is enough |

Every number is an account (`why::account`): one row for each cause, in points of win rate and in
damage, that adds up to the total as it is shown. Causes too small to name are one row, "Everything
else", so the sum is always whole. A sale, a choice of the player and a build that changed by itself
say so in words.

A stat shard of the Arena has no results of its own to show. Its badge says what the stat goes from and to
on this champion, and what that is worth in damage or in health, whichever is more (`view/arena/shard.rs`).
Two shards within a tenth of each other are a tie.

One purchase of the Arena asks for an augment to give up. The cards have red corners then, which `vision` tells in
`Card::leaves`, and the request says `removal`. Each badge shows what is lost, and the first is the one that costs the least.

Under the cursor an item or a card shows its own reasons; a click on another item makes it the next
one, until it is bought or the player goes back to the suggestion. Gold alone never changes what is
suggested, and neither does a near tie: the item that led goes on until another is clearly better.

### Badges hold

A badge goes when its card does, and not because one frame could not be read:

- An Arena shard has the same title with other numbers. A card that was hidden, or whose title or
  rarity changed a little, is read again behind the badge it has.
- An answer that knows less of a card still on screen waits 2 s for a better one. After that the
  badges stay without their places.
- The offer that closed last is remembered. If exactly the same cards are back (the scoreboard,
  the options or the panel's own button hid them), so are their badges, and they are read again.
- Out of sight (another window, a grab that failed for longer than 0.75 s) the overlay only
  hides. A Live Client reading that failed hides nothing: the match ends after 10 s without one.

### What the player picked

The card pressed last is the pick once the panel closes. A press is dropped when a frame with
every card readable shows it older than 2 s, or another card in its place. In Mayhem an augment
that is on offer again was not picked, and comes off the list. In Arena the scoreboard decides,
and a card to give up comes off the list when it is picked. What the player adds or removes in the Riemann window stands in both.

A Core build is followed until all of it is owned or the player lets go of it. The backend only
follows a build that has every Legendary owned, in three items at most, so a purchase from outside
the build takes the place of its last item in the request, and the panel adds that item back. A
click shows its result at once, from the rows already on screen, and the analysis completes it.
With no answer from the backend the panel stays usable, and its bar says so once it has failed
for 3 s or kept an answer waiting for 5 s.

### Who each player is

The Live Client names a player after the character on screen: `GnarBig` for Mega Gnar, an ally or a
minion for Neeko in disguise, the victim, with the victim's items and stats, while Viego possesses
one. `roster` corrects every reading before it is parsed, for all the players of both modes, so
nothing after it knows of a change. The first reading of a match says who each player is. From
then on another character changes nothing, and items that come with it are not the player's for as
long as a possession can last. Past that they were bought in the second a disguise began.

An app opened in the middle of a change sees the wrong character first. What corrects it is a
champion of the catalog shown later that nobody else in the match plays, or any champion when the
first character is none. An analysis that fails because the catalog lacks the champion still hands
the catalog over for this. One case is left: in Arena, a Viego or a Neeko first seen as another
champion stays that one if a second player has the same champion.

### A match survives the app

`engine::kept` hands out what was picked (`Effect::Keep`) each time it changes, and the app saves
it in `%LOCALAPPDATA%\Riemann\match.json`, without any player's name. The first reading of a match
brings it back, with the champion played, when the mode and the start of the match (the time of
day minus the game's clock, within 30 s) are the same: after a restart or an update of the app, a
new game window, or a long outage. The champion on screen is not compared: it can be another one's.
The engine's time is the time of day for this, read once at the start and then only counted up.

The catalog (`/v1/catalog/live-mapping`, ~120 KB) is cached per game mode and dropped when
`/health` reports another snapshot or a ranking names one.
Analyses that miss it at once each download it (the one begun last is kept), and a new match
of the other mode downloads that mode's catalog, so a snapshot is usually downloaded once per
mode but can be downloaded more.

## Windows and pages

- **Overlay.** A transparent, undecorated, always-on-top, never-focused window over the game's
  client area, excluded from screen capture (`WDA_EXCLUDEFROMCAPTURE`), so neither our capture
  nor a stream sees it. It is click-through except over the rectangles the page reports as
  clickable (the strip, the panel's tab, the items and builds to choose from); hovering never takes
  the mouse: the tracker sends the cursor position each time another of the reported hover
  rectangles is under it, and the page shows the reasons of what is there. The window is built visible and never hidden, because showing a capture-excluded
  window again resets the exclusion; it shows nothing by rendering an empty view. It stays one
  pixel wide until the page calls `overlay_ready`, and every page load shrinks it again: a page that
  fails to load (a browser error page) never covers the game.
- **Where the blocks stand.** The build and its details can be dragged by any point and resized by a
  corner (`overlay/grab.ts`, `overlay/layout.ts`). Both share one size, and both places are kept in
  design pixels in the settings (`settings::Layout`), brought back inside a window of another shape. While
  a press lasts the page asks for the mouse (`drag`) and the tracker keeps it there, wherever the cursor
  goes. An anti-cheat can hide the button from Windows, so the page's word is enough to begin; a release
  that Windows did see ends the drag even if the page missed it. Text is as large as in other programs:
  a sharper screen shows more of the game, not larger words.
- **Controls.** The Riemann window. It opens when the player starts Riemann, so that they see it
  is on, and says what it is waiting for; closing it leaves Riemann in the tray, whose tooltip says
  the same. In a match it has the augments held (filled in by the picks above), and a field for
  each card the engine asks the player to name: unread, read as another one, or as an augment
  held (`Controls::cards`). The rest is the switch of the overlay, its size, the language and the theme.
  It is as tall as its page (`fit`). It never opens over a game, and after an update or a fault
  it comes back as it was, without the focus (`shell/launch.rs`).
- **Pages.** Svelte 5 + TypeScript, one page per window. The overlay lays out on a design stage of
  at least 1920 × 1080 pixels scaled to the window, so an ultrawide screen gets a wider stage and a
  4:3 one a taller stage; the engine sends card bounds already in design pixels. A column that
  is taller than its place gives up its least needed parts (`overlay/fit.ts`), and a card that fails
  to draw leaves the others on screen (`overlay/Guard.svelte`).
  Pages get events (`view`, `controls`, `info`, `ocr`, `cursor`, `pulse`) and call the commands
  in `shell/commands.rs` (`send` carries what the player does). Item icons load from
  CommunityDragon, the only remote host the content security policy allows.

## When something breaks

| What | What happens |
| --- | --- |
| the backend does not answer | asked again after 1 s, then less often, down to every 5 s; after 15 s when its answer was broken; a change in the match asks at once; what is shown stays |
| the backend's catalog changes in a match | the first answer from the new one tells; the catalog is downloaded and the state analyzed again after 1 s |
| the OCR reader does not load | tried again every 30 s |
| an analysis panics | that analysis is lost; the same state is analyzed again after 15 s |
| another thread panics | the app starts again and goes on with the match; within 60 s of its start it ends instead |
| the overlay page stops answering | loaded again after 12 s of silence, up to twice, then the app starts again |
| a page's script fails | the error goes to the log |

All of it is written to `%LOCALAPPDATA%\Riemann\riemann.log`, with every change of the engine's
status. A full log (512 KB) is set aside as `riemann.old.log`.

## Two languages

The **player's** language (the settings, else Windows) writes every text. The **game's**
language (`globals.locale` in the Riot client settings beside the game) is the one the card
titles are in: the OCR reader and the title resolution use it, and until a game is found the
player's language stands in. A player on an English Windows playing a Portuguese client gets
Portuguese titles read correctly and English badges.

Every player-visible string is in `locales/<code>.json`, with a `_meta` block for the backend
locale, the OCR language and the number format. `build.rs` embeds and checks every file, so a new
language is one file.

## Decisions

- **No `unsafe`, no FFI of our own.** OS access goes through safe APIs: Tauri, `winsafe`,
  `xcap`, and the WinRT projections of the `windows` crate.
- **Windows OCR, not Tesseract.** On the recorded titles it reads every settled title exactly in
  ~3 ms; the Tesseract CLI took ~1.1 s and misread the reveal frames. Nothing to install
  beyond the OCR pack of the game's language. One engine runs one read at a time
  (`RecognizeAsync` refuses a second), so reads take turns; a read that timed out keeps the
  turn until Windows finishes it.
- **Cards are placed, not searched for.** The game's own layout files say where the panel is in
  a client of any size or shape (`vision::Placement`, `crates/testdata/recorded/geometry.md`), so
  only a band and the card area are ever grabbed. Text from a client smaller or larger than the
  two measured ones is resized to the nearest of them before it is read (`vision/src/text.rs`).
  Reading the whole area or the whole screen, a reader shipped with the client and the picture of
  the card were measured: [docs/ocr-alternatives.md](docs/ocr-alternatives.md).
- **GDI capture.** Windows Graphics Capture cost ~64 ms a grab here; DXGI duplication gives no
  frame while the screen is still and needs raw D3D calls. The band is small (20–36 k pixels, 80–140 KB), so
  GDI stays until a measurement in a match says otherwise.
- **Exact titles skip the network.** A title that reads exactly as one catalog name (letters
  and digits, case-insensitive) resolves locally, unless a longer name starts with it.
- **Backend timeouts** are 1 s on loopback and 6 s remote, 2.5 s of them to connect: a small
  shared server takes up to 3 s for an answer while it syncs. The Live Client gets 0.8 s.
  Pooled connections idle for 4 s are dropped before the server closes them.
- **Robust against the backend's growth.** Unknown enum values from a newer backend map to a
  neutral variant instead of failing the whole response.

## Install

`npx tauri build` makes one per-user NSIS installer (about 6 MiB) with the WebView2
bootstrapper embedded. No Python, no certificate, no admin rights. The settings, the match being
played and the log live in `%LOCALAPPDATA%\Riemann`.
