use crate::auth::AuthStore;
use crate::repl::ReplSession;
use crate::repl::live::modal::selectors::session::open_listed_session_selector;
use crate::repl::live::modal::{
    ModalKeyResult, handle_modal_key, open_help_selector, open_login_selector, open_mcp_selector, open_model_selector,
    open_tree_selector,
};
use crate::repl::live::turn::{TurnModelSwitchInput, apply_turn_model_switch};
use crate::ui::TerminalRenderer;
use crate::ui::interactive::NullBackend;
use crate::ui::interactive::{EditorState, FooterState, LayoutInput, ModalMode, TerminalController, layout};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use rho_harness_core::auth::StoredCredential;
use rho_harness_core::config::{Config, McpConfig, McpServerConfig, ModelRole};
use rho_harness_core::provider::ModelRoute;
use test_case::test_case;

fn send_modal_key(c: &mut TerminalController<NullBackend>, code: KeyCode) -> ModalKeyResult {
    send_modal_event(c, KeyEvent::new(code, KeyModifiers::NONE))
}

fn send_modal_char(c: &mut TerminalController<NullBackend>, ch: char) -> ModalKeyResult {
    send_modal_key(c, KeyCode::Char(ch))
}

fn setup_model_selector_session(config_dir: std::path::PathBuf) -> crate::repl::ReplSession {
    let config = rho_harness_core::config::Config {
        sessions_dir: config_dir.join("sessions"),
        config_dir,
        model: "claude-sonnet-5-5".to_string(),
        provider: "anthropic".to_string(),
        ..Default::default()
    };
    let mut session = crate::repl::ReplSession::new(config, crate::auth::AuthStore::default(), None);
    session.catalog = crate::repl::interactive::models::catalog_with(
        "anthropic",
        &["claude-opus-5-5", "claude-sonnet-5-5", "claude-haiku-4-5-20251001"],
    );
    session
}

#[test]
fn model_selector_modal_filtering() {
    let temp = rho_test_support::TestDir::new();
    let session = setup_model_selector_session(temp.to_path_buf());
    let mut controller = crate::repl::test_controller();

    super::super::modal::open_model_selector(&session, &mut controller);
    assert_eq!(controller.state().active_modal().unwrap().title, "Select Model");
    assert_eq!(send_modal_char(&mut controller, 's'), ModalKeyResult::Handled);
    assert_eq!(controller.state().active_modal().unwrap().filter_query, "s");
}

#[test]
fn model_selector_modal_selection() {
    let temp = rho_test_support::TestDir::new();
    let session = setup_model_selector_session(temp.to_path_buf());
    let mut controller = crate::repl::test_controller();

    super::super::modal::open_model_selector(&session, &mut controller);
    controller.state_mut().active_modal_mut().unwrap().set_filter("claude");
    let res = send_modal_key(&mut controller, KeyCode::Enter);
    match res {
        super::super::modal::ModalKeyResult::ModelSelected {
            model,
            provider,
            save_as_default,
        } => {
            assert!(model.contains("claude") && !provider.is_empty() && !save_as_default);
        }
        _ => panic!("expected ModelSelected"),
    }
    assert!(controller.state().active_modal().is_none());
}

#[test]
fn model_selector_fills_in_as_provider_lists_arrive() {
    use rho_engine::provider::{DiscoveredModel, ProviderModels};
    let temp = rho_test_support::TestDir::new();
    let mut session = setup_model_selector_session(temp.to_path_buf());
    session.config.model.clear();
    session.catalog = rho_engine::provider::ModelCatalog::default();
    session.catalog.set("claude", ProviderModels::Loading);
    let mut controller = crate::repl::test_controller();
    open_model_selector(&session, &mut controller);
    controller.state_mut().active_modal_mut().unwrap().set_filter("opus");
    assert_eq!(
        controller.state().active_modal().unwrap().body,
        "Fetching models from claude…"
    );
    assert!(controller.state().active_modal().unwrap().options.is_empty());

    let listed = |id: &str| DiscoveredModel::new(id, id, "1M ctx");
    session.catalog.set(
        "claude",
        ProviderModels::Ready(vec![listed("claude-opus-5"), listed("claude-sonnet-5")]),
    );
    super::super::modal::refresh_open_model_selector(&session, &mut controller);

    let modal = controller.state().active_modal().unwrap();
    assert_eq!(modal.body, "");
    assert_eq!(modal.filter_query, "opus");
    let labels: Vec<&str> = modal.options.iter().map(|o| o.label.as_str()).collect();
    assert_eq!(labels, ["claude/claude-opus-5"]);
}

fn settings_modal(model: Option<&str>, thinking: Option<&str>) -> TerminalController<NullBackend> {
    let mut controller = crate::repl::test_controller();
    super::super::modal::open_settings_selector(model, None, thinking, &mut controller);
    controller
}

fn send_modal_event(c: &mut TerminalController<NullBackend>, key: KeyEvent) -> ModalKeyResult {
    handle_modal_key(c, key, &mut None).unwrap()
}

fn jump_to_row(c: &mut TerminalController<NullBackend>, digit: char, index: usize) {
    send_modal_char(c, digit);
    assert_eq!(c.state().active_modal().unwrap().selected, index);
}

fn row_description(c: &TerminalController<NullBackend>, index: usize) -> Option<&str> {
    c.state().active_modal().unwrap().options[index].description.as_deref()
}

fn thinking_selected(level: &str) -> ModalKeyResult {
    ModalKeyResult::ThinkingLevelSelected {
        level: Some(level.to_string()),
        save_as_default: true,
    }
}

