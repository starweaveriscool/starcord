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
