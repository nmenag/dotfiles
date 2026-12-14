use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::Duration;

use anyhow::{Context, Result};
use colored::Colorize;
use indicatif::{ProgressBar, ProgressStyle};

use super::report::{ExecutionReport, ReportError, ReportItem};
use crate::catalog::model::InstallMethod;
use crate::catalog::registry::find_tool;
use crate::planner::plan::{ActionType, InstallPlan, PlannedAction};
use crate::system::detector::{OsFamily, SystemInfo};
use crate::system::package::check_tool_status;

const MAX_ATTEMPTS: u32 = 3;
const RETRY_BASE_DELAY_SECS: u64 = 2;

pub fn find_dotfiles_root() -> PathBuf {
    if let Ok(dir) = env::var("DOTFILES_DIR") {
        let p = PathBuf::from(dir);
        if p.exists() {
            return p;
        }
    }

    if let Ok(current) = env::current_dir() {
        if current.join("scripts").is_dir() && current.join("shell").is_dir() {
            return current;
        }
        if let Some(parent) = current.parent() {
            if parent.join("scripts").is_dir() && parent.join("shell").is_dir() {
                return parent.to_path_buf();
            }
        }
    }

    if let Ok(home) = env::var("HOME") {
        let p = PathBuf::from(home).join("personal-projects/dotfiles");
        if p.exists() {
            return p;
        }
    }

    PathBuf::from(".")
}

pub fn execute_plan(plan: &InstallPlan, dry_run: bool) -> Result<ExecutionReport> {
    let mut report = ExecutionReport::new();
    let root = find_dotfiles_root();

    if dry_run {
        println!("\n{}", "--- DRY-RUN MODE (No system modifications will be made) ---".yellow().bold());
        for action in &plan.actions {
            println!(" [DRY-RUN] Would execute {:?} for {}", action.install_method, action.tool_name);
            report.successes.push(ReportItem {
                tool_name: action.tool_name.clone(),
                message: format!("[DRY-RUN] {}", action.summary),
            });
        }
        return Ok(report);
    }

    let total = plan.actions.len();
    if total == 0 {
        return Ok(report);
    }

    println!("\n{}", "Executing approved actions...".bold().cyan());

    let pb = ProgressBar::new(total as u64);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} {msg}")
            .expect("Valid progress template")
            .progress_chars("#>-"),
    );

    for (idx, action) in plan.actions.iter().enumerate() {
        pb.set_message(format!("{}: {}", action.tool_name, action.summary));

        let res = execute_action_with_retry(action, &root, &pb);
        match res {
            Ok(msg) => {
                if action.action_type == ActionType::VerifyOrSync && msg.contains("Already installed") {
                    report.skips.push(ReportItem {
                        tool_name: action.tool_name.clone(),
                        message: msg,
                    });
                } else {
                    report.successes.push(ReportItem {
                        tool_name: action.tool_name.clone(),
                        message: msg,
                    });
                }
            }
            Err(e) => {
                report.errors.push(ReportError {
                    tool_name: action.tool_name.clone(),
                    error: format!("{:#}", e),
                });
            }
        }

        pb.set_position((idx + 1) as u64);
    }

    pb.finish_with_message("Execution complete");
    Ok(report)
}

fn execute_action_with_retry(
    action: &PlannedAction,
    root: &Path,
    pb: &ProgressBar,
) -> Result<String> {
    let mut last_err = None;

    for attempt in 1..=MAX_ATTEMPTS {
        if attempt > 1 {
            pb.set_message(format!(
                "{} (retry {}/{}): {}",
                action.tool_name, attempt, MAX_ATTEMPTS, action.summary
            ));
        }

        match execute_action(action, root) {
            Ok(msg) => {
                if attempt > 1 {
                    return Ok(format!("{} (succeeded on attempt {}/{})", msg, attempt, MAX_ATTEMPTS));
                }
                return Ok(msg);
            }
            Err(err) => {
                last_err = Some(err);
                if attempt < MAX_ATTEMPTS {
                    let wait_secs = RETRY_BASE_DELAY_SECS * u64::from(attempt);
                    eprintln!(
                        "\n{} Installation of '{}' failed (attempt {}/{}). Retrying in {}s...",
                        "[RETRY]".yellow().bold(),
                        action.tool_name,
                        attempt,
                        MAX_ATTEMPTS,
                        wait_secs
                    );
                    thread::sleep(Duration::from_secs(wait_secs));
                }
            }
        }
    }

    Err(last_err.unwrap_or_else(|| anyhow::anyhow!("Action failed after {} attempts", MAX_ATTEMPTS)))
}