#[test]
fn settings_selector_modal_toggles_block_style() {
    let mut controller = settings_modal(None, None);
    assert_eq!(controller.state().active_modal().unwrap().selected, 0);

    let res = send_modal_key(&mut controller, KeyCode::Enter);
    assert_eq!(
        res,
        ModalKeyResult::BlockStyleToggled {
            style: "solid".to_string()
        }
    );
    assert_eq!(controller.block_style(), crate::ui::theme::BlockStyle::Solid);
}

#[test]
fn settings_selector_modal_opens_tools_menu() {
    let mut controller = settings_modal(None, None);
    controller.state_mut().active_modal_mut().unwrap().selected = 8;

    let res = send_modal_key(&mut controller, KeyCode::Enter);
    assert_eq!(res, ModalKeyResult::OpenToolsMenu);
}

#[test]
fn settings_selector_modal_toggles_cursor_mode() {
    let mut controller = settings_modal(None, None);
    jump_to_row(&mut controller, '7', 6);

    let res = send_modal_key(&mut controller, KeyCode::Enter);
    assert_eq!(
        res,
        ModalKeyResult::CursorToggled {
            cursor: "software".to_string()
        }
    );
    assert_eq!(controller.cursor_mode(), crate::ui::theme::CursorMode::Software);
}

#[test]
fn settings_selector_modal_opens_models_menu() {
    let mut controller = settings_modal(Some("claude-3-7-sonnet"), Some("medium"));
    controller.state_mut().active_modal_mut().unwrap().selected = 7;
    assert_eq!(row_description(&controller, 7), Some("claude-3-7-sonnet  ›"));
    assert_eq!(
        send_modal_key(&mut controller, KeyCode::Enter),
        ModalKeyResult::OpenModelsMenu
    );
}

#[test]
fn settings_selector_modal_cycles_thinking_effort() {
    let mut controller = settings_modal(Some("claude-3-7-sonnet"), Some("medium"));
    jump_to_row(&mut controller, '3', 2);
    assert_eq!(row_description(&controller, 2), Some("medium"));
    assert_eq!(
        send_modal_key(&mut controller, KeyCode::Enter),
        thinking_selected("high")
    );
    assert_eq!(row_description(&controller, 2), Some("high"));
}

#[test_case(
    '4',
    3,
    ModalKeyResult::ThinkingOutputToggled { hidden: true },
    "Hidden",
    |c| c.state().hide_thinking();
    "thinking output"
)]
#[test_case(
    '5',
    4,
    ModalKeyResult::ToolOutputToggled { expanded: true },
    "Expanded",
    |c| c.state().tools_expanded();
    "tools expanded"
)]
fn settings_selector_modal_toggles_display_row(
    digit: char,
    index: usize,
    toggled: ModalKeyResult,
    marker: &str,
    is_on: fn(&TerminalController<NullBackend>) -> bool,
) {
    let mut controller = crate::repl::test_controller();
    assert!(!is_on(&controller));
    super::super::modal::open_settings_selector(None, None, None, &mut controller);
    jump_to_row(&mut controller, digit, index);
    assert_eq!(send_modal_key(&mut controller, KeyCode::Enter), toggled);
    assert!(is_on(&controller));
    assert!(row_description(&controller, index).unwrap().contains(marker));
}

#[test]
fn settings_selector_modal_toggles_box_responses_and_labels() {
    let mut controller = settings_modal(None, None);

    jump_to_row(&mut controller, '2', 1);
    let res = send_modal_key(&mut controller, KeyCode::Enter);
    assert_eq!(res, ModalKeyResult::AgentBoxToggled { boxed: true });
    assert!(controller.block_agent_output());

    jump_to_row(&mut controller, '6', 5);
    let res = send_modal_key(&mut controller, KeyCode::Enter);
    assert_eq!(res, ModalKeyResult::ShowLabelToggled { shown: true });
    assert!(controller.state().show_label());
}

#[test]
fn settings_selector_modal_arrows_step_thinking_effort() {
    let mut controller = settings_modal(None, Some("medium"));
    jump_to_row(&mut controller, '3', 2);

    let res = send_modal_key(&mut controller, KeyCode::Left);
    assert_eq!(res, thinking_selected("low"));
    assert_eq!(row_description(&controller, 2), Some("low"));

    let res = send_modal_key(&mut controller, KeyCode::Right);
    assert_eq!(res, thinking_selected("medium"));
}

#[test]
fn settings_selector_modal_ctrl_s_saves_thinking_as_default() {
    let mut controller = settings_modal(None, Some("high"));
    jump_to_row(&mut controller, '3', 2);

    let ctrl_s = KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL);
    let res = send_modal_event(&mut controller, ctrl_s);
    assert_eq!(res, thinking_selected("high"));
}

#[test]
fn settings_selector_modal_digit_jump_navigates() {
    let mut controller = settings_modal(None, None);
    assert_eq!(controller.state().active_modal().unwrap().selected, 0);

    jump_to_row(&mut controller, '7', 6);
    jump_to_row(&mut controller, '1', 0);
}

fn release_key(code: KeyCode) -> KeyEvent {
    KeyEvent {
        code,
        modifiers: KeyModifiers::NONE,
        kind: crossterm::event::KeyEventKind::Release,
        state: crossterm::event::KeyEventState::empty(),
    }
}

