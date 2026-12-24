use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;
const LANG: &str = "rust python js ts java cpp cs go ruby bash sql html css json yaml toml ini diff xml kotlin swift lua php r scala dockerfile powershell markdown dart elixir haskell perl c";
pub fn render(input: &str) -> Option<String> {
    let (cmd, s) = input.strip_prefix("!ok ")?.split_once(' ')?;
    if input.len() > 8000 || s.trim().is_empty() || s.contains('@') {
        return None;
    }
    let words = || s.split_whitespace().collect::<Vec<_>>();
    let lines = || {
        s.lines()
            .map(str::trim)
            .filter(|x| !x.is_empty())
            .collect::<Vec<_>>()
    };
    let cap = |w: &str| {
        let mut chars = w.chars();
        chars
            .next()
            .map(|c| c.to_uppercase().collect::<String>() + chars.as_str())
            .unwrap_or_default()
    };
    let out = match cmd {
        "upper" => s.to_uppercase(),
        "lower" => s.to_lowercase(),
        "title" => words().into_iter().map(cap).collect::<Vec<_>>().join(" "),
        "sentence" => cap(s.trim()),
        "swap" => s
            .chars()
            .map(|c| {
                if c.is_lowercase() {
                    c.to_uppercase().to_string()
                } else {
                    c.to_lowercase().to_string()
                }
            })
            .collect(),
        "snake" => words().join("_").to_lowercase(),
        "constant" => words().join("_").to_uppercase(),
        "kebab" => words().join("-").to_lowercase(),
        "dot" => words().join(".").to_lowercase(),
        "pascal" => words().into_iter().map(cap).collect(),
        "camel" => words()
            .iter()
            .enumerate()
            .map(|(i, w)| if i == 0 { w.to_lowercase() } else { cap(w) })
            .collect(),
        "compact" => words().join(" "),
        "trim" => s.trim().into(),
        "tight" => words().join(""),
        "vertical" => words().join("\n"),
        "reverse" => words().into_iter().rev().collect::<Vec<_>>().join(" "),
        "sort" | "natural" | "desc" | "unique" | "flip" | "longest" | "shortest" | "cleanlines"
        | "csv" | "pipe" | "join" | "paragraphs" => {
            let mut a = lines();
            match cmd {
                "sort" => a.sort(),
                "natural" => a.sort_by(|x, y| natural_cmp(x, y)),
                "desc" => a.sort_by(|x, y| y.cmp(x)),
                "unique" => {
                    let mut seen = std::collections::BTreeSet::new();
                    a.retain(|v| seen.insert(*v))
                }
                "flip" => a.reverse(),
                "longest" => a.sort_by_key(|x| std::cmp::Reverse(x.chars().count())),
                "shortest" => a.sort_by_key(|x| x.chars().count()),
                _ => (),
            }
            a.join(match cmd {
                "csv" => ", ",
                "pipe" => " | ",
                "join" => " ",
                "paragraphs" => "\n\n",
                _ => "\n",
            })
        }
        "bullet" | "number" | "todo" | "done" | "quote" | "indent" | "plus" | "minus" | "steps" => {
            lines()
                .iter()
                .enumerate()
                .map(|(i, l)| match cmd {
                    "number" => format!("{}. {l}", i + 1),
                    "steps" => format!("**Step {}** • {l}", i + 1),
                    _ => format!(
                        "{}{l}",
                        match cmd {
                            "bullet" => "- ",
                            "todo" => "☐ ",
                            "done" => "☑ ",
                            "quote" => "> ",
                            "indent" => "    ",
                            "plus" => "＋ ",
                            _ => "− ",
                        }
                    ),
                })
                .collect::<Vec<_>>()
                .join("\n")
        }
        "table" if !s.contains("```") => table(&lines())?,
        "wrap80" => s.lines().map(wrap80).collect::<Vec<_>>().join("\n"),
        "graphemes" => format!("{} graphemes", s.graphemes(true).count()),
        "readtime" => format!(
            "{} words • {} min read",
            words().len(),
            words().len().div_ceil(200)
        ),
        "freq" => frequencies(&lines()),
        "tabs" => expand_tabs(s),
        "nfc" => s.nfc().collect(),
        "checklist" => checklist(lines())?,
        "embed" => unwrap_links(s)?,
        "timestamp" => {
            let seconds: i64 = s.trim().parse().ok()?;
            // Years 1 to 9999. Milliseconds land outside, so they are refused.
            if !(-62_135_596_800..=253_402_300_799).contains(&seconds) {
                return None;
            }
            format!("<t:{seconds}:F>")
        }
        "bold" => format!("**{s}**"),
        "italic" => format!("*{s}*"),
        "underline" => format!("__{s}__"),
        "strike" => format!("~~{s}~~"),
        "spoiler" => format!("||{s}||"),
        "inline" if !s.contains('`') => format!("`{s}`"),
        "h1" => format!("# {s}"),
        "h2" => format!("## {s}"),
        "h3" => format!("### {s}"),
        "small" => format!("-# {s}"),
        "block" => format!(">>> {s}"),
        "emphasis" => format!("***{s}***"),
        "caption" => format!("“{s}”"),
        "plain" => s
            .chars()
            .flat_map(|c| {
                if "*_~|`>\\#".contains(c) {
                    vec!['\\', c]
                } else {
                    vec![c]
                }
            })
            .collect(),
        "count" => format!(
            "{} words • {} characters • {} lines",
            words().len(),
            s.chars().count(),
            s.lines().count()
        ),
        "bytes" => format!("{} UTF-8 bytes", s.len()),
        "hex" => s
            .bytes()
            .map(|x| format!("{x:02X}"))
            .collect::<Vec<_>>()
            .join(" "),
        "binary" => s
            .bytes()
            .map(|x| format!("{x:08b}"))
            .collect::<Vec<_>>()
            .join(" "),
        "unicode" => s
            .chars()
            .map(|x| format!("U+{:04X}", x as u32))
            .collect::<Vec<_>>()
            .join(" "),
        "url" => s
            .bytes()
            .map(|b| {
                if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
                    (b as char).to_string()
                } else {
                    format!("%{b:02X}")
                }
            })
            .collect(),
        "unembed" if s.starts_with("https://") && words().len() == 1 => format!("<{s}>"),
        "ascii" => s.chars().filter(char::is_ascii).collect(),
        "digits" => s.chars().filter(char::is_ascii_digit).collect(),
        "smart" => s
            .replace("...", "…")
            .replace(" -- ", " — ")
            .replace("->", "→"),
        "straight" => s
            .replace(['“', '”'], "\"")
            .replace(['‘', '’'], "'")
            .replace('…', "...")
            .replace('—', "--"),
        "code" | _
            if (cmd == "code" || LANG.split_whitespace().any(|l| l == cmd))
                && !s.contains("```") =>
        {
            format!("```{}\n{s}\n```", if cmd == "code" { "" } else { cmd })
        }
        "bug" | "idea" | "release" | "meeting" | "event" | "review" | "decision" | "handoff"
        | "ask" | "progress" | "issue" | "plan" | "retro" | "compare" | "guide" | "faq" => {
            let labels = match cmd {
                "bug" => "Observed|Expected|Steps",
                "idea" => "Proposal|Benefit|Cost",
                "release" => "Version|Added|Fixed",
                "meeting" => "Agenda|Owner|Time",
                "event" => "Event|When|Where",
                "review" => "Review|Feedback needed|Due",
                "decision" => "Decision|Reason|Next step",
                "handoff" => "Completed|Pending|Owner",
                "ask" => "Question|Context|Tried",
                "progress" => "Yesterday|Today|Blockers",
                "issue" => "Issue|Impact|Workaround",
                "plan" => "Goal|Milestone|Deadline",
                "retro" => "Keep|Stop|Start",
                "compare" => "Option A|Option B|Tradeoff",
                "guide" => "Prerequisites|Instructions|Verify",
                _ => "Question|Answer|Reference",
            };
            let fields = s.split('|').map(str::trim).collect::<Vec<_>>();
            if fields.len() != 3 || fields.contains(&"") {
                return None;
            }
            labels
                .split('|')
                .zip(fields)
                .map(|(k, v)| format!("**{k}** • {v}"))
                .collect::<Vec<_>>()
                .join("\n")
        }
        _ => return None,
    };
    (!out.trim().is_empty() && out.encode_utf16().count() <= 2000).then_some(out)
}
/// Scalar order, except that runs of ASCII digits compare by numeric value at any length.
fn natural_cmp(mut a: &str, mut b: &str) -> std::cmp::Ordering {
    let run = |s: &str| s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
    loop {
        let (x, y) = (run(a), run(b));
        if x > 0 && y > 0 {
            let (p, q) = (
                a[..x].trim_start_matches('0'),
                b[..y].trim_start_matches('0'),
            );
            let order = p.len().cmp(&q.len()).then(p.cmp(q));
            if order.is_ne() {
                return order;
            }
            (a, b) = (&a[x..], &b[y..]);
        } else {
            match (a.chars().next(), b.chars().next()) {
                (Some(c), Some(d)) if c == d => {
                    (a, b) = (&a[c.len_utf8()..], &b[c.len_utf8()..]);
                }
                (c, d) => return c.cmp(&d),
            }
        }
    }
}
/// Cells of one row. A `|` right after a backslash is literal and keeps its backslash.
fn cells(row: &str) -> Vec<&str> {
    let (mut out, mut start) = (vec![], 0);
    for (i, _) in row.match_indices('|') {
        if !row[..i].ends_with('\\') {
            out.push(row[start..i].trim());
            start = i + 1;
        }
    }
    out.push(row[start..].trim());
    out
}
/// The first row is the header. `None` if any row has a different number of cells.
fn table(rows: &[&str]) -> Option<String> {
    let mut rows: Vec<_> = rows.iter().map(|r| cells(r)).collect();
    let width = rows.first()?.len();
    if rows.iter().any(|r| r.len() != width) {
        return None;
    }
    rows.insert(1, vec!["---"; width]);
    let body: Vec<_> = rows
        .iter()
        .map(|r| format!("| {} |", r.join(" | ")))
        .collect();
    Some(format!("```\n{}\n```", body.join("\n")))
}
/// Greedy wrap of one line at 80 Unicode scalar values. Words are never split.
fn wrap80(line: &str) -> String {
    let space = |c: char| c.is_whitespace() && !matches!(c, '\u{a0}' | '\u{2007}' | '\u{202f}');
    let (mut out, mut width) = (String::new(), 0);
    for word in line.split(space).filter(|w| !w.is_empty()) {
        let len = word.chars().count();
        if width > 0 && width + 1 + len > 80 {
            out.push('\n');
            width = 0;
        } else if width > 0 {
            out.push(' ');
            width += 1;
        }
        out.push_str(word);
        width += len;
    }
    out
}
/// Each distinct line with its count, most common first. Ties keep the order of first appearance.
fn frequencies(lines: &[&str]) -> String {
    let mut counts = std::collections::BTreeMap::new();
    for (i, line) in lines.iter().enumerate() {
        counts.entry(*line).or_insert((0, i)).0 += 1;
    }
    let mut rows: Vec<(&str, (usize, usize))> = counts.into_iter().collect();
    rows.sort_by_key(|&(_, (count, first))| (std::cmp::Reverse(count), first));
    rows.iter()
        .map(|(line, (count, _))| format!("{line} • {count}"))
        .collect::<Vec<_>>()
        .join("\n")
}
/// Tab stops every 4 columns. One grapheme is one column.
fn expand_tabs(s: &str) -> String {
    let (mut out, mut column) = (String::new(), 0);
    for g in s.graphemes(true) {
        match g {
            "\t" => {
                let pad = 4 - column % 4;
                out.extend(std::iter::repeat_n(' ', pad));
                column += pad;
            }
            _ => {
                out.push_str(g);
                column = if g.ends_with('\n') { 0 } else { column + 1 };
            }
        }
    }
    out
}
/// Open items, then done items. `None` if any line is not a checklist item.
fn checklist(items: Vec<&str>) -> Option<String> {
    let is_done = |line: &str| {
        let line = line
            .strip_prefix("- ")
            .or_else(|| line.strip_prefix("* "))
            .unwrap_or(line);
        let starts = |marks: &[&str]| marks.iter().any(|m| line.starts_with(m));
        if starts(&["☐", "[ ]"]) {
            Some(false)
        } else if starts(&["☑", "[x]", "[X]"]) {
            Some(true)
        } else {
            None
        }
    };
    let mut keyed = items
        .into_iter()
        .map(|line| Some((is_done(line)?, line)))
        .collect::<Option<Vec<_>>>()?;
    keyed.sort_by_key(|&(done, _)| done);
    Some(
        keyed
            .iter()
            .map(|&(_, line)| line)
            .collect::<Vec<_>>()
            .join("\n"),
    )
}
/// Drops the angle brackets around http and https links. `None` if there are none.
fn unwrap_links(s: &str) -> Option<String> {
    let (mut out, mut rest, mut found) = (String::new(), s, false);
    while let Some(open) = rest.find('<') {
        out.push_str(&rest[..open]);
        rest = &rest[open + 1..];
        let end = rest.find(|c: char| c == '<' || c == '>' || c.is_whitespace());
        let link = end
            .filter(|&e| rest[e..].starts_with('>'))
            .map(|e| &rest[..e]);
        let web = |l: &&str| {
            l.strip_prefix("https://")
                .or_else(|| l.strip_prefix("http://"))
                .is_some_and(|host| !host.is_empty())
        };
        if let Some(link) = link.filter(web) {
            out.push_str(link);
            rest = &rest[link.len() + 1..];
            found = true;
        } else {
            out.push('<');
        }
    }
    out.push_str(rest);
    found.then_some(out)
}
#[test]
fn checks() {
    for x in [
        "normal",
        "!ok unknown x",
        "!ok upper @here",
        "!ok bug a|b",
        "!ok upper  ",
        "!ok code ```",
    ] {
        assert_eq!(render(x), None)
    }
    assert!(render(&format!("!ok bold {}", "😀".repeat(999))).is_none());
    for (x, y) in [
        ("unique a\nb\na", "a\nb"),
        ("camel one two", "oneTwo"),
        (
            "bug a|b|c",
            "**Observed** • a\n**Expected** • b\n**Steps** • c",
        ),
        ("rust fn f(){}", "```rust\nfn f(){}\n```"),
        ("upper café", "CAFÉ"),
    ] {
        assert_eq!(render(&format!("!ok {x}")).unwrap(), y)
    }
}
#[cfg(test)]
fn ok(args: &str) -> Option<String> {
    render(&format!("!ok {args}"))
}
#[test]
fn natural_orders_digit_runs_by_value() {
    for (input, want) in [
        ("item10\nitem2\nitem1", "item1\nitem2\nitem10"),
        ("v1.10\nv1.9\nv1.9.1", "v1.9\nv1.9.1\nv1.10"),
        // Runs longer than any integer type still compare by value.
        (
            "n100000000000000000000000000000000000000000\nn99999999999999999999999999999999999999999",
            "n99999999999999999999999999999999999999999\nn100000000000000000000000000000000000000000",
        ),
        // Equal keys keep their input order; duplicates stay; lines are trimmed, blank ones dropped.
        ("a01\na1\na01", "a01\na1\na01"),
        ("  b2 \n\n b1\r\nb1", "b1\nb1\nb2"),
        // Case-sensitive scalar order, as in `sort`.
        ("a1\nB1\n😀2\n😀10", "B1\na1\n😀2\n😀10"),
    ] {
        assert_eq!(ok(&format!("natural {input}")).as_deref(), Some(want));
    }
}
#[test]
fn table_is_fenced_markdown_with_escaped_pipes_kept() {
    for (input, want) in [
        (
            "Name|Qty\napple|3\npear|12",
            "```\n| Name | Qty |\n| --- | --- |\n| apple | 3 |\n| pear | 12 |\n```",
        ),
        (
            r"Op|Means
a\|b|either 😀",
            "```\n| Op | Means |\n| --- | --- |\n| a\\|b | either 😀 |\n```",
        ),
        ("A|B\n|x", "```\n| A | B |\n| --- | --- |\n|  | x |\n```"),
    ] {
        assert_eq!(ok(&format!("table {input}")).as_deref(), Some(want));
    }
}
#[test]
fn table_rejects_ragged_rows_and_fence_breakers() {
    assert_eq!(ok("table A|B\nonly one"), None);
    assert_eq!(ok("table A|B\n1|2|3"), None);
    assert_eq!(ok("table A|B\n```|2"), None);
}
#[test]
fn wrap80_breaks_only_at_spaces() {
    let long = "x".repeat(81);
    let forty = "y".repeat(40);
    let emoji = "😀".repeat(40);
    for (input, want) in [
        (long.clone(), long.clone()),
        (format!("a {long} b"), format!("a\n{long}\nb")),
        // 40 + space + 39 = 80 fits; one more does not.
        (
            format!("{forty} {}", "z".repeat(39)),
            format!("{forty} {}", "z".repeat(39)),
        ),
        (format!("{forty} {forty}"), format!("{forty}\n{forty}")),
        (format!("{emoji} {emoji}"), format!("{emoji}\n{emoji}")),
        // Existing line breaks and blank lines stay; space runs collapse.
        ("a  b\n\nc".into(), "a b\n\nc".into()),
        // A no-break space is not a break point.
        (
            format!("{forty}\u{a0}{forty}"),
            format!("{forty}\u{a0}{forty}"),
        ),
    ] {
        assert_eq!(ok(&format!("wrap80 {input}")), Some(want));
    }
}
#[test]
fn new_commands_share_the_pass_through_rules() {
    for cmd in ["natural", "table", "wrap80"] {
        assert_eq!(ok(&format!("{cmd} hi @here")), None);
        assert_eq!(ok(&format!("{cmd}   ")), None);
        assert_eq!(ok(&format!("{cmd} {}", "w ".repeat(1500))), None);
        assert_eq!(ok(&format!("{cmd} {}", "w".repeat(8000))), None);
    }
}
#[cfg(test)]
fn table_test(cmd: &str, cases: &[(&str, Option<&str>)]) {
    for (input, want) in cases {
        assert_eq!(ok(&format!("{cmd} {input}")).as_deref(), *want, "{input:?}");
    }
}
#[test]
fn graphemes_counts_what_a_reader_sees() {
    table_test(
        "graphemes",
        &[
            ("👨\u{200d}👩\u{200d}👧\u{200d}👦", Some("1 graphemes")),
            ("e\u{301}a", Some("2 graphemes")),
            ("🇫🇷🇩🇪", Some("2 graphemes")),
            // Spaces and line breaks count; CR LF is one.
            ("a b\r\nc", Some("5 graphemes")),
        ],
    );
}
#[test]
fn readtime_rounds_up_at_200_words_per_minute() {
    for (count, want) in [
        (1, "1 words • 1 min read"),
        (200, "200 words • 1 min read"),
        (201, "201 words • 2 min read"),
        (400, "400 words • 2 min read"),
    ] {
        assert_eq!(
            ok(&format!("readtime {}", "w ".repeat(count))).as_deref(),
            Some(want)
        );
    }
}
#[test]
fn freq_lists_the_most_common_lines_first() {
    table_test(
        "freq",
        &[
            ("a\nb\na", Some("a • 2\nb • 1")),
            // Ties keep the order of first appearance.
            ("z\n b \n\na\nb", Some("b • 2\nz • 1\na • 1")),
            ("A\na", Some("A • 1\na • 1")),
        ],
    );
}
#[test]
fn tabs_expand_to_four_column_stops() {
    table_test(
        "tabs",
        &[
            ("a\tb", Some("a   b")),
            ("abcd\te", Some("abcd    e")),
            ("\ta\n\tb", Some("    a\n    b")),
            ("a\tb\nabc\td", Some("a   b\nabc d")),
            // A combining accent takes no column.
            ("e\u{301}\tb", Some("e\u{301}   b")),
            ("no tabs\n", Some("no tabs\n")),
        ],
    );
}
#[test]
fn nfc_composes_accents_only() {
    table_test(
        "nfc",
        &[
            ("e\u{301}", Some("\u{e9}")),
            ("\u{e9} ﬁ 😀", Some("\u{e9} ﬁ 😀")),
        ],
    );
}
#[test]
fn checklist_puts_open_items_first() {
    table_test(
        "checklist",
        &[
            ("☑ a\n☐ b\n☑ c\n☐ d", Some("☐ b\n☐ d\n☑ a\n☑ c")),
            (
                "- [x] a\n- [ ] b\n* [X] c\n[ ] d",
                Some("- [ ] b\n[ ] d\n- [x] a\n* [X] c"),
            ),
            ("☐ a\n☑ b", Some("☐ a\n☑ b")),
            // Any other line is refused instead of being guessed at.
            ("☑ a\nnot an item", None),
            ("- [y] a", None),
        ],
    );
}
#[test]
fn embed_unwraps_web_links_only() {
    table_test(
        "embed",
        &[
            ("<https://example.org>", Some("https://example.org")),
            (
                "see <http://a.example> and [b](<https://b.example/x>).",
                Some("see http://a.example and [b](https://b.example/x)."),
            ),
            (
                "<:wave:1> <t:5:F> <https://a.example>",
                Some("<:wave:1> <t:5:F> https://a.example"),
            ),
            ("< <https://a.example>", Some("< https://a.example")),
            // Nothing to unwrap.
            ("https://example.org", None),
            ("<https://a b>", None),
            ("<https://a.example", None),
            ("<https://>", None),
        ],
    );
}
#[test]
fn timestamp_takes_whole_unix_seconds() {
    table_test(
        "timestamp",
        &[
            ("1700000000", Some("<t:1700000000:F>")),
            (" 0 ", Some("<t:0:F>")),
            ("-1", Some("<t:-1:F>")),
            // Year 9999 is the last one accepted, so milliseconds are refused.
            ("253402300799", Some("<t:253402300799:F>")),
            ("253402300800", None),
            ("1700000000000", None),
            ("1.5", None),
            ("now", None),
            ("1 2", None),
        ],
    );
}
#[test]
fn batch_two_shares_the_pass_through_rules() {
    for (cmd, valid) in [
        ("graphemes", "a"),
        ("readtime", "a"),
        ("freq", "a"),
        ("tabs", "a"),
        ("nfc", "a"),
        ("checklist", "☐ a"),
        ("embed", "<https://a.example>"),
        ("timestamp", "5"),
    ] {
        assert!(ok(&format!("{cmd} {valid}")).is_some(), "{cmd}");
        assert_eq!(ok(&format!("{cmd} {valid} @here")), None, "{cmd}");
        assert_eq!(ok(&format!("{cmd}   ")), None, "{cmd}");
        let long = format!("{valid}{}", " ".repeat(8000));
        assert_eq!(ok(&format!("{cmd} {long}")), None, "{cmd}");
    }
    for cmd in ["tabs", "nfc"] {
        assert_eq!(ok(&format!("{cmd} {}", "w".repeat(2001))), None);
    }
}
