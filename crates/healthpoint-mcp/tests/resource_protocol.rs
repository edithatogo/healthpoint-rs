//! Exercise the real stdio server with synthetic data across both RMCP lifecycles.

use std::{
    io::{BufRead, BufReader, Write},
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc::{self, Receiver},
    thread::{self, JoinHandle},
    time::Duration,
};

use serde_json::{Value, json};

struct SyntheticServer {
    child: Child,
    input: ChildStdin,
    output: Receiver<Result<Value, String>>,
    reader: Option<JoinHandle<()>>,
    next_id: u64,
    modern: bool,
}

impl SyntheticServer {
    fn start(modern: bool) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_healthpoint-mcp"))
            .env("HEALTHPOINT_MODE", "synthetic")
            .env_remove("HEALTHPOINT_API_KEY")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("start synthetic MCP server");
        let input = child.stdin.take().expect("server stdin");
        let stdout = child.stdout.take().expect("server stdout");
        let (sender, output) = mpsc::channel();
        let reader = thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let message = line.map_err(|error| error.to_string()).and_then(|line| {
                    serde_json::from_str(&line).map_err(|error| error.to_string())
                });
                if sender.send(message).is_err() {
                    break;
                }
            }
        });
        Self {
            child,
            input,
            output,
            reader: Some(reader),
            next_id: 1,
            modern,
        }
    }

    fn send(&mut self, message: Value) {
        serde_json::to_writer(&mut self.input, &message).expect("write JSON-RPC message");
        writeln!(self.input).expect("write message delimiter");
        self.input.flush().expect("flush message");
    }

    fn response(&mut self, method: &str, mut params: Value) -> Value {
        if self.modern {
            params["_meta"] = json!({
                "io.modelcontextprotocol/protocolVersion": "2026-07-28",
                "io.modelcontextprotocol/clientCapabilities": {},
                "io.modelcontextprotocol/clientInfo": {
                    "name": "healthpoint-synthetic-regression", "version": "1"
                }
            });
        }
        let id = self.next_id;
        self.next_id += 1;
        self.send(json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        let response = self
            .output
            .recv_timeout(Duration::from_secs(15))
            .expect("server response before timeout")
            .expect("valid JSON-RPC response");
        assert_eq!(response["jsonrpc"], "2.0");
        assert_eq!(response["id"], id);
        response
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        let response = self.response(method, params);
        assert!(response.get("error").is_none(), "{method}: {response}");
        response.get("result").expect("result").clone()
    }

    fn assert_resource_envelope(&self, result: &Value) {
        if self.modern {
            assert_eq!(result["resultType"], "complete");
            assert_eq!(result["ttlMs"], 0);
            assert_eq!(result["cacheScope"], "private");
        } else {
            for field in ["resultType", "ttlMs", "cacheScope"] {
                assert!(result.get(field).is_none(), "legacy response has {field}");
            }
        }
    }

    fn exercise_resources(&mut self) {
        let resources = self.request("resources/list", json!({}));
        self.assert_resource_envelope(&resources);
        assert_eq!(
            resources["resources"].as_array().expect("resources").len(),
            3
        );
        assert!(
            resources["resources"]
                .as_array()
                .expect("resources")
                .iter()
                .any(|resource| resource["uri"] == "healthpoint://access/policy")
        );
        let templates = self.request("resources/templates/list", json!({}));
        self.assert_resource_envelope(&templates);
        assert_eq!(
            templates["resourceTemplates"]
                .as_array()
                .expect("templates")
                .len(),
            4
        );

        for (uri, expected_id) in [
            (
                "healthpoint://service/svc-cervical-screening-1",
                "svc-cervical-screening-1",
            ),
            (
                "healthpoint://location/loc-auckland-clinic-1",
                "loc-auckland-clinic-1",
            ),
            (
                "healthpoint://organization/org-example-provider-1",
                "org-example-provider-1",
            ),
        ] {
            let resource = self.request("resources/read", json!({"uri": uri}));
            self.assert_resource_envelope(&resource);
            let contents = resource["contents"].as_array().expect("contents");
            assert_eq!(contents.len(), 1);
            assert_eq!(contents[0]["uri"], uri);
            assert_eq!(contents[0]["mimeType"], "application/json");
            let record: Value = serde_json::from_str(contents[0]["text"].as_str().expect("text"))
                .expect("synthetic JSON record");
            assert_eq!(record["id"], expected_id);
            assert!(record["provenance"]["retrieved_at"].is_string());
        }

        let missing = self.response("resources/read", json!({"uri": "healthpoint://unknown"}));
        assert_eq!(
            missing["error"]["code"],
            if self.modern { -32602 } else { -32002 }
        );
        let invalid_query = self.response(
            "resources/read",
            json!({
                "uri": "healthpoint://query/services?limit=invalid"
            }),
        );
        assert_eq!(invalid_query["error"]["code"], -32602);
    }
}

impl Drop for SyntheticServer {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        if let Some(reader) = self.reader.take() {
            let _ = reader.join();
        }
    }
}

#[test]
fn legacy_initialize_keeps_resource_wire_compatibility() {
    let mut server = SyntheticServer::start(false);
    let initialized = server.request(
        "initialize",
        json!({
            "protocolVersion": "2025-11-25",
            "capabilities": {},
            "clientInfo": {"name": "healthpoint-synthetic-regression", "version": "1"}
        }),
    );
    assert_eq!(initialized["protocolVersion"], "2025-11-25");
    server.send(json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
    server.exercise_resources();
}

#[test]
fn discovery_resources_are_immediately_stale_and_private() {
    let mut server = SyntheticServer::start(true);
    let discovered = server.request("server/discover", json!({}));
    assert!(discovered["capabilities"]["resources"].is_object());
    server.exercise_resources();
}
