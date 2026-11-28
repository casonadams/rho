use crate::repl::live::batch::LiveBatch;
use crate::repl::live::idle::modal_action::{ModalActionContext, apply_modal_key_result};
use crate::repl::live::modal::ModalKeyResult;
use crate::ui::interactive::NullBackend;
use crate::ui::interactive::TerminalController;
use rho_harness_core::config::ModelRole;
use rho_harness_core::provider::ModelRoute;
use test_case::test_case;

struct ModalActionHarness {
    controller: TerminalController<NullBackend>,
    batch: LiveBatch,
    session: crate::repl::ReplSession,
    engine: crate::engine::AgentEngine,
    input: crate::repl::input_reader::TerminalInputReader,
    temp: rho_test_support::TestDir,
}

impl ModalActionHarness {
    async fn new() -> Self {
        let temp = rho_test_support::TestDir::new();
        let (session, engine) = super::common::keyed_session_and_engine(&temp).await;
        Self {
            controller: crate::repl::test_controller(),
            batch: LiveBatch::new(),
            session,
            engine,
            input: crate::repl::input_reader::TerminalInputReader::spawn_dummy(),
            temp,
        }
    }

    async fn dispatch(&mut self, res: ModalKeyResult) -> bool {
        let ctx = ModalActionContext {
            controller: &mut self.controller,
            session: &mut self.session,
            engine: &mut self.engine,
            input: &mut self.input,
        };
        apply_modal_key_result(res, ctx, &mut self.batch).await.unwrap()
    }

    fn assert_top(&self, depth: usize, title: &str) {
        assert_eq!(self.controller.state().modal_depth(), depth);
        assert_eq!(self.controller.state().active_modal().unwrap().title, title);
    }

    fn option_description(&self, index: usize) -> Option<&str> {
        self.controller.state().active_modal().unwrap().options[index]
            .description
            .as_deref()
    }

    fn pop_modal(&mut self) {
        self.controller.state_mut().pop_modal();
    }
}

#[tokio::test]
async fn test_modal_action_handled_and_not_handled() {
    let mut h = ModalActionHarness::new().await;

    assert!(h.dispatch(ModalKeyResult::Handled).await);
    assert!(!h.dispatch(ModalKeyResult::NotHandled).await);
}

#[test_case(ModalKeyResult::OpenModelSelector { save_as_default: false }, "Select Model"; "model selector")]
#[test_case(ModalKeyResult::OpenToolsMenu, "Tools & Permissions"; "tools menu")]
#[test_case(ModalKeyResult::OpenSearchEngineSelector, "Select Search Engine"; "search engine selector")]
#[test_case(ModalKeyResult::OpenRoleModelSelector { role: ModelRole::GUARD }, "Select Guard Model"; "guard role selector")]
#[tokio::test]
async fn test_modal_action_menu_openers(res: ModalKeyResult, title: &str) {
    let mut h = ModalActionHarness::new().await;

    assert!(h.dispatch(res).await);
    assert_eq!(h.controller.state().active_modal().unwrap().title, title);
}

#[tokio::test]
async fn test_modal_action_guard_model_selected() {
    let mut h = ModalActionHarness::new().await;

    assert!(
        h.dispatch(ModalKeyResult::RoleModelSelected {
            role: ModelRole::GUARD,
            model: Some(ModelRoute::new("local", "qwen2.5-coder:7b")),
        })
        .await
    );
    assert_eq!(h.session.config.guard_model(), Some("local/qwen2.5-coder:7b"));
    assert_eq!(h.engine.config.guard_model(), Some("local/qwen2.5-coder:7b"));

    assert!(
        h.dispatch(ModalKeyResult::RoleModelSelected {
            role: ModelRole::GUARD,
            model: None,
        })
        .await
    );
    assert_eq!(h.session.config.guard_model(), None);
    assert_eq!(h.engine.config.guard_model(), None);
}