#[test]
fn modal_key_handler_ignores_key_release_events() {
    let mut controller = settings_modal(None, None);
    assert_eq!(controller.state().active_modal().unwrap().selected, 0);

    let res = send_modal_event(&mut controller, release_key(KeyCode::Down));
    assert_eq!(
        (res, controller.state().active_modal().unwrap().selected),
        (ModalKeyResult::Handled, 0)
    );

    let res = send_modal_event(&mut controller, release_key(KeyCode::Enter));
    assert_eq!(res, ModalKeyResult::Handled);
    assert!(controller.state().active_modal().is_some() && !controller.state().hide_thinking());
}

async fn setup_model_switch_env(temp: &std::path::Path) -> (crate::repl::ReplSession, rho_engine::engine::AgentEngine) {
    let config = rho_harness_core::config::Config {
        model: "claude-3-5-sonnet-20241022".to_string(),
        provider: "anthropic".to_string(),
        sessions_dir: temp.join("sessions"),
        config_dir: temp.to_path_buf(),
        ..Default::default()
    };
    let mut auth_store = crate::auth::AuthStore::default();
    let _ = auth_store.set_key("anthropic", "test-anthropic-key");
    let session = crate::repl::ReplSession::new(config.clone(), auth_store.clone(), None);
    let engine = rho_engine::engine::AgentEngineBuilder::new(config, auth_store)
        .build()
        .await
        .unwrap();
    (session, engine)
}

fn modal_test_env() -> (TerminalController<NullBackend>, crate::repl::live::batch::LiveBatch) {
    (
        crate::repl::test_controller(),
        crate::repl::live::batch::LiveBatch::new(),
    )
}

#[tokio::test]
async fn model_selector_selection_applies_model_switch_without_rebuild() {
    let _env = rho_test_support::EnvVarGuard::set("ANTHROPIC_API_KEY", "test-key-not-real");
    let temp = rho_test_support::TestDir::new();
    let (mut session, mut engine) = setup_model_switch_env(&temp).await;
    let (mut controller, mut batch) = modal_test_env();

    super::super::modal::open_model_selector(&session, &mut controller);
    let modal_res = send_modal_key(&mut controller, KeyCode::Enter);
    assert!(
        matches!(modal_res, super::super::modal::ModalKeyResult::ModelSelected { .. })
            && controller.state().active_modal().is_none()
    );

    let mut input = crate::repl::input_reader::TerminalInputReader::spawn_dummy();
    let ctx = crate::repl::live::idle::modal_action::ModalActionContext {
        controller: &mut controller,
        session: &mut session,
        engine: &mut engine,
        input: &mut input,
    };
    assert!(
        crate::repl::live::idle::modal_action::apply_modal_key_result(modal_res, ctx, &mut batch)
            .await
            .unwrap()
    );
}

#[tokio::test]
async fn model_selector_modal_with_save_as_default_emits_true_on_enter() {
    let temp = rho_test_support::TestDir::new();
    let (session, _) = setup_model_switch_env(&temp).await;
    let (mut controller, _) = modal_test_env();

    super::super::modal::open_model_selector_with_default(&session, &mut controller, true);
    let modal_res = send_modal_key(&mut controller, KeyCode::Enter);
    match modal_res {
        super::super::modal::ModalKeyResult::ModelSelected { save_as_default, .. } => assert!(save_as_default),
        other => panic!("expected ModelSelected, got {other:?}"),
    }
}

#[tokio::test]
async fn settings_modal_actions_persist_to_disk() {
    let temp = rho_test_support::TestDir::new();
    let (mut session, mut engine) = setup_model_switch_env(&temp).await;
    let (mut controller, mut batch) = modal_test_env();

    let actions = vec![
        super::super::modal::ModalKeyResult::BlockStyleToggled {
            style: "solid".to_string(),
        },
        super::super::modal::ModalKeyResult::AgentBoxToggled { boxed: true },
        super::super::modal::ModalKeyResult::ShowLabelToggled { shown: true },
        super::super::modal::ModalKeyResult::ThinkingOutputToggled { hidden: true },
        super::super::modal::ModalKeyResult::ToolOutputToggled { expanded: true },
        super::super::modal::ModalKeyResult::CursorToggled {
            cursor: "hardware".to_string(),
        },
        super::super::modal::ModalKeyResult::ThinkingLevelSelected {
            level: Some("high".to_string()),
            save_as_default: true,
        },
        super::super::modal::ModalKeyResult::ModelSelected {
            model: "claude-3-5-haiku-20241022".to_string(),
            provider: "anthropic".to_string(),
            save_as_default: true,
        },
    ];

    let mut input = crate::repl::input_reader::TerminalInputReader::spawn_dummy();
    for action in actions {
        let ctx = crate::repl::live::idle::modal_action::ModalActionContext {
            controller: &mut controller,
            session: &mut session,
            engine: &mut engine,
            input: &mut input,
        };
        assert!(
            crate::repl::live::idle::modal_action::apply_modal_key_result(action, ctx, &mut batch)
                .await
                .unwrap()
        );
    }

    let config_path = temp.join("config.toml");
    let content = std::fs::read_to_string(&config_path).expect("config.toml written");
    let toml: toml::Value = toml::from_str(&content).unwrap();

    let models = toml.get("models").expect("models section in config");
    assert_eq!(
        models.get("default").and_then(|v| v.as_str()),
        Some("anthropic/claude-3-5-haiku-20241022")
    );
    assert_eq!(toml.get("thinking_level").and_then(|v| v.as_str()), Some("high"));
    assert_eq!(toml.get("show_label").and_then(|v| v.as_bool()), Some(true));

    let ui = toml.get("ui").expect("ui section in config");
    assert_eq!(ui.get("block_style").and_then(|v| v.as_str()), Some("solid"));
    assert_eq!(ui.get("agent_block_output").and_then(|v| v.as_bool()), Some(true));
    assert_eq!(ui.get("hide_thinking").and_then(|v| v.as_bool()), Some(true));
    assert_eq!(ui.get("tools_expanded").and_then(|v| v.as_bool()), Some(true));
    assert_eq!(ui.get("cursor").and_then(|v| v.as_str()), Some("hardware"));
}

