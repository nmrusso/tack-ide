use super::*;

fn claude(options: ClaudeLaunchOptions) -> LaunchOptions {
    LaunchOptions::Claude(options)
}

fn codex(options: CodexLaunchOptions) -> LaunchOptions {
    LaunchOptions::Codex(options)
}

#[test]
fn the_defaults_pass_no_flag() {
    for provider in ProviderKind::ALL {
        let options = LaunchOptions::default_for(provider);
        assert_eq!(options.provider(), provider);
        assert!(options.flags().is_empty());
        assert!(!options.is_dangerous());
    }
}

#[test]
fn claude_flags_follow_its_help() {
    let options = claude(ClaudeLaunchOptions {
        permission_mode: ClaudePermissionMode::AcceptEdits,
        model: Some("opus".to_owned()),
        effort: Some(ClaudeEffort::Xhigh),
        extra_args: vec!["--verbose".to_owned()],
    });

    assert_eq!(
        options.flags(),
        [
            "--permission-mode",
            "acceptEdits",
            "--model",
            "opus",
            "--effort",
            "xhigh"
        ]
    );
    assert_eq!(options.extra_args(), ["--verbose"]);
}

#[test]
fn every_claude_permission_mode_but_default_is_a_flag_value() {
    let modes = [
        (ClaudePermissionMode::AcceptEdits, "acceptEdits"),
        (ClaudePermissionMode::Plan, "plan"),
        (ClaudePermissionMode::Auto, "auto"),
        (ClaudePermissionMode::DontAsk, "dontAsk"),
        (ClaudePermissionMode::BypassPermissions, "bypassPermissions"),
    ];
    for (mode, value) in modes {
        assert_eq!(mode.flag_value(), Some(value));
    }
    assert_eq!(ClaudePermissionMode::Default.flag_value(), None);
}

#[test]
fn codex_flags_follow_its_help() {
    let options = codex(CodexLaunchOptions {
        sandbox: Some(CodexSandbox::WorkspaceWrite),
        approval: Some(CodexApproval::OnRequest),
        model: Some("gpt-5".to_owned()),
        ..CodexLaunchOptions::default()
    });

    assert_eq!(
        options.flags(),
        ["-s", "workspace-write", "-a", "on-request", "-m", "gpt-5"]
    );
}

#[test]
fn the_codex_bypass_replaces_sandbox_and_approval() {
    let options = codex(CodexLaunchOptions {
        sandbox: Some(CodexSandbox::ReadOnly),
        approval: Some(CodexApproval::Never),
        bypass_approvals_and_sandbox: true,
        ..CodexLaunchOptions::default()
    });

    assert_eq!(
        options.flags(),
        ["--dangerously-bypass-approvals-and-sandbox"]
    );
    assert!(options.is_dangerous());
}

#[test]
fn bypassing_permissions_or_the_sandbox_is_dangerous() {
    assert!(
        claude(ClaudeLaunchOptions {
            permission_mode: ClaudePermissionMode::BypassPermissions,
            ..ClaudeLaunchOptions::default()
        })
        .is_dangerous()
    );
    assert!(
        codex(CodexLaunchOptions {
            sandbox: Some(CodexSandbox::DangerFullAccess),
            ..CodexLaunchOptions::default()
        })
        .is_dangerous()
    );
    assert!(
        !claude(ClaudeLaunchOptions {
            permission_mode: ClaudePermissionMode::DontAsk,
            ..ClaudeLaunchOptions::default()
        })
        .is_dangerous()
    );
}

#[test]
fn a_blank_model_is_none_and_a_model_is_trimmed() {
    let options = claude(ClaudeLaunchOptions {
        model: Some("  sonnet ".to_owned()),
        ..ClaudeLaunchOptions::default()
    })
    .validated()
    .expect("valid");
    assert_eq!(options.flags(), ["--model", "sonnet"]);

    let blank = codex(CodexLaunchOptions {
        model: Some("   ".to_owned()),
        ..CodexLaunchOptions::default()
    })
    .validated()
    .expect("valid");
    assert!(blank.flags().is_empty());
}

#[test]
fn a_model_that_looks_like_a_flag_or_is_too_long_is_refused() {
    for model in ["--dangerously-skip-permissions", "a\nb", &"m".repeat(101)] {
        let result = claude(ClaudeLaunchOptions {
            model: Some(model.to_owned()),
            ..ClaudeLaunchOptions::default()
        })
        .validated();
        assert!(
            matches!(result, Err(ProviderError::InvalidLaunchOptions(_))),
            "{model:?}"
        );
    }
}

#[test]
fn extra_args_are_capped_and_never_contain_nul_or_nothing() {
    let with = |args: Vec<String>| {
        codex(CodexLaunchOptions {
            extra_args: args,
            ..CodexLaunchOptions::default()
        })
        .validated()
    };
    assert!(with(vec!["--search".to_owned(), "a b; rm -rf /".to_owned()]).is_ok());
    for refused in [
        vec!["a\0b".to_owned()],
        vec![String::new()],
        vec!["x".repeat(1_001)],
        vec!["x".to_owned(); 33],
    ] {
        assert!(
            matches!(with(refused), Err(ProviderError::InvalidLaunchOptions(_))),
            "refused"
        );
    }
}

