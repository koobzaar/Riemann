# Reading the cards: what was measured, and the alternatives

A player reported that "Ataque Duplo" was not recognized, that some augment always has a problem,
and that stat anvils and the augment of level 21 did not work. The question was whether another
way of reading the cards would end that: reading the whole screen, a reader shipped with the
client, the picture of the card. This is what was measured in December 2026 on patch 16.24, what
was changed, and what is still not known.

## The answer

Keep Windows OCR on crops that the game's own layout places. No reported failure came from
finding the text or from reading its letters. Each came from what was done with the text
afterwards, so reading more of the screen would have removed none of them.

| Reported | Cause | How wide |
| --- | --- | --- |
| "Ataque Duplo" is not recognized | Two augments have that name in Portuguese. The color of the frame tells them apart, and it was never compared: the catalog writes the rarities in lowercase, and the client read every one as unknown | 8 of the 16 languages of the game files have augments of the mode with the same name, or with names that differ by an exclamation mark alone: 7 different sets |
| The augment of level 21 | The client stopped at four augments held, and never looked at a fifth offer | every match that gives one |
| Stat anvils | Their cards are stat shards. The catalog of the mode did not name them, so each was sent to the name matcher as an augment and came back as a card that could not be read | every anvil. In Portuguese two shards also begin the name of another ("Fragmento de Poder", "Fragmento de Vida"), which a lookup made for titles of two lines refused |
| "Always some augment" | Each card was named from its text alone, and the tests fed the code names made up for the test, never an answer of the backend | the three above went unseen for that |

What ends the run of special cases is one rule that names no augment and no language:

> The text of a card proposes every augment it may name. What else the card and the offer show
> decides between them: the color of the frame, the augments held, the other cards.

Evidence that would leave a card with no augment is not used on it. It is in
`crates/core/src/analysis/cards.rs`.

## What the measurements are

No Windows and no game here: a Linux container with four cores. So:

- **Frames.** The recordings of `crates/testdata/recorded`: seven settled offers of Mayhem at
  2560×1440 (21 titles), two under the light that sweeps the cards as they are revealed (6 titles)
  and one whole frame of Arena at 1920×1080. Every other size is one of them resized.
- **Readers.** Tesseract 5.3.4 with its Portuguese model, and RapidOCR 1.2.3 (the PP-OCRv3
  models on ONNX Runtime 1.32, on the processor). They stand in for Windows OCR, which is not
  the same reader. Its own numbers are the ones of [ARCHITECTURE.md](../ARCHITECTURE.md): every
  settled title of the recordings read exactly, in about 3 ms.
- **Names and pictures.** The game files of patch 16.24 from CommunityDragon, in 16 languages.

## The alternatives

### Read the whole card area, or the whole screen

Every text line a reader found was matched with the catalog, with no card placed.

| Read | Reader and input | Titles found | Names on no card | A frame |
| --- | --- | --- | --- | --- |
| Card area, 1908×708 | Tesseract, sparse text, binarized | 20 of 21 | 0 | 0.39 s |
| | Tesseract, sparse text, as grabbed | 20 of 21 | 0 | 0.85 s |
| | Tesseract, page layout, as grabbed | 15 of 21 | 0 | 0.78 s |
| | RapidOCR, as grabbed | 20 of 21 | 1 | 0.81 s |
| Whole frame, 1920×1080 | Tesseract, sparse text, binarized | 3 of 3 | 0 | 0.59 s |
| | Tesseract, page layout, as grabbed | 1 of 3 | 0 | 1.48 s |
| | RapidOCR, as grabbed | 3 of 3 | 0 | 1.59 s |
| | RapidOCR, twice as large | 3 of 3 | 1 | 3.66 s |

It finds the titles. It is still the wrong trade:

- **It needs the layout anyway.** The title missed in every row of the card area is one of two
  lines ("Aprimorar Ápice da Tempestade"): it comes back as two texts, and only where they are
  says they are one. The name on no card was "Recarga": the last line of a description was that
  one word, and an augment has that name. Which line is a title is again a question of where it is.
- **Where the cards are is not what fails.** The game files give their place in any client (see
  below), and the tests check it.
