use super::*;
use rho_harness_core::model::ChatMessage;
use test_case::test_case;

fn sample_user_request() -> ModelCompletionRequest {
    minimal_request(vec![ChatMessage::user("hi")])
}

#[test_case("gemini-4-neon", Effort::Off, "gemini-4-neon-low"; "gemini 4 neon off")]
#[test_case("gemini-4-neon", Effort::Medium, "gemini-4-neon-medium"; "gemini 4 neon medium")]
#[test_case("gemini-4-neon", Effort::High, "gemini-4-neon-high"; "gemini 4 neon high")]
#[test_case("gemini-4-neon", Effort::XHigh, "gemini-4-neon-xhigh"; "gemini 4 neon xhigh")]
#[test_case("gemini-4-hydrogen", Effort::XHigh, "gemini-4-hydrogen-xhigh"; "gemini 4 hydrogen xhigh")]
#[test_case("gemini-4-carbon", Effort::XHigh, "gemini-4-carbon-high"; "gemini 4 carbon clamps xhigh to high")]
#[test_case("claude-opus-5-5", Effort::Off, "claude-opus-5-5-low"; "claude opus 5 5 off")]
#[test_case("claude-opus-5-5", Effort::XHigh, "claude-opus-5-5-high"; "claude opus 5 5 xhigh")]
#[test_case("claude-sonnet-5-5", Effort::Medium, "claude-sonnet-5-5-medium"; "claude sonnet 5 5 medium")]
#[test_case("gemini-3.8-flash", Effort::Off, "gemini-3.8-flash-tiered"; "gemini 3.8 flash off")]
#[test_case("gemini-3.5-flash", Effort::Off, "gemini-3.5-flash-extra-low"; "gemini 3.5 flash off")]
#[test_case("claude-opus-4-6", Effort::Off, "claude-opus-4-6-thinking"; "claude opus off")]
#[test_case("gpt-oss-120b", Effort::Off, "gpt-oss-120b-medium"; "gpt oss off")]
#[test_case("gemini-4-neon-high", Effort::High, "gemini-4-neon-high"; "gemini 4 runtime id passes through")]
#[test_case("gemini-3.8-flash-high", Effort::High, "gemini-3.8-flash-high"; "runtime id passes through")]
#[test_case("claude-sonnet-4-6", Effort::High, "claude-sonnet-4-6"; "claude sonnet high")]
fn runtime_mapping_covers_known_families_and_passes_through_unknown(model: &str, effort: Effort, expected: &str) {
    assert_eq!(resolve_runtime_model(model, effort), expected);
}

#[test_case("gemini-4-neon-xhigh", Some("gemini-4-neon-high"); "gemini 4 xhigh degrades to high")]
#[test_case("gemini-4-argon", Some("gemini-3.8-flash-tiered"); "gemini 4 argon")]
#[test_case("gemini-3.8-flash-low", Some("gemini-3.8-flash-tiered"); "gemini 3.8 flash low")]
#[test_case("gemini-3.8-flash-tiered", None; "gemini 3.8 flash tiered")]
#[test_case("gemini-3.7-flash-medium", Some("gemini-3.6-flash-medium"); "gemini 3.7 flash")]
#[test_case("gemini-3.6-flash-low", None; "oldest gemini flash")]
#[test_case("claude-sonnet-4-6", None; "claude")]
fn fallback_chain_degrades_next_generation(runtime: &str, expected: Option<&str>) {
    assert_eq!(fallback_runtime_model(runtime).as_deref(), expected);
}

#[test]
fn max_tokens_is_capped_per_runtime_family() {
    let mut request = sample_user_request();
    request.max_tokens = Some(1_000_000);
    let body = build_request_body(target("p", "claude-sonnet-4-6"), &request, &envelope()).unwrap();
    assert_eq!(body["request"]["generationConfig"]["maxOutputTokens"], 64000);

    let body = build_request_body(target("p", "gpt-oss-120b-medium"), &request, &envelope()).unwrap();
    assert_eq!(body["request"]["generationConfig"]["maxOutputTokens"], 32768);
}