#[tokio::test]
async fn init_live_state_hydrates_ui_preferences() {
    let temp = rho_test_support::TestDir::new();
    let (mut session, engine) = setup_model_switch_env(&temp).await;
    session.config.ui.hide_thinking = Some(true);
    session.config.ui.tools_expanded = Some(true);
    session.config.show_label = true;

    let state = super::super::setup::init_live_state(&session, &engine);
    assert!(state.hide_thinking());
    assert!(state.tools_expanded());
    assert!(state.show_label());

    let controller = TerminalController::new(NullBackend, state).unwrap();
    assert!(controller.hide_thinking());
    assert!(controller.tools_expanded());
    assert!(controller.state().show_label());
}

// =========================================================================
// Help Modal Tests
// =========================================================================

#[test]
fn help_modal_opens_with_commands_and_shortcuts() {
    let mut controller = crate::repl::test_controller();
    open_help_selector(&mut controller);
    let modal = controller.state().active_modal().unwrap();
    assert_eq!(modal.title, "Help");
    assert_eq!(modal.body, "");
    assert!(modal.is_searchable);

    let labels: Vec<&str> = modal.options.iter().map(|o| o.label.trim()).collect();
    let expected_items = [
        "/settings",
        "/model",
        "/resume",
        "/session",
        "/compact",
        "/tree",
        "/mcp",
        "/login",
        "/clear",
        "Tab",
        "Shift+Tab",
        "Ctrl+L",
        "Escape",
    ];
    for expected in expected_items {
        assert!(labels.contains(&expected));
    }
}

#[test]
fn help_modal_navigates_and_filters() {
    let mut controller = crate::repl::test_controller();
    open_help_selector(&mut controller);
    assert_eq!(controller.state().active_modal().unwrap().selected, 0);

    let _ = send_modal_key(&mut controller, KeyCode::Down);
    assert_eq!(controller.state().active_modal().unwrap().selected, 1);

    let _ = send_modal_key(&mut controller, KeyCode::Up);
    assert_eq!(controller.state().active_modal().unwrap().selected, 0);

    send_modal_char(&mut controller, 'm');
    send_modal_char(&mut controller, 'c');
    send_modal_char(&mut controller, 'p');

    let modal = controller.state().active_modal().unwrap();
    assert!(!modal.options.is_empty());
    assert_eq!(modal.options[0].label.trim(), "/mcp");

    send_modal_key(&mut controller, KeyCode::Backspace);
    let modal_back = controller.state().active_modal().unwrap();
    assert!(modal_back.options.len() > 1);
}

#[test]
fn help_modal_enter_on_command_returns_command_selected() {
    let mut controller = crate::repl::test_controller();
    open_help_selector(&mut controller);

    assert_key_closes_modal(
        controller,
        KeyCode::Enter,
        ModalKeyResult::HelpCommandSelected {
            command: "/settings".to_string(),
        },
    );
}

#[test]
fn help_modal_esc_and_ctrl_c_dismiss() {
    let mut controller = crate::repl::test_controller();
    open_help_selector(&mut controller);
    assert!(controller.state().active_modal().is_some());

    let res = send_modal_key(&mut controller, KeyCode::Esc);
    assert_eq!(res, ModalKeyResult::Handled);
    assert!(controller.state().active_modal().is_none());

    open_help_selector(&mut controller);
    send_modal_char(&mut controller, 'x');
    assert_eq!(controller.state().active_modal().unwrap().filter_query, "x");

    let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
    let res = send_modal_event(&mut controller, ctrl_c);
    assert_eq!(res, ModalKeyResult::Handled);
    assert_eq!(controller.state().active_modal().unwrap().filter_query, "");
    assert!(controller.state().active_modal().is_some());

    let res = send_modal_event(&mut controller, ctrl_c);
    assert_eq!(res, ModalKeyResult::Handled);
    assert!(controller.state().active_modal().is_none());
}

// =========================================================================
// Login Modal Tests
// =========================================================================

fn setup_login_controller(provider: &str) -> (TerminalController<NullBackend>, rho_test_support::TestDir) {
    let temp = rho_test_support::TestDir::new();
    let auth_file = temp.join("auth.json");
    let mut auth_store = AuthStore::load(&auth_file).unwrap();
    auth_store.set_key("anthropic", "test-key").unwrap();
    let config = Config {
        provider: provider.to_string(),
        auth_file,
        ..Default::default()
    };
    let session = ReplSession::new(config, auth_store, None);
    let mut controller = crate::repl::test_controller();
    open_login_selector(&session, &mut controller);
    (controller, temp)
}

fn assert_contains_providers(modal: &crate::ui::interactive::ModalState) {
    let labels: std::collections::HashSet<_> = modal.options.iter().map(|o| o.label.trim()).collect();
    assert!(labels.contains("claude"));
    assert!(labels.contains("openai"));
    assert!(labels.contains("anthropic"));
    assert!(labels.contains("chatgpt"));
}

