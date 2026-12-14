//! HTML tables in the reading pane (#231).

use ely_mail_engine::page::{self, Align, Block, Cell, Inline, Style};

fn text(text: &str) -> Block {
    Block::Text(Inline {
        text: text.into(),
        ..Inline::default()
    })
}

fn cell(words: &[&str]) -> Cell {
    words.iter().map(|word| text(word)).collect()
}

#[test]
fn a_data_table_keeps_its_rows_columns_and_alignment() {
    let page = page::html(
        "<p>Plans</p><table><caption>Prices</caption>\
         <tr><td>Plan</td><td>Price</td><td align='right'>Rate</td></tr>\
         <tr><td><div>Month</div><div>$4,208</div></td>\
         <td style='text-align:right!important'>¥589.05</td><td><b>0.140</b></td></tr>\
         <tr><td>Trial</td><td>¥8.88</td></tr></table><p>after</p>",
        &[],
    );
    let bold = Block::Text(Inline {
        text: "0.140".into(),
        styles: vec![(0..5, Style::Strong)],
        ..Inline::default()
    });
    assert_eq!(
        page.blocks,
        [
            text("Plans"),
            text("Prices"),
            Block::Table {
                aligns: vec![None, Some(Align::Right), None],
                head: vec![cell(&["Plan"]), cell(&["Price"]), cell(&["Rate"])],
                rows: vec![
                    vec![cell(&["Month\n$4,208"]), cell(&["¥589.05"]), vec![bold]],
                    vec![cell(&["Trial"]), cell(&["¥8.88"]), Vec::new()],
                ],
            },
            text("after"),
        ],
        "the head row's alignment does not set the column"
    );
}

#[test]
fn spans_leave_empty_cells_where_they_cover() {
    let page = page::html(
        "<table><thead><tr><th colspan='2'>Who</th><th>Rate</th></tr></thead>\
         <tbody><tr><td rowspan='2'>Team</td><td>a</td><td>1</td></tr>\
         <tr><td>b</td><td>2</td><td>spilled</td></tr></tbody></table>",
        &[],
    );
    let [Block::Table { head, rows, .. }] = &page.blocks[..] else {
        panic!("one table: {page:?}");
    };
    assert_eq!(
        head,
        &[cell(&["Who"]), Vec::new(), cell(&["Rate"]), Vec::new()]
    );
    assert_eq!(
        rows,
        &[
            vec![cell(&["Team"]), cell(&["a"]), cell(&["1"]), Vec::new()],
            vec![Vec::new(), cell(&["b"]), cell(&["2"]), cell(&["spilled"])],
        ],
        "a span pushes a cell into a new column, as browsers do"
    );
}

#[test]
fn layout_tables_stay_blocks_and_their_data_tables_do_not() {
    let page = page::html(
        "<table><tr><td><h2>News</h2>\
         <table><tr><td>a</td><td>b</td></tr><tr><td>c</td><td>d</td></tr></table>\
         </td></tr></table>",
        &[],
    );
    assert_eq!(
        page.blocks,
        [
            Block::Heading(
                2,
                Inline {
                    text: "News".into(),
                    ..Inline::default()
                }
            ),
            Block::Table {
                aligns: vec![None, None],
                head: vec![cell(&["a"]), cell(&["b"])],
                rows: vec![vec![cell(&["c"]), cell(&["d"])]],
            },
        ]
    );
    for layout in [
        "<table role='presentation'><tr><td>a</td><td>b</td></tr><tr><td>c</td><td>d</td></tr></table>",
        "<table><tr><td>a</td><td>b</td></tr></table>",
        "<table><tr><td>a</td></tr><tr><td>c</td></tr></table>",
        "<table><tr><td><ul><li>a</li></ul></td><td>b</td></tr><tr><td>c</td><td>d</td></tr></table>",
        "<table><tr><td colspan='2'>a</td></tr><tr><td colspan='2'>b</td></tr></table>",
        "<table><tr><td><img src='cid:x' alt='x'>name</td><td>b</td></tr><tr><td>c</td><td>d</td></tr></table>",
    ] {
        let page = page::html(layout, &[]);
        assert!(
            !page
                .blocks
                .iter()
                .any(|block| matches!(block, Block::Table { .. })),
            "{layout}: {page:?}"
        );
    }
}

