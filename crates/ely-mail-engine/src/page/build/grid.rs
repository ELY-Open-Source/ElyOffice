//! Data tables; layout tables stay blocks (#231).

use html5ever::{LocalName, local_name};

use super::{Build, Context, Flow, heading, pixel, unseen, value};
use crate::{
    html::{self, Data},
    page::{Align, Block, Cell, Inline, NESTED, Source},
};

/// Wider tables are likely layout, and hard to read.
const WIDEST: usize = 12;

/// A cell and the column it starts at.
struct Placed {
    cell: usize,
    column: usize,
}

impl Build<'_> {
    /// Pushes `at` as a table; false leaves it untouched.
    pub(super) fn table(&mut self, at: usize, flow: &mut Flow, context: &Context) -> bool {
        if context.nested >= NESTED {
            return false;
        }
        let Some((placed, width)) = self.grid(at) else {
            return false;
        };
        let inner = Context {
            nested: context.nested + 1,
            ..context.clone()
        };
        flow.end();
        self.skipped(at);
        for &child in &self.nodes[at].children {
            if self.seen(child) && self.named(child, &local_name!("caption")) {
                self.walk(child, flow, &inner);
                flow.end();
            }
        }
        let mut aligns: Vec<Option<Align>> = vec![None; width];
        let mut built: Vec<Vec<Cell>> = Vec::with_capacity(placed.len());
        for row in placed {
            let mut cells: Vec<Cell> = vec![Vec::new(); width];
            for Placed { cell, column } in row {
                let mut each = Flow::default();
                self.children(cell, &mut each, &inner);
                each.end();
                cells[column] = joined(each.blocks);
                // The first body row that states one sets the column.
                if let (false, Some(align)) = (built.is_empty(), align(self.attrs(cell))) {
                    aligns[column].get_or_insert(align);
                }
            }
            built.push(cells);
        }
        let mut built = built.into_iter();
        let head = built.next().unwrap_or_default();
        flow.push(Block::Table {
            aligns,
            head,
            rows: built.collect(),
        });
        true
    }

    /// Each shown row's cells placed, and the width, for data.
    fn grid(&self, at: usize) -> Option<(Vec<Vec<Placed>>, usize)> {
        let role = value(self.attrs(at), "role").map(str::trim);
        if role.is_some_and(|role| {
            role.eq_ignore_ascii_case("presentation") || role.eq_ignore_ascii_case("none")
        }) {
            return None;
        }
        let mut groups: Vec<Vec<usize>> = Vec::new();
        // Rows straight under the table share one group.
        let mut loose = false;
        for &child in &self.nodes[at].children {
            if !self.seen(child) {
                continue;
            }
            let Data::Element { name, .. } = &self.nodes[child].data else {
                continue;
            };
            match name.local {
                local_name!("tr") => match (loose, groups.last_mut()) {
                    (true, Some(group)) => group.push(child),
                    _ => {
                        groups.push(vec![child]);
                        loose = true;
                    }
                },
                local_name!("thead") | local_name!("tbody") | local_name!("tfoot") => {
                    loose = false;
                    groups.push(
                        (self.nodes[child].children.iter().copied())
                            .filter(|&row| self.seen(row) && self.named(row, &local_name!("tr")))
                            .collect(),
                    );
                }
                _ => loose = false,
            }
        }
        groups.retain(|group| !group.is_empty());
        let (mut placed, mut width, mut paired) = (Vec::new(), 0, false);
        for group in &groups {
            // Rows each column stays covered; spans end with the group.
            let mut carry: Vec<usize> = Vec::new();
            for (at, &row) in group.iter().enumerate() {
                let after = group.len() - at - 1;
                let covered: Vec<bool> = carry.iter().map(|&rows| rows > 0).collect();
                let mut set = vec![false; carry.len()];
                let (mut column, mut cells) = (0, Vec::new());
                for cell in self.cells(row) {
                    if !self.plain(cell) {
                        return None;
                    }
                    while covered.get(column) == Some(&true) {
                        column += 1;
                    }
                    let attrs = self.attrs(cell);
                    let end = column + spans(attrs, "colspan");
                    if end > WIDEST {
                        return None;
                    }
                    let down = match rowspan(attrs) {
                        0 => after,
                        rows => (rows - 1).min(after),
                    };
                    carry.resize(carry.len().max(end), 0);
                    set.resize(carry.len(), false);
                    carry[column..end].fill(down);
                    set[column..end].fill(true);
                    cells.push(Placed { cell, column });
                    (column, width) = (end, width.max(end));
                }
                for (rows, (&was, &now)) in carry.iter_mut().zip(covered.iter().zip(&set)) {
                    if was && !now {
                        *rows -= 1;
                    }
                }
                paired |= cells.len() >= 2;
                placed.push(cells);
            }
        }
        (placed.len() >= 2 && paired && width >= 2).then_some((placed, width))
    }

    /// Counts the pictures of hidden rows and cells.
    fn skipped(&mut self, at: usize) {
        let nodes = self.nodes;
        for &child in &nodes[at].children {
            if !self.seen(child) {
                self.trackers += self.remote_under(child);
            } else if [
                local_name!("thead"),
                local_name!("tbody"),
                local_name!("tfoot"),
                local_name!("tr"),
            ]
            .iter()
            .any(|name| self.named(child, name))
            {
                self.skipped(child);
            }
        }
    }

    /// A row's shown `td` and `th`.
    fn cells(&self, row: usize) -> impl Iterator<Item = usize> + '_ {
        (self.nodes[row].children.iter().copied()).filter(|&cell| {
            self.seen(cell)
                && (self.named(cell, &local_name!("td")) || self.named(cell, &local_name!("th")))
        })
    }

    /// Text, then pictures; no table or block structure.
    fn plain(&self, cell: usize) -> bool {
        let mut stack: Vec<usize> = self.nodes[cell].children.iter().rev().copied().collect();
        let mut pictured = false;
        while let Some(next) = stack.pop() {
            match &self.nodes[next].data {
                // One text per cell keeps selection in reading order.
                Data::Text(text) if pictured && !text.trim().is_empty() => return false,
                Data::Element { name, attrs, .. } if self.seen(next) => {
                    if structure(&name.local) {
                        return false;
                    }
                    if name.local == local_name!("img") {
                        let source = value(attrs, "src").map(|src| self.source(src));
                        pictured |= !(matches!(source, Some(Source::Remote(_))) && pixel(attrs));
                    }
                    stack.extend(self.nodes[next].children.iter().rev());
                }
                _ => {}
            }
        }
        true
    }

    /// `shows` without counting its pictures.
    fn seen(&self, at: usize) -> bool {
        match &self.nodes[at].data {
            Data::Element { name, attrs, .. } => !html::hidden(&name.local) && !unseen(attrs),
            _ => true,
        }
    }

    fn named(&self, at: usize, local: &LocalName) -> bool {
        matches!(&self.nodes[at].data, Data::Element { name, .. } if name.local == *local)
    }

    fn attrs(&self, at: usize) -> &[(LocalName, String)] {
        match &self.nodes[at].data {
            Data::Element { attrs, .. } => attrs,
            _ => &[],
        }
    }
}