fn claude_extras(args: &[&str]) -> LaunchOptions {
    claude(ClaudeLaunchOptions {
        extra_args: args.iter().map(|arg| (*arg).to_owned()).collect(),
        ..ClaudeLaunchOptions::default()
    })
}

fn codex_extras(args: &[&str]) -> LaunchOptions {
    codex(CodexLaunchOptions {
        extra_args: args.iter().map(|arg| (*arg).to_owned()).collect(),
        ..CodexLaunchOptions::default()
    })
}

#[test]
fn claude_extras_that_repeat_the_apps_own_flags_are_refused() {
    for args in [
        &["--session-id", "0f0e0d0c-0b0a-0908-0706-050403020100"][..],
        &["--session-id=0f0e0d0c-0b0a-0908-0706-050403020100"],
        &["--resume", "abc"],
        &["--resume=abc"],
        &["-r"],
        &["-rabc"],
        &["--continue"],
        &["-c"],
        &["--fork-session"],
        &["--settings", "{}"],
        &["--settings={}"],
        &["--name", "x"],
        &["-n", "x"],
        &["--verbose", "--settings", "/tmp/s.json"],
    ] {
        assert!(
            matches!(
                claude_extras(args).validated(),
                Err(ProviderError::ReservedLaunchArgument(_))
            ),
            "{args:?}"
        );
    }
}

#[test]
fn codex_extras_that_repeat_the_apps_own_flags_are_refused() {
    for args in [
        &["-c", "notify=[\"x\"]"][..],
        &["-c", " notify = []"],
        &["--config", "notify=[]"],
        &["--config=notify=[]"],
        &["-cnotify=[]"],
        &["-c=notify=[]"],
        &["-c", "notify.x=1"],
        &["resume"],
        &["--last"],
    ] {
        assert!(
            matches!(
                codex_extras(args).validated(),
                Err(ProviderError::ReservedLaunchArgument(_))
            ),
            "{args:?}"
        );
    }
}

#[test]
fn extras_that_do_not_touch_the_apps_flags_are_accepted() {
    assert!(
        claude_extras(&[
            "--verbose",
            "--add-dir",
            "/tmp/x",
            "--settings-file-like",
            "-p"
        ])
        .validated()
        .is_ok()
    );
    assert!(
        codex_extras(&["-c", "model_reasoning_effort=high", "--search", "notify"])
            .validated()
            .is_ok()
    );
}

#[test]
fn dangerous_flags_among_the_extras_make_the_launch_dangerous() {
    for args in [
        &["--dangerously-skip-permissions"][..],
        &["--permission-mode", "bypassPermissions"],
        &["--permission-mode=bypassPermissions"],
    ] {
        assert!(claude_extras(args).is_dangerous(), "{args:?}");
    }
    for args in [
        &["--dangerously-bypass-approvals-and-sandbox"][..],
        &["-s", "danger-full-access"],
        &["--sandbox", "danger-full-access"],
        &["--sandbox=danger-full-access"],
        &["-s=danger-full-access"],
        &["-sdanger-full-access"],
    ] {
        assert!(codex_extras(args).is_dangerous(), "{args:?}");
    }
    for (options, why) in [
        (claude_extras(&["--permission-mode", "plan"]), "plan"),
        (claude_extras(&["bypassPermissions"]), "a bare value"),
        (codex_extras(&["-s", "workspace-write"]), "a sandbox"),
        (
            claude_extras(&["--dangerously-bypass-approvals-and-sandbox"]),
            "another provider's flag",
        ),
    ] {
        assert!(!options.is_dangerous(), "{why}");
    }
}

#[test]
fn a_codex_config_override_of_the_sandbox_to_full_access_is_dangerous() {
    for args in [
        &["-c", "sandbox_mode=danger-full-access"][..],
        &["-c", "sandbox_mode=\"danger-full-access\""],
        &["-c", "sandbox_mode='danger-full-access'"],
        &["-c", " sandbox_mode = \"danger-full-access\" "],
        &["--config", "sandbox_mode=danger-full-access"],
        &["--config=sandbox_mode=danger-full-access"],
        &["-c=sandbox_mode=danger-full-access"],
        &["-csandbox_mode=danger-full-access"],
        &["--search", "-c", "sandbox_mode=\"danger-full-access\""],
    ] {
        assert!(codex_extras(args).is_dangerous(), "{args:?}");
    }
    for (args, why) in [
        (
            &["-c", "sandbox_mode=workspace-write"][..],
            "another sandbox",
        ),
        (
            &["-c", "sandbox_mode=\"danger-full-access'"],
            "unmatched quotes",
        ),
        (&["-c", "approval_policy=never"], "approvals alone"),
        (&["-c", "sandbox_mode.x=danger-full-access"], "another key"),
        (&["sandbox_mode=danger-full-access"], "not an override"),
        (&["-c"], "no value"),
    ] {
        assert!(!codex_extras(args).is_dangerous(), "{why}: {args:?}");
    }
    assert!(
        !claude_extras(&["-c", "sandbox_mode=danger-full-access"]).is_dangerous(),
        "Claude's -c is --continue"
    );
}
