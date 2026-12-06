//! `/etc/locale.conf` and `/etc/vconsole.conf` handling, matching the
//! systemd-localed on-disk formats: `KEY=VALUE` lines, `#` comments,
//! blank lines ignored.

use crate::{KeymapConfig, LocaleConfig};
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

/// Parse `KEY=VALUE` lines into a map; `#` starts a comment only at
/// line start (values may legitimately contain `#`).
pub fn parse_kv(text: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            map.insert(k.trim().to_string(), v.trim().to_string());
        }
    }
    map
}

fn render_kv(pairs: &[(&str, &str)]) -> String {
    let mut out = String::new();
    for (k, v) in pairs {
        if !v.is_empty() {
            out.push_str(&format!("{k}={v}\n"));
        }
    }
    out
}

fn get<'a>(map: &'a BTreeMap<String, String>, key: &str) -> &'a str {
    map.get(key).map(String::as_str).unwrap_or("")
}

/// Build a `LocaleConfig` from parsed `/etc/locale.conf` content.
pub fn locale_from_map(map: &BTreeMap<String, String>) -> LocaleConfig {
    let pick = |key: &str| get(map, key).to_string();
    LocaleConfig {
        lang: pick("LANG"),
        language: pick("LANGUAGE"),
        lc_address: pick("LC_ADDRESS"),
        lc_collate: pick("LC_COLLATE"),
        lc_ctype: pick("LC_CTYPE"),
        lc_identification: pick("LC_IDENTIFICATION"),
        lc_measurement: pick("LC_MEASUREMENT"),
        lc_messages: pick("LC_MESSAGES"),
        lc_monetary: pick("LC_MONETARY"),
        lc_name: pick("LC_NAME"),
        lc_numeric: pick("LC_NUMERIC"),
        lc_paper: pick("LC_PAPER"),
        lc_telephone: pick("LC_TELEPHONE"),
        lc_time: pick("LC_TIME"),
    }
}

/// Render `/etc/locale.conf` content for a `LocaleConfig`.
pub fn locale_to_conf(lc: &LocaleConfig) -> String {
    render_kv(&[
        ("LANG", lc.lang.as_str()),
        ("LANGUAGE", lc.language.as_str()),
        ("LC_ADDRESS", lc.lc_address.as_str()),
        ("LC_COLLATE", lc.lc_collate.as_str()),
        ("LC_CTYPE", lc.lc_ctype.as_str()),
        ("LC_IDENTIFICATION", lc.lc_identification.as_str()),
        ("LC_MEASUREMENT", lc.lc_measurement.as_str()),
        ("LC_MESSAGES", lc.lc_messages.as_str()),
        ("LC_MONETARY", lc.lc_monetary.as_str()),
        ("LC_NAME", lc.lc_name.as_str()),
        ("LC_NUMERIC", lc.lc_numeric.as_str()),
        ("LC_PAPER", lc.lc_paper.as_str()),
        ("LC_TELEPHONE", lc.lc_telephone.as_str()),
        ("LC_TIME", lc.lc_time.as_str()),
    ])
}

/// Load `/etc/locale.conf` if present; `None` when the file is absent.
pub fn load_locale_conf(path: &Path) -> io::Result<Option<LocaleConfig>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(locale_from_map(&parse_kv(&text)))),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// Write `/etc/locale.conf` atomically (temp file + rename).
pub fn write_locale_conf(lc: &LocaleConfig, path: &Path) -> io::Result<()> {
    atomic_write(path, locale_to_conf(lc).as_bytes())
}

/// Build a `KeymapConfig` from parsed `/etc/vconsole.conf` content.
/// Only `KEYMAP` and `FONT` are meaningful there; X11 fields stay empty.
pub fn keymap_from_map(map: &BTreeMap<String, String>) -> KeymapConfig {
    KeymapConfig {
        vconsole_keymap: get(map, "KEYMAP").to_string(),
        vconsole_font: get(map, "FONT").to_string(),
        x11_layout: String::new(),
        x11_model: String::new(),
        x11_variant: String::new(),
        x11_options: String::new(),
    }
}

