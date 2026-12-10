// ── metalogos-server/tests/naryad_1067_mcp_skills.rs ─────────────────
// №1067 (MX-006, issue #2220): the MCP face of the skill registry. The
// host tools `skill_find` / `skill_install` answer по форме существующих
// actions (the tools/list entry shape + the tools/call envelope), ride
// the transport Bearer lane (the same check_auth as every other
// request — no separate auth surface), and land installs as PENDING
// (channel `mcp`) — the response carries the provenance and the sha256.
// The refusals carry the named [SKILL_*] codes in the isError envelope —
// the loud form, never a silent empty list.
#![allow(clippy::disallowed_methods)]

use metalogos_server::mcp_server::McpServer;
use std::sync::Mutex;

/// The registry path rides the process env — serialize (the №1069/№1071
/// ENV_LOCK form).
static ENV_LOCK: Mutex<()> = Mutex::new(());

fn lock_env() -> std::sync::MutexGuard<'static, ()> {
    ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn server() -> McpServer {
    let src = r#"
tool echo {
  say(text: String) -> String {
    return text
  }
}
"#;
    let decls = metalogos::parser::parse(src).expect("parses");
    // The host skill tools are allowlistable surfaces like any other (the
    // №1063 wave-surfaces catch): they list and serve ONLY when named.
    McpServer::new(
        &decls,
        &[
            "echo.say".to_string(),
            "skill_find".to_string(),
            "skill_install".to_string(),
        ],
    )
    .expect("server builds")
}

fn set_registry_env(dir: &std::path::Path) {
    std::env::set_var(
        "METALOGOS_SKILL_REGISTRY",
        dir.join("reg").join("skills-registry.json"),
    );
}

fn call(server: &McpServer, name: &str, arguments: serde_json::Value) -> serde_json::Value {
    server.handle_request(
        "tools/call",
        &serde_json::json!({"name": name, "arguments": arguments}),
        &serde_json::json!(7),
    )
}

fn text_of(resp: &serde_json::Value) -> String {
    resp["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or("(no text)")
        .to_string()
}

/// tools/list carries the two native entries по форме program tools
/// (name/description/inputSchema).
#[test]
fn n1067_mcp_tools_list_carries_host_skill_tools() {
    let server = server();
    let resp = server.handle_request("tools/list", &serde_json::json!({}), &serde_json::json!(1));
    let names: Vec<&str> = resp["result"]["tools"]
        .as_array()
        .expect("tools array")
        .iter()
        .filter_map(|t| t["name"].as_str())
        .collect();
    assert!(
        names.contains(&"skill_find"),
        "skill_find is listed: {names:?}"
    );
    assert!(
        names.contains(&"skill_install"),
        "skill_install is listed: {names:?}"
    );
    assert!(
        names.contains(&"echo.say"),
        "the program tools stay listed: {names:?}"
    );
}

/// The №1063 wave-surfaces catch: the host skill tools obey the SAME
/// fail-closed gate as the program tools — an allowlist that does not
/// name them lists nothing and refuses the call loudly (the core
/// unknown-tool form, code -32602, the ledger record rides).
#[test]
fn n1067_mcp_skill_tools_obey_the_allowlist() {
    let src = r#"
tool echo {
  say(text: String) -> String {
    return text
  }
}
"#;
    let decls = metalogos::parser::parse(src).expect("parses");
    let server =
        McpServer::new(&decls, &["echo.say".to_string()]).expect("the server builds");
    let resp = server.handle_request("tools/list", &serde_json::json!({}), &serde_json::json!(1));
    let names: Vec<&str> = resp["result"]["tools"]
        .as_array()
        .expect("tools array")
        .iter()
        .filter_map(|t| t["name"].as_str())
        .collect();
    assert!(
        !names.contains(&"skill_find"),
        "skill_find is NOT listed outside the allowlist: {names:?}"
    );
    assert!(
        !names.contains(&"skill_install"),
        "skill_install is NOT listed outside the allowlist: {names:?}"
    );
    let denied = call(&server, "skill_find", serde_json::json!({"query": ""}));
    assert_eq!(
        denied["error"]["code"], -32602,
        "the unlisted skill call refuses loudly: {denied}"
    );
}

/// install via MCP lands PENDING with the `mcp` channel; find returns
/// it as JSON; the envelope is isError:false with a session-label meta.
#[test]
fn n1067_mcp_install_pending_then_find() {
    let _env = lock_env();
    let tmp = tempfile::tempdir().expect("tempdir");
    let src = tmp.path().join("pack-src");
    std::fs::create_dir_all(&src).expect("pack dir");
    std::fs::write(
        src.join("SKILL.md"),
        "---\nname: mcp-pack\ndescription: installed over MCP\n---\n\nbody\n",
    )
    .expect("pack");
    set_registry_env(tmp.path());

    let server = server();
    let resp = call(
        &server,
        "skill_install",
        serde_json::json!({"source": src.to_str().unwrap()}),
    );
    assert_eq!(resp["result"]["isError"], false, "install succeeds: {resp}");
    let text = text_of(&resp);
    assert!(
        text.contains("\"status\":\"pending\""),
        "the response carries the status: {text}"
    );
    assert!(text.contains("channel mcp"), "the channel note: {text}");
    assert!(
        text.contains("sha256"),
        "the response carries the digest: {text}"
    );

    let resp2 = call(&server, "skill_find", serde_json::json!({"query": "mcp"}));
    assert_eq!(resp2["result"]["isError"], false);
    let records: serde_json::Value =
        serde_json::from_str(&text_of(&resp2)).expect("find returns a JSON array");
    let arr = records.as_array().expect("the JSON array");
    assert_eq!(arr.len(), 1, "the installed pack is found: {arr:?}");
    assert_eq!(arr[0]["name"], "mcp-pack");
    assert_eq!(arr[0]["status"], "pending");
    assert_eq!(arr[0]["channel"], "mcp");
    assert_eq!(arr[0]["provenance"]["kind"], "path");
}

/// The refusals are loud and carry the named codes in the isError
/// envelope: a missing source argument, a bogus path, an empty registry
/// find is an EMPTY ARRAY (not an error) — the honest readout form.
#[test]
fn n1067_mcp_refusals_carry_named_codes() {
    let _env = lock_env();
    let tmp = tempfile::tempdir().expect("tempdir");
    set_registry_env(tmp.path());
    let server = server();

    let resp = call(&server, "skill_install", serde_json::json!({}));
    assert_eq!(resp["result"]["isError"], true, "a missing source refuses");
    assert!(
        text_of(&resp).contains("SKILL_SOURCE"),
        "{}",
        text_of(&resp)
    );

    let resp2 = call(
        &server,
        "skill_install",
        serde_json::json!({"source": "/no/such/path/anywhere"}),
    );
    assert_eq!(resp2["result"]["isError"], true);
    assert!(
        text_of(&resp2).contains("SKILL_SOURCE"),
        "{}",
        text_of(&resp2)
    );

    let resp3 = call(&server, "skill_find", serde_json::json!({"query": "zzz"}));
    assert_eq!(
        resp3["result"]["isError"], false,
        "an empty find is not an error"
    );
    let records: serde_json::Value =
        serde_json::from_str(&text_of(&resp3)).expect("the empty array");
    assert!(records.as_array().expect("array").is_empty(), "{records}");
}
