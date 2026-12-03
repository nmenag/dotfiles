use mena::planner::plan::InstallPlan;
use mena::system::detector::SystemInfo;

#[test]
fn test_summary_matches_plan() {
    let system = SystemInfo::detect();
    let selected = vec![
        "brave".to_string(),
        "vscode".to_string(),
        "claude".to_string(),
        "skills".to_string(),
    ];

    let plan = InstallPlan::build(&selected, &system);
    let summary_raw = plan.render_summary();
    let summary = console::strip_ansi_codes(&summary_raw);

    // Verify all tool names appear in the summary
    assert!(summary.contains("Brave Browser"), "Summary must contain Brave Browser");
    assert!(summary.contains("Visual Studio Code"), "Summary must contain Visual Studio Code");
    assert!(summary.contains("Claude Code"), "Summary must contain Claude Code");
    assert!(summary.contains("Skills CLI"), "Summary must contain Skills CLI");

    // Verify sections exist in the summary
    assert!(summary.contains("PRE-INSTALLATION SUMMARY"), "Must have summary header");
    assert!(summary.contains("Planned Actions"), "Must have planned actions breakdown");

    // Action count should be reflected in summary
    assert!(
        summary.contains(&format!("4. Planned Actions: ({})", plan.actions.len())),
        "Summary action count must match plan action count. Summary was:\n{}",
        summary
    );
}

#[test]
fn test_dependency_resolution() {
    let system = SystemInfo::detect();
    // ASDF depends on git, curl, build-essential
    let selected = vec!["asdf".to_string()];
    let plan = InstallPlan::build(&selected, &system);

    assert!(!plan.actions.is_empty(), "Plan for asdf must not be empty");

    let action_tool_ids: Vec<&str> = plan.actions.iter().map(|a| a.tool_id.as_str()).collect();
    assert!(action_tool_ids.contains(&"asdf"), "Plan must include asdf");

    // If git, curl or build-essential are missing on a minimal system, they would be added.
    // In all cases, plan.selected_tools must contain asdf
    assert_eq!(plan.selected_tools[0].tool.id, "asdf");
}

#[test]
fn test_mise_matches_asdf_dependencies_and_always_runs_in_install() {
    use mena::catalog::registry::find_tool;
    use mena::commands::handle_install;

    let system = SystemInfo::detect();
    let asdf = find_tool("asdf").expect("asdf must exist");
    let mise = find_tool("mise").expect("mise must exist");

    assert_eq!(
        mise.dependencies, asdf.dependencies,
        "Mise and ASDF must share the same prerequisite build dependencies"
    );

    let plan = InstallPlan::build(&["mise".to_string()], &system);
    assert!(!plan.actions.is_empty(), "Plan for mise must not be empty");
    assert!(
        plan.actions.iter().any(|a| a.tool_id == "mise"),
        "Plan must include mise action"
    );

    // `mena install mise --dry-run` must always execute its plan to configure all
    // languages in scripts/version-managers/plugins.sh even if `mise` binary exists.
    let res = handle_install(Some("mise".to_string()), true, false, &system);
    assert!(res.is_ok(), "mena install mise --dry-run should succeed");
}

#[test]
fn test_arch_planner_skips_snapd_and_maps_system_packages() {
    use mena::system::detector::OsFamily;

    let omarchy = SystemInfo::for_test(OsFamily::Arch, true);

    // 1. Direct selection of snapd on Arch produces 0 actions + 1 warning
    let snap_plan = InstallPlan::build(&["snapd".to_string()], &omarchy);
    assert!(snap_plan.actions.is_empty(), "snapd must produce zero actions on Arch");
    assert!(
        snap_plan.warnings.iter().any(|w| w.contains("not supported")),
        "snapd on Arch must emit an unsupported warning; got {:?}",
        snap_plan.warnings
    );

    // 2. Selecting ghostty or postman on Arch must NOT pull snapd as a dependency
    let app_plan = InstallPlan::build(&["ghostty".to_string(), "postman".to_string()], &omarchy);
    let action_ids: Vec<&str> = app_plan.actions.iter().map(|a| a.tool_id.as_str()).collect();
    assert!(!action_ids.contains(&"snapd"), "snapd must not be queued on Arch");
    assert!(action_ids.contains(&"ghostty"));
    assert!(action_ids.contains(&"postman"));

    // 3. build-essential maps to base-devel on Arch without APT warnings
    let build_plan = InstallPlan::build(&["build-essential".to_string()], &omarchy);
    assert_eq!(build_plan.actions.len(), 1);
    assert!(
        build_plan.warnings.is_empty(),
        "build-essential on Arch should produce no warnings; got {:?}",
        build_plan.warnings
    );
    if build_plan.actions[0].action_type == mena::planner::plan::ActionType::InstallFresh {
        assert!(
            build_plan.actions[0].summary.contains("base-devel"),
            "Install summary must reference base-devel on Arch: {}",
            build_plan.actions[0].summary
        );
    }
}
