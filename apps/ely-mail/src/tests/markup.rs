use crate::markup::html;

#[test]
fn raw_html_and_unsafe_links_stay_text() {
    let made = html("**Yes** <script>x()</script> [go](javascript:x) ![p](data:x)");
    assert!(made.contains("<strong>Yes</strong>"), "{made}");
    assert!(made.contains("&lt;script&gt;x()&lt;/script&gt;"), "{made}");
    assert!(
        !made.contains("javascript:") && !made.contains("data:"),
        "{made}"
    );
    assert!(made.contains(" go p</p>"), "{made}");
}

#[test]
fn bare_addresses_link_as_the_composer_shows() {
    let made = html("See https://ex.am/ple and www.ex.am now");
    assert!(
        made.contains("<a href=\"https://ex.am/ple\">https://ex.am/ple</a>"),
        "{made}"
    );
    assert!(
        made.contains("<a href=\"http://www.ex.am\">www.ex.am</a>"),
        "{made}"
    );
}

#[test]
fn lists_tables_references_and_notes() {
    let words = "# Plan\n\n3. three\n4. four\n\n- [x] done\n- [ ] not\n\n\
                 | a | b |\n|:--|--:|\n| 1 | 2 |\n\n\
                 ~~old~~ [site][s] and a note[^n].\n\n[s]: https://s.ex\n[^n]: The *note*.\n";
    let made = html(words);
    for part in [
        "<h1>Plan</h1>",
        "<ol start=\"3\">\n<li>three</li>",
        "<li>☑ done</li>\n<li>☐ not</li>",
        "<th style=\"text-align:left\">a</th><th style=\"text-align:right\">b</th>",
        "<td style=\"text-align:left\">1</td>",
        "<del>old</del> <a href=\"https://s.ex\">site</a>",
        "a note<sup>1</sup>.",
        "<hr>\n<ol>\n<li><p>The <em>note</em>.</p>\n</li>",
    ] {
        assert!(made.contains(part), "{part} not in {made}");
    }
}

#[test]
fn code_and_formulas_keep_their_text() {
    let made = html("```rust\nlet a = 1 < 2;\n```\n\n$$\nx^2\n$$\n\nand $y$\n");
    assert!(
        made.contains("<pre><code class=\"language-rust\">let a = 1 &lt; 2;</code></pre>"),
        "{made}"
    );
    assert!(made.contains("<pre>$$\nx^2\n$$</pre>"), "{made}");
    assert!(made.contains("and $y$"), "{made}");
}

#[test]
fn loose_tasks_and_long_notes_keep_their_shape() {
    let made = html("- [x] first\n\n  second\n- [ ] next\n\na[^n]\n\n[^n]: one\n\n    two\n");
    assert!(made.contains("<li><p>☑ first</p>\n<p>second</p>"), "{made}");
    assert!(made.contains("<li><p>☐ next</p>"), "{made}");
    assert!(made.contains("<li><p>one</p>\n<p>two</p>\n</li>"), "{made}");
}

#[test]
fn rows_have_the_header_s_columns() {
    let made = html("| a |\n|---|\n| shown | hidden |\n\n| a | b |\n|---|---|\n| only |\n");
    assert!(
        made.contains("<tr><td>shown</td></tr>") && !made.contains("hidden"),
        "{made}"
    );
    assert!(made.contains("<tr><td>only</td><td></td></tr>"), "{made}");
}

#[test]
fn shortcodes_read_as_the_composer_reads_them() {
    let made =
        html("Hi :smile: `:smile:` https://ex.am/:smile: at 10:30\n\n| a |\n|---|\n| :+1: |\n");
    assert!(made.contains("<p>Hi 😄 <code>:smile:</code>"), "{made}");
    assert!(
        made.contains(">https://ex.am/:smile</a>: at 10:30</p>"),
        "{made}"
    );
    assert!(made.contains("<td>👍</td>"), "{made}");
}

#[test]
fn text_after_an_element_reads_its_own_shortcodes() {
    let made = html("**x**:smile: and [x](https://e.x):smile:");
    assert!(made.contains("<strong>x</strong>😄"), "{made}");
    assert!(made.contains("<a href=\"https://e.x\">x</a>😄"), "{made}");
}

#[test]
fn raw_html_tags_split_the_text_as_the_composer_reads_them() {
    // An HTML code element keeps its shortcodes.
    let made = html("a <code>:smile:</code> b :smile:");
    assert!(
        made.contains("a &lt;code&gt;:smile:&lt;/code&gt; b 😄"),
        "{made}"
    );
    let made = html("x<span>:smile:");
    assert!(made.contains("x&lt;span&gt;😄"), "{made}");
    // The first follows ink; the comment starts a new text.
    let made = html("x:smile:<!-- c --> :smile:");
    assert!(made.contains("x:smile:&lt;!-- c --&gt; 😄"), "{made}");
    // A code element left open ends with its paragraph.
    let made = html("<code>:smile:\n\n:smile:");
    assert!(made.contains(":smile:</p>\n<p>😄</p>"), "{made}");
}

#[test]
fn an_ancestor_s_end_closes_pre_as_the_composer_reads_it() {
    // `</div>` ends the `pre` inside it, as HTML5 does.
    let made = html("a <div><pre>x</div> :smile:");
    assert!(made.contains("x&lt;/div&gt; 😄</p>"), "{made}");
}

#[test]
fn a_cell_s_end_closes_pre_as_the_composer_reads_it() {
    // The composer reads a cell inside `td`.
    let made = html("| h |\n|---|\n| <pre>x</td> :smile: |\n");
    assert!(made.contains("x&lt;/td&gt; 😄</td>"), "{made}");
}