- **It costs more.** The area took 0.4 to 0.9 s. With the one reader measured both ways it was
  0.81 s against 39 ms for the three titles, 20 times. Windows OCR was not measured on the area:
  it has 15 times the pixels of the three titles, and the whole client 40 times.
- **It reads what is not ours to read.** The client grabs a thin band, and the card area while a
  panel is up. The whole screen has the chat and the names of the players.

One thing it would give: a patch that moves the cards would not break it. The cheaper answer to
that is in "Next".

### A reader shipped with the client

The PP-OCR models on ONNX Runtime, read with RapidOCR.

| What runs | 1440p | 1080p | 720p | A title |
| --- | --- | --- | --- | --- |
| Finding the lines, then reading them | 13 of 21 | 18 of 21 | 15 of 21 | 470–500 ms |
| The recognizer alone, on each line of the crop | 19 of 21 | 21 of 21 | 21 of 21 | 13 ms |
| Tesseract, for comparison | 20 of 21 | 20 of 21 | 19 of 21 | 125–157 ms |

Counted as the same letters, without accents or spaces. The model it ships by default is the
Chinese and English one and has no accented letter ("Dança" came out "Danga"). Under the reveal
light the recognizer alone read 4, 5 and 5 of 6 from the crops as grabbed, and Tesseract 5, 4
and 4.

- **For it.** The same reader on every computer and in the tests, with no language pack of
  Windows to install. On a placed crop it needs no line finder, and is then fast enough.
- **Against it.** A native library to ship (34 MB here, the Linux build) and a model for each
  script: 10.7 MB the recognizer measured, and PaddleOCR has separate ones for Latin, Korean and
  Cyrillic text. It was four times slower here than Windows OCR is said to be, on another machine.
  No Rust crate for it was tried.

Not now: reading the letters is not what failed. It is the candidate if it ever does, or for a
player with no OCR pack, and then as the recognizer alone on the crops, never as a reader of the
whole screen.

### Tesseract

As the project had found. It read the settled titles nearly as well (20 of 21) and took 125 to
157 ms a title as a program, mostly its start. It is a C library with another under it, which a
client with no FFI of its own would have to wrap or to start as a program. No.

### The picture of the card

Each card has the augment's picture over its title, drawn from the same file the catalog
already names for the list. It says the same in every language.

- **It is not one picture for each augment.** 331 augments of the mode have 266 picture files,
  248 of them different, and about 210 different drawings when the tint is left out. The 27
  augments of a champion's ability show that ability, with no picture of their own. A picture
  and a frame color name one augment alone for 156 of 331.
- **It is easy to tell.** Matching the top of each recorded card against every picture named
  the right drawing on 19 of 19 cards that have one, at 1440p and resized to 1080, 900, 768 and
  720, and on 6 of 6 under the reveal light, in 0.5 ms a card. The margin to the next drawing was
  thin, 0.02 at the least on a scale of 2: the signature tried is the simplest there is.
- **It settles what a color cannot.** Of the 7 sets of augments with one name, the frame color
  tells 4 apart, the picture 6, and one or the other all 7. In Chinese, a language the client
  has, the only such pair differs by an exclamation mark, and has one color and two pictures.

Worth building next, as one more thing that decides between the augments a text proposes, and
never as the reader: for half of the augments it cannot say which one it is.

### What was set aside without a measurement

- **The newer text recognition of Windows.** Microsoft's documentation asks for a Copilot+ PC
  with a neural processor and Windows 11 25H2. Not for a game overlay.
- **Not reading the screen at all.** The lists of the Live Client's endpoints that were found
  have the player, the items, the runes and the events, and nothing for the cards on offer.
  Riot's own page was not read.

## A client of any size or shape

The files of the selection panel (`uibase` of `kiwiaugmentselection` and of
`cherry/augmentselection`) give every element the anchor `[0.5, 1.0]`, a source of 1600×1200 and
`IgnoreGlobalScale`: a 4:3 canvas as tall as the client, hung from the middle of its bottom edge.
A wider or narrower client moves the cards sideways, a larger or smaller one scales them by its
height. `vision::Placement` is that rule, and at 16:9 it is the scaling that was measured before.

