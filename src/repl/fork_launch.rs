use std::path::Path;

use crate::repl::commands::types::ForkTarget;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForkLaunchPlan {
    pub program: String,
    pub args: Vec<String>,
    pub label: &'static str,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MuxEnv {
    pub tmux: Option<String>,
    pub zellij: Option<String>,
    pub term_program: Option<String>,
    pub kitty_window_id: Option<String>,
    pub wezterm_pane: Option<String>,
    pub ghostty_resources_dir: Option<String>,
    pub is_macos: bool,
}

fn non_empty_env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

impl MuxEnv {
    pub fn from_process() -> Self {
        Self {
            tmux: non_empty_env("TMUX"),
            zellij: non_empty_env("ZELLIJ"),
            term_program: non_empty_env("TERM_PROGRAM"),
            kitty_window_id: non_empty_env("KITTY_WINDOW_ID"),
            wezterm_pane: non_empty_env("WEZTERM_PANE"),
            ghostty_resources_dir: non_empty_env("GHOSTTY_RESOURCES_DIR"),
            is_macos: cfg!(target_os = "macos"),
        }
    }
}

fn unsupported_fork_message(session_id: &str) -> String {
    format!(
        "Forked session {session_id}, but no supported multiplexer or terminal was detected. \
         `/fork <target>` requires tmux, Zellij, WezTerm, Kitty, or macOS Terminal/iTerm2. \
         Resume manually with: rho --resume {session_id}"
    )
}

struct ResumeCommand<'a> {
    exe: &'a Path,
    session_id: &'a str,
    cwd: &'a Path,
}

impl ResumeCommand<'_> {
    fn launch_plan(
        &self,
        program: &str,
        mut args: Vec<String>,
        cwd_flag: &str,
        separator: bool,
        label: &'static str,
    ) -> ForkLaunchPlan {
        args.push(cwd_flag.to_string());
        args.push(self.cwd.to_string_lossy().into_owned());
        if separator {
            args.push("--".to_string());
        }
        args.push(self.exe.to_string_lossy().into_owned());
        args.push("--resume".to_string());
        args.push(self.session_id.to_string());
        ForkLaunchPlan {
            program: program.to_string(),
            args,
            label,
        }
    }
}

fn tmux_plan(target: ForkTarget, resume: &ResumeCommand<'_>) -> ForkLaunchPlan {
    let (subcmd, split_flag, label) = match target {
        ForkTarget::Pane => ("split-window", Some("-h"), "tmux pane"),
        ForkTarget::HSplit => ("split-window", Some("-h"), "tmux hsplit"),
        ForkTarget::VSplit => ("split-window", Some("-v"), "tmux vsplit"),
        ForkTarget::Window => ("new-window", None, "tmux window"),
        ForkTarget::Tab => ("new-window", None, "tmux tab"),
    };
    let mut args = vec![subcmd.to_string()];
    args.extend(split_flag.map(str::to_string));
    resume.launch_plan("tmux", args, "-c", true, label)
}

fn zellij_plan(target: ForkTarget, resume: &ResumeCommand<'_>) -> ForkLaunchPlan {
    let (action, direction, label) = match target {
        ForkTarget::Pane => ("new-pane", None, "Zellij pane"),
        ForkTarget::HSplit => ("new-pane", Some("right"), "Zellij hsplit"),
        ForkTarget::VSplit => ("new-pane", Some("down"), "Zellij vsplit"),
        ForkTarget::Window => ("new-tab", None, "Zellij window"),
        ForkTarget::Tab => ("new-tab", None, "Zellij tab"),
    };
    let mut args = vec!["action".to_string(), action.to_string()];
    if let Some(dir) = direction {
        args.push("--direction".to_string());
        args.push(dir.to_string());
    }
    resume.launch_plan("zellij", args, "--cwd", true, label)
}