#[test]
fn login_selector_opens_with_clean_title_and_search() {
    let (controller, _temp) = setup_login_controller("claude");
    let modal = controller.state().active_modal().unwrap();
    assert_eq!(modal.title, "Login Provider");
    assert_eq!(modal.body, "");
    assert!(modal.is_searchable);
    assert_contains_providers(modal);
}

fn option_description<'a>(modal: &'a crate::ui::interactive::ModalState, label: &str) -> &'a str {
    let option = modal.options.iter().find(|o| o.label.trim() == label).unwrap();
    option.description.as_deref().unwrap()
}

fn assert_key_closes_modal(mut controller: TerminalController<NullBackend>, code: KeyCode, expected: ModalKeyResult) {
    assert_eq!(send_modal_key(&mut controller, code), expected);
    assert!(controller.state().active_modal().is_none());
}

#[test]
fn login_selector_marks_configured_providers_with_check() {
    let (controller, _temp) = setup_login_controller("claude");
    let modal = controller.state().active_modal().unwrap();
    assert!(option_description(modal, "anthropic").contains('✓'));
    assert!(!option_description(modal, "openai").contains('✓'));
}

#[test]
fn login_selector_lists_each_signed_in_account() {
    let temp = rho_test_support::TestDir::new();
    let mut auth_store = AuthStore::load(temp.join("auth.json")).unwrap();
    for (key, email) in [("claude", "me@home.com"), ("claude:me@work.com", "me@work.com")] {
        let login = rho_harness_core::auth::StoredCredential::OAuth {
            access_token: "tok".into(),
            refresh_token: None,
            expires_at_ms: None,
            account_id: None,
            account_email: Some(email.into()),
        };
        auth_store.set_credential(key, login).unwrap();
    }
    let config = Config {
        provider: "claude:me@work.com".to_string(),
        ..Default::default()
    };
    let session = ReplSession::new(config, auth_store, None);
    let mut controller = crate::repl::test_controller();
    open_login_selector(&session, &mut controller);

    let modal = controller.state().active_modal().unwrap();
    let claude = &modal.options[modal.selected];
    assert_eq!(claude.label.trim(), "claude");
    assert!(
        claude
            .description
            .as_deref()
            .unwrap()
            .contains("· me@home.com, me@work.com")
    );
}

#[test]
fn login_selector_initial_selection_matches_active_provider() {
    let (controller, _temp) = setup_login_controller("claude");
    let modal = controller.state().active_modal().unwrap();
    let selected_opt = &modal.options[modal.selected];
    assert_eq!(selected_opt.label.trim(), "claude");
}

#[test]
fn login_selector_navigates_with_arrows() {
    let (mut controller, _temp) = setup_login_controller("chatgpt");
    assert_eq!(controller.state().active_modal().unwrap().selected, 0);

    let _ = send_modal_key(&mut controller, KeyCode::Down);
    assert_eq!(controller.state().active_modal().unwrap().selected, 1);

    let _ = send_modal_key(&mut controller, KeyCode::Up);
    assert_eq!(controller.state().active_modal().unwrap().selected, 0);
}

#[test]
fn login_selector_filters_with_fuzzy_search() {
    let (mut controller, _temp) = setup_login_controller("antigravity");
    send_modal_char(&mut controller, 'g');
    send_modal_char(&mut controller, 'r');
    send_modal_char(&mut controller, 'o');
    send_modal_char(&mut controller, 'q');

    let modal = controller.state().active_modal().unwrap();
    assert_eq!(modal.options.len(), 1);
    assert_eq!(modal.options[0].label.trim(), "groq");

    send_modal_key(&mut controller, KeyCode::Backspace);
    let modal_back = controller.state().active_modal().unwrap();
    assert!(modal_back.options.len() > 1);
}

#[test]
fn login_selector_selects_on_enter() {
    let (controller, _temp) = setup_login_controller("claude");
    assert_key_closes_modal(
        controller,
        KeyCode::Enter,
        ModalKeyResult::LoginProviderSelected {
            provider: "claude".to_string(),
        },
    );
}

#[test]
fn login_selector_cancels_on_esc() {
    let (controller, _temp) = setup_login_controller("claude");
    assert_key_closes_modal(controller, KeyCode::Esc, ModalKeyResult::Handled);
}

#[tokio::test]
async fn login_provider_selected_dispatches_with_input_pause_and_resume() {
    let temp = rho_test_support::TestDir::new();
    let (mut session, mut engine) = setup_model_switch_env(&temp).await;
    let (mut controller, mut batch) = modal_test_env();
    let mut input = crate::repl::input_reader::TerminalInputReader::spawn_dummy();

    let ctx = crate::repl::live::idle::modal_action::ModalActionContext {
        controller: &mut controller,
        session: &mut session,
        engine: &mut engine,
        input: &mut input,
    };

    let action = ModalKeyResult::LoginProviderSelected {
        provider: "local".to_string(),
    };
    let handled = crate::repl::live::idle::modal_action::apply_modal_key_result(action, ctx, &mut batch)
        .await
        .unwrap();
    assert!(handled);
}

// =========================================================================
// MCP Modal Tests
// =========================================================================

fn setup_mcp_controller() -> TerminalController<NullBackend> {
    mcp_controller(false)
}