#[test]
fn model_enum_label_uses_rollout_ids() {
    let request = sample_user_request();
    let body = build_request_body(target("p", "gemini-3.5-flash-extra-low"), &request, &envelope()).unwrap();
    assert_eq!(body["request"]["labels"]["model_enum"], "MODEL_PLACEHOLDER_M187");

    let neon = build_request_body(high_target("p", "gemini-4-neon-high"), &request, &envelope()).unwrap();
    assert_eq!(neon["request"]["labels"]["model_enum"], "MODEL_PLACEHOLDER_M532");

    let opus = build_request_body(high_target("p", "claude-opus-5-5-high"), &request, &envelope()).unwrap();
    assert_eq!(opus["request"]["labels"]["model_enum"], "MODEL_PLACEHOLDER_M402");
}

#[test_case("gemini-3.7-flash", Effort::Off, "gemini-3.7-flash-low"; "flash off")]
#[test_case("gemini-3.7-flash", Effort::Low, "gemini-3.7-flash-low"; "flash low")]
#[test_case("gemini-3.7-flash", Effort::Medium, "gemini-3.7-flash-medium"; "flash medium")]
#[test_case("gemini-3.7-flash", Effort::High, "gemini-3.7-flash-high"; "flash high")]
#[test_case("gemini-3.1-pro", Effort::High, "gemini-pro-agent"; "pro high")]
#[test_case("gemini-3.1-pro", Effort::Medium, "gemini-3.1-pro-low"; "pro medium")]
#[test_case("gemini-3.5-flash", Effort::High, "gemini-3-flash-agent"; "gemini 3.5 flash high")]
fn thinking_level_routes_runtime_variants(model: &str, effort: Effort, expected: &str) {
    assert_eq!(resolve_runtime_model(model, effort), expected);
}

#[test]
fn effort_parse_max_and_off() {
    assert_eq!(Effort::parse(Some("xhigh")), Effort::XHigh);
    assert_eq!(Effort::parse(Some("max")), Effort::XHigh);
    assert_eq!(Effort::parse(Some("high")), Effort::High);
    assert_eq!(Effort::parse(Some("medium")), Effort::Medium);
    assert_eq!(Effort::parse(Some("low")), Effort::Low);
    assert_eq!(Effort::parse(Some("off")), Effort::Off);
    assert_eq!(Effort::parse(None), Effort::Off);
}

#[test_case("gemini-4-neon-xhigh", "gemini-4-neon", Some(Effort::XHigh); "xhigh suffix")]
#[test_case("gemini-4-hydrogen-tiered-high", "gemini-4-hydrogen", Some(Effort::High); "tiered high suffix")]
#[test_case("gemini-4-hydrogen-tiered-xhigh", "gemini-4-hydrogen", Some(Effort::XHigh); "tiered xhigh suffix")]
#[test_case("gemini-4-hydrogen-sonar", "gemini-4-hydrogen-sonar", None; "sonar kept distinct")]
#[test_case("claude-opus-5-5-high", "claude-opus-5-5", Some(Effort::High); "claude 5 5 high suffix")]
#[test_case("gemini-3.7-flash-high", "gemini-3.7-flash", Some(Effort::High); "high suffix")]
#[test_case("gemini-3.5-flash-extra-low", "gemini-3.5-flash", Some(Effort::Low); "extra low suffix")]
#[test_case("gemini-3.6-flash-tiered", "gemini-3.6-flash", None; "tiered suffix")]
#[test_case("gemini-3-flash-agent", "gemini-3.5-flash", Some(Effort::High); "flash agent")]
#[test_case("claude-sonnet-4-6", "claude-sonnet-4-6", None; "no suffix")]
#[test_case("gpt-oss-120b-medium", "gpt-oss-120b", Some(Effort::Medium); "gpt oss medium")]
fn collapse_runtime_id_preserves_canonical(id: &str, exp_base: &str, exp_level: Option<Effort>) {
    let (base, level) = collapse_runtime_id(id);
    assert_eq!((base.as_str(), level), (exp_base, exp_level));
}

