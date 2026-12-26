# Ely Office 0.1.23 update film: One Line, again

60 s, 1920×1080, 60 fps. 120 BPM: a beat is 0.5 s, a bar is 2 s, 30 bars. The engine, look and rules are the 0.1.18 film's (`ENGINE.md`, `AUDIO.md`), through the 0.1.22 project: the pen touches the paper at 1.0 s and lifts at 58.5 s, and everything between is one unbroken line.

## Rules

- No captions, labels, feature names or taglines. The only words are what the apps show (a menu item, a file name, a dialog, a status bar switch), what the documents in them say, and, at the end, "Ely Office" and "0.1.23".
- Only what `site/changelog/0.1.23.md` says shipped, checked against the code so nothing shown goes further. UI words are the apps' English entries (`crates/ely-ui/src/i18n`).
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
| c01 | 0–6 | The pen lands (1.0) and writes "0.1.22"; the last 2 springs into a 3, each half taking one bowl (4.0). | 1.0, 4.0 |
| c02 | 6–12 | ElyDoc (#271): Notes.docx with Insert Formula open; Syntax goes from StarMath to LaTeX (7.75); `x = \frac{-b \pm \sqrt{d}}{2a}` appears in the field at once, as a paste (8.75); Insert (9.5) closes the dialog and the page draws the fraction. | 7.75, 8.75, 9.5 |
| c03 | 12–18 | ElyPDF on Windows (#274): the print preview of a six-page Report.pdf; Two-sided printing opens (13.875), Both sides, long edge is picked (14.5): the pages stand in pairs and "Sheets: 6" becomes "Sheets: 3"; Print (16.0) closes the preview, "Sent to printer". | 14.5, 16.0 |
| c04 | 18–24 | ElyMark on Windows (#267): Guide.md; a middle click sets the mark (19.25); the page scrolls while the pointer is below it, faster farther away (21.125), back up when it is above (from 22.0); a second middle click stops it (23.0). | 19.25, 21.125, 22.0, 23.0 |
| c05 | 24–30 | ElyTable (#258): Prices.xlsx, B2:B5 as Currency; the Symbol menu (25.25) turns the column from $ to € (26.0), then (26.75) to ₩, which has no decimals (27.375). | 25.25, 26.75, 27.375 |
| c06 | 30–36 | ElyShow (#260): Launch.pptx; a disc is dragged onto a box, a translucent copy moving while the disc stays (31.25–32.0); both are selected (32.75); a right-click on the disc, Merge Shapes, Union (34.0) leaves one outline. | 32.0, 34.0 |
| c07 | 36–42 | ElyDoc (#264): Letter.docx misses Optima; Choose substitutes… (37.5), the list (38.0), Georgia (38.75): the banner and the page change at once and the lines break anew; Close (40.25). | 38.0, 40.25 |
| c08 | 42–50 | ElyShow plays a slide (#273), one click an effect: "Lift off" ascends letter by letter (44.0); a rocket follows a straight motion path (46.0); a star grows from its middle (48.0). | 44.0, 46.0, 48.0 |
| c09 | 50–60 | The camera pulls back over every panel (50–55); the line writes "Ely Office" and "0.1.23" (54.2–57); the pen lifts (58.5). | 55.0, 58.5 |

Checked in the code for what is drawn:

- c02: the dialog is `doc.formula.title`, `written` and `text`, its two syntaxes StarMath and LaTeX (`refs/formula.rs`); `\frac`, `\pm` and `\sqrt` are in the translator's tables (`latex.rs`). The dialog's hints and size are simplified. The formula's look is the film's, not the kernel's pixels.
- c03: the preview is Windows only. The rows follow `preview/draw.rs`: printer, copies, page range, odd or even, two-sided, then "Pages: {pages} · Sheets: {sheets}"; the film shows the panel scrolled past printer and copies. Two pages a sheet stand close together. After Print the preview closes and the toast is `office.print.sent`.
- c04: `autoscroll.rs` is Windows only; nothing moves within 12 px of the mark, then the speed is past × (2 + past / 40) px a second, and the film uses that formula. The mouse below the window is drawn to say which button.
- c05: the seven currencies, their order and their decimals are `CURRENCIES` in `format.rs`; the Symbol row shows under Currency only.
- c06: the object menu's rows are `OBJECT` in `apps/ely-show/src/menu.rs`; Group, Merge Shapes, Bring to Front and Send to Back open submenus, and Cut, Copy and Paste are one row of icons above them (`crates/ely-office/src/menu.rs`). One frame of eight handles goes round everything picked (`handles.rs`), so Union leaves it where it was; the marquee or Shift-click that adds the second shape is shown as one click.
- c07: the banner is `doc.fonts.missing` with `fonts.instead`; it stays after a pick and names the new face. The dialog is `doc.fonts.pick.*`, its choice "Automatic" first. The film's list is cut to three rows. Sans and serif stand for Arial and Georgia.
- c08: Ascend rises a tenth of the slide while fading in (`preview/presets.rs`); letters start in turn at the file's interval; a path moves its object without turning it. The star stands for an entrance that grows from the middle.

Left out, and why:

- #242 Beamer notes: the 0.1.22 film showed ElyPDF presenting.
- #261 Default cell font, #257 text scaling, colour pickers and the Shape submenu (#260): settings and menus without a visible result in a six-second panel.
- #276 font names, #265 line heights, #262 and #263 fontconfig: the film's own type cannot show them.
- #254 shadows, #273 checkerboard and fades, #255 window shadows: soft greys and fills, which one line cannot draw.
- #256 right-to-left sheets: the closest eighth; the currency panel reads faster.
- #270 editing a formula and the jump after inserting one: c02 already shows the dialog and the formula in place.
- #272 and #275, each app's icon in Windows' "Open with" menu: the menu is Windows' own, and the icons are told apart by colour.
- #259, #268, #269, the updater, tab closing and the engine at login: nothing to see happen.

## Sound

The 0.1.18 score and foley as in 0.1.22 (`tools/audio/grid.py` unchanged); the key hits above are taken from its `HITS` where they fall, and the cues sit on the grid.