/// Elements a cell may not hold and stay a cell.
fn structure(name: &LocalName) -> bool {
    heading(name).is_some()
        || matches!(
            *name,
            local_name!("table")
                | local_name!("ul")
                | local_name!("ol")
                | local_name!("menu")
                | local_name!("blockquote")
                | local_name!("pre")
                | local_name!("listing")
                | local_name!("xmp")
                | local_name!("hr")
        )
}

/// `colspan`, as browsers clamp it: 1 to 1000.
fn spans(attrs: &[(LocalName, String)], name: &str) -> usize {
    let span = value(attrs, name).and_then(|span| span.trim().parse::<usize>().ok());
    span.unwrap_or(1).clamp(1, 1000)
}

/// `rowspan`, 0 to 65534; 0 runs to the group's end.
fn rowspan(attrs: &[(LocalName, String)]) -> usize {
    let span = value(attrs, "rowspan").and_then(|span| span.trim().parse::<usize>().ok());
    span.unwrap_or(1).min(65534)
}

/// A cell's paragraphs as one, lines kept, pictures after.
fn joined(blocks: Vec<Block>) -> Cell {
    let mut text: Option<Inline> = None;
    let mut rest = Vec::new();
    for block in blocks {
        match (block, text.as_mut()) {
            (Block::Text(next), None) => text = Some(next),
            (Block::Text(next), Some(run)) => {
                run.text.push('\n');
                let shift = run.text.len();
                let moved = |range: std::ops::Range<usize>| range.start + shift..range.end + shift;
                (run.styles).extend(
                    next.styles
                        .into_iter()
                        .map(|(at, style)| (moved(at), style)),
                );
                (run.links).extend(next.links.into_iter().map(|(at, link)| (moved(at), link)));
                run.text.push_str(&next.text);
            }
            (other, _) => rest.push(other),
        }
    }
    text.map(Block::Text).into_iter().chain(rest).collect()
}

/// `align`, or `text-align` in the inline style.
fn align(attrs: &[(LocalName, String)]) -> Option<Align> {
    let styled = value(attrs, "style").and_then(|style| {
        style.split(';').rev().find_map(|declaration| {
            let (key, value) = declaration.split_once(':')?;
            (key.trim().eq_ignore_ascii_case("text-align")).then(|| value.trim().to_owned())
        })
    });
    let word = styled.or_else(|| value(attrs, "align").map(str::to_owned))?;
    let word = word.to_ascii_lowercase();
    // `!important` may follow, with or without a space.
    match word.split('!').next()?.trim() {
        "left" | "start" => Some(Align::Left),
        "center" | "middle" => Some(Align::Center),
        "right" | "end" => Some(Align::Right),
        _ => None,
    }
}
