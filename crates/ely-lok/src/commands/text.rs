//! Text rows: editing, characters, paragraphs, lists, styles.

use super::{Arg, Check, Command, command};

/// Editing, formatting and style commands.
pub(super) const ROWS: &[Command] = &[
    command("edit.undo", ".uno:Undo", &[], Check::History),
    command("edit.redo", ".uno:Redo", &[], Check::History),
    command("edit.select_all", ".uno:SelectAll", &[], Check::Result),
    command(
        "text.line_break",
        ".uno:InsertLinebreak",
        &[],
        Check::Undoable,
    ),
    command(
        "text.nbsp",
        ".uno:InsertNonBreakingSpace",
        &[],
        Check::Undoable,
    ),
    command(
        "text.nbhyphen",
        ".uno:InsertHardHyphen",
        &[],
        Check::Undoable,
    ),
    command(
        "text.soft_hyphen",
        ".uno:InsertSoftHyphen",
        &[],
        Check::Undoable,
    ),
    command("format.bold", ".uno:Bold", &[], Check::Result),
    command("format.italic", ".uno:Italic", &[], Check::Result),
    command("format.underline", ".uno:Underline", &[], Check::Result),
    command(
        "format.double_underline",
        ".uno:UnderlineDouble",
        &[],
        Check::Result,
    ),
    command("format.overline", ".uno:Overline", &[], Check::Result),
    command("format.strikeout", ".uno:Strikeout", &[], Check::Result),
    command("format.shadow", ".uno:Shadowed", &[], Check::Result),
    command("format.outline", ".uno:OutlineFont", &[], Check::Result),
    command(
        "format.spacing",
        ".uno:Spacing",
        &[Arg::Int("Spacing", "short", -200, 1000)],
        Check::Reports,
    ),
    command(
        "format.font",
        ".uno:CharFontName",
        &[Arg::Font("CharFontName.FamilyName")],
        Check::Reports,
    ),
    command(
        "format.size",
        ".uno:FontHeight",
        &[Arg::Points("FontHeight.Height")],
        Check::Reports,
    ),
    command(
        "format.style",
        ".uno:StyleApply",
        &[Arg::Text("Style"), Arg::Text("FamilyName")],
        Check::Result,
    ),
    command(
        "text.format",
        ".uno:ElyFormatMatches",
        &[Arg::Loose("Find"), Arg::Loose("Formats")],
        Check::Undoable,
    ),
    command(
        "text.append",
        ".uno:ElyAppendParagraphs",
        &[Arg::Loose("Text"), Arg::Loose("Style")],
        Check::Undoable,
    ),
    command(
        "text.table",
        ".uno:ElyInsertTable",
        &[
            Arg::Loose("Cells"),
            Arg::Loose("After"),
            Arg::Text("Header"),
        ],
        Check::Undoable,
    ),
    command(
        "text.image",
        ".uno:ElyInsertImage",
        &[Arg::Text("Url"), Arg::Loose("After"), Arg::Loose("Width")],
        Check::Undoable,
    ),
    command(
        "text.formula",
        ".uno:ElyFormula",
        &[
            Arg::Loose("Formula"),
            Arg::Loose("After"),
            Arg::Loose("Index"),
        ],
        Check::Changed,
    ),
    command("format.superscript", ".uno:SuperScript", &[], Check::Result),
    command("format.subscript", ".uno:SubScript", &[], Check::Result),
    command("format.small_caps", ".uno:SmallCaps", &[], Check::Result),
    command("format.clear", ".uno:ResetAttributes", &[], Check::Changed),
    command(
        "format.paint",
        ".uno:FormatPaintbrush",
        &[],
        Check::Finished,
    ),
    // Never arms it: the kernel knows whether it is held.
    command(
        "format.brush_down",
        ".uno:ElyBrushDown",
        &[],
        Check::Finished,
    ),
    // Enters a cell being typed; elsewhere it does nothing.
    command(
        "edit.enter_typed",
        ".uno:ElyEnterTyped",
        &[],
        Check::Finished,
    ),
    command("format.grow", ".uno:Grow", &[], Check::Result),
    command("format.shrink", ".uno:Shrink", &[], Check::Result),
    command(
        "format.case_upper",
        ".uno:ChangeCaseToUpper",
        &[],
        Check::Changed,
    ),
    command(
        "format.case_lower",
        ".uno:ChangeCaseToLower",
        &[],
        Check::Changed,
    ),
    command(
        "format.case_title",
        ".uno:ChangeCaseToTitleCase",
        &[],
        Check::Changed,
    ),
    command(
        "format.case_sentence",
        ".uno:ChangeCaseToSentenceCase",
        &[],
        Check::Changed,
    ),
    command(
        "format.case_toggle",
        ".uno:ChangeCaseToToggleCase",
        &[],
        Check::Changed,
    ),
    command(
        "format.color",
        ".uno:FontColor",
        &[Arg::Int("FontColor.Color", "long", 0, 0xFF_FFFF)],
        Check::Reports,
    ),
    command(
        "format.highlight",
        ".uno:CharBackColor",
        &[Arg::Int("CharBackColor.Color", "long", -1, 0xFF_FFFF)],
        Check::Reports,
    ),
    command(
        "paragraph.shading",
        ".uno:BackgroundColor",
        &[Arg::Int("BackgroundColor.Color", "long", -1, 0xFF_FFFF)],
        Check::Undoable,
    ),
    command("paragraph.left", ".uno:LeftPara", &[], Check::Result),
    command("paragraph.center", ".uno:CenterPara", &[], Check::Result),
    command("paragraph.right", ".uno:RightPara", &[], Check::Result),
    command("paragraph.justify", ".uno:JustifyPara", &[], Check::Result),
    command(
        "paragraph.indent",
        ".uno:IncrementIndent",
        &[],
        Check::Result,
    ),
    command(
        "paragraph.outdent",
        ".uno:DecrementIndent",
        &[],
        Check::Result,
    ),
    command("paragraph.move_up", ".uno:MoveUp", &[], Check::Changed),
    command("paragraph.move_down", ".uno:MoveDown", &[], Check::Changed),
    command(
        "paragraph.first_line",
        ".uno:ElyFirstLineChars",
        &[Arg::Int("Chars", "long", -2_000, 2_000)],
        Check::Undoable,
    ),
    command(
        "paragraph.indent_set",
        ".uno:ElyParaIndent",
        &[
            Arg::Text("Side"),
            Arg::Int("Value", "long", -31_680, 31_680),
        ],
        Check::Undoable,
    ),
    command("paragraph.spacing_1", ".uno:SpacePara1", &[], Check::Result),
    command(
        "paragraph.spacing_115",
        ".uno:SpacePara115",
        &[],
        Check::Result,
    ),
    command(
        "paragraph.spacing_15",
        ".uno:SpacePara15",
        &[],
        Check::Result,
    ),
    command("paragraph.spacing_2", ".uno:SpacePara2", &[], Check::Result),
    command(
        "paragraph.spacing",
        ".uno:ULSpacing",
        &[
            // The kernel holds 65535 twips a side.
            Arg::Int("ULSpacing.TopMargin", "long", 0, 115_596),
            Arg::Int("ULSpacing.BottomMargin", "long", 0, 115_596),
        ],
        Check::Undoable,
    ),
    command(
        "paragraph.line_spacing",
        ".uno:LineSpacing",
        &[
            Arg::Int("LineSpacing.Mode", "short", 0, 3),
            Arg::Int("LineSpacing.Height", "short", 1, 32_767),
        ],
        Check::Undoable,
    ),
    // Each edge: keep, none, or style:width:color.
    command(
        "paragraph.border",
        ".uno:ElyParaBorder",
        &[
            Arg::Side("Left"),
            Arg::Side("Right"),
            Arg::Side("Top"),
            Arg::Side("Bottom"),
        ],
        Check::Undoable,
    ),
    command(
        "paragraph.keep_next",
        ".uno:ParaKeepTogether",
        &[Arg::Bool("ParaKeepTogether")],
        Check::Undoable,
    ),
    command(
        "paragraph.split",
        ".uno:ParaSplit",
        &[Arg::Bool("ParaSplit")],
        Check::Undoable,
    ),
    command(
        "view.formatting_marks",
        ".uno:ControlCodes",
        &[],
        Check::Result,
    ),
    // A new stop, in twips from the indent.
    command(
        "paragraph.tab",
        ".uno:ChangeTabStop",
        &[
            Arg::Fixed("Index", "long", "-1"),
            Arg::Int("Position", "long", 0, 31_680),
            Arg::Fixed("Remove", "boolean", "false"),
        ],
        Check::Undoable,
    ),
    // The ruler's stop, at its signed 1/100 mm.
    command(
        "paragraph.untab",
        ".uno:ChangeTabStop",
        &[
            Arg::Int("Index", "long", 0, 99),
            Arg::Int("Position", "long", -55_880, 55_880),
            Arg::Fixed("Remove", "boolean", "true"),
        ],
        Check::Undoable,
    ),
    // Impress never reports these two as done.
    command("list.bullets", ".uno:DefaultBullet", &[], Check::Undoable),
    command(
        "list.numbering",
        ".uno:DefaultNumbering",
        &[],
        Check::Undoable,
    ),
    command("list.deeper", ".uno:DecrementLevel", &[], Check::Result),
    command("list.higher", ".uno:IncrementLevel", &[], Check::Result),
    command(
        "list.number_from",
        ".uno:ElyNumberFrom",
        &[Arg::Int("Start", "unsigned short", 1, 9999)],
        Check::Finished,
    ),
    command("list.join", ".uno:ElyNumberJoin", &[], Check::Undoable),
    command(
        "list.number_format",
        ".uno:ElyNumberFormat",
        &[Arg::Text("Format")],
        Check::Undoable,
    ),
    command(
        "list.levels",
        ".uno:ElyListLevels",
        &[Arg::Text("Levels")],
        Check::Undoable,
    ),
    command(
        "style.new",
        ".uno:StyleNewByExample",
        &[
            Arg::Text("Param"),
            Arg::Int("Family", "unsigned short", 1, 8),
        ],
        Check::Listed,
    ),
    command(
        "style.update",
        ".uno:StyleUpdateByExample",
        &[
            Arg::Text("Param"),
            Arg::Int("Family", "unsigned short", 1, 2),
        ],
        Check::Undoable,
    ),
];
