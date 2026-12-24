//! The shipped package inside PhoeCord's own loader and plugin chain. Synthetic data only.
use phoecord_core::Val;
use phoecord_plugin_runtime::package::{PackageManifest, PackageSet};
use phoecord_plugin_runtime::wasm::{WasmLimits, WasmRuntime};
use phoecord_plugin_runtime::{Chain, NullHost, Outcome};
use serde_json::{Value, json};
use std::path::PathBuf;

const SEND: &str = "/channels/123/messages";

fn package() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../starcord")
}

struct Loaded {
    chain: Chain,
    _set: PackageSet,
    root: PathBuf,
}
impl Drop for Loaded {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// Installs plugin.toml and plugin.wasm the way the README says, into a scratch folder.
fn load(name: &str) -> Loaded {
    let root = std::env::temp_dir().join(format!("starcord-{}-{name}", std::process::id()));
    let dir = root.join("starcord");
    std::fs::create_dir_all(&dir).unwrap();
    for file in ["plugin.toml", "plugin.wasm"] {
        std::fs::copy(package().join(file), dir.join(file)).unwrap();
    }
    let chain = Chain::default();
    let mut set = PackageSet::new(WasmRuntime::new().unwrap(), root.clone());
    let logs = set.sync(&chain);
    assert_eq!(chain.ids(), ["starcord"], "{logs:?}");
    Loaded {
        chain,
        _set: set,
        root,
    }
}

fn run(l: &Loaded, method: &str, route: &str, body: &Value) -> (Outcome, Value) {
    let mut val = Val::from_json(body.clone());
    let mut host = NullHost::default();
    let out = l
        .chain
        .rest_request(&mut host, method, route, Some(&mut val));
    // The chain itself notes any event over 5 ms, which a busy machine can cause.
    host.logs.retain(|line| !line.starts_with("slow: "));
    assert!(host.logs.is_empty(), "plugin logged: {:?}", host.logs);
    assert_eq!(l.chain.stopped("starcord").map(|s| format!("{s:?}")), None);
    (out, val.to_json())
}

/// A full message body: every field except `content` must survive unchanged.
fn message(content: &str) -> Value {
    json!({
        "content": content,
        "nonce": "1320000000000000001",
        "tts": false,
        "flags": 4096,
        "message_reference": {"guild_id": "10", "channel_id": "123", "message_id": "456"},
        "allowed_mentions": {"parse": ["users"], "replied_user": false},
        "attachments": [{"id": "0", "filename": "a😀.png", "uploaded_filename": "x/a.png"}],
        "embeds": [], "sticker_ids": ["9"], "extra": {"nested": [null, 1.5, -7, true]}
    })
}

fn changes(l: &Loaded, input: &str, want: &str) {
    let (out, body) = run(l, "POST", SEND, &message(input));
    assert_eq!(out, Outcome::Changed, "{input}");
    assert_eq!(body, message(want));
}

fn passes(l: &Loaded, method: &str, route: &str, body: &Value) {
    let (out, after) = run(l, method, route, body);
    assert_eq!(out, Outcome::Untouched, "{method} {route} {body}");
    assert_eq!(&after, body);
}

#[test]
fn package_declares_one_route_no_rights_and_one_version() {
    let text = std::fs::read_to_string(package().join("plugin.toml")).unwrap();
    let parsed = PackageManifest::parse(&text).unwrap();
    assert!(parsed.rights.is_empty());
    let raw: toml::Table = text.parse().unwrap();
    let events = raw["events"].as_array().unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(
        events[0].as_str(),
        Some("rest_request:POST /channels/*/messages")
    );
    let cargo: toml::Table = std::fs::read_to_string(package().join("Cargo.toml"))
        .unwrap()
        .parse()
        .unwrap();
    assert_eq!(raw["version"], cargo["package"]["version"]);
    assert_eq!(raw["id"].as_str(), Some("starcord"));
    assert_eq!(raw["name"].as_str(), Some("Starcord"));
    let authors = raw["authors"].as_array().unwrap();
    assert_eq!(authors.len(), 1);
    assert_eq!(authors[0].as_str(), Some("_starweaver_"));
}

#[test]
fn goldens_change_only_the_content() {
    let l = load("goldens");
    changes(
        &l,
        "!ok natural item10\nitem2\nitem2\nitem1",
        "item1\nitem2\nitem2\nitem10",
    );
    changes(
        &l,
        "!ok table Op|Use\na\\|b|either 😀",
        "```\n| Op | Use |\n| --- | --- |\n| a\\|b | either 😀 |\n```",
    );
    let long = "x".repeat(81);
    changes(&l, &format!("!ok wrap80 {long}"), &long);
    changes(&l, "!ok bold hello", "**hello**");
    changes(&l, "!ok unique a\nb\na", "a\nb");
    changes(
        &l,
        "!ok bug a|b|c",
        "**Observed** • a\n**Expected** • b\n**Steps** • c",
    );
    for (input, want) in [
        ("graphemes 👨\u{200d}👩\u{200d}👧\u{200d}👦", "1 graphemes"),
        ("freq a\nb\na", "a • 2\nb • 1"),
        ("tabs a\tb", "a   b"),
        ("nfc e\u{301}", "\u{e9}"),
        ("checklist ☑ a\n☐ b", "☐ b\n☑ a"),
        ("embed <https://example.org>", "https://example.org"),
        ("timestamp 1700000000", "<t:1700000000:F>"),
    ] {
        changes(&l, &format!("!ok {input}"), want);
    }
    let words = "w ".repeat(400);
    changes(
        &l,
        &format!("!ok readtime {words}"),
        "400 words • 2 min read",
    );
}

#[test]
fn everything_else_passes_through_unchanged() {
    let l = load("noop");
    for text in [
        "hello 😀",
        "",
        "!ok",
        "!ok nosuch text",
        "!ok natural ",
        "!ok table A|B\n1",
        "!ok table A|B\n1|```",
        "!ok wrap80 hi @everyone",
        "!ok natural <@123>\n<@&456>",
        "!OK natural b\na",
        "!ok graphemes ",
        "!ok readtime hi @here",
        "!ok freq  ",
        "!ok tabs a\t@here",
        "!ok nfc ",
        "!ok checklist ☑ a\nb",
        "!ok embed https://example.org",
        "!ok timestamp soon",
    ] {
        passes(&l, "POST", SEND, &message(text));
    }
    let cmd = message("!ok natural b2\nb1");
    passes(&l, "PATCH", "/channels/123/messages/456", &cmd);
    passes(&l, "POST", "/channels/123/messages/456/crosspost", &cmd);
    passes(&l, "POST", "/webhooks/1/messages", &cmd);
    passes(&l, "GET", SEND, &cmd);
    for content in [
        json!(null),
        json!(5),
        json!(["!ok bold x"]),
        json!({"a": 1}),
    ] {
        passes(&l, "POST", SEND, &json!({"content": content, "nonce": "1"}));
    }
    passes(&l, "POST", SEND, &json!({"nonce": "1"}));
    passes(&l, "POST", SEND, &json!({}));
    passes(&l, "POST", SEND, &json!([]));
}

#[test]
fn long_inputs_respect_both_limits() {
    let l = load("long");
    // 2000 UTF-16 units is allowed, 2001 is not; an emoji counts as two.
    let ok = "w".repeat(2000);
    changes(&l, &format!("!ok wrap80 {ok}"), &ok);
    passes(&l, "POST", SEND, &message(&format!("!ok wrap80 {ok}w")));
    let emoji = "😀".repeat(1000);
    changes(&l, &format!("!ok wrap80 {emoji}"), &emoji);
    passes(&l, "POST", SEND, &message(&format!("!ok wrap80 {emoji}w")));
    // Just under and over the 8000-byte input limit.
    let lines = worst_case();
    for cmd in ["natural", "table", "wrap80"] {
        passes(&l, "POST", SEND, &message(&format!("!ok {cmd} {lines}")));
        passes(
            &l,
            "POST",
            SEND,
            &message(&format!("!ok {cmd} {lines}{lines}")),
        );
    }
    changes(&l, "!ok natural b2\nb1", "b1\nb2");
}

fn worst_case() -> String {
    (0..1100).rev().map(|i| format!("0{i:04}\n")).collect()
}

/// The host allows 50 ms per event. The fastest of several runs is the plugin's own cost; slower
/// ones also measure whatever else the machine is doing.
#[test]
fn worst_case_input_stays_well_inside_the_host_time_budget() {
    let l = load("budget");
    let budget = WasmLimits::default().event_timeout;
    let lines = worst_case();
    let checks = "☑ a\n".repeat(1300);
    let links = "<https://a> ".repeat(650);
    let nested = "<https://".repeat(850);
    let flags = "🇫🇷".repeat(950);
    let marks = "\u{301}\u{323}".repeat(1900);
    for (cmd, text) in [
        ("natural", &lines),
        ("table", &lines),
        ("wrap80", &lines),
        ("graphemes", &flags),
        ("graphemes", &marks),
        ("readtime", &lines),
        ("freq", &lines),
        ("tabs", &"\t".repeat(7800)),
        ("nfc", &marks),
        ("checklist", &checks),
        ("embed", &links),
        ("embed", &nested),
        ("timestamp", &"1".repeat(7800)),
    ] {
        let body = message(&format!("!ok {cmd} {text}"));
        let fastest = (0..20)
            .map(|_| {
                let start = std::time::Instant::now();
                run(&l, "POST", SEND, &body);
                start.elapsed()
            })
            .min()
            .unwrap();
        assert!(fastest < budget / 2, "{cmd}: {fastest:?} of {budget:?}");
    }
}
