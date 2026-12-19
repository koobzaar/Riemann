# Recorded match data

Recorded 2026-11-29 in a Mayhem match (Live Client `KIWI`, map 12), client
2560x1440 borderless. Each PNG is the card area of the Mayhem profiles
(client x 328-2236, y 256-964, offset `(328, 256)`) with every pixel outside
the three `MAYHEM_THREE` card rectangles set to black, because the chat log
and nameplates sit beside the cards. Checked by eye: no player name or chat
text remains.

| File | Game time | Panel | Titles (pt_BR) |
| --- | --- | --- | --- |
| `mayhem_05-29.png` | 05:29 | plain, tooltip below the cards | Sifão da Alma, COBALTO CARMESIM, Vulnerabilidade |
| `mayhem_08-48.png` | 08:48 | middle card hovered | O Boom e o Grave, Raio Encolhedor, Salvação |
| `mayhem_08-51.png` | 08:51 | reveal animation, three blank cards | none (expected `Incomplete selection panel`) |
| `mayhem_13-45.png` | 13:45 | left card hovered | Axioma Arcano, Inventor Apex, Pão com Queijo |
| `mayhem_silver.png` | 03:20 (custom Mayhem) | three Silver cards | Aprimorar Dança da Morte, Aprimorar Coletora, Mente Materializada |
| `mayhem_entrance.png` | 04:21 (2026-12-06, Outplayed recording, 16.23) | first frame of a Prismatic offer, reveal light sweep; Tesseract reads "Cora sem do Colosso" | Laceração Dourada, Bola de Neve Sagrada, Coragem do Colosso |
| `mayhem_entrance_settled.png` | 04:22 | the same offer 0.8 s later | Laceração Dourada, Bola de Neve Sagrada, Coragem do Colosso |

`13-45` has a hovered card, whose border sits a few pixels outside the
rectangle: the detector must accept it. `silver` has Silver cards, whose
metallic side gradient dips to RGB 115–132: the border check is relative to the
card, not an absolute brightness.

The vision tests (`crates/vision/tests/recorded.rs`) check every file here; the
Windows OCR test (`crates/sources/tests/windows_ocr.rs`) reads every settled title.

## Arena scoreboard (Tab)

Client 2560x1440, patch 16.24, recorded 2026-12-18. Each PNG is the client area
x 800-1760, y 412-1264 (offset `(800, 412)`). Everything but the champion names, the
augment slots and the tooltip is painted with the panel's color, and a gold bar
stands for the local player's name. Checked by eye: no player name or chat text remains.

| File | Shows |
| --- | --- |
| `arena_board.png` | six players, 23 augments |
| `arena_board_tooltip.png` | the tooltip of Condutor Infernal over the lower rows |
| `arena_board_over_cards.png` | the tooltip of Fogo Baixo, with an offer open behind |

## `kiwi_teams_16.23.json`

One Live Client `allgamedata` reading from a Mayhem match (`KIWI`, map 12, patch
16.23, 2026-12-04, 12:27 game time), trimmed to what `parse_match` reads: game
data, the active player's `championStats` (armor, magicResist, maxHealth,
critChance) and, per player, champion, `team`, `isDead`, level and items. Riot
IDs are replaced by `Fixture player#TEST` (the active player, Lee Sin, ORDER)
and `Player N#TEST`. Jayce's Hubris is the Mayhem variant `126697`.