fn mcp_controller(remote_enabled: bool) -> TerminalController<NullBackend> {
    let mut servers = std::collections::BTreeMap::new();
    servers.insert(
        "filesystem".to_string(),
        McpServerConfig::stdio("npx", vec!["-y".to_string()]),
    );
    let remote = McpServerConfig {
        url: Some("https://example.com/mcp".to_string()),
        enabled: remote_enabled,
        ..Default::default()
    };
    servers.insert("remote_tool".to_string(), remote);

    let config_dir = rho_test_support::TestDir::new();
    let config = Config {
        mcp: McpConfig {
            enabled: true,
            defer_threshold: 10,
            idle_timeout_seconds: 600,
            startup_timeout_ms: 0,
            servers,
            project: None,
        },
        config_dir: config_dir.to_path_buf(),
        ..Default::default()
    };
    let session = ReplSession::new(config, AuthStore::default(), None);
    let mut controller = crate::repl::test_controller();
    open_mcp_selector(&session, &mut controller);
    controller
}

#[test]
fn mcp_selector_opens_with_configured_servers() {
    let controller = setup_mcp_controller();
    let modal = controller.state().active_modal().unwrap();
    assert_eq!(modal.title, "Model Context Protocol");
    assert_eq!(modal.options.len(), 2);
    assert_eq!(
        option_description(modal, "remote_tool"),
        "[http] https://example.com/mcp · not signed in  (off)"
    );
    assert!(!option_description(modal, "filesystem").contains("sign"));
}

#[test]
fn mcp_selector_enter_signs_in_to_enabled_servers_that_need_it() {
    let mut controller = mcp_controller(true);
    let remote = &controller.state().active_modal().unwrap().options[1];
    assert_eq!(
        remote.description.as_deref(),
        Some("[http] https://example.com/mcp · Enter to sign in  ✓")
    );
    let _ = send_modal_key(&mut controller, KeyCode::Down);
    let res = send_modal_key(&mut controller, KeyCode::Enter);
    assert_eq!(
        res,
        ModalKeyResult::LoginProviderSelected {
            provider: "mcp:remote_tool".to_string()
        }
    );
}

#[test]
fn mcp_selector_marks_active_servers() {
    let controller = setup_mcp_controller();
    let modal = controller.state().active_modal().unwrap();
    assert!(modal.options[0].description.as_deref().unwrap().contains('✓'));
    assert!(modal.options[1].description.as_deref().unwrap().contains("(off)"));
}

#[test]
fn mcp_selector_navigates_and_toggles() {
    let mut controller = setup_mcp_controller();
    let _ = send_modal_key(&mut controller, KeyCode::Down);
    assert_eq!(controller.state().active_modal().unwrap().selected, 1);

    assert_key_closes_modal(
        controller,
        KeyCode::Enter,
        ModalKeyResult::McpServerToggled {
            server: "remote_tool".to_string(),
        },
    );
}

#[test]
fn mcp_selector_cancels_on_esc() {
    assert_key_closes_modal(setup_mcp_controller(), KeyCode::Esc, ModalKeyResult::Handled);
}

// =========================================================================
// Session Modal Tests
// =========================================================================

async fn open_session_selector_for_test(
    prefix: &str,
) -> (rho_test_support::TestDir, String, TerminalController<NullBackend>) {
    let temp_dir = rho_test_support::TestDir::with_prefix(&format!("{prefix}_"));
    let manager = rho_harness_core::session::SessionManager::new(&temp_dir, None).unwrap();
    manager.set_session_name("Test Session").await.unwrap();
    let session_id = manager.session_id.clone();
    let mut controller = crate::repl::test_controller();
    open_listed_session_selector(&temp_dir, &session_id, &mut controller).await;
    (temp_dir, session_id, controller)
}

async fn press_session_selector_key(
    prefix: &str,
    code: KeyCode,
    modifiers: KeyModifiers,
) -> (String, ModalKeyResult, TerminalController<NullBackend>) {
    let (_temp_dir, session_id, mut controller) = open_session_selector_for_test(prefix).await;
    assert_eq!(controller.state().active_modal().unwrap().title, "Resume Session");
    let res = send_modal_event(&mut controller, KeyEvent::new(code, modifiers));
    (session_id, res, controller)
}

#[tokio::test]
async fn session_selector_enter_selects_the_highlighted_session() {
    let (session_id, res, controller) =
        press_session_selector_key("test_sessions", KeyCode::Enter, KeyModifiers::NONE).await;
    assert_eq!(res, ModalKeyResult::SessionSelected { session_id });
    assert!(controller.state().active_modal().is_none());
}

#[tokio::test]
async fn session_selector_deletes_only_after_ctrl_d_is_pressed_twice() {
    let (_temp_dir, session_id, mut controller) = open_session_selector_for_test("test_sessions_del").await;
    let ctrl_d = KeyEvent::new(KeyCode::Char('d'), KeyModifiers::CONTROL);

    let first = send_modal_event(&mut controller, ctrl_d);
    assert_eq!(first, ModalKeyResult::Handled);
    assert_eq!(controller.state().active_modal().unwrap().options.len(), 1);

    let second = send_modal_event(&mut controller, ctrl_d);
    assert_eq!(second, ModalKeyResult::SessionDeleted { session_id });
    assert!(controller.state().active_modal().unwrap().options.is_empty());
}

// =========================================================================
// Tree Modal Tests
// =========================================================================

fn tree_controller(id: &str, label: Option<&str>) -> TerminalController<NullBackend> {
    let tree = crate::repl::single_turn_tree(id, label, vec![rho_harness_core::model::ChatMessage::user("Hello")]);
    let mut controller = crate::repl::test_controller();
    open_tree_selector(&tree, &mut controller);
    controller
}