#[tokio::test]
async fn test_modal_action_search_help_and_login_results() {
    let mut h = ModalActionHarness::new().await;

    assert!(
        h.dispatch(ModalKeyResult::SearchEngineSelected {
            engine: "brave".to_string(),
        })
        .await
    );
    assert_eq!(h.session.config.tools.web.search.default, "brave");
    assert_eq!(h.engine.config.tools.web.search.default, "brave");

    for cmd in ["/settings", "/model", "/resume", "/tree", "/mcp", "/login", "/unknown"] {
        assert!(
            h.dispatch(ModalKeyResult::HelpCommandSelected {
                command: cmd.to_string(),
            })
            .await
        );
        h.pop_modal();
    }

    let before = h.session.config.provider.clone();
    assert!(
        h.dispatch(ModalKeyResult::LoginProviderSelected {
            provider: "local".to_string(),
        })
        .await
    );
    assert_eq!(h.session.config.provider, before);
}

#[tokio::test]
async fn test_modal_action_tool_settings_toggled() {
    let mut h = ModalActionHarness::new().await;

    let actions = [
        ModalKeyResult::WebSearchToggled { enabled: true },
        ModalKeyResult::WebSearchToggled { enabled: false },
        ModalKeyResult::WebFetchToggled { enabled: true },
        ModalKeyResult::WebFetchToggled { enabled: false },
        ModalKeyResult::McpToggled { enabled: true },
        ModalKeyResult::McpToggled { enabled: false },
        ModalKeyResult::PermissionToggled { enabled: true },
        ModalKeyResult::PermissionToggled { enabled: false },
    ];
    for action in actions {
        assert!(h.dispatch(action).await);
    }

    assert!(!h.session.config.tools.web.search.enabled);
    assert!(!h.session.config.tools.web.fetch.enabled);
    assert!(!h.session.config.mcp.enabled);
    assert!(!h.session.config.permission.enabled);
}

#[tokio::test]
async fn test_modal_action_ui_settings_toggled() {
    let mut h = ModalActionHarness::new().await;
    h.session.config.mcp.servers.insert(
        "test_srv".to_string(),
        rho_harness_core::config::McpServerConfig::stdio("test", vec![]),
    );

    for server in ["test_srv", "nonexistent"] {
        assert!(
            h.dispatch(ModalKeyResult::McpServerToggled {
                server: server.to_string(),
            })
            .await
        );
    }

    assert!(!h.session.config.mcp.servers["test_srv"].enabled);
}

#[tokio::test]
async fn test_modal_action_session_operations() {
    let mut h = ModalActionHarness::new().await;
    let current_session = h.engine.session_manager.session_id.clone();

    let actions = [
        ModalKeyResult::TreeNodeSelected {
            node_id: "nonexistent-node".to_string(),
        },
        ModalKeyResult::NodeLabelUpdated {
            node_id: "nonexistent-node".to_string(),
            label: "checkpoint-a".to_string(),
        },
        ModalKeyResult::NodeLabelUpdated {
            node_id: "nonexistent-node".to_string(),
            label: "".to_string(),
        },
        ModalKeyResult::SessionDeleted {
            session_id: "nonexistent-session".to_string(),
        },
        ModalKeyResult::SessionSelected {
            session_id: current_session,
        },
    ];
    for action in actions {
        assert!(h.dispatch(action).await);
    }
}

#[tokio::test]
async fn test_modal_action_selection_operations() {
    let mut h = ModalActionHarness::new().await;

    assert!(
        h.dispatch(ModalKeyResult::ModelSelected {
            model: "claude-3-5-sonnet-20241022".to_string(),
            provider: "anthropic".to_string(),
            save_as_default: false,
        })
        .await
    );
    assert_eq!(h.session.config.model, "claude-3-5-sonnet-20241022");

    assert!(
        h.dispatch(ModalKeyResult::ModelSelected {
            model: "claude-3-5-haiku-20241022".to_string(),
            provider: "anthropic".to_string(),
            save_as_default: true,
        })
        .await
    );
    assert_eq!(h.session.config.model, "claude-3-5-haiku-20241022");

    assert!(
        h.dispatch(ModalKeyResult::ThinkingLevelSelected {
            level: Some("high".to_string()),
            save_as_default: false,
        })
        .await
    );
    assert_eq!(h.session.config.thinking_level.as_deref(), Some("high"));

    assert!(
        h.dispatch(ModalKeyResult::ThinkingLevelSelected {
            level: None,
            save_as_default: true,
        })
        .await
    );
    assert_eq!(h.session.config.thinking_level, None);
}

