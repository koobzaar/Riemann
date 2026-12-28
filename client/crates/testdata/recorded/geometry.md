# Card geometry

Measurements below use a 640×360 preview with half-open rectangles. Multiply
coordinates by three for the 1920×1080 reference. Each row is in screen order.
The frame sources are local Outplayed recordings.

| Mode and date | Stamps in recording | Card bounds | Title bounds |
| --- | --- | --- | --- |
| Mayhem, 2026-11-23, match beginning around 20:34 | 00:19 open, 00:32 first card rerolled, 00:45 shop | (82,64,190,241), (205,64,313,241), (328,64,436,241), (451,64,559,241) | (91,134,181,155), (214,134,304,155), (337,134,427,155), (460,134,550,155) |
| Mayhem three-card, 2026-11-29, 2560×1440, panels at 05:29, 08:48 and 13:45 | the crops in this folder | `MAYHEM_THREE` = (143,64,251,241), (266,64,374,241), (389,64,497,241) | (152,134,242,155), (275,134,365,155), (398,134,488,155) |

## Clients of other sizes and shapes

Every rectangle above was measured in 16:9, at 1920×1080 and 2560×1440. For any other client the
cards are placed as the game's own layout says (`riemann_vision::Placement`), read from the game
files of patch 16.24, not measured on a frame:

- `game/clientstates/gameplay/ux/lol/kiwi/kiwiaugmentselection/uibase` (Mayhem) and
  `.../cherry/augmentselection/uibase` (Arena) give every element of the panel
  `SourceResolutionWidth` 1600, `SourceResolutionHeight` 1200, the anchor `[0.5, 1.0]` and
  `IgnoreGlobalScale`: a 4:3 canvas as tall as the client, hung from the middle of its bottom
  edge, that the HUD scale of the options does not change.
- The 640×360 frame of this file is that canvas at 0.3 with 80 more on each side. The four cards
  of Mayhem reach from 82 to 559: the canvas, 80 to 560, to within 2.
- So a wider or a narrower client moves the cards sideways and never stretches them, and a
  larger or a smaller one scales them by its height. At 16:9 this is the scaling that was measured.
- A client narrower than 4:3 (1280×1024) is taken to fit the canvas to its width. Nothing in the
  files says so, and no such frame was recorded.

Text is read at the size of the two measured clients: a title from a smaller or a larger client
is resized to the nearest of them first (`crates/vision/src/text.rs`). The recorded frames
resized to other clients are what the tests read (`a_client_of_another_size_or_shape...` in
`crates/vision/tests/recorded.rs`), and `cargo run -p riemann-sources --example read_sizes` shows
how Windows OCR reads them. The HUD and the scoreboard of Arena are read only at the two measured
sizes: their place in another shape is not known, and their small numbers do not survive a resizing.

## What the game draws around the overlay (1080p pixels)

`app/ui/src/overlay/layout.ts` places the overlay clear of these, and `layout.test.ts` checks it.
The stage of the overlay is scaled to the window, so the same holds at other sizes. Measured in
the Mayhem recordings of 2026-11-23 (00:45, 00:50) and 2026-11-29, and in recorded Arena matches.

| Mode | HUD element | Rectangle |
| --- | --- | --- |
| Mayhem | Ally portraits | `(4,165,66,505)` |
| Mayhem | Score | `(1560,0,1920,56)` |
| Mayhem | Three cards | y 193–719, reroll buttons y 743–785 |
| Mayhem | "Hide cards" button | `(857,824,1065,890)` |
| Mayhem | Open shop | `(495,168,1287,696)` |
| Mayhem | Lower central HUD | `(558,895,1207,1080)` |
| Mayhem | Minimap | `(1642,802,1920,1080)` |
| Arena | Countdown | `(770,0,1148,100)` |
| Arena | Three cards | y 180–708, reroll buttons y 731–772 |
| Arena | Open shop | `(498,174,1278,688)` |
| Arena | Item descriptions of the shop | `(753,552,1463,796)` |
| Arena | List of teams | `(1670,187,1920,850)` |

The Arena has no minimap. The shop's item descriptions can open over the reasons, which fade while
the mouse is on the shop.

Outplayed's game data logged KIWI / Map12 for Mayhem. It does not give a
verified nonzero Riot crit value matched to the HUD. Live mode therefore omits observed crit.

The three-card Mayhem rectangles were measured on the 2026-11-29 recording:
bright outer borders at x 144.5–250.5, 267–373 and 389.5–495.5, top edge at
y 64.25 and bottom frame line at y 233.25–235.25. The integer `MAYHEM_THREE`
rectangles in `crates/vision/src/geometry.rs` agree within 1.5 reference
pixels, and those integers define every expected value in the tests.

## Arena scoreboard (1440p pixels)

First slot's center: (923.2, 556) for the player's team, (1454.2, 555) for the opponents.
Slots are 3 x 2, 51.6 apart across and 52.6 down; players are 245 apart. A slot is 44 wide,
with its stars 15.6 below the center, 11 apart. The panel is RGB (12, 28, 35).