#[test_case("node-1", "checkpoint-1"; "plain label")]
#[test_case("node-7", "release [v1] final"; "label with spaces and brackets")]
fn tree_selector_enter_returns_the_node_id(id: &str, label: &str) {
    assert_key_closes_modal(
        tree_controller(id, Some(label)),
        KeyCode::Enter,
        ModalKeyResult::TreeNodeSelected { node_id: id.into() },
    );
}

#[test]
fn tree_selector_modal_has_empty_subtitle_and_search() {
    let controller = tree_controller("node-1", None);

    let modal = controller.state().active_modal().unwrap();
    assert_eq!(modal.title, "Conversation Tree");
    assert_eq!(modal.body, "");
    assert!(modal.is_searchable);
}

#[test]
fn tree_selector_ctrl_c_clears_filter_before_cancelling() {
    let mut controller = tree_controller("node-1", None);

    send_modal_char(&mut controller, 'x');
    let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
    send_modal_event(&mut controller, ctrl_c);
    let modal = controller
        .state()
        .active_modal()
        .expect("filter clear keeps the modal open");
    assert_eq!(modal.filter_query, "");

    send_modal_event(&mut controller, ctrl_c);
    assert!(controller.state().active_modal().is_none());
}

#[test]
fn tree_selector_typed_capital_l_filters_instead_of_labeling() {
    let mut controller = tree_controller("node-9", None);

    let capital_l = KeyEvent::new(KeyCode::Char('L'), KeyModifiers::SHIFT);
    assert_eq!(send_modal_event(&mut controller, capital_l), ModalKeyResult::Handled);
    let modal = controller.state().active_modal().unwrap();
    assert_eq!(modal.filter_query, "L");
    assert!(matches!(modal.mode, ModalMode::Select));
}

#[test]
fn tree_selector_ctrl_l_labels_checkpoint() {
    let mut controller = tree_controller("node-42", None);

    let ctrl_l = KeyEvent::new(KeyCode::Char('l'), KeyModifiers::CONTROL);
    assert_eq!(send_modal_event(&mut controller, ctrl_l), ModalKeyResult::Handled);
    assert!(matches!(
        controller.state().active_modal().unwrap().mode,
        ModalMode::Input { .. }
    ));

    for c in ['a', 'b'] {
        send_modal_char(&mut controller, c);
    }

    let res = send_modal_key(&mut controller, KeyCode::Enter);
    assert_eq!(
        res,
        ModalKeyResult::NodeLabelUpdated {
            node_id: "node-42".into(),
            label: "ab".into()
        }
    );
}

fn select_role_option_by_label(session: &ReplSession, label: &str) -> ModalKeyResult {
    let mut controller = crate::repl::test_controller();
    super::super::modal::open_role_model_selector(session, &mut controller, &ModelRole::SMOL);
    let modal = controller.state_mut().active_modal_mut().unwrap();
    modal.selected = modal.options.iter().position(|o| o.label == label).unwrap();
    send_modal_key(&mut controller, KeyCode::Enter)
}

#[test_case("none", &["gpt-x"], "none/gpt-x", ModelRoute::new("none", "gpt-x"); "provider named none")]
#[test_case("claude", &["none"], "claude/none", ModelRoute::new("claude", "none"); "model named none")]
fn role_selector_named_none_routes_select_that_route(provider: &str, models: &[&str], label: &str, route: ModelRoute) {
    let (_dir, mut session) = setup_claude_session();
    session.catalog = crate::repl::interactive::models::catalog_with(provider, models);
    assert_eq!(
        select_role_option_by_label(&session, label),
        ModalKeyResult::RoleModelSelected {
            role: ModelRole::SMOL,
            model: Some(route),
        }
    );
}

// =========================================================================
// Claude Modal Tests
// =========================================================================

fn seed_claude_auth(auth_file: &std::path::Path) -> AuthStore {
    let mut auth_store = AuthStore::load(auth_file).unwrap();
    auth_store
        .set_credential(
            "claude",
            StoredCredential::OAuth {
                access_token: "test-access-token".into(),
                refresh_token: Some("test-refresh-token".into()),
                expires_at_ms: Some((chrono::Utc::now().timestamp() + 3600) * 1000),
                account_id: None,
                account_email: Some("user@example.com".into()),
            },
        )
        .unwrap();
    auth_store
}

fn setup_claude_session() -> (rho_test_support::TestDir, ReplSession) {
    let temp_dir = rho_test_support::TestDir::new();
    let config_dir = temp_dir.to_path_buf();
    let auth_file = config_dir.join("auth.json");
    let auth_store = seed_claude_auth(&auth_file);

    let config = Config {
        sessions_dir: config_dir.join("sessions"),
        config_dir,
        auth_file,
        model: "claude-sonnet-4-6".into(),
        provider: "claude".into(),
        ..Config::default()
    };
    let mut session = ReplSession::new(config, auth_store, None);
    session.catalog =
        crate::repl::interactive::models::catalog_with("claude", &["claude-opus-4-6", "claude-sonnet-4-6"]);
    (temp_dir, session)
}

#[test]
fn model_selector_displays_claude_tag() {
    let (_dir, session) = setup_claude_session();
    let mut controller = crate::repl::test_controller();
    open_model_selector(&session, &mut controller);
    let modal = controller.state().active_modal().unwrap();
    assert_eq!(modal.title, "Select Model");

    let claude_opt = modal
        .options
        .iter()
        .find(|o| o.label == "claude/claude-sonnet-4-6")
        .unwrap();
    assert!(claude_opt.description.as_deref().unwrap().starts_with("claude\t"));

    let rendered = layout(LayoutInput {
        editor: &EditorState::default(),
        modal: Some(modal),
        autocomplete: None,
        footer: &FooterState::default(),
        system_message: None,
        queued_messages: &[],
        widget_lines: &[],
        below_widget_lines: &[],
        terminal_width: 80,
        terminal_height: 24,
        spinner_frame: 0,
        theme: None,
        focused: true,
    });
    assert!(rendered.editor_lines.iter().any(|l| l.contains("[claude]")));
}

