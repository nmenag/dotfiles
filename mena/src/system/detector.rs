use std::collections::HashMap;
use std::env;
use std::fmt;
use std::fs;
use std::path::Path;

use super::package::command_path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OsFamily {
    Debian,
    Arch,
    Unknown,
}

impl OsFamily {
    /// Classify OS family from `/etc/os-release` `ID` and `ID_LIKE` fields.
    pub fn from_ids(id: &str, id_like: &str) -> Self {
        let id_lower = id.to_lowercase();
        let id_like_lower = id_like.to_lowercase();
        let has_token = |needle: &str| {
            id_lower
                .split_whitespace()
                .chain(id_like_lower.split_whitespace())
                .any(|tok| tok == needle)
        };

        if has_token("arch") {
            OsFamily::Arch
        } else if has_token("debian") || has_token("ubuntu") {
            OsFamily::Debian
        } else {
            OsFamily::Unknown
        }
    }
}

impl fmt::Display for OsFamily {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OsFamily::Debian => write!(f, "Debian/Ubuntu"),
            OsFamily::Arch => write!(f, "Arch Linux"),
            OsFamily::Unknown => write!(f, "Unknown"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct SystemInfo {
    pub os_name: String,
    pub distro_id: String,
    pub version_id: String,
    pub codename: String,
    pub os_family: OsFamily,
    pub is_omarchy: bool,
    pub arch: String,
    pub current_user: String,
    pub shell: String,
    pub has_apt: bool,
    pub has_pacman: bool,
    pub has_yay: bool,
    pub has_snap: bool,
    pub has_cargo: bool,
    pub has_asdf: bool,
    pub has_mise: bool,
    pub has_npm: bool,
    pub has_npx: bool,
    pub has_pnpm: bool,
}

impl SystemInfo {
    pub fn detect() -> Self {
        let os_release_map = read_os_release();

        let distro_id = os_release_map
            .get("ID")
            .cloned()
            .unwrap_or_else(|| "linux".to_string());

        let id_like = os_release_map
            .get("ID_LIKE")
            .cloned()
            .unwrap_or_default();

        let os_name = os_release_map
            .get("PRETTY_NAME")
            .or_else(|| os_release_map.get("NAME"))
            .cloned()
            .unwrap_or_else(|| "Linux System".to_string());

        let version_id = os_release_map
            .get("VERSION_ID")
            .cloned()
            .unwrap_or_else(|| "unknown".to_string());

        // Dynamic codename resolution (UBUNTU_CODENAME fallback)
        let codename = os_release_map
            .get("UBUNTU_CODENAME")
            .or_else(|| os_release_map.get("VERSION_CODENAME"))
            .cloned()
            .unwrap_or_else(|| "unknown".to_string());

        let arch = env::consts::ARCH.to_string();
        let current_user = env::var("USER").unwrap_or_else(|_| "unknown".to_string());
        let shell = env::var("SHELL").unwrap_or_else(|_| "/bin/bash".to_string());
        let home = env::var("HOME").unwrap_or_default();
        let home_path = Path::new(&home);

        let has_apt = command_path("apt-get").is_some();
        let has_pacman = command_path("pacman").is_some();
        let has_yay = command_path("yay").is_some();

        let os_family = match OsFamily::from_ids(&distro_id, &id_like) {
            OsFamily::Unknown => {
                if has_pacman {
                    OsFamily::Arch
                } else if has_apt {
                    OsFamily::Debian
                } else {
                    OsFamily::Unknown
                }
            }
            family => family,
        };

        let is_omarchy = home_path.join(".local/share/omarchy").is_dir()
            || command_path("omarchy-version").is_some();

        Self {
            os_name,
            distro_id,
            version_id,
            codename,
            os_family,
            is_omarchy,
            arch,
            current_user,
            shell,
            has_apt,
            has_pacman,
            has_yay,
            has_snap: command_path("snap").is_some(),
            has_cargo: command_path("cargo").is_some(),
            has_asdf: command_path("asdf").is_some() || home_path.join(".asdf/asdf.sh").exists(),
            has_mise: command_path("mise").is_some() || home_path.join(".local/bin/mise").exists(),
            has_npm: command_path("npm").is_some(),
            has_npx: command_path("npx").is_some(),
            has_pnpm: command_path("pnpm").is_some()
                || home_path.join(".local/share/pnpm/pnpm").exists()
                || home_path.join(".local/share/pnpm/bin/pnpm").exists(),
        }
    }

    /// Construct a synthetic `SystemInfo` for deterministic unit and planner tests.
    pub fn for_test(os_family: OsFamily, is_omarchy: bool) -> Self {
        let (os_name, distro_id, codename, has_apt, has_pacman, has_yay, has_snap) = match os_family {
            OsFamily::Arch => (
                if is_omarchy { "Omarchy (Arch Linux)" } else { "Arch Linux" }.to_string(),
                if is_omarchy { "omarchy" } else { "arch" }.to_string(),
                "rolling".to_string(),
                false,
                true,
                is_omarchy,
                false,
            ),
            OsFamily::Debian => (
                "Ubuntu 24.04 LTS".to_string(),
                "ubuntu".to_string(),
                "noble".to_string(),
                true,
                false,
                false,
                true,
            ),
            OsFamily::Unknown => (
                "Unknown Linux".to_string(),
                "linux".to_string(),
                "unknown".to_string(),
                false,
                false,
                false,
                false,
            ),
        };

        Self {
            os_name,
            distro_id,
            version_id: "test".to_string(),
            codename,
            os_family,
            is_omarchy,
            arch: env::consts::ARCH.to_string(),
            current_user: "testuser".to_string(),
            shell: "/bin/bash".to_string(),
            has_apt,
            has_pacman,
            has_yay,
            has_snap,
            has_cargo: true,
            has_asdf: false,
            has_mise: is_omarchy,
            has_npm: false,
            has_npx: false,
            has_pnpm: false,
        }
    }
}

fn read_os_release() -> HashMap<String, String> {
    let mut map = HashMap::new();
    let paths = ["/etc/os-release", "/usr/lib/os-release"];

    for p in paths {
        if let Ok(content) = fs::read_to_string(p) {
            for line in content.lines() {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                if let Some((k, v)) = line.split_once('=') {
                    let clean_val = v.trim().trim_matches('"').trim_matches('\'');
                    map.insert(k.trim().to_string(), clean_val.to_string());
                }
            }
            break;
        }
    }
    map
}