fn wezterm_plan(target: ForkTarget, resume: &ResumeCommand<'_>) -> ForkLaunchPlan {
    let (subcmd, dir_flag, label) = match target {
        ForkTarget::Pane => ("split-pane", None, "WezTerm pane"),
        ForkTarget::HSplit => ("split-pane", Some("--right"), "WezTerm hsplit"),
        ForkTarget::VSplit => ("split-pane", Some("--bottom"), "WezTerm vsplit"),
        ForkTarget::Window => ("spawn", None, "WezTerm window"),
        ForkTarget::Tab => ("spawn", None, "WezTerm tab"),
    };
    let mut args = vec!["cli".to_string(), subcmd.to_string()];
    args.extend(dir_flag.map(str::to_string));
    resume.launch_plan("wezterm", args, "--cwd", true, label)
}

fn kitty_plan(target: ForkTarget, resume: &ResumeCommand<'_>) -> ForkLaunchPlan {
    let (launch_type, label) = match target {
        ForkTarget::Window | ForkTarget::Tab => ("--type=tab", "Kitty tab"),
        ForkTarget::Pane | ForkTarget::HSplit | ForkTarget::VSplit => ("--type=window", "Kitty pane"),
    };
    let args = vec!["@".to_string(), "launch".to_string(), launch_type.to_string()];
    resume.launch_plan("kitten", args, "--cwd", false, label)
}

fn shell_quote(raw: &str) -> String {
    let escaped = raw.replace('\'', "'\\''");
    format!("'{escaped}'")
}

fn applescript_escape(raw: &str) -> String {
    raw.replace('\\', "\\\\").replace('"', "\\\"")
}

fn iterm_plan(target: ForkTarget, shell_cmd: &str) -> ForkLaunchPlan {
    let escaped = applescript_escape(shell_cmd);
    let (action, label) = match target {
        ForkTarget::Window => ("create window", "iTerm2 window"),
        ForkTarget::Tab => ("tell current window to create tab", "iTerm2 tab"),
        ForkTarget::Pane | ForkTarget::HSplit => (
            "tell current session of current window to split vertically",
            "iTerm2 split",
        ),
        ForkTarget::VSplit => (
            "tell current session of current window to split horizontally",
            "iTerm2 vsplit",
        ),
    };
    let script = format!("tell application \"iTerm\" to {action} with default profile command \"{escaped}\"");
    ForkLaunchPlan {
        program: "osascript".to_string(),
        args: vec!["-e".to_string(), script],
        label,
    }
}

fn apple_terminal_plan(shell_cmd: &str) -> ForkLaunchPlan {
    let escaped = applescript_escape(shell_cmd);
    let script = format!("tell application \"Terminal\" to do script \"{escaped}\"");
    ForkLaunchPlan {
        program: "osascript".to_string(),
        args: vec!["-e".to_string(), script],
        label: "Terminal.app",
    }
}

fn macos_plan(
    target: ForkTarget,
    exe: &Path,
    session_id: &str,
    cwd: &Path,
    env: &MuxEnv,
) -> Result<ForkLaunchPlan, String> {
    let shell_cmd = format!(
        "cd {} && {} --resume {}",
        shell_quote(&cwd.to_string_lossy()),
        shell_quote(&exe.to_string_lossy()),
        shell_quote(session_id)
    );
    match env.term_program.as_deref() {
        Some("iTerm.app") => Ok(iterm_plan(target, &shell_cmd)),
        Some("Apple_Terminal") => Ok(apple_terminal_plan(&shell_cmd)),
        _ if env.ghostty_resources_dir.is_some() || env.term_program.as_deref() == Some("ghostty") => Err(format!(
            "Forked session {session_id}, but Ghostty does not support remote pane/tab spawning. \
             Resume manually with: rho --resume {session_id}"
        )),
        _ => Err(unsupported_fork_message(session_id)),
    }
}

pub fn build_fork_launch_plan(
    target: ForkTarget,
    exe: &Path,
    session_id: &str,
    cwd: &Path,
    env: &MuxEnv,
) -> Result<ForkLaunchPlan, String> {
    let resume = ResumeCommand { exe, session_id, cwd };
    if env.tmux.is_some() {
        return Ok(tmux_plan(target, &resume));
    }
    if env.zellij.is_some() {
        return Ok(zellij_plan(target, &resume));
    }
    if env.wezterm_pane.is_some() || env.term_program.as_deref() == Some("WezTerm") {
        return Ok(wezterm_plan(target, &resume));
    }
    if env.kitty_window_id.is_some() || env.term_program.as_deref() == Some("kitty") {
        return Ok(kitty_plan(target, &resume));
    }
    if env.is_macos {
        return macos_plan(target, exe, session_id, cwd, env);
    }
    Err(unsupported_fork_message(session_id))
}

