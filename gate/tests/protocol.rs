//! The transport as the specification of 2026-07-28 wants it.

mod common;
use common::*;
use rmcp::{
    ClientLifecycleMode, ClientServiceExt,
    model::{CallToolRequestParams, ClientConfig, ProtocolVersion},
    transport::streamable_http_client::{
        StreamableHttpClientTransport, StreamableHttpClientTransportConfig,
    },
};
use serde_json::{Value, json};

fn code(v: &Value) -> i64 {
    v["error"]["code"].as_i64().unwrap_or(0)
}

#[tokio::test(flavor = "multi_thread")]
async fn rmcp_client_over_a_restart() {
    let mut y = Yard::open(quick());
    let config =
        StreamableHttpClientTransportConfig::with_uri(format!("http://127.0.0.1:{}/mcp", y.port()))
            .auth_header(y.ash.clone());
    let client = ClientConfig::default()
        .serve_with_lifecycle(
            StreamableHttpClientTransport::from_config(config),
            ClientLifecycleMode::Discover {
                preferred_versions: vec![ProtocolVersion::V_2026_07_28],
            },
        )
        .await
        .unwrap();
    let names: Vec<String> = client
        .list_all_tools()
        .await
        .unwrap()
        .into_iter()
        .map(|t| t.name.to_string())
        .collect();
    assert_eq!(
        names,
        [
            "look",
            "read_script",
            "write_script",
            "edit_script",
            "history",
            "say",
            "notes",
            "write_notes",
            "write_lesson",
            "spar",
            "attention",
            "wait"
        ]
    );
    let write = |based_on: u32| {
        let args =
            json!({ "text": format!("wait({based_on})"), "based_on": based_on, "why": "test" });
        CallToolRequestParams::new("write_script").with_arguments(args.as_object().unwrap().clone())
    };
    let first = client.call_tool(write(1)).await.unwrap();
    assert_ne!(first.is_error, Some(true));
    y.stop();
    assert!(client.call_tool(write(2)).await.is_err());
    y.start();
    let second = client.call_tool(write(2)).await.unwrap();
    assert_ne!(second.is_error, Some(true), "{second:?}");
    assert_eq!(y.world.lock().unwrap().people["Ash"].scripts.len(), 3);
    client.cancel().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn discover_and_no_initialize() {
    let y = Yard::open(quick());
    let p = y.port();
    let (status, v) = req(p, &y.ash, "server/discover", json!({})).send(p).await;
    assert_eq!(status, 200, "{v}");
    assert_eq!(v["result"]["supportedVersions"], json!([VERSION]), "{v}");
    assert!(
        v["result"]["capabilities"]["extensions"]["io.modelcontextprotocol/events"].is_object()
    );
    // An old client: no headers of this revision, no _meta.
    let old = req(p, &y.ash, "initialize", json!({}))
        .without("MCP-Protocol-Version")
        .without("Mcp-Method")
        .edit(|b| b["params"] = json!({ "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "old", "version": "1" } }));
    let new = req(p, &y.ash, "initialize", json!({}));
    for r in [old, new] {
        let (status, v) = r.send(p).await;
        assert_eq!((status, code(&v)), (400, -32022), "{v}");
        assert_eq!(v["error"]["data"]["supported"], json!([VERSION]));
        assert_eq!(v["id"], 7);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn headers_must_be_there_and_match() {
    let y = Yard::open(quick());
    let p = y.port();
    let look = || tool(p, &y.ash, "look", json!({}));
    let list = || req(p, &y.ash, "tools/list", json!({}));
    let events = || {
        req(
            p,
            &y.ash,
            "events/stream",
            json!({ "name": "bellward.stirred" }),
        )
    };
    let cases = [
        ("no version", look().without("MCP-Protocol-Version")),
        ("no method", look().without("Mcp-Method")),
        ("no method on list", list().without("Mcp-Method")),
        ("no name", look().without("Mcp-Name")),
        ("other method", look().with("Mcp-Method", "tools/list")),
        ("other name", look().with("Mcp-Name", "notes")),
        ("event without name", events().without("Mcp-Name")),
        ("event with other name", events().with("Mcp-Name", "x")),
        (
            "body names another version",
            look().edit(|b| {
                b["params"]["_meta"]["io.modelcontextprotocol/protocolVersion"] =
                    "2025-11-25".into()
            }),
        ),
        (
            "header names another version",
            look().with("MCP-Protocol-Version", "2025-11-25"),
        ),
    ];
    for (what, r) in cases {
        let (status, v) = r.send(p).await;
        assert_eq!((status, code(&v)), (400, -32020), "{what}: {v}");
    }
    for version in ["2025-11-25", "2025-03-26", "2099-01-01"] {
        for inside in [Some(version), None] {
            let r = look().with("MCP-Protocol-Version", version).edit(|b| {
                b["params"]["_meta"]["io.modelcontextprotocol/protocolVersion"] = inside.into();
                if inside.is_none() {
                    b["params"].as_object_mut().unwrap().remove("_meta");
                }
            });
            let (status, v) = r.send(p).await;
            assert_eq!((status, code(&v)), (400, -32022), "{version}: {v}");
            assert_eq!(v["error"]["data"]["requested"], version);
        }
    }
    // No _meta at all, although the header is right.
    let (status, v) = look()
        .edit(|b| {
            b["params"].as_object_mut().unwrap().remove("_meta");
        })
        .send(p)
        .await;
    assert_eq!(status, 400, "{v}");
    // A session id is ignored and not answered (`open` checks every head).
    let (status, _) = look().with("Mcp-Session-Id", "abc").send(p).await;
    assert_eq!(status, 200);
    let coded = events().with("Mcp-Name", "=?base64?YmVsbHdhcmQuc3RpcnJlZA==?=");
    assert_eq!(coded.open(p).await.status, 200);
}

#[tokio::test(flavor = "multi_thread")]
async fn verbs_methods_and_media_types() {
    let y = Yard::open(quick());
    let p = y.port();
    let look = || tool(p, &y.ash, "look", json!({}));
    for verb in ["GET", "DELETE", "PUT"] {
        assert_eq!(look().verb(verb).send(p).await.0, 405, "{verb}");
        let nobody = look().verb(verb).without("Authorization");
        assert_eq!(nobody.send(p).await.0, 405, "{verb}");
    }
    for method in [
        "no/such",
        "events/poll",
        "resources/subscribe",
        "prompts/list",
    ] {
        let (status, v) = req(p, &y.ash, method, json!({})).send(p).await;
        println!("{method}: {status} {v}");
        assert!(status >= 400 || !v["error"].is_null() || method == "prompts/list");
    }
    let (status, v) = req(p, &y.ash, "no/such", json!({})).send(p).await;
    assert_eq!((status, code(&v)), (404, -32601), "{v}");
    let (_, v) = tool(p, &y.ash, "no_such", json!({})).send(p).await;
    assert_eq!(code(&v), -32602, "{v}");
    let r = look().with("Accept", "application/json");
    assert_eq!(r.send(p).await.0, 406);
    let r = look().with("Content-Type", "text/plain");
    assert_eq!(r.send(p).await.0, 415);
    let r = look().edit(|b| b["params"]["arguments"]["part"] = "x".repeat(600_000).into());
    assert_eq!(r.send(p).await.0, 413);
    let note = req(
        p,
        &y.ash,
        "notifications/cancelled",
        json!({ "requestId": 1 }),
    )
    .edit(|b| {
        b.as_object_mut().unwrap().remove("id");
    });
    let mut open = note.open(p).await;
    assert_eq!((open.status, open.rest().await.as_str()), (202, ""));
}

#[tokio::test(flavor = "multi_thread")]
async fn only_from_here_and_only_with_a_token() {
    let y = Yard::open(quick());
    let p = y.port();
    let look = || tool(p, &y.ash, "look", json!({}));
    for origin in [
        "http://evil.example",
        "null",
        "http://127.0.0.1:1",
        "https://localhost",
    ] {
        assert_eq!(
            look().with("Origin", origin).send(p).await.0,
            403,
            "{origin}"
        );
    }
    let ours = format!("http://localhost:{p}");
    assert_eq!(look().with("Origin", &ours).send(p).await.0, 200);
    for host in ["evil.example", "127.0.0.1:1", "127.0.0.1", ""] {
        assert_eq!(look().with("Host", host).send(p).await.0, 403, "{host}");
    }
    let wrong = format!("Bearer {}0", y.ash);
    for auth in [
        "Bearer nonsense",
        &wrong,
        "Bearer ",
        "Bearer",
        "Basic abc",
        &y.ash,
    ] {
        let mut open = look().with("Authorization", auth).open(p).await;
        assert_eq!(open.status, 401, "{auth}");
        assert!(open.head.contains("www-authenticate: bearer"));
        let body = open.rest().await;
        assert!(!body.contains(&y.ash) && !body.contains("nonsense"));
    }
    assert_eq!(look().without("Authorization").send(p).await.0, 401);
    let mut twice = look();
    twice
        .headers
        .push(("Authorization", format!("Bearer {}", y.wren)));
    assert_eq!(twice.send(p).await.0, 401);
    y.tokens.revoke("Ash");
    assert_eq!(look().send(p).await.0, 401);
}
