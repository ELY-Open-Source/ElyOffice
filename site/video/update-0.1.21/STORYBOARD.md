# Ely Office 0.1.21 update film: One Line, again

60 s, 1920×1080, 60 fps. 120 BPM: a beat is 0.5 s, a bar is 2 s, 30 bars. The engine, look and rules are the 0.1.18 film's (`ENGINE.md`, `AUDIO.md`), through the 0.1.20 project: the pen touches the paper at 1.0 s and lifts at 58.5 s, and everything between is one unbroken line.

## Rules

- No captions, labels, feature names or taglines. The only words are what the apps show (a menu item, a file name, a status bar line) and, at the end, "Ely Office" and "0.1.21".
- Only what `site/changelog/0.1.21.md` says shipped. UI words are the apps' English entries (`crates/ely-ui/src/i18n`).
- Deterministic: frame n is a pure function of n.
- Readable at 1080p: anything a viewer must read is at least 28 px tall on screen.
- A colour that changes is drawn as new ink at the end of the line, so it shows wet; what it replaces stays on the path unseen (`ghost` in `scenes/util.js`).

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
| c01 | 0–6 | The pen lands (1.0) and writes "0.1.20"; the last 0 winds up and springs into a 1, its foot growing out (4.0). | 1.0, 4.0 |
| c02 | 6–12 | ElyDoc review (#209; deletions hidden): Color by Reviewer → Change type (7.75), the strikes re-ink red and the underlines green; Show deletions in text off (9.5): "May" and "Two" leave, the line closes up, the insertions keep their underline (10.5). | 7.75, 9.5, 10.5 |
| c03 | 12–18 | ElyDoc Mail Merge (#217): Record 3, Preview (14.5) opens the tab "Letter.docx record 3" and «Name» becomes Mia; Records → Range, From 2, To 4, Generate… (16.0); the toast "Wrote 3 files to Letters". | 14.5, 16.0 |
| c04 | 18–24 | ElyPDF (#212): the swatch by the highlighter opens six colours (19.25), green is picked (19.875) and a drag highlights a line in it (20.25–21.125); right-click the yellow highlight (22.0), Change Color…, pink in the Annotations palette (23.0). | 19.25, 21.125, 22.0, 23.0 |
| c05 | 24–30 | ElyPDF on macOS (#216): two fingers pinch on the trackpad and the page steps 100% → 120% → 150% → 225% (25.25, 26.0, 26.75), then back to 150% (28.0). | 25.25, 26.75, 28.0 |
| c06 | 30–36 | ElyTable on Windows (#207): from Recent, Sales.csv opens straight into its sheet (32.0); Stock.csv double-clicked on the desktop opens in a second tab (34.0). | 32.0, 34.0 |
| c07 | 36–42 | ElyMail on Windows (#204): clicking the link in a message (38.0) opens the browser at office.elygpui.com/changelog; its page draws in (40.25). | 38.0, 40.25 |
| c08 | 42–50 | ElyDoc on macOS (#211): Handbook.docx lays out past page 2, the pages flow in and the status bar counts "Page 1 of 2" up to "Page 1 of 48" (43.0–47.5); click the last page, "Page 48 of 48" (48.0). | 44.0, 46.0, 48.0 |
| c09 | 50–60 | The camera pulls back over every panel (50–55); the line writes "Ely Office" and "0.1.21" (55–57); the pen lifts (58.5). | 55.0, 58.5 |

Left out as not visual enough for a panel: #213 (FangSong under either name), the macOS slide-deletion crash, saving while another program holds the file, settings saved on quit, the import-options dialog, ElyMark typewriter mode (#218) and Save As, ElyTree's "No newline at end of file", the borderless transparent window.

## Sound

The 0.1.18 score and foley as in 0.1.20 (`tools/audio/grid.py` unchanged); the key hits above are taken from its `HITS` where they fall, and the cues sit on the grid.