Text is then read at a size that was measured: a title from a smaller or a larger client is
resized to the nearest of 1080p and 1440p, and one from a client below 1080p is brightened for
the reader, because a recording resized to such a size loses about a fifth of its bright pixels.

Settled titles read with the right letters, of 21, by Tesseract on the picture the reader gets:

| Client | 2560×1440 | 1920×1080 | 1920×1200 | 3840×2160 | 1600×900 | 1366×768 | 1280×720 | 1024×768 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Resized only | 20 | 19 | 18 | 19 | 16 | 17 | 16 | 17 |
| And brightened | | | | | 18 | 19 | 18 | 19 |

Finding the cards cost 9.0–9.2 ms a frame here at 1440p and 5.0–5.3 ms at 1080p, as before
(9.4–9.9 and 5.3–5.5), 4.6 ms at 720p and 25 ms at 3840×2160.

Under the reveal light the picture the reader gets may lose more than the crop it is made from:
Tesseract read 3 of 6 titles from it at 1440p and none or one at any smaller size, and 5 and 4
from the crops as grabbed. Whether Windows OCR does the same is for a measurement on Windows.
The client reads a card again when a reading comes to nothing, so this costs a moment, not a card.

## How much misreading the names take

Every name of the mode in English, Portuguese and Chinese was misread on purpose (letters
dropped, taken for a like one, accents lost, words joined) and given to the backend's matcher,
1,968 readings for each language and level. With one character in twenty wrong it named the
right augment in 98% of them in the two Latin languages and in 92% in Chinese, and with one in
ten in 94% and 84%. It named another augment in 0.2% at most, at any level: the rest it did not
answer, which the client shows as a card to check and never as a wrong badge. Chinese names are
short, four characters at the median, so one wrong character costs more there, and what the
card shows besides its text matters most.

## Not verified

- **Windows OCR at other sizes.** `cargo run -p riemann-sources --example read_sizes` on Windows
  reads the recorded titles as ten client sizes give them, and prints how many were exact.
- **A frame of a client that is not 16:9, or of a small one.** Everything said of other sizes
  comes from a recording resized, and takes for granted that the game draws a smaller client as
  a larger one looks when it is shrunk. That a client narrower than 4:3 fits the canvas to its
  width is an assumption too: no file says it.
- **A stat anvil of Mayhem, an offer at level 21, a Chinese client.** None is recorded. That the
  shards of Mayhem have the names of Arena's comes from the game files.
- **The HUD and the scoreboard of Arena** are read at 1920×1080 and 2560×1440 only. By Tesseract
  their small numbers did not survive a resizing.
- **The code for Windows** was compiled for it and not run: the tests of `sources` and of the
  app, and the app itself.

## Next

1. **Recordings**: a stat anvil of Mayhem, an offer at level 21, one client that is not 16:9, one
   at 1280×720 and one in Chinese. Each becomes a test.
2. **The picture as one more witness** (above).
3. **More languages of the names.** Nothing in the reading is made for one language. The game
   files have the names in all of them, and the backend serves three.
4. **The cards' rectangles from the game files**, served with the catalog. They are measured on
   frames today, so a patch that moves the panel needs a release. This is what reading the whole
   screen would have given, for less.
5. **A rank for the shards of Mayhem.** They are known now, and nothing says which is best.

## Sources

- Windows OCR and its language packs:
  [OcrEngine.AvailableRecognizerLanguages](https://learn.microsoft.com/en-us/uwp/api/windows.media.ocr.ocrengine.availablerecognizerlanguages).
- The newer text recognition of Windows:
  [What are Windows AI APIs?](https://learn.microsoft.com/en-us/windows/ai/apis/).
- The recognition models of PaddleOCR by script:
  [PP-OCRv5 multilingual text recognition](https://paddlepaddle.github.io/PaddleOCR/main/en/version3.x/algorithm/PP-OCRv5/PP-OCRv5_multi_languages.html).
- Game files: [CommunityDragon](https://raw.communitydragon.org/16.24/), patch 16.24.

Of the three pages only what a search showed of them was read.
