//! The written `opencode.json`: who may do what.

use bellward_gate::*;
use serde_json::{Value, json};

fn fits(pattern: &str, text: &str) -> bool {
    match pattern.strip_suffix('*') {
        Some(start) => text.starts_with(start),
        None => pattern == text,
    }
}

/// As OpenCode does it: the rules of the file, then those of the agent, and
/// the last one that fits counts.
fn may(file: &Value, agent: &str, action: &str, resource: &str) -> bool {
    let own = &file["agents"][agent]["permissions"];
    let all = [&file["permissions"], own];
    let last = all
        .iter()
        .flat_map(|rules| rules.as_array().unwrap())
        .rfind(|r| {
            fits(r["action"].as_str().unwrap(), action)
                && fits(r["resource"].as_str().unwrap(), resource)
        });
    last.unwrap()["effect"] == "allow"
}

fn written() -> Value {
    let folder = std::env::temp_dir().join(format!("bellward-gate-{}", std::process::id()));
    let token = Tokens::default().make("Ash").unwrap();
    let mind = Mind {
        name: "Ash".into(),
        ..Mind::default()
    };
    let path = write_client_config(&folder, "http://127.0.0.1:46250/mcp", &token, &mind).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = |p| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!((mode(&folder), mode(&path)), (0o700, 0o600));
    }
    std::fs::remove_dir_all(&folder).unwrap();
    serde_json::from_str(&text).unwrap()
}

#[test]
fn mind_leads_and_warden_only_watches() {
    let file = written();
    let rules = |all: &[(&str, &str, &str)]| -> Value {
        all.iter()
            .map(|(a, r, e)| json!({ "action": a, "resource": r, "effect": e }))
            .collect()
    };
    let mind = rules(&[
        ("*", "*", "deny"),
        ("bellward_*", "*", "allow"),
        ("bellward_wait", "*", "deny"),
        ("execute", "*", "allow"),
        ("skill", "bellward:*", "allow"),
        ("opencode_list_mcp_resources", "bellward", "allow"),
        ("opencode_read_mcp_resource", "bellward:*", "allow"),
    ]);
    let warden = rules(&[
        ("*", "*", "deny"),
        ("execute", "*", "allow"),
        ("automation_create", "*", "allow"),
        ("opencode_watch_mcp_event", "bellward", "allow"),
    ]);
    assert_eq!(file["permissions"], mind);
    assert_eq!(file["agents"]["mind"]["permissions"], mind);
    assert_eq!(file["agents"]["warden"]["permissions"], warden);
    assert_eq!(file["agents"].as_object().unwrap().len(), 2);
    assert_eq!(file["default_agent"], "mind");

    // action, resource, mind, warden
    let cases = [
        ("bellward_look", "*", true, false),
        ("bellward_write_script", "*", true, false),
        ("bellward_wait", "*", false, false),
        ("execute", "*", true, true),
        ("skill", "bellward:waking", true, false),
        ("skill", "opencode", false, false),
        ("opencode_list_mcp_resources", "bellward", true, false),
        ("opencode_read_mcp_resource", "bellward:x", true, false),
        ("opencode_read_mcp_resource", "other:x", false, false),
        ("automation_create", "*", false, true),
        ("automation_delete", "*", false, false),
        ("opencode_watch_mcp_event", "bellward", false, true),
        ("opencode_watch_mcp_event", "other", false, false),
        ("opencode_session_create", "*", false, false),
        ("shell", "ls", false, false),
        ("webfetch", "*", false, false),
        ("read", "/etc/passwd", false, false),
        ("edit", "x", false, false),
        ("subagent", "*", false, false),
    ];
    for (action, resource, mind, warden) in cases {
        let got = ["mind", "warden"].map(|a| may(&file, a, action, resource));
        assert_eq!(got, [mind, warden], "{action} {resource}");
    }
}
