use crate::tokens::Token;
use serde_json::{Value, json};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

/// `opencode.json` for one character: this server and nothing else.
pub fn client_config(url: &str, token: &Token) -> Value {
    json!({
        "$schema": "https://opencode.ai/config.json",
        "mcp": { "servers": { "bellward": {
            "type": "remote",
            "url": url,
            "protocol": "2026-07-28",
            "oauth": false,
            "headers": { "Authorization": format!("Bearer {}", token.show()) },
            // `wait` and `spar` may take minutes.
            "timeout": { "execution": 360_000 }
        } } },
        "permissions": [
            { "action": "*", "resource": "*", "effect": "deny" },
            { "action": "bellward_*", "resource": "*", "effect": "allow" }
        ]
    })
}

/// Writes `opencode.json` into `folder`, readable only by the user.
pub fn write_client_config(folder: &Path, url: &str, token: &Token) -> io::Result<PathBuf> {
    let mut dir = fs::DirBuilder::new();
    let mut open = fs::OpenOptions::new();
    open.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
        dir.mode(0o700);
        open.mode(0o600);
    }
    dir.recursive(true).create(folder)?;
    let (path, fresh) = (
        folder.join("opencode.json"),
        folder.join(".opencode.json.new"),
    );
    match fs::remove_file(&fresh) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    let mut file = open.open(&fresh)?;
    writeln!(file, "{:#}", client_config(url, token))?;
    file.sync_all()?;
    fs::rename(&fresh, &path)?;
    Ok(path)
}
