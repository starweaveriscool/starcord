wit_bindgen::generate!({ path: "wit", world: "plugin" });
use phoecord::plugin::types::*;
mod tools;
struct Starcord;
fn accepts(method: &str, route: &str) -> bool {
    method == "POST"
        && matches!(route.trim_matches('/').split('/').collect::<Vec<_>>().as_slice(),["channels",id,"messages"] if !id.is_empty())
}
fn update(tree: &mut Tree) -> Option<()> {
    let Node::Map(entries) = tree.nodes.first()? else {
        return None;
    };
    let index = entries
        .iter()
        .find_map(|&(key, value)| match tree.nodes.get(key as usize) {
            Some(Node::String(k)) if k == "content" => Some(value as usize),
            _ => None,
        })?;
    let Node::String(content) = tree.nodes.get_mut(index)? else {
        return None;
    };
    *content = tools::render(content)?;
    Some(())
}
impl Guest for Starcord {
    fn manifest() -> Manifest {
        Manifest {
            id: "starcord".into(),
            name: "Starcord".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            description: "Explicit !ok text tools for outgoing messages".into(),
            authors: vec!["_starweaver_".into()],
            vencord: None,
            layers: vec![Layer::Network],
            api: 1,
        }
    }
    fn wants(kind: EventKind) -> bool {
        matches!(kind,EventKind::RestRequest(k) if accepts(&k.method,&k.route))
    }
    fn on_event(event: Event) -> Outcome {
        if let Event::RestRequest(r) = event
            && accepts(&r.method, &r.route)
            && let Some(mut body) = r.body
            && update(&mut body).is_some()
        {
            return Outcome {
                verdict: Verdict::Changed,
                payload: Some(body),
                extra: vec![],
            };
        }
        Outcome {
            verdict: Verdict::Pass,
            payload: None,
            extra: vec![],
        }
    }
}
export!(Starcord);
#[test]
fn wiring() {
    for (method, path) in [
        ("PATCH", "/channels/1/messages"),
        ("POST", "/channels/1/messages/2"),
        ("GET", "/channels/1/messages"),
    ] {
        assert!(!accepts(method, path))
    }
    let tree = Tree {
        nodes: vec![
            Node::Map(vec![(1, 2), (3, 4)]),
            Node::String("content".into()),
            Node::String("!ok bold hello".into()),
            Node::String("nonce".into()),
            Node::Int(42),
        ],
    };
    let out = Starcord::on_event(Event::RestRequest(RestRequest {
        method: "POST".into(),
        route: "/channels/1/messages".into(),
        body: Some(tree),
    }));
    let nodes = out.payload.unwrap().nodes;
    assert!(matches!(&nodes[2],Node::String(s) if s=="**hello**"));
    assert!(matches!(nodes[4], Node::Int(42)));
}
