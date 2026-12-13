use mena::catalog::model::Category;
use mena::catalog::registry::{all_tools, find_tool, tools_by_category};

#[test]
fn test_catalog_completeness() {
    let tools = all_tools();
    assert!(!tools.is_empty(), "Catalog must not be empty");

    // Ensure every category has at least one registered tool
    for cat in Category::all() {
        let in_cat = tools_by_category(*cat);
        assert!(
            !in_cat.is_empty(),
            "Category '{}' must have registered tools in catalog",
            cat.display_name()
        );
    }

    // Ensure specific core tools exist
    assert!(find_tool("brave").is_some(), "Brave must be in catalog");
    assert!(find_tool("chrome").is_some(), "Chrome must be in catalog");
    assert!(find_tool("cursor").is_some(), "Cursor must be in catalog");
    assert_eq!(find_tool("cursor").unwrap().category, Category::DevUtilities);
    assert!(find_tool("cosmic-term").is_some(), "COSMIC Terminal must be in catalog");
    assert_eq!(find_tool("cosmic-term").unwrap().category, Category::Terminals);
    assert!(find_tool("ghostty").is_some(), "Ghostty must be in catalog");
    assert_eq!(find_tool("ghostty").unwrap().category, Category::Terminals);
    assert!(find_tool("firefox").is_none(), "Firefox should not be in catalog");
    assert!(find_tool("claude").is_some(), "Claude must be in catalog");
    assert!(find_tool("opencode").is_some(), "OpenCode must be in catalog");
    assert!(find_tool("codex").is_some(), "Codex must be in catalog");
    assert!(find_tool("kilo").is_some(), "Kilo must be in catalog");
    assert!(find_tool("agy").is_some(), "Agy must be in catalog");
    assert!(find_tool("pi").is_some(), "Pi must be in catalog");
    assert!(find_tool("skills").is_some(), "skills CLI must be in catalog");
    assert!(find_tool("orca").is_some(), "Orca must be in catalog");
    assert!(find_tool("pgadmin").is_some(), "pgAdmin must be in catalog");
    assert!(find_tool("mongocompass").is_some(), "MongoCompass must be in catalog");
    assert!(find_tool("dbgate").is_some(), "DbGate must be in catalog");
    assert_eq!(find_tool("dbgate").unwrap().category, Category::Databases);
    assert!(find_tool("dbeaver").is_some(), "DBeaver must be in catalog");
    assert_eq!(find_tool("dbeaver").unwrap().category, Category::Databases);
    assert_eq!(find_tool("pgadmin").unwrap().category, Category::Databases);
    assert_eq!(find_tool("mongocompass").unwrap().category, Category::Databases);
    assert!(find_tool("asdf").is_some(), "ASDF must be in catalog");
    assert_eq!(find_tool("asdf").unwrap().category, Category::VersionManagers);
    assert!(find_tool("mise").is_some(), "Mise must be in catalog");
    assert_eq!(find_tool("mise").unwrap().category, Category::VersionManagers);
    assert!(find_tool("git").is_some(), "Git must be in catalog");
    assert_eq!(find_tool("git").unwrap().category, Category::CliTools);
    assert!(find_tool("docker").is_some(), "Docker must be in catalog");
    assert_eq!(find_tool("docker").unwrap().category, Category::CliTools);
    assert!(find_tool("ohmyzsh").is_some(), "Oh My Zsh must be in catalog");
    assert_eq!(find_tool("ohmyzsh").unwrap().category, Category::CliTools);
    assert!(find_tool("gh").is_some(), "GitHub CLI must be in catalog");
    assert_eq!(find_tool("gh").unwrap().category, Category::CliTools);
    assert!(find_tool("github-ssh").is_some(), "GitHub SSH must be in catalog");
    assert_eq!(find_tool("github-ssh").unwrap().category, Category::CliTools);
    assert!(find_tool("shell-dotfiles").is_some(), "Shell dotfiles must be in catalog");
    assert_eq!(find_tool("shell-dotfiles").unwrap().category, Category::CliTools);

    // Desktop programs
    assert!(find_tool("bleachbit").is_some(), "BleachBit must be in catalog");
    assert_eq!(find_tool("bleachbit").unwrap().category, Category::Programs);
    assert!(find_tool("flameshot").is_some(), "Flameshot must be in catalog");
    assert_eq!(find_tool("flameshot").unwrap().category, Category::Programs);
    assert!(find_tool("vlc").is_some(), "VLC must be in catalog");
    assert_eq!(find_tool("vlc").unwrap().category, Category::Programs);
    assert!(find_tool("obsidian").is_some(), "Obsidian must be in catalog");
    assert_eq!(find_tool("obsidian").unwrap().category, Category::Programs);
    assert!(find_tool("stacer").is_some(), "Stacer must be in catalog");
    assert_eq!(find_tool("stacer").unwrap().category, Category::Programs);

    // API clients
    assert!(find_tool("postman").is_some(), "Postman must be in catalog");
    assert_eq!(find_tool("postman").unwrap().category, Category::ApiClients);
    assert!(find_tool("bruno").is_some(), "Bruno must be in catalog");
    assert_eq!(find_tool("bruno").unwrap().category, Category::ApiClients);
}

