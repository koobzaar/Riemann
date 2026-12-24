# Card geometry

Measurements below use a 640×360 preview with half-open rectangles. Multiply
coordinates by three for the 1920×1080 reference. Each row is in screen order.
The frame sources are local Outplayed recordings.

| Mode and date | Stamps in recording | Card bounds | Title bounds |
| --- | --- | --- | --- |
| Mayhem, 2026-11-23, match beginning around 20:34 | 00:19 open, 00:32 first card rerolled, 00:45 shop | (82,64,190,241), (205,64,313,241), (328,64,436,241), (451,64,559,241) | (91,134,181,155), (214,134,304,155), (337,134,427,155), (460,134,550,155) |
| Mayhem three-card, 2026-11-29, 2560×1440, panels at 05:29, 08:48 and 13:45 | the crops in this folder | `MAYHEM_THREE` = (143,64,251,241), (266,64,374,241), (389,64,497,241) | (152,134,242,155), (275,134,365,155), (398,134,488,155) |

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