#[test]
fn hidden_rows_stay_out_and_their_pictures_count_once() {
    let page = page::html(
        "<table><tr><td>a</td><td>b</td></tr>\
         <tr style='display:none'><td><img src='https://ex.am/t.png'></td><td>x</td></tr>\
         <tr><td>c</td><td>d</td></tr></table>",
        &[],
    );
    assert_eq!(page.trackers, 1);
    assert!(page.remote.is_empty());
    let [Block::Table { rows, .. }] = &page.blocks[..] else {
        panic!("one table: {page:?}");
    };
    assert_eq!(rows, &[vec![cell(&["c"]), cell(&["d"])]]);
}

#[test]
fn a_quoted_table_reads_row_by_row_and_snippets_take_its_words() {
    let page = page::html(
        "<table><tr><td>Plan</td><td>Price</td></tr>\
         <tr><td><div>Month</div><div>$4,208</div></td><td></td></tr></table>",
        &[],
    );
    assert_eq!(page.text(), "Plan | Price\nMonth $4,208 |");
    assert_eq!(page.snippet(80), "Plan Price Month $4,208");
}

#[test]
fn a_cell_is_one_paragraph_with_its_links_then_its_pictures() {
    let page = page::html(
        "<table><tr><td><div>A</div><div><a href='https://ex.am/b'>B</a></div>\
         <img src='cid:x' alt='x'></td><td>C</td></tr><tr><td>c</td><td>d</td></tr></table>",
        &[],
    );
    let [Block::Table { head, .. }] = &page.blocks[..] else {
        panic!("one table: {page:?}");
    };
    let [Block::Text(inline), Block::Image(_)] = &head[0][..] else {
        panic!("one paragraph, then the picture: {head:?}");
    };
    assert_eq!(inline.text, "A\nB");
    assert_eq!(inline.links, [(2..3, "https://ex.am/b".to_owned())]);
}

#[test]
fn a_row_span_stops_at_its_group_and_zero_fills_it() {
    let page = page::html(
        "<table><tbody><tr><td rowspan='0'>A</td><td>10</td></tr><tr><td>20</td></tr></tbody>\
         <tbody><tr><td rowspan='5'>B</td><td>30</td></tr></tbody>\
         <tbody><tr><td>40</td><td>50</td></tr></tbody></table>",
        &[],
    );
    let [Block::Table { head, rows, .. }] = &page.blocks[..] else {
        panic!("one table: {page:?}");
    };
    assert_eq!(head, &[cell(&["A"]), cell(&["10"])]);
    assert_eq!(
        rows,
        &[
            vec![Vec::new(), cell(&["20"])],
            vec![cell(&["B"]), cell(&["30"])],
            vec![cell(&["40"]), cell(&["50"])],
        ]
    );
}

#[test]
fn a_hidden_caption_counts_its_picture_once() {
    let page = page::html(
        "<table><caption hidden><img src='https://ex.am/t.png'></caption>\
         <tr><td>a</td><td>b</td></tr><tr><td>c</td><td>d</td></tr></table>",
        &[],
    );
    assert_eq!((page.trackers, page.remote.len()), (1, 0));
    assert!(matches!(&page.blocks[..], [Block::Table { .. }]));
}

#[test]
fn a_cell_pushed_right_by_a_span_widens_the_table_in_order() {
    let page = page::html(
        "<table><tr><td rowspan='2'>A</td><td>B</td></tr>\
         <tr><td><img src='cid:x' alt='X'></td><td>Y</td></tr></table>",
        &[],
    );
    let [Block::Table { head, rows, .. }] = &page.blocks[..] else {
        panic!("one table: {page:?}");
    };
    assert_eq!(head, &[cell(&["A"]), cell(&["B"]), Vec::new()]);
    let [row] = &rows[..] else {
        panic!("one body row: {rows:?}");
    };
    assert!(row[0].is_empty());
    assert!(matches!(&row[1][..], [Block::Image(_)]));
    assert_eq!(row[2], cell(&["Y"]), "the picture stays before Y");
    assert_eq!(page.text(), "A | B |\n | [X] | Y");
}