/// Render `/etc/vconsole.conf` content for a `KeymapConfig`.
pub fn keymap_to_conf(km: &KeymapConfig) -> String {
    render_kv(&[
        ("KEYMAP", km.vconsole_keymap.as_str()),
        ("FONT", km.vconsole_font.as_str()),
    ])
}

/// Load `/etc/vconsole.conf` if present; `None` when absent.
pub fn load_keymap_conf(path: &Path) -> io::Result<Option<KeymapConfig>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(keymap_from_map(&parse_kv(&text)))),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// Write `/etc/vconsole.conf` atomically (temp file + rename).
pub fn write_keymap_conf(km: &KeymapConfig, path: &Path) -> io::Result<()> {
    atomic_write(path, keymap_to_conf(km).as_bytes())
}

fn atomic_write(path: &Path, data: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut tmp = path.as_os_str().to_os_string();
    tmp.push(".tmp");
    let tmp = Path::new(&tmp);
    fs::write(tmp, data)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(tmp, fs::Permissions::from_mode(0o644))?;
    }
    fs::rename(tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_kv_skips_comments_and_blanks_aaa() {
        let map = parse_kv("# comment\n\nLANG=C.UTF-8\nLC_TIME=de_DE.UTF-8 # trailing\n");
        assert_eq!(map.get("LANG").map(String::as_str), Some("C.UTF-8"));
        assert_eq!(
            map.get("LC_TIME").map(String::as_str),
            Some("de_DE.UTF-8 # trailing")
        );
    }

    #[test]
    fn locale_conf_roundtrip_aaa() {
        let mut lc = LocaleConfig {
            lang: "de_DE.UTF-8".into(),
            language: "de_DE:de".into(),
            lc_address: String::new(),
            lc_collate: "de_DE.UTF-8".into(),
            lc_ctype: String::new(),
            lc_identification: String::new(),
            lc_measurement: String::new(),
            lc_messages: String::new(),
            lc_monetary: String::new(),
            lc_name: String::new(),
            lc_numeric: String::new(),
            lc_paper: String::new(),
            lc_telephone: String::new(),
            lc_time: String::new(),
        };
        let text = locale_to_conf(&lc);
        assert!(text.contains("LANG=de_DE.UTF-8\n"));
        assert!(text.contains("LC_COLLATE=de_DE.UTF-8\n"));
        assert!(!text.contains("LC_ADDRESS"));
        let back = locale_from_map(&parse_kv(&text));
        lc.lang = back.lang.clone();
        assert_eq!(back.lang, "de_DE.UTF-8");
        assert_eq!(back.lc_collate, "de_DE.UTF-8");
        assert_eq!(back.lc_address, "");
    }

    #[test]
    fn keymap_conf_roundtrip_aaa() {
        let km = KeymapConfig {
            vconsole_keymap: "de".into(),
            vconsole_font: "Lat2-Terminus16".into(),
            x11_layout: String::new(),
            x11_model: String::new(),
            x11_variant: String::new(),
            x11_options: String::new(),
        };
        let text = keymap_to_conf(&km);
        assert_eq!(text, "KEYMAP=de\nFONT=Lat2-Terminus16\n");
        let back = keymap_from_map(&parse_kv(&text));
        assert_eq!(back.vconsole_keymap, "de");
        assert_eq!(back.vconsole_font, "Lat2-Terminus16");
    }

    #[test]
    fn write_and_load_locale_conf_aaa() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("locale.conf");
        let lc = locale_from_map(&parse_kv("LANG=C.UTF-8\n"));
        write_locale_conf(&lc, &path).unwrap();
        let back = load_locale_conf(&path).unwrap().unwrap();
        assert_eq!(back.lang, "C.UTF-8");
        assert!(load_locale_conf(&tmp.path().join("missing"))
            .unwrap()
            .is_none());
    }
}
