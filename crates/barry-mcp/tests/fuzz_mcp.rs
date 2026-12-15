//! Adversarial `proptest!` Fuzzing Gate for `barry-mcp` JSON-RPC 2.0 Handler (Wave 5E.1).

use barry_mcp::handle_barry_mcp_jsonrpc;
use proptest::prelude::*;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    #[test]
    fn fuzz_handle_barry_mcp_jsonrpc_never_panics_on_arbitrary_input(raw in "\\PC{0,256}") {
        if let Some(reply) = handle_barry_mcp_jsonrpc(&raw) {
            let parsed: Result<serde_json::Value, _> = serde_json::from_str(&reply);
            prop_assert!(parsed.is_ok(), "every non-empty reply must be valid JSON-RPC 2.0");
            let v = parsed.unwrap();
            prop_assert_eq!(v["jsonrpc"].as_str(), Some("2.0"));
        }
    }

    #[test]
    fn fuzz_barry_mcp_arbitrary_method_and_tool_names_never_panic(
        method in "[a-zA-Z0-9/_-]{0,32}",
        tool in "[a-zA-Z0-9_-]{0,32}",
    ) {
        let req1 = serde_json::json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": method,
            "params": {}
        })
        .to_string();
        let rep1 = handle_barry_mcp_jsonrpc(&req1).unwrap();
        let v1: serde_json::Value = serde_json::from_str(&rep1).unwrap();
        prop_assert_eq!(v1["jsonrpc"].as_str(), Some("2.0"));

        let req2 = serde_json::json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/call",
            "params": { "name": tool, "arguments": {} }
        })
        .to_string();
        let rep2 = handle_barry_mcp_jsonrpc(&req2).unwrap();
        let v2: serde_json::Value = serde_json::from_str(&rep2).unwrap();
        prop_assert_eq!(v2["jsonrpc"].as_str(), Some("2.0"));
    }
}