#[tokio::test]
async fn test_settings_and_models_modal_stack_preservation_and_updates() {
    let mut h = ModalActionHarness::new().await;

    crate::repl::live::modal::open_settings_selector(Some("initial-model"), None, Some("off"), &mut h.controller);
    h.assert_top(1, "Settings");
    assert_eq!(h.option_description(7), Some("initial-model  \u{203a}"));

    assert!(h.dispatch(ModalKeyResult::OpenModelsMenu).await);
    h.assert_top(2, "Models");

    assert!(
        h.dispatch(ModalKeyResult::OpenModelSelector { save_as_default: true })
            .await
    );
    h.assert_top(3, "Select Model");

    h.pop_modal();
    assert_eq!(h.controller.state().modal_depth(), 2);

    assert!(
        h.dispatch(ModalKeyResult::ModelSelected {
            model: "claude-3-7-sonnet".to_string(),
            provider: "anthropic".to_string(),
            save_as_default: true,
        })
        .await
    );

    h.assert_top(2, "Models");
    assert_eq!(h.option_description(0), Some("claude-3-7-sonnet"));

    h.pop_modal();
    h.assert_top(1, "Settings");
    assert_eq!(h.option_description(7), Some("claude-3-7-sonnet  \u{203a}"));

    h.pop_modal();
    assert_eq!(h.controller.state().modal_depth(), 0);
}

#[tokio::test]
async fn test_role_model_selection_updates_models_menu_in_place() {
    let mut h = ModalActionHarness::new().await;

    crate::repl::live::modal::open_models_selector(&h.session, &mut h.controller);
    assert_eq!(h.controller.state().modal_depth(), 1);

    assert!(
        h.dispatch(ModalKeyResult::OpenRoleModelSelector { role: ModelRole::GUARD })
            .await
    );
    h.assert_top(2, "Select Guard Model");

    h.pop_modal();
    assert_eq!(h.controller.state().modal_depth(), 1);

    assert!(
        h.dispatch(ModalKeyResult::RoleModelSelected {
            role: ModelRole::GUARD,
            model: Some(ModelRoute::new("ollama", "qwen2.5-coder:7b")),
        })
        .await
    );

    assert_eq!(h.controller.state().modal_depth(), 1);
    assert_eq!(h.option_description(3), Some("local/qwen2.5-coder:7b"));
}

#[tokio::test]
async fn test_tools_and_permissions_modal_stack_preservation_and_updates() {
    let mut h = ModalActionHarness::new().await;

    crate::repl::live::modal::open_settings_selector(Some("default-model"), None, Some("off"), &mut h.controller);
    assert_eq!(h.controller.state().modal_depth(), 1);

    assert!(h.dispatch(ModalKeyResult::OpenToolsMenu).await);
    h.assert_top(2, "Tools & Permissions");

    assert!(h.dispatch(ModalKeyResult::OpenSearchEngineSelector).await);
    h.assert_top(3, "Select Search Engine");

    h.pop_modal();
    assert_eq!(h.controller.state().modal_depth(), 2);

    assert!(
        h.dispatch(ModalKeyResult::SearchEngineSelected {
            engine: "duckduckgo".to_string(),
        })
        .await
    );

    h.assert_top(2, "Tools & Permissions");
    assert_eq!(h.option_description(0), Some("duckduckgo"));

    h.pop_modal();
    h.assert_top(1, "Settings");

    h.pop_modal();
    assert_eq!(h.controller.state().modal_depth(), 0);
}

#[test_case(ModalKeyResult::OpenModelsMenu; "models menu")]
#[test_case(ModalKeyResult::OpenRoleModelSelector { role: ModelRole::GUARD }; "guard role")]
#[test_case(ModalKeyResult::OpenRoleModelSelector { role: ModelRole::SMOL }; "smol role")]
#[test_case(ModalKeyResult::OpenRoleModelSelector { role: ModelRole::SLOW }; "slow role")]
#[tokio::test]
async fn test_modal_action_model_role_openers_open_their_selectors(res: ModalKeyResult) {
    let mut h = ModalActionHarness::new().await;
    assert!(h.dispatch(res).await);
    assert!(h.controller.state().active_modal().is_some());
}

