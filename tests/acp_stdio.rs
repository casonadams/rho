use rho_harness_core::rpc::transport::{JsonLinesReader, JsonLinesWriter};
use rho_test_support::TestDir;
use serde_json::{Value, json};
use std::{process::Stdio, time::Duration};
use tokio::{io::BufReader, process::Command};

#[tokio::test]
async fn acp_stdio_uses_the_requested_workspace_and_keeps_stdout_protocol_only() {
    let dir = TestDir::new();
    let launch = dir.join("launch");
    let workspace = dir.join("workspace");
    std::fs::create_dir_all(launch.join(".rho")).unwrap();
    std::fs::write(launch.join(".rho/config.toml"), "[invalid").unwrap();
    std::fs::create_dir_all(&workspace).unwrap();
    let home = dir.join("home");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::write(home.join("config.toml"), "[mcp]\nenabled = false\n").unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_rho"))
        .args(["--mode", "acp"])
        .current_dir(&launch)
        .env_clear()
        .env("HOME", dir.as_ref())
        .env("RHO_HOME", &home)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let mut reader = JsonLinesReader::new(BufReader::new(child.stdout.take().unwrap()));
    let mut writer = JsonLinesWriter::new(child.stdin.take().unwrap());
    tokio::time::timeout(Duration::from_secs(2), async {
        writer
            .write_message(&json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":1}}))
            .await
            .unwrap();
        let init: Value = reader.read_message().await.unwrap().unwrap();
        assert_eq!(init["result"]["protocolVersion"], 1);
        writer
            .write_message(&json!({"jsonrpc":"2.0","id":2,"method":"session/new","params":{
                "cwd":workspace,"mcpServers":[{"name":"example","command":"/unused","args":[],"env":[]}]
            }}))
            .await
            .unwrap();
        let blocked: Value = reader.read_message().await.unwrap().unwrap();
        assert_eq!(blocked["error"]["message"], "MCP is disabled in rho's configuration");
        writer
            .write_message(
                &json!({"jsonrpc":"2.0","id":3,"method":"session/new","params":{"cwd":workspace,"mcpServers":[]}}),
            )
            .await
            .unwrap();
        let session: Value = reader.read_message().await.unwrap().unwrap();
        let id = session["result"]["sessionId"]
            .as_str()
            .unwrap_or_else(|| panic!("{session}"));
        let indexed = rho_harness_core::session::SessionManager::cwd_for_session(&home.join("sessions"), id).unwrap();
        assert_eq!(indexed, Some(workspace.canonicalize().unwrap()));
        drop(writer);
        assert!(reader.read_message::<Value>().await.unwrap().is_none());
        assert!(child.wait().await.unwrap().success());
    })
    .await
    .unwrap();
}
