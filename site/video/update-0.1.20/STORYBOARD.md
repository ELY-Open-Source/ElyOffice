# Ely Office 0.1.20 update film: One Line, again

60 s, 1920×1080, 60 fps. 120 BPM: a beat is 0.5 s, a bar is 2 s, 30 bars. The engine, look and rules are the 0.1.18 film's (`ENGINE.md`, `AUDIO.md`): the pen touches the paper at 1.0 s and lifts at 58.5 s, and everything between is one unbroken line.

## Rules

- No captions, labels, feature names or taglines. The only words are what the apps show (a menu item, a file name, a command, a status bar line) and, at the end, "Ely Office" and "0.1.20".
- Only what `site/changelog/0.1.20.md` says shipped.
- Deterministic: frame n is a pure function of n.
- Readable at 1080p: anything a viewer must read is at least 28 px tall on screen.

## Map

Eight panels on a serpentine grid, the title band below:

```text
c01 c02 c03 c04
c08 c07 c06 c05
 [   c09 title   ]
```

## Chapters (global seconds)

| Ch | Window | Shows (changelog line) | Key hits |
| --- | --- | --- | --- |
| c01 | 0–6 | The pen lands (1.0) and writes "0.1.19"; the 1 and 9 wind up and spring into 2 and 0 (4.0). | 1.0, 4.0 |
| c02 | 6–12 | ElyDoc comments (#145, #148): right-click Lee's card, Resolve (8.5) greys it with a tick; Delete All Comments… asks, Delete All (10.5) clears the cards and keeps the text. | 7.75, 8.5, 10.5 |
| c03 | 12–18 | ElyDoc (#143, #147): with Track Changes on, "May" is deleted and leaves the line, "June." closes up (14.25), the sidebar keeps "Deleted by Ana"; right-click item 3, Restart at 1 (16.0). | 14.25, 16.0 |
| c04 | 18–24 | ElyDoc (#190, #186): double-click the empty header and type "Q4 Plan" (19.0); select a picture, Crop draws a dashed frame with solid handles, the right handle drags in (21.75–22.375). | 19.0, 21.25, 22.375 |
| c05 | 24–30 | ElyShow (#155): pick the bottom-right corner (25.25), Add slide number (26.0); the slide shows 1, the thumbnails 1, 2, 3. | 25.25, 26.0 |
| c06 | 30–36 | ElyTable (#191): B2:B5 selected, the status bar reads "Average 6  Filled 4  Sum 24" (31.5); Show Note leaves the note on the sheet (32.75); in the pivot panel Move Up puts Product over Region (34.0). | 31.5, 32.75, 34.0 |
| c07 | 36–42 | ElyMark (#166): a `$$` block is typed and becomes e^iπ + 1 = 0 (38.5); inline `$a^2 + b^2 = c^2$` renders in its line (40.25). | 38.5, 40.25 |
| c08 | 42–50 | Windows installer (#153): its text follows the language chip, English, Chinese, German, Japanese (43.0, 44.75, 46.5, 48.25). | 44.75, 46.5, 48.25 |
| c09 | 50–60 | The camera pulls back over every panel (50–55); the line writes "Ely Office" and "0.1.20" (55–57); the pen lifts (58.5). | 55.0, 58.5 |

## Sound

The 0.1.18 score and foley; hits land on the grid above.