#[test]
fn test_wizard_categories_excludes_core_cli() {
    let wizard_cats = Category::wizard_categories();
    assert!(
        !wizard_cats.contains(&Category::CliTools),
        "Wizard categories must not contain CliTools (core tools are mandatory/auto-installed)"
    );
    assert!(
        wizard_cats.contains(&Category::Programs),
        "Wizard categories must contain Programs"
    );
    assert!(Category::CliTools.is_core());
    assert!(!Category::Programs.is_core());
    assert!(!Category::Browsers.is_core());
}

#[test]
fn test_category_filtering() {
    let browsers = tools_by_category(Category::Browsers);
    assert!(!browsers.is_empty(), "Browsers category must not be empty");
    for tool in browsers {
        assert_eq!(tool.category, Category::Browsers);
    }

    let ai_tools = tools_by_category(Category::AiAssistants);
    assert!(ai_tools.len() >= 6, "Must have at least 6 AI tools registered");
    for tool in ai_tools {
        assert_eq!(tool.category, Category::AiAssistants);
    }

    let db_tools = tools_by_category(Category::Databases);
    assert_eq!(db_tools.len(), 4, "Must have exactly 4 database tools registered");
    for tool in &db_tools {
        assert_eq!(tool.category, Category::Databases);
    }
    let db_ids: Vec<&str> = db_tools.iter().map(|t| t.id).collect();
    assert!(db_ids.contains(&"pgadmin"));
    assert!(db_ids.contains(&"mongocompass"));
    assert!(db_ids.contains(&"dbgate"));
    assert!(db_ids.contains(&"dbeaver"));

    let api_tools = tools_by_category(Category::ApiClients);
    assert_eq!(api_tools.len(), 2, "Must have exactly 2 API tools registered");
    for tool in &api_tools {
        assert_eq!(tool.category, Category::ApiClients);
    }
    let api_ids: Vec<&str> = api_tools.iter().map(|t| t.id).collect();
    assert!(api_ids.contains(&"postman"));
    assert!(api_ids.contains(&"bruno"));
}

#[test]
fn test_find_tool_case_insensitivity() {
    assert!(find_tool("brave").is_some());
    assert!(find_tool("BRAVE").is_some());
    assert!(find_tool("Brave").is_some());
    assert!(find_tool("nonexistent_tool_xyz").is_none());
}

#[test]
fn test_install_core_cli_parsing() {
    use clap::Parser;
    use mena::cli::{Cli, Commands};

    let parsed = Cli::try_parse_from(["mena", "install", "core"]).expect("Should parse 'mena install core'");
    match parsed.command {
        Some(Commands::Install { category, core, dry_run, yes }) => {
            assert_eq!(category.as_deref(), Some("core"));
            assert!(!core);
            assert!(!dry_run);
            assert!(!yes);
        }
        _ => panic!("Expected Commands::Install with category 'core'"),
    }

    let parsed_dry = Cli::try_parse_from(["mena", "install", "core", "--dry-run"]).expect("Should parse 'mena install core --dry-run'");
    match parsed_dry.command {
        Some(Commands::Install { category, dry_run, .. }) => {
            assert_eq!(category.as_deref(), Some("core"));
            assert!(dry_run);
        }
        _ => panic!("Expected Commands::Install with dry_run true"),
    }
}

#[test]
fn test_install_unknown_target_errors() {
    use mena::commands::handle_install;
    use mena::system::detector::SystemInfo;

    let result = handle_install(Some("definitely-not-a-tool".to_string()), true, false, &SystemInfo::detect());
    assert!(result.is_err(), "Unknown tool/category must return an error");
}

#[test]
fn test_os_family_classification() {
    use mena::system::detector::OsFamily;

    assert_eq!(OsFamily::from_ids("arch", ""), OsFamily::Arch);
    assert_eq!(OsFamily::from_ids("omarchy", "arch"), OsFamily::Arch);
    assert_eq!(OsFamily::from_ids("cachyos", "arch"), OsFamily::Arch);
    assert_eq!(OsFamily::from_ids("ubuntu", "debian"), OsFamily::Debian);
    assert_eq!(OsFamily::from_ids("pop", "ubuntu debian"), OsFamily::Debian);
    assert_eq!(OsFamily::from_ids("debian", ""), OsFamily::Debian);
    assert_eq!(OsFamily::from_ids("fedora", ""), OsFamily::Unknown);
}

#[test]
fn test_tool_support_across_os_families() {
    use mena::system::detector::{OsFamily, SystemInfo};

    let arch = SystemInfo::for_test(OsFamily::Arch, true);
    let debian = SystemInfo::for_test(OsFamily::Debian, false);

    let snapd = find_tool("snapd").expect("snapd must exist");
    assert!(!snapd.is_supported(&arch), "snapd must not be supported on Arch/Omarchy");
    assert!(snapd.is_supported(&debian), "snapd must be supported on Debian/Ubuntu");

    for id in [
        "build-essential",
        "curl",
        "wget",
        "ghostty",
        "postman",
        "vscode",
        "orca",
        "claude-desktop",
        "chatgpt-desktop",
    ] {
        let tool = find_tool(id).unwrap_or_else(|| panic!("tool '{id}' must exist"));
        assert!(tool.is_supported(&arch), "{id} must be supported on Arch/Omarchy");
        assert!(tool.is_supported(&debian), "{id} must be supported on Debian/Ubuntu");
    }
}
