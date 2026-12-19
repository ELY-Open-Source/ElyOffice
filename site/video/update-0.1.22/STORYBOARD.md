# Ely Office 0.1.22 update film: One Line, again

60 s, 1920×1080, 60 fps. 120 BPM: a beat is 0.5 s, a bar is 2 s, 30 bars. The engine, look and rules are the 0.1.18 film's (`ENGINE.md`, `AUDIO.md`), through the 0.1.21 project: the pen touches the paper at 1.0 s and lifts at 58.5 s, and everything between is one unbroken line.

## Rules

- No captions, labels, feature names or taglines. The only words are what the apps show (a menu item, a file name, a dialog, a status bar switch), what the documents in them say, and, at the end, "Ely Office" and "0.1.22".
- Only what `site/changelog/0.1.22.md` says shipped, checked against the code so nothing shown goes further. UI words are the apps' English entries (`crates/ely-ui/src/i18n`).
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
| c01 | 0–6 | The pen lands (1.0) and writes "0.1.21"; the last 1 winds up and springs into a 2, its foot sliding into the 2's base (4.0). | 1.0, 4.0 |
| c02 | 6–12 | ElyMark (#252): Plan.md in Preview; clicking the box by "Write the notes" (7.75) and "Record the film" (8.75) ticks each, the item greys; Source in the status bar switch (10.5) shows the same file, "- [x]" twice and "- [ ]" once. | 7.75, 8.75, 10.5 |
| c03 | 12–18 | ElyTable (#234): Budget.xlsx; a plain click on the cell link "Lease.pdf" (14.5) asks "Open “Lease.pdf”?", "This file opens in the app your system uses for it. Open only files you trust.", Cancel / Open; Open (16.0) hands the file to the system's default app, drawn as a neutral window titled "Lease.pdf" that stands for whatever app that is. | 14.5, 16.0 |
| c04 | 18–24 | ElyPDF (#242): View (19.25) → Present from Beginning (19.75); the page fills the screen's height, solid black either side; a click turns to page 2 (21.125); the laser pointer, a red dot, follows the pointer (22.0) to the tallest bar (23.0). | 19.25, 21.125, 22.0, 23.0 |
| c05 | 24–30 | ElyDoc (#253): Handbook.docx; each mouse-wheel notch (25.25, 26.0, 26.75, 27.375, then one back at 28.0) glides the pages 200 ms, easing out, instead of jumping; the wheel turns under the pen and the scrollbar thumb follows. | 25.25, 26.75, 28.0 |
| c06 | 30–36 | ElyTree (diff selection): a Unified diff of README.md; a double-click selects "offline" (32.0); a triple-click on the first line selects "files" on the second click and the whole line's code on the third (34.0–34.25), not its numbers or sign. | 32.0, 34.0 |
| c07 | 36–42 | ElyMark (long lines): Sales.md in Source; a wide table row runs past the window's edge; two fingers swipe on the touchpad and the text scrolls sideways to the row's end (38.0), then back (40.25). | 38.0, 40.25 |
| c08 | 42–50 | ElyMark (#249): Curves.md in Editing; the window's right edge is dragged in three times (44.0, 46.0, 48.0); the words after the inline formula f(x) = ax³ + bx² + cx + d wrap while it stays whole; then it wraps after a "+"; then, wider than a line, after "=" and "+", the signs ending their lines. | 44.0, 46.0, 48.0 |
| c09 | 50–60 | The camera pulls back over every panel (50–55); the line writes "Ely Office" and "0.1.22" (55–57); the pen lifts (58.5). | 55.0, 58.5 |

Checked in the code for what is drawn:

- c02: Preview edits only task boxes; a tick writes a lowercase x in the brackets, one undo step (`document/task.rs` in the component library at 3c87fb10). The status bar switch reads Editing, Source, Preview (`mark.mode.*`).
- c03: ElyTable follows a link on a plain click; the dialog is `office.link.open.*` with `office.cancel`. The link cells are drawn as plain cell text, with no underline: the engine draws them, and no Ely code or test fixes their look. After Open, Ely only hands the file to the system's default app; the window titled "Lease.pdf" stands for that app, with no app's chrome or name, and does not promise a new window.
- c04: Present from Beginning sits in the View menu after Rotate Left and Rotate Right (`pdf.present.from_start`); the audience screen shows the page fitted on black and no words, drawn as the page between two solid ink bars; left click is next page; L toggles the laser, a filled dot drawn on the page. The presenter view needs two screens and is not shown.
- c05: whole-line notches glide 200 ms, ease-out cubic, 3 lines of 40 px a notch; touchpads, fractional lines and reduced motion still jump, so the film uses a wheel.
- c06: double- and triple-click are the component library's diff viewer (ea3604f2); the selection is drawn behind the characters only; the clicks fall on unchanged lines, away from the staging picks a click makes on + and − lines.
- c07: ElyMark's source view never wraps and scrolls sideways only when a line is wider than the view; there is no horizontal scrollbar, so none is drawn; a touchpad swipe (or Shift+wheel) does it.
- c08: the formula is cut after top-level `=` and binary `+`, each piece unbreakable, the operator kept at its line's end; a break is taken only where the formula does not fit.

Left out, and why:

- #238 scrollbar thumb contrast: a 3:1 and 4.5:1 contrast change against the page reads in a one-colour line only as "a thicker thumb", which says something else.
- #229 Start when I log in, #230 web pictures Always, Ask, Never, #241 Command-H and Hide, Hide Others, Show All, #233 Merge Cells and Split Cells and the alignment buttons: settings switches and menu items without a visible result in a six-second panel.
- #228 the system interface font: a typeface change the film's own type cannot show.
- #231 ElyMail HTML tables, #223 IDLE new mail, #224 Outlook.com SMTP: no one panel showed them better than the seven above; #231 came closest.
- ElyDoc's layout and loading fixes (#237, #244, #245, #247, #250, #251), font names and fallbacks (#226, #246), punctuation compression (#248), zip64 packages (#236): correctness fixes with nothing to see happen.
- ElyTable's AutoFilter narrowing (#243), ElyPDF's thin lines (#233) and display-list budget (#208): small or invisible at film scale.
- ElyPDF's black screen, page-number jump and dual-screen presenter view (#242): one panel holds the start, a page turn and the laser; the rest would crowd it.

## Sound

The 0.1.18 score and foley as in 0.1.21 (`tools/audio/grid.py` unchanged); the key hits above are taken from its `HITS` where they fall, and the cues sit on the grid.