#[test]
fn model_selector_selects_claude_model() {
    let (_dir, session) = setup_claude_session();
    let mut controller = crate::repl::test_controller();
    open_model_selector(&session, &mut controller);

    let res = send_modal_key(&mut controller, KeyCode::Enter);
    match res {
        ModalKeyResult::ModelSelected {
            model,
            provider,
            save_as_default,
        } => {
            assert_eq!(
                (model.as_str(), provider.as_str(), save_as_default),
                ("claude/claude-sonnet-4-6", "claude", false)
            );
        }
        _ => panic!("expected ModelSelected"),
    }
}

#[test_case(ModelRole::SMOL; "smol")]
#[test_case(ModelRole::SLOW; "slow")]
#[test_case(ModelRole::GUARD; "guard")]
#[test_case(ModelRole::WIDGET; "widget")]
#[test_case(ModelRole::parse("custom_role").unwrap(); "custom role")]
fn role_model_selector_lifecycle(role: ModelRole) {
    let (_dir, session) = setup_claude_session();
    let mut controller = crate::repl::test_controller();
    super::super::modal::open_role_model_selector(&session, &mut controller, &role);
    let modal = controller.state().active_modal().unwrap();
    assert_eq!(modal.title, format!("Select {} Model", role.title()));
    assert_eq!(modal.options[0].label, "None");
    assert_eq!(send_modal_key(&mut controller, KeyCode::Esc), ModalKeyResult::Handled);
    assert!(controller.state().active_modal().is_none());

    super::super::modal::open_role_model_selector(&session, &mut controller, &role);
    assert_eq!(
        send_modal_key(&mut controller, KeyCode::Enter),
        ModalKeyResult::RoleModelSelected {
            role: role.clone(),
            model: None,
        }
    );

    super::super::modal::open_role_model_selector(&session, &mut controller, &role);
    send_modal_key(&mut controller, KeyCode::Down);
    match send_modal_key(&mut controller, KeyCode::Enter) {
        ModalKeyResult::RoleModelSelected { role: picked, model } => {
            assert_eq!(picked, role);
            assert!(model.is_some());
        }
        other => panic!("expected RoleModelSelected, got {other:?}"),
    }
}

#[tokio::test]
async fn turn_model_switch_applies_claude_model_to_config() {
    let (_dir, session) = setup_claude_session();
    let mut controller = crate::repl::test_controller();
    let mut batch = crate::repl::live::batch::LiveBatch::new();
    let mut config = session.config.clone();
    let renderer = TerminalRenderer::default();

    let input = TurnModelSwitchInput {
        route: rho_harness_core::provider::ModelRoute::new("claude", "claude-opus-4-6"),
        save_as_default: false,
        config: &mut config,
        auth_store: &session.auth_store,
        renderer: &renderer,
        controller: &mut controller,
        batch: &mut batch,
    };

    apply_turn_model_switch(input).await.unwrap();
    assert_eq!(
        (config.model.as_str(), config.provider.as_str()),
        ("claude-opus-4-6", "claude")
    );
}

#[test]
fn search_engine_selector_modal_lifecycle() {
    let temp = rho_test_support::TestDir::new();
    let session = setup_model_selector_session(temp.to_path_buf());
    let mut controller = crate::repl::test_controller();

    super::super::modal::open_search_engine_selector(&session, &mut controller);
    assert_eq!(controller.state().active_modal().unwrap().title, "Select Search Engine");

    assert_eq!(send_modal_key(&mut controller, KeyCode::Down), ModalKeyResult::Handled);
    assert_eq!(controller.state().active_modal().unwrap().selected, 1);

    assert_key_closes_modal(
        controller,
        KeyCode::Enter,
        ModalKeyResult::SearchEngineSelected {
            engine: "duckduckgo".to_string(),
        },
    );
}

#[test]
fn test_repl_model_selection_format() {
    let temp = rho_test_support::TestDir::new();
    let session = setup_model_selector_session(temp.to_path_buf());
    let mut controller = crate::repl::test_controller();

    super::super::modal::open_model_selector(&session, &mut controller);
    let modal = controller.state().active_modal().unwrap();
    assert_eq!(modal.title, "Select Model");

    for opt in &modal.options {
        assert!(
            opt.label.contains('/'),
            "option label must be <provider>/<model>: {}",
            opt.label
        );
    }

    let active_opt = modal
        .options
        .iter()
        .find(|o| o.label == session.config.canonical_model_spec());
    assert!(active_opt.is_some(), "active model option must exist");
    assert!(active_opt.unwrap().description.as_deref().unwrap().contains('✓'));

    let res = send_modal_key(&mut controller, KeyCode::Enter);
    match res {
        super::super::modal::ModalKeyResult::ModelSelected {
            model,
            provider,
            save_as_default,
        } => {
            assert!(
                model.contains('/'),
                "selected model must be in <provider>/<model> format: {model}"
            );
            let route = rho_harness_core::provider::ModelRoute::parse(&model, None, "");
            assert_eq!(route.provider(), provider);
            assert!(!save_as_default);
        }
        other => panic!("expected ModelSelected, got {other:?}"),
    }
}
