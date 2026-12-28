//! Reference and review rows: notes, marks, formulas, comments.

use super::{Arg, Check, Command, command};

/// Reference, comment and tracked-change commands.
pub(super) const ROWS: &[Command] = &[
    command("note.footnote", ".uno:InsertFootnote", &[], Check::Undoable),
    command("note.endnote", ".uno:InsertEndnote", &[], Check::Undoable),
    command("note.next", ".uno:JumpToNextFootnote", &[], Check::Answered),
    command(
        "note.previous",
        ".uno:JumpToPrevFootnote",
        &[],
        Check::Answered,
    ),
    command(
        "note.anchor",
        ".uno:JumpToFootnoteOrAnchor",
        &[],
        Check::Answered,
    ),
    command("table.next", ".uno:JumpToNextTable", &[], Check::Answered),
    command(
        "table.previous",
        ".uno:JumpToPrevTable",
        &[],
        Check::Answered,
    ),
    command(
        "bookmark.next",
        ".uno:JumpToNextBookmark",
        &[],
        Check::Answered,
    ),
    command(
        "bookmark.previous",
        ".uno:JumpToPrevBookmark",
        &[],
        Check::Answered,
    ),
    command(
        "bookmark.insert",
        ".uno:InsertBookmark",
        &[Arg::Text("Bookmark")],
        Check::Undoable,
    ),
    command(
        "bookmark.delete",
        ".uno:DeleteBookmark",
        &[Arg::Text("Bookmark")],
        Check::Undoable,
    ),
    command(
        "link.jump",
        ".uno:JumpToMark",
        &[Arg::Text("Bookmark")],
        Check::Finished,
    ),
    command(
        "link.insert",
        ".uno:SetHyperlink",
        // No text links the selection as it stands.
        &[Arg::Loose("Hyperlink.Text"), Arg::Text("Hyperlink.URL")],
        Check::Undoable,
    ),
    command("link.remove", ".uno:RemoveHyperlink", &[], Check::Undoable),
    command(
        "reference.insert",
        ".uno:InsertField",
        &[
            Arg::Int("Type", "unsigned short", 13, 13),
            Arg::Int("SubType", "unsigned short", 2, 2),
            Arg::Text("Name"),
            Arg::Int("Format", "uint32", 0, 3),
        ],
        Check::Undoable,
    ),
    command(
        "index.insert",
        ".uno:InsertMultiIndex",
        &[Arg::Text("Title")],
        Check::Undoable,
    ),
    command(
        "index.update",
        ".uno:UpdateAllIndexes",
        &[],
        Check::Undoable,
    ),
    command(
        "caption.insert",
        ".uno:InsertCaptionDialog",
        &[Arg::Text("Category"), Arg::Text("Text")],
        Check::Undoable,
    ),
    command(
        "formula.insert",
        ".uno:InsertObjectStarMath",
        &[Arg::Text("Formula")],
        Check::Undoable,
    ),
    command(
        "comment.insert",
        ".uno:InsertAnnotation",
        &[Arg::Text("Text")],
        Check::Undoable,
    ),
    command("note.delete", ".uno:DeleteNote", &[], Check::Undoable),
    // Calc offers each only when it would change the note.
    command("note.show", ".uno:ShowNote", &[], Check::Offered),
    command("note.hide", ".uno:HideNote", &[], Check::Offered),
    command(
        "comment.reply",
        ".uno:ReplyComment",
        &[Arg::Text("Id"), Arg::Text("Text")],
        Check::Undoable,
    ),
    command(
        "comment.edit",
        ".uno:EditAnnotation",
        &[Arg::Text("Id"), Arg::Text("Text")],
        Check::Undoable,
    ),
    command(
        "comment.delete",
        ".uno:DeleteComment",
        &[Arg::Text("Id")],
        Check::Undoable,
    ),
    command(
        "comment.delete_thread",
        ".uno:DeleteCommentThread",
        &[Arg::Text("Id")],
        Check::Undoable,
    ),
    command(
        "comment.resolve",
        ".uno:ResolveCommentThread",
        &[Arg::Text("Id")],
        Check::Undoable,
    ),
    command(
        "comment.delete_all",
        ".uno:DeleteAllNotes",
        &[],
        Check::Undoable,
    ),
    command("track.toggle", ".uno:TrackChanges", &[], Check::Result),
    command(
        "track.hide",
        ".uno:HideTrackedDeletions",
        &[Arg::Bool("HideTrackedDeletions")],
        Check::Reports,
    ),
    command(
        "track.shown",
        ".uno:ShowTrackedChanges",
        &[Arg::Bool("ShowTrackedChanges")],
        Check::Reports,
    ),
    command(
        "track.colours",
        ".uno:ElyChangeColors",
        &[Arg::Loose("Insert"), Arg::Loose("Delete")],
        Check::Finished,
    ),
    command(
        "track.goto",
        ".uno:NextTrackedChange",
        &[Arg::Int("NextTrackedChange", "uint32", 1, 4_294_967_295)],
        Check::Result,
    ),
    command(
        "track.accept",
        ".uno:AcceptTrackedChange",
        &[Arg::Int("AcceptTrackedChange", "uint32", 1, 4_294_967_295)],
        Check::Undoable,
    ),
    command(
        "track.reject",
        ".uno:RejectTrackedChange",
        &[Arg::Int("RejectTrackedChange", "uint32", 1, 4_294_967_295)],
        Check::Undoable,
    ),
    command(
        "track.accept_all",
        ".uno:AcceptAllTrackedChanges",
        &[],
        Check::Undoable,
    ),
    command(
        "track.reject_all",
        ".uno:RejectAllTrackedChanges",
        &[],
        Check::Undoable,
    ),
];
