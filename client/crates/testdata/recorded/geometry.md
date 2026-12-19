# Card geometry

Measurements below use a 640×360 preview with half-open rectangles. Multiply
coordinates by three for the 1920×1080 reference. Each row is in screen order.
The frame sources are local Outplayed recordings.

| Mode and date | Stamps in recording | Card bounds | Title bounds |
| --- | --- | --- | --- |
| Mayhem, 2026-11-23, match beginning around 20:34 | 00:19 open, 00:32 first card rerolled, 00:45 shop | (82,64,190,241), (205,64,313,241), (328,64,436,241), (451,64,559,241) | (89,142,183,155), (212,142,306,155), (335,142,429,155), (458,142,552,155) |
| Mayhem three-card, 2026-11-29, 2560×1440, panels at 05:29, 08:48 and 13:45 | the crops in this folder | `MAYHEM_THREE` = (143,64,251,241), (266,64,374,241), (389,64,497,241) | (152,142,242,155), (275,142,365,155), (398,142,488,155) |

## Item panel placement

The item panel's default place, its bar included, is `(24,94,138,239)` at 640×360: the
body starts at `DEFAULT_BAR` (y 102) and the bar's `BAR_HEIGHT` sits above it, with
`PANEL_WIDTH` and `PANEL_ROOM` (all in `app/ui/src/overlay/layout.ts`). At 1080p this is
`(72,282,414,717)`; at 1440p it is `(96,376,552,956)`. The following
obstacles were measured at 1080p from the Mayhem recording at 00:45 and
00:50. Rectangles here use reference
coordinates; `layout.test.ts` checks the panel stays clear of all of them. The overlay scales
one 1920-pixel stage, so the same check holds at 1440p.

| Mode | HUD element | Rectangle |
| --- | --- | --- |
| Mayhem | Ally portraits | `(0,54,22,167)` |
| Mayhem | Open shop | `(165,56,429,232)` |
| Mayhem | Lower central HUD | `(184,295,405,360)` |
| Mayhem | Minimap | `(546,264,640,360)` |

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
