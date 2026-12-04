use anyhow::Result;
use colored::Colorize;
use serde::Serialize;

use crate::system::detector::{OsFamily, SystemInfo};

#[derive(Debug, Serialize)]
pub struct OsReport {
    pub platform: String,
    pub os_name: String,
    pub distro_id: String,
    pub version_id: String,
    pub codename: String,
    pub os_family: String,
    pub is_omarchy: bool,
    pub arch: String,
}

impl OsReport {
    /// Build a serializable OS report from detected system information.
    pub fn from_system(system: &SystemInfo) -> Self {
        let platform = if system.is_omarchy {
            "Omarchy (Arch Linux)".to_string()
        } else {
            system.os_family.to_string()
        };

        let os_family = match system.os_family {
            OsFamily::Debian => "debian",
            OsFamily::Arch => "arch",
            OsFamily::Unknown => "unknown",
        }
        .to_string();

        Self {
            platform,
            os_name: system.os_name.clone(),
            distro_id: system.distro_id.clone(),
            version_id: system.version_id.clone(),
            codename: system.codename.clone(),
            os_family,
            is_omarchy: system.is_omarchy,
            arch: system.arch.clone(),
        }
    }
}

/// Print the detected operating system, distro family, and Omarchy status.
pub fn handle_os(json: bool, system: &SystemInfo) -> Result<()> {
    let report = OsReport::from_system(system);

    if json {
        println!("{}", serde_json::to_string_pretty(&report)?);
        return Ok(());
    }

    let omarchy_label = if report.is_omarchy {
        "yes".green().bold()
    } else {
        "no".dimmed()
    };

    println!("   {} Platform:     {}", "•".cyan(), report.platform.bold().cyan());
    println!("   {} OS:           {} ({})", "•".cyan(), report.os_name, report.codename);
    println!("   {} Distro ID:    {} ({})", "•".cyan(), report.distro_id, report.version_id);
    println!("   {} OS Family:    {}", "•".cyan(), report.os_family);
    println!("   {} Omarchy:      {}", "•".cyan(), omarchy_label);
    println!("   {} Architecture: {}", "•".cyan(), report.arch);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_os_report_debian() {
        let sys = SystemInfo::for_test(OsFamily::Debian, false);
        let report = OsReport::from_system(&sys);
        assert_eq!(report.os_family, "debian");
        assert!(!report.is_omarchy);
        assert_eq!(report.platform, "Debian/Ubuntu");
    }

    #[test]
    fn test_os_report_arch() {
        let sys = SystemInfo::for_test(OsFamily::Arch, false);
        let report = OsReport::from_system(&sys);
        assert_eq!(report.os_family, "arch");
        assert!(!report.is_omarchy);
        assert_eq!(report.platform, "Arch Linux");
    }

    #[test]
    fn test_os_report_omarchy() {
        let sys = SystemInfo::for_test(OsFamily::Arch, true);
        let report = OsReport::from_system(&sys);
        assert_eq!(report.os_family, "arch");
        assert!(report.is_omarchy);
        assert_eq!(report.platform, "Omarchy (Arch Linux)");
    }
}
