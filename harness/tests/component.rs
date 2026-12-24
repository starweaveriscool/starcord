//! The shipped component in a bare Wasmtime host: exports called directly, malformed trees included.
use wasmtime::component::{Component, Linker};
use wasmtime::{Engine, Store};

wasmtime::component::bindgen!({ path: "../starcord/wit", world: "plugin" });
use phoecord::plugin::types::*;

fn guest() -> (Store<()>, Plugin) {
    let engine = Engine::default();
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../starcord/plugin.wasm");
    let component = Component::from_file(&engine, file).unwrap();
    let mut linker = Linker::new(&engine);
    // Any host or WASI call would trap and fail the test: the plugin needs none.
    linker.define_unknown_imports_as_traps(&component).unwrap();
    let mut store = Store::new(&engine, ());
    let plugin = Plugin::instantiate(&mut store, &component, &linker).unwrap();
    (store, plugin)
}

fn s(x: &str) -> Node {
    Node::String(x.into())
}
fn post(body: Option<Tree>) -> Event {
    Event::RestRequest(RestRequest {
        method: "POST".into(),
        route: "/channels/1/messages".into(),
        body,
    })
}

#[test]
fn manifest_matches_the_crate() {
    let (mut store, p) = guest();
    let m = p.call_manifest(&mut store).unwrap();
    assert_eq!((m.id.as_str(), m.api), ("starcord", 1));
    assert_eq!(m.name, "Starcord");
    assert_eq!(m.authors, ["_starweaver_"]);
    assert_eq!(m.version, env!("CARGO_PKG_VERSION"));
}

#[test]
fn wants_only_message_creation() {
    let (mut store, p) = guest();
    let rest = |method: &str, route: &str| RestKind {
        method: method.into(),
        route: route.into(),
    };
    for (kind, want) in [
        (
            EventKind::RestRequest(rest("POST", "/channels/1/messages")),
            true,
        ),
        (
            EventKind::RestRequest(rest("PATCH", "/channels/1/messages/2")),
            false,
        ),
        (
            EventKind::RestRequest(rest("GET", "/channels/1/messages")),
            false,
        ),
        (
            EventKind::RestRequest(rest("POST", "/channels//messages")),
            false,
        ),
        (
            EventKind::RestResponse(rest("POST", "/channels/1/messages")),
            false,
        ),
        (EventKind::Dispatch("MESSAGE_CREATE".into()), false),
        (EventKind::Send(3), false),
        (EventKind::Ui("menu_action".into()), false),
    ] {
        assert_eq!(p.call_wants(&mut store, &kind).unwrap(), want, "{kind:?}");
    }
}

#[test]
fn malformed_trees_pass_without_a_trap() {
    let (mut store, p) = guest();
    let cmd = || s("!ok natural b2\nb1");
    let trees = [
        vec![],
        vec![cmd()],
        vec![Node::Null],
        vec![Node::Map(vec![(1, 99)]), s("content")],
        vec![Node::Map(vec![(99, 1)]), cmd()],
        vec![Node::Map(vec![(1, u32::MAX)]), s("content")],
        vec![Node::Map(vec![(1, 0)]), s("content")],
        vec![Node::Map(vec![(1, 1)]), s("content")],
        vec![
            Node::Map(vec![(1, 2)]),
            s("content"),
            Node::Bin(b"!ok bold x".to_vec()),
        ],
        vec![Node::List(vec![1, 2]), s("content"), cmd()],
    ];
    for nodes in trees {
        let label = format!("{nodes:?}");
        let out = p
            .call_on_event(&mut store, &post(Some(Tree { nodes })))
            .unwrap();
        assert!(matches!(out.verdict, Verdict::Pass), "{label}");
        assert!(out.payload.is_none() && out.extra.is_empty(), "{label}");
    }
    let out = p.call_on_event(&mut store, &post(None)).unwrap();
    assert!(matches!(out.verdict, Verdict::Pass));
}

#[test]
fn on_event_returns_the_changed_tree() {
    let (mut store, p) = guest();
    let nodes = vec![
        Node::Map(vec![(1, 2)]),
        s("content"),
        s("!ok natural b10\nb2"),
    ];
    let out = p
        .call_on_event(&mut store, &post(Some(Tree { nodes })))
        .unwrap();
    assert!(matches!(out.verdict, Verdict::Changed) && out.extra.is_empty());
    assert!(matches!(&out.payload.unwrap().nodes[2], Node::String(x) if x == "b2\nb10"));
}
