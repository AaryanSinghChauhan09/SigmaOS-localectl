// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS Localectl CLI

use localectl::conf;
use localectl::Localectl;
use std::path::{Path, PathBuf};
use std::process::exit;

fn state_path() -> PathBuf {
    Localectl::state_path()
}

fn load() -> Localectl {
    let path = state_path();
    if path.exists() {
        if let Ok(l) = Localectl::load_from(&path) {
            return l;
        }
    }
    Localectl::new()
}

fn save(l: &Localectl) -> Result<(), String> {
    l.save_to(&state_path())
}

fn opt_value(args: &[String], flag: &str, default: &str) -> String {
    args.windows(2)
        .find(|w| w[0] == flag)
        .map(|w| w[1].clone())
        .unwrap_or_else(|| default.to_string())
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-localectl <command> [args] [--etc DIR]");
    eprintln!("commands:");
    eprintln!("  set-locale <locale|LANG=locale>   set system locale, writes locale.conf");
    eprintln!("  set-keymap <keymap>               set keymap, writes vconsole.conf");
    eprintln!("  status [--etc DIR]                show effective locale/keymap from /etc");
    eprintln!("  show-locale");
    eprintln!("  show-keymap");
    eprintln!("  render-locale-conf");
    eprintln!("  render-vconsole-conf");
    eprintln!("  save");
    eprintln!("  load");
    eprintln!("  path");
    exit(2);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let mut localectl = load();
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "set-locale" => {
                if args.len() < 2 {
                    return Err(
                        "usage: sigmaos-localectl set-locale <locale|LANG=locale> [--etc DIR]"
                            .into(),
                    );
                }
                let locale = args[1]
                    .strip_prefix("LANG=")
                    .unwrap_or(&args[1])
                    .to_string();
                localectl.set_locale(&locale).map_err(|e| e.to_string())?;
                save(&localectl)?;
                let etc = opt_value(&args, "--etc", "/etc");
                let path = Path::new(&etc).join("locale.conf");
                // Merge into the existing file so unrelated LC_* settings survive.
                let mut lc = conf::load_locale_conf(&path)
                    .map_err(|e| e.to_string())?
                    .unwrap_or_else(|| {
                        conf::locale_from_map(&std::collections::BTreeMap::from([(
                            "LANG".to_string(),
                            locale.clone(),
                        )]))
                    });
                lc.lang = locale.clone();
                conf::write_locale_conf(&lc, &path).map_err(|e| e.to_string())?;
                println!("set locale to {locale} (wrote {etc}/locale.conf)");
            }
            "set-keymap" => {
                if args.len() < 2 {
                    return Err("usage: sigmaos-localectl set-keymap <keymap> [--etc DIR]".into());
                }
                localectl.set_keymap(&args[1]).map_err(|e| e.to_string())?;
                save(&localectl)?;
                let etc = opt_value(&args, "--etc", "/etc");
                let path = Path::new(&etc).join("vconsole.conf");
                let mut km = conf::load_keymap_conf(&path)
                    .map_err(|e| e.to_string())?
                    .unwrap_or_else(|| conf::keymap_from_map(&std::collections::BTreeMap::new()));
                km.vconsole_keymap = args[1].clone();
                conf::write_keymap_conf(&km, &path).map_err(|e| e.to_string())?;
                println!("set keymap to {} (wrote {etc}/vconsole.conf)", args[1]);
            }
            "status" => {
                let etc = opt_value(&args, "--etc", "/etc");
                let etc = Path::new(&etc);
                match conf::load_locale_conf(&etc.join("locale.conf")).map_err(|e| e.to_string())? {
                    Some(lc) => println!("locale.conf: LANG={}", lc.lang),
                    None => println!("locale.conf: (absent)"),
                }
                match conf::load_keymap_conf(&etc.join("vconsole.conf"))
                    .map_err(|e| e.to_string())?
                {
                    Some(km) => println!("vconsole.conf: KEYMAP={}", km.vconsole_keymap),
                    None => println!("vconsole.conf: (absent)"),
                }
            }
            "show-locale" => {
                let lc = localectl.get_locale();
                println!("LANG={}", lc.lang);
                println!("LANGUAGE={}", lc.language);
            }
            "show-keymap" => {
                let km = localectl.get_keymap();
                println!("KEYMAP={}", km.vconsole_keymap);
                println!("X11_LAYOUT={}", km.x11_layout);
            }
            "render-locale-conf" => {
                print!("{}", conf::locale_to_conf(localectl.get_locale()));
            }
            "render-vconsole-conf" => {
                print!("{}", conf::keymap_to_conf(localectl.get_keymap()));
            }
            "save" => {
                save(&localectl)?;
                println!("saved config to {}", state_path().display());
            }
            "load" => {
                localectl = Localectl::load_from(&state_path()).map_err(|e| e.to_string())?;
                println!("loaded config from {}", state_path().display());
            }
            "path" => {
                println!("{}", state_path().display());
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-localectl: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