#[test_case(ModelRole::SMOL, ModelRoute::new("anthropic", "haiku"), "smol", "anthropic/haiku"; "smol anthropic")]
#[test_case(ModelRole::SLOW, ModelRoute::new("anthropic", "opus"), "slow", "anthropic/opus"; "slow anthropic")]
#[test_case(
    ModelRole::SLOW,
    ModelRoute::new("openrouter", "anthropic/claude-3.7-sonnet"),
    "slow",
    "openrouter/anthropic/claude-3.7-sonnet";
    "slow openrouter nested model"
)]
#[test_case(
    ModelRole::SMOL,
    ModelRoute::new("claude:me@work.com", "claude:me@work.com/haiku"),
    "smol",
    "claude:me@work.com/haiku";
    "smol account qualified model"
)]
#[tokio::test]
async fn test_modal_action_remaining_role_model_selections_update_config(
    role: ModelRole,
    route: ModelRoute,
    role_name: &str,
    expected: &str,
) {
    let mut h = ModalActionHarness::new().await;
    let res = ModalKeyResult::RoleModelSelected {
        role,
        model: Some(route),
    };
    assert!(h.dispatch(res).await);
    assert_eq!(h.session.config.role_model(role_name), Some(expected));
}

#[tokio::test]
async fn test_modal_action_ui_setting_toggles_update_config() {
    let mut h = ModalActionHarness::new().await;

    assert!(
        h.dispatch(ModalKeyResult::BlockStyleToggled {
            style: "bar".to_string()
        })
        .await
    );
    assert_eq!(h.session.config.ui.block_style.as_deref(), Some("bar"));
    assert!(h.dispatch(ModalKeyResult::AgentBoxToggled { boxed: false }).await);
    assert_eq!(h.session.config.ui.agent_block_output, Some(false));
    assert!(h.dispatch(ModalKeyResult::ShowLabelToggled { shown: true }).await);
    assert!(h.session.config.show_label);
    assert!(h.dispatch(ModalKeyResult::ThinkingOutputToggled { hidden: true }).await);
    assert_eq!(h.session.config.ui.hide_thinking, Some(true));
    assert!(h.dispatch(ModalKeyResult::ToolOutputToggled { expanded: true }).await);
    assert_eq!(h.session.config.ui.tools_expanded, Some(true));
    assert!(
        h.dispatch(ModalKeyResult::CursorToggled {
            cursor: "block".to_string()
        })
        .await
    );
    assert_eq!(h.session.config.ui.cursor.as_deref(), Some("block"));
    assert!(h.temp.join("config.toml").exists());
}

#[tokio::test]
async fn test_modal_action_failed_saves_keep_in_memory_settings() {
    let mut h = ModalActionHarness::new().await;
    let blocker = h.temp.join("not-a-dir");
    std::fs::write(&blocker, "").unwrap();
    h.session.config.config_dir = blocker.clone();

    assert!(
        h.dispatch(ModalKeyResult::ModelSelected {
            model: "claude-3-5-haiku-20241022".to_string(),
            provider: "anthropic".to_string(),
            save_as_default: true,
        })
        .await
    );
    assert_eq!(h.session.config.model, "claude-3-5-haiku-20241022");
    assert!(
        h.dispatch(ModalKeyResult::BlockStyleToggled {
            style: "bar".to_string()
        })
        .await
    );
    assert_eq!(h.session.config.ui.block_style.as_deref(), Some("bar"));
    assert!(h.dispatch(ModalKeyResult::WebSearchToggled { enabled: false }).await);
    assert!(!h.session.config.tools.web.search.enabled);
    assert!(
        h.dispatch(ModalKeyResult::ThinkingLevelSelected {
            level: Some("high".to_string()),
            save_as_default: true,
        })
        .await
    );
    assert_eq!(h.session.config.thinking_level.as_deref(), Some("high"));
    assert_eq!(std::fs::read_to_string(&blocker).unwrap(), "");
}

#[tokio::test]
async fn failed_model_selection_with_save_as_default_changes_neither_config_nor_saved_default() {
    let mut h = ModalActionHarness::new().await;
    let state = |session: &crate::repl::ReplSession| {
        (
            session.config.model.clone(),
            session.config.provider.clone(),
            session.config.default_model.clone(),
        )
    };
    let before = state(&h.session);

    assert!(
        h.dispatch(ModalKeyResult::ModelSelected {
            model: "some-model".to_string(),
            provider: "no-such-provider".to_string(),
            save_as_default: true,
        })
        .await
    );

    assert_eq!(state(&h.session), before);
    assert!(!h.temp.join("config.toml").exists());
}