pub fn spawn_forked_session(target: ForkTarget, session_id: &str, cwd: &Path) -> Result<&'static str, String> {
    let exe = std::env::current_exe().map_err(|err| {
        format!(
            "Forked session {session_id}, but failed to resolve current executable: {err}. \
             Resume manually with: rho --resume {session_id}"
        )
    })?;
    let env = MuxEnv::from_process();
    let plan = build_fork_launch_plan(target, &exe, session_id, cwd, &env)?;
    let status = std::process::Command::new(&plan.program)
        .args(&plan.args)
        .status()
        .map_err(|err| {
            format!(
                "Forked session {session_id}, but failed to launch {} ({}): {err}. \
                 Resume manually with: rho --resume {session_id}",
                plan.label, plan.program
            )
        })?;
    if !status.success() {
        return Err(format!(
            "Forked session {session_id}, but {} exited with {status}. \
             Resume manually with: rho --resume {session_id}",
            plan.label
        ));
    }
    Ok(plan.label)
}

pub fn fork_status_message(session_id: &str, target: Option<ForkTarget>, fallback_cwd: &Path) -> String {
    let Some(target) = target else {
        return format!("Forked session: {session_id}");
    };
    let cwd = std::env::current_dir().unwrap_or_else(|_| fallback_cwd.to_path_buf());
    match spawn_forked_session(target, session_id, &cwd) {
        Ok(label) => format!("Forked session {session_id} in {label}"),
        Err(err) => err,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_case::test_case;

    const CWD: &str = "/tmp/my workspace";

    fn launch_plan(target: ForkTarget, session_id: &str, env: &MuxEnv) -> Result<ForkLaunchPlan, String> {
        build_fork_launch_plan(target, Path::new("/usr/local/bin/rho"), session_id, Path::new(CWD), env)
    }

    fn resume_argv(prefix: &[&str], session_id: &str) -> Vec<String> {
        prefix
            .iter()
            .copied()
            .chain(["--", "/usr/local/bin/rho", "--resume", session_id])
            .map(String::from)
            .collect()
    }

    fn tmux_env() -> MuxEnv {
        MuxEnv {
            tmux: Some("/tmp/tmux-1000/default,123,0".into()),
            wezterm_pane: Some("1".into()),
            ..MuxEnv::default()
        }
    }

    fn zellij_env() -> MuxEnv {
        MuxEnv {
            zellij: Some("0".into()),
            ..MuxEnv::default()
        }
    }

    fn wezterm_pane_env() -> MuxEnv {
        MuxEnv {
            wezterm_pane: Some("42".into()),
            ..MuxEnv::default()
        }
    }

    fn wezterm_term_env() -> MuxEnv {
        MuxEnv {
            term_program: Some("WezTerm".into()),
            ..MuxEnv::default()
        }
    }

    #[test_case(tmux_env(), ForkTarget::Pane, "tmux", &["split-window", "-h", "-c", CWD]; "tmux pane")]
    #[test_case(tmux_env(), ForkTarget::HSplit, "tmux", &["split-window", "-h", "-c", CWD]; "tmux hsplit")]
    #[test_case(tmux_env(), ForkTarget::VSplit, "tmux", &["split-window", "-v", "-c", CWD]; "tmux vsplit")]
    #[test_case(tmux_env(), ForkTarget::Window, "tmux", &["new-window", "-c", CWD]; "tmux window")]
    #[test_case(tmux_env(), ForkTarget::Tab, "tmux", &["new-window", "-c", CWD]; "tmux tab")]
    #[test_case(zellij_env(), ForkTarget::Pane, "zellij", &["action", "new-pane", "--cwd", CWD]; "zellij pane")]
    #[test_case(
        zellij_env(),
        ForkTarget::HSplit,
        "zellij",
        &["action", "new-pane", "--direction", "right", "--cwd", CWD];
        "zellij hsplit"
    )]
    #[test_case(
        zellij_env(),
        ForkTarget::VSplit,
        "zellij",
        &["action", "new-pane", "--direction", "down", "--cwd", CWD];
        "zellij vsplit"
    )]
    #[test_case(zellij_env(), ForkTarget::Tab, "zellij", &["action", "new-tab", "--cwd", CWD]; "zellij tab")]
    #[test_case(wezterm_pane_env(), ForkTarget::Pane, "wezterm", &["cli", "split-pane", "--cwd", CWD]; "wezterm pane")]
    #[test_case(
        wezterm_pane_env(),
        ForkTarget::HSplit,
        "wezterm",
        &["cli", "split-pane", "--right", "--cwd", CWD];
        "wezterm hsplit"
    )]
    #[test_case(
        wezterm_pane_env(),
        ForkTarget::VSplit,
        "wezterm",
        &["cli", "split-pane", "--bottom", "--cwd", CWD];
        "wezterm vsplit"
    )]
    #[test_case(wezterm_term_env(), ForkTarget::Tab, "wezterm", &["cli", "spawn", "--cwd", CWD]; "wezterm tab via term program")]
    fn multiplexer_launch_plan_resumes_the_session(env: MuxEnv, target: ForkTarget, program: &str, prefix: &[&str]) {
        let plan = launch_plan(target, "s1", &env).unwrap();
        assert_eq!(plan.program, program);
        assert_eq!(plan.args, resume_argv(prefix, "s1"));
    }

    #[test]
    fn kitty_launch_plans_work_via_window_id_or_term_program() {
        let env = MuxEnv {
            kitty_window_id: Some("7".into()),
            ..MuxEnv::default()
        };
        let tab = launch_plan(ForkTarget::Tab, "s4", &env).unwrap();
        assert_eq!(tab.program, "kitten");
        assert_eq!(
            tab.args,
            [
                "@",
                "launch",
                "--type=tab",
                "--cwd",
                CWD,
                "/usr/local/bin/rho",
                "--resume",
                "s4"
            ]
        );

        let env_term = MuxEnv {
            term_program: Some("kitty".into()),
            ..MuxEnv::default()
        };
        let pane = launch_plan(ForkTarget::Pane, "s4", &env_term).unwrap();
        assert_eq!(pane.args[0..3], ["@", "launch", "--type=window"]);
    }

    fn macos_terminal_env(term_program: &str) -> MuxEnv {
        MuxEnv {
            is_macos: true,
            term_program: Some(term_program.into()),
            ..MuxEnv::default()
        }
    }

    fn ghostty_env() -> MuxEnv {
        MuxEnv {
            is_macos: true,
            ghostty_resources_dir: Some("/Applications/Ghostty.app/Contents/Resources".into()),
            ..MuxEnv::default()
        }
    }

    #[test_case(
        "iTerm.app",
        ForkTarget::Tab,
        &["create tab with default profile command", "'/usr/local/bin/rho' --resume 's5'"];
        "iterm tab"
    )]
    #[test_case("Apple_Terminal", ForkTarget::Window, &["tell application \"Terminal\" to do script"]; "terminal window")]
    fn macos_iterm_and_terminal_launch_plans_use_osascript(
        term_program: &str,
        target: ForkTarget,
        script_parts: &[&str],
    ) {
        let plan = launch_plan(target, "s5", &macos_terminal_env(term_program)).unwrap();
        assert_eq!(plan.program, "osascript");
        assert_eq!(plan.args[0], "-e");
        for part in script_parts {
            assert!(plan.args[1].contains(part), "{part}");
        }
    }

    #[test_case(MuxEnv::default(), ForkTarget::Pane, "sess-99", &["tmux", "Zellij"]; "unsupported")]
    #[test_case(ghostty_env(), ForkTarget::Tab, "sess-100", &["Ghostty"]; "ghostty")]
    fn unsupported_and_ghostty_envs_return_actionable_errors_with_resume_hint(
        env: MuxEnv,
        target: ForkTarget,
        session_id: &str,
        hints: &[&str],
    ) {
        let err = launch_plan(target, session_id, &env).unwrap_err();
        for hint in hints {
            assert!(err.contains(hint), "{hint}");
        }
        assert!(err.contains(&format!("rho --resume {session_id}")));
    }
}