#[test]
fn thinking_config_tracks_gemini() {
    let request = sample_user_request();
    let body = build_request_body(high_target("p", "gemini-3.7-flash-high"), &request, &envelope()).unwrap();
    let cfg = &body["request"]["generationConfig"]["thinkingConfig"];
    assert_eq!(
        (cfg["thinkingBudget"].as_i64(), cfg["includeThoughts"].as_bool()),
        (Some(-1), Some(true))
    );

    let body_off = build_request_body(target("p", "gemini-3.7-flash-low"), &request, &envelope()).unwrap();
    assert_eq!(
        (
            body_off["request"]["generationConfig"]["thinkingConfig"]["includeThoughts"].as_bool(),
            body_off["request"]["generationConfig"]["thinkingConfig"]["thinkingBudget"].as_i64(),
        ),
        (Some(false), Some(0))
    );

    let body_pro = build_request_body(high_target("p", "gemini-pro-agent"), &request, &envelope()).unwrap();
    assert_eq!(
        body_pro["request"]["generationConfig"]["thinkingConfig"]["thinkingBudget"],
        10001
    );

    let body_medium = build_request_body(
        RequestTarget {
            project: "p",
            runtime_model: "gemini-3.8-flash-medium",
            effort: Effort::Medium,
        },
        &request,
        &envelope(),
    )
    .unwrap();
    let med_cfg = &body_medium["request"]["generationConfig"]["thinkingConfig"];
    assert_eq!(
        (med_cfg["thinkingBudget"].as_i64(), med_cfg["includeThoughts"].as_bool()),
        (Some(4000), Some(true))
    );
}

#[test]
fn thinking_config_tracks_claude_headers() {
    let request = sample_user_request();
    let body = build_request_body(high_target("p", "claude-sonnet-4-6"), &request, &envelope()).unwrap();
    assert!(body["request"]["generationConfig"].get("thinkingConfig").is_none());
    assert!(wants_claude_thinking_header("claude-sonnet-4-6", Effort::High));
    assert!(!wants_claude_thinking_header("claude-sonnet-4-6", Effort::Off));
    assert!(!wants_claude_thinking_header("gemini-3.7-flash-high", Effort::High));
}

#[test_case("gemini-4-carbon"; "carbon")]
#[test_case("gemini-4-neon"; "neon")]
#[test_case("gemini-4-hydrogen"; "hydrogen")]
fn gemini_4_family_ids_use_thinking_level_and_fallback(id: &str) {
    assert!(is_gemini_4(id));
    assert_eq!(thinking_config(id, Effort::High), json!({ "thinkingLevel": "HIGH" }));
    assert_eq!(thinking_config(id, Effort::XHigh), json!({ "thinkingLevel": "HIGH" }));
    let runtime = resolve_runtime_model(id, Effort::High);
    assert_eq!(runtime, format!("{id}-high"));
    assert_eq!(
        fallback_runtime_model(&runtime).as_deref(),
        Some("gemini-3.8-flash-tiered")
    );
}

#[test]
fn gemini_4_argon_thinking_config_and_envelope() {
    assert!(is_gemini_4("gemini-4-argon"));
    assert!(is_gemini_4("gemini-4-argon-cyber-permissive"));
    assert!(!is_gemini_4("gemini-3.8-flash"));

    let levels = [
        (Effort::Off, "LOW"),
        (Effort::Low, "LOW"),
        (Effort::Medium, "MEDIUM"),
        (Effort::High, "HIGH"),
    ];
    for (effort, expected) in levels {
        let cfg = thinking_config("gemini-4-argon", effort);
        assert_eq!(cfg["thinkingLevel"], expected);
    }

    let cyber_cfg = thinking_config("gemini-4-argon-cyber-permissive", Effort::Medium);
    assert_eq!(cyber_cfg, json!({ "thinkingLevel": "HIGH" }));

    let mut request = sample_user_request();
    request.temperature = Some(0.7);

    let body = build_request_body(
        RequestTarget {
            project: "p",
            runtime_model: "gemini-4-argon",
            effort: Effort::Medium,
        },
        &request,
        &envelope(),
    )
    .unwrap();

    let gen_cfg = &body["request"]["generationConfig"];
    assert_eq!(gen_cfg["maxOutputTokens"], 65535);
    assert_eq!(gen_cfg["thinkingConfig"]["thinkingLevel"], "MEDIUM");
    assert!(gen_cfg["thinkingConfig"].get("thinkingBudget").is_none());
    assert!(gen_cfg.get("temperature").is_none());
}

#[test]
fn gemini_3_omits_temperature() {
    let mut request = sample_user_request();
    request.temperature = Some(0.0);
    let body = build_request_body(
        RequestTarget {
            project: "p",
            runtime_model: "gemini-3.8-flash-medium",
            effort: Effort::Medium,
        },
        &request,
        &envelope(),
    )
    .unwrap();
    assert!(body["request"]["generationConfig"].get("temperature").is_none());
}