fn execute_action(action: &PlannedAction, root: &Path) -> Result<String> {
    let result_msg = match &action.install_method {
        InstallMethod::Script(script_rel) => {
            let script_path = root.join(script_rel);
            if !script_path.exists() {
                anyhow::bail!("Installer script not found: {}", script_path.display());
            }

            let status = Command::new("bash")
                .arg(&script_path)
                .status()
                .with_context(|| format!("Failed to run script {}", script_path.display()))?;

            if !status.success() {
                anyhow::bail!("Script exited with non-zero status code: {:?}", status.code());
            }
            format!("Script '{}' finished successfully", script_rel)
        }

        InstallMethod::AiAdapter(adapter_rel) => {
            let adapter_path = root.join(adapter_rel);
            if !adapter_path.exists() {
                anyhow::bail!("AI adapter script not found: {}", adapter_path.display());
            }

            let status = Command::new("bash")
                .arg(&adapter_path)
                .status()
                .with_context(|| format!("Failed to run adapter {}", adapter_path.display()))?;

            if !status.success() {
                anyhow::bail!("Adapter exited with code: {:?}", status.code());
            }
            format!("Installed and synchronized adapter '{}'", adapter_rel)
        }

        InstallMethod::AptPackage(pkg) => {
            let status = Command::new("sudo")
                .args(["apt-get", "install", "-y", pkg])
                .status()
                .with_context(|| format!("Failed to install APT package {}", pkg))?;

            if !status.success() {
                anyhow::bail!("apt-get install failed for {}", pkg);
            }
            format!("Installed APT package '{}'", pkg)
        }

        InstallMethod::SystemPackage { apt, pacman } => {
            let os_family = SystemInfo::detect().os_family;
            if os_family == OsFamily::Arch {
                let status = Command::new("sudo")
                    .args(["pacman", "-S", "--needed", "--noconfirm", pacman])
                    .status()
                    .with_context(|| format!("Failed to install pacman package {}", pacman))?;

                if !status.success() {
                    anyhow::bail!("pacman install failed for {}", pacman);
                }
                format!("Installed pacman package '{}'", pacman)
            } else {
                let status = Command::new("sudo")
                    .args(["apt-get", "install", "-y", apt])
                    .status()
                    .with_context(|| format!("Failed to install APT package {}", apt))?;

                if !status.success() {
                    anyhow::bail!("apt-get install failed for {}", apt);
                }
                format!("Installed APT package '{}'", apt)
            }
        }

        InstallMethod::SnapPackage { name, classic } => {
            let mut cmd = Command::new("sudo");
            cmd.args(["snap", "install", name]);
            if *classic {
                cmd.arg("--classic");
            }
            let status = cmd.status().with_context(|| format!("Failed to install snap {}", name))?;
            if !status.success() {
                anyhow::bail!("snap install failed for {}", name);
            }
            format!("Installed Snap package '{}'", name)
        }

        InstallMethod::ShellCommand(cmd_str) => {
            let status = Command::new("bash")
                .args(["-c", cmd_str])
                .status()
                .with_context(|| format!("Failed to run shell command: {}", cmd_str))?;

            if !status.success() {
                anyhow::bail!("Command failed: {}", cmd_str);
            }
            format!("Ran command '{}'", cmd_str)
        }
    };

    if let Some(tool) = find_tool(&action.tool_id) {
        if !check_tool_status(&tool).is_installed() {
            anyhow::bail!(
                "Installer exited successfully, but '{}' was still not detected on the system",
                action.tool_name
            );
        }
    }

    Ok(result_msg)
}
