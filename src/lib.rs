// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-localectl: Locale and keyboard configuration
//!
//! System locale, keyboard layout, and console font management.

#![forbid(unsafe_code)]

pub mod conf;

use std::fmt;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct LocaleConfig {
    pub lang: String,
    pub language: String,
    pub lc_address: String,
    pub lc_collate: String,
    pub lc_ctype: String,
    pub lc_identification: String,
    pub lc_measurement: String,
    pub lc_messages: String,
    pub lc_monetary: String,
    pub lc_name: String,
    pub lc_numeric: String,
    pub lc_paper: String,
    pub lc_telephone: String,
    pub lc_time: String,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct KeymapConfig {
    pub vconsole_keymap: String,
    pub vconsole_font: String,
    pub x11_layout: String,
    pub x11_model: String,
    pub x11_variant: String,
    pub x11_options: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LocalectlError {
    EmptyLocale,
    EmptyKeymap,
}

impl fmt::Display for LocalectlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyLocale => write!(f, "locale must not be empty"),
            Self::EmptyKeymap => write!(f, "keymap must not be empty"),
        }
    }
}

impl std::error::Error for LocalectlError {}

pub struct Localectl {
    locale: LocaleConfig,
    keymap: KeymapConfig,
}

impl Localectl {
    pub fn new() -> Self {
        Self {
            locale: LocaleConfig {
                lang: "en_US.UTF-8".into(),
                language: "en_US:en".into(),
                lc_address: "en_US.UTF-8".into(),
                lc_collate: "en_US.UTF-8".into(),
                lc_ctype: "en_US.UTF-8".into(),
                lc_identification: "en_US.UTF-8".into(),
                lc_measurement: "en_US.UTF-8".into(),
                lc_messages: "en_US.UTF-8".into(),
                lc_monetary: "en_US.UTF-8".into(),
                lc_name: "en_US.UTF-8".into(),
                lc_numeric: "en_US.UTF-8".into(),
                lc_paper: "en_US.UTF-8".into(),
                lc_telephone: "en_US.UTF-8".into(),
                lc_time: "en_US.UTF-8".into(),
            },
            keymap: KeymapConfig {
                vconsole_keymap: "us".into(),
                vconsole_font: "".into(),
                x11_layout: "us".into(),
                x11_model: "pc105".into(),
                x11_variant: "".into(),
                x11_options: "".into(),
            },
        }
    }

    pub fn set_locale(&mut self, locale: &str) -> Result<(), LocalectlError> {
        if locale.trim().is_empty() {
            return Err(LocalectlError::EmptyLocale);
        }
        self.locale.lang = locale.into();
        Ok(())
    }

    pub fn set_keymap(&mut self, keymap: &str) -> Result<(), LocalectlError> {
        if keymap.trim().is_empty() {
            return Err(LocalectlError::EmptyKeymap);
        }
        self.keymap.vconsole_keymap = keymap.into();
        self.keymap.x11_layout = keymap.into();
        Ok(())
    }

    pub fn get_locale(&self) -> &LocaleConfig {
        &self.locale
    }

    pub fn get_keymap(&self) -> &KeymapConfig {
        &self.keymap
    }

    pub fn render_locale_conf(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!("LANG={}\n", self.locale.lang));
        out.push_str(&format!("LANGUAGE={}\n", self.locale.language));
        out.push_str(&format!("LC_ADDRESS={}\n", self.locale.lc_address));
        out.push_str(&format!("LC_COLLATE={}\n", self.locale.lc_collate));
        out.push_str(&format!("LC_CTYPE={}\n", self.locale.lc_ctype));
        out.push_str(&format!(
            "LC_IDENTIFICATION={}\n",
            self.locale.lc_identification
        ));
        out.push_str(&format!("LC_MEASUREMENT={}\n", self.locale.lc_measurement));
        out.push_str(&format!("LC_MESSAGES={}\n", self.locale.lc_messages));
        out.push_str(&format!("LC_MONETARY={}\n", self.locale.lc_monetary));
        out.push_str(&format!("LC_NAME={}\n", self.locale.lc_name));
        out.push_str(&format!("LC_NUMERIC={}\n", self.locale.lc_numeric));
        out.push_str(&format!("LC_PAPER={}\n", self.locale.lc_paper));
        out.push_str(&format!("LC_TELEPHONE={}\n", self.locale.lc_telephone));
        out.push_str(&format!("LC_TIME={}\n", self.locale.lc_time));
        out
    }

    pub fn render_vconsole_conf(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!("KEYMAP={}\n", self.keymap.vconsole_keymap));
        if !self.keymap.vconsole_font.is_empty() {
            out.push_str(&format!("FONT={}\n", self.keymap.vconsole_font));
        }
        out
    }

    pub fn state_path() -> PathBuf {
        if let Ok(p) = std::env::var("SIGMAOS_LOCALECTL_FILE") {
            return PathBuf::from(p);
        }
        let base = std::env::var("XDG_STATE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                let mut p = std::env::var("HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|_| PathBuf::from("/tmp"));
                p.push(".local/state");
                p
            });
        base.join("sigmaos/localectl.json")
    }

    pub fn save_to(&self, path: &PathBuf) -> Result<(), String> {
        #[derive(serde::Serialize, serde::Deserialize)]
        struct Disk {
            locale: LocaleConfig,
            keymap: KeymapConfig,
        }
        let d = Disk {
            locale: self.locale.clone(),
            keymap: self.keymap.clone(),
        };
        let j = serde_json::to_string_pretty(&d).map_err(|e| e.to_string())?;
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        // Atomic write via sibling temp file + rename; owner-only mode —
        // locale/keymap config must not be world-writable state.
        let mut tmp = path.clone().into_os_string();
        tmp.push(".tmp");
        let tmp = PathBuf::from(tmp);
        std::fs::write(&tmp, j).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))
                .map_err(|e| e.to_string())?;
        }
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
    }

    pub fn load_from(path: &PathBuf) -> Result<Self, String> {
        #[derive(serde::Serialize, serde::Deserialize)]
        struct Disk {
            locale: LocaleConfig,
            keymap: KeymapConfig,
        }
        let txt = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let d: Disk = serde_json::from_str(&txt).map_err(|e| e.to_string())?;
        Ok(Self {
            locale: d.locale,
            keymap: d.keymap,
        })
    }
}

impl Default for Localectl {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create() {
        let l = Localectl::new();
        assert_eq!(l.get_locale().lang, "en_US.UTF-8");
        assert_eq!(l.get_keymap().vconsole_keymap, "us");
    }

    #[test]
    fn test_set_locale() {
        let mut l = Localectl::new();
        l.set_locale("de_DE.UTF-8").unwrap();
        assert_eq!(l.get_locale().lang, "de_DE.UTF-8");
    }

    #[test]
    fn test_empty_locale_rejected() {
        let mut l = Localectl::new();
        assert!(l.set_locale("").is_err());
    }

    #[test]
    fn test_render_locale_conf() {
        let l = Localectl::new();
        let conf = l.render_locale_conf();
        assert!(conf.contains("LANG=en_US.UTF-8"));
    }

    #[test]
    fn test_persistence() {
        let mut l = Localectl::new();
        l.set_locale("de_DE.UTF-8").unwrap();
        let path = PathBuf::from("/tmp/test-localectl.json");
        l.save_to(&path).unwrap();
        let l2 = Localectl::load_from(&path).unwrap();
        assert_eq!(l2.get_locale().lang, "de_DE.UTF-8");
        std::fs::remove_file(path).ok();
    }
}
