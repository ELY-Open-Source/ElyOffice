//! Presentation rows: slides, design, charts, notes, comments.

use super::{Arg, Check, Command, command};

/// Slide management and design (SHOW-01, 02).
pub(super) const ROWS: &[Command] = &[
    command("slide.insert", ".uno:InsertPage", &[], Check::Undoable),
    command(
        "slide.duplicate",
        ".uno:DuplicatePage",
        &[],
        Check::Undoable,
    ),
    command("slide.delete", ".uno:DeletePage", &[], Check::Undoable),
    command("slide.hide", ".uno:HideSlide", &[], Check::Undoable),
    command("slide.show", ".uno:ShowSlide", &[], Check::Undoable),
    command("slide.up", ".uno:MovePageUp", &[], Check::Undoable),
    command("slide.down", ".uno:MovePageDown", &[], Check::Undoable),
    command("slide.first", ".uno:MovePageFirst", &[], Check::Undoable),
    command("slide.last", ".uno:MovePageLast", &[], Check::Undoable),
    command(
        "slide.at",
        ".uno:ElySlide",
        &[
            Arg::Text("Verb"),
            Arg::Int("Slide", "long", 0, 65_534),
            Arg::Int("Value", "long", -1, 65_534),
        ],
        Check::Undoable,
    ),
    command(
        "slide.clear",
        ".uno:ElyClearSlides",
        &[Arg::Read("Slides")],
        Check::Result,
    ),
    command(
        "slide.text",
        ".uno:ElySlideText",
        &[
            Arg::Int("Slide", "long", 0, 65_534),
            Arg::Text("Box"),
            Arg::Loose("Text"),
        ],
        Check::Undoable,
    ),
    command(
        "slide.image",
        ".uno:ElySlideImage",
        &[
            Arg::Int("Slide", "long", 0, 65_534),
            Arg::Text("Url"),
            Arg::Loose("Width"),
        ],
        Check::Undoable,
    ),
    command(
        "slide.layout",
        ".uno:AssignLayout",
        &[Arg::Int("WhatLayout", "long", 0, 34)],
        Check::Undoable,
    ),
    command(
        "slide.size",
        ".uno:PageSize",
        &[
            Arg::Int("PageWidth", "long", 1_000, 300_000),
            Arg::Int("PageHeight", "long", 1_000, 300_000),
            Arg::Bool("ScaleObjects"),
        ],
        Check::Changed,
    ),
    // Zero keeps the page's own side (0191).
    command(
        "slide.width",
        ".uno:PageSize",
        &[
            Arg::Int("PageWidth", "long", 1_000, 300_000),
            Arg::Fixed("PageHeight", "long", "0"),
            Arg::Bool("ScaleObjects"),
        ],
        Check::Changed,
    ),
    command(
        "slide.height",
        ".uno:PageSize",
        &[
            Arg::Fixed("PageWidth", "long", "0"),
            Arg::Int("PageHeight", "long", 1_000, 300_000),
            Arg::Bool("ScaleObjects"),
        ],
        Check::Changed,
    ),
    command(
        "slide.master",
        ".uno:PresentationLayout",
        &[Arg::Text("Master")],
        Check::Undoable,
    ),
    command(
        "slide.theme",
        ".uno:ThemeDialog",
        &[Arg::Text("ColorSet")],
        Check::Undoable,
    ),
    command("master.edit", ".uno:SlideMasterPage", &[], Check::Finished),
    command(
        "master.insert",
        ".uno:InsertMasterPage",
        &[],
        Check::Finished,
    ),
    command("master.close", ".uno:CloseMasterView", &[], Check::Finished),
    // On a master, its background style (0186).
    command(
        "page.fill",
        ".uno:FillPageColor",
        &[Arg::Int("FillColor", "long", 0, 0xFF_FFFF)],
        Check::Undoable,
    ),
    // The slide's own fill goes; its master's shows (0186).
    command(
        "page.follow",
        ".uno:FillPageStyle",
        &[Arg::Fixed("FillPageStyle", "long", "0")],
        Check::Undoable,
    ),
    // The slide's master objects shown or hidden (0187).
    command(
        "slide.master_objects",
        ".uno:DisplayMasterObjects",
        &[],
        Check::Undoable,
    ),
    // A slide number field in a new box.
    command("slide.number", ".uno:InsertPageField", &[], Check::Undoable),
    command(
        "show.chart",
        ".uno:InsertObjectChart",
        &[Arg::Text("Chart")],
        Check::Undoable,
    ),
    command(
        "slide.transition",
        ".uno:SetSlideTransition",
        &[Arg::Text("Transition")],
        Check::Undoable,
    ),
    command(
        "animation.add",
        ".uno:AddAnimation",
        &[Arg::Text("Animation")],
        Check::Undoable,
    ),
    command(
        "animation.change",
        ".uno:ChangeAnimation",
        &[Arg::Text("Animation")],
        Check::Undoable,
    ),
    command(
        "media.insert",
        ".uno:InsertAVMedia",
        &[
            Arg::Text("URL"),
            Arg::Bool("IsLink"),
            Arg::Int("Width", "long", 1, 1_000_000),
            Arg::Int("Height", "long", 1, 1_000_000),
        ],
        Check::Undoable,
    ),
    command(
        "notes.set",
        ".uno:SlideNotes",
        &[Arg::Loose("Text"), Arg::Int("Part", "long", 0, 9_999)],
        Check::Undoable,
    ),
    command(
        "remark.edit",
        ".uno:EditAnnotation",
        &[Arg::Text("Id"), Arg::Text("Text")],
        Check::Undoable,
    ),
    command(
        "remark.delete",
        ".uno:DeleteAnnotation",
        &[Arg::Text("Id")],
        Check::Undoable,
    ),
    // Impress answers false; text edit keeps its own undo.
    command(
        "show.link.insert",
        ".uno:SetHyperlink",
        &[Arg::Text("Hyperlink.Text"), Arg::Text("Hyperlink.URL")],
        Check::Finished,
    ),
    // Impress answers false; SetDefault clears direct text attributes.
    command("show.clear_format", ".uno:SetDefault", &[], Check::Finished),
    // Impress returns false at the top or bottom outline level.
    command("show.demote", ".uno:OutlineRight", &[], Check::Finished),
    command("show.promote", ".uno:OutlineLeft", &[], Check::Finished),
];
