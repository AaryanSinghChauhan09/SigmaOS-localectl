// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS Localectl CLI

use localectl::Localectl;
use std::path::PathBuf;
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

fn usage() -> ! {
    eprintln!("usage: sigmaos-localectl <command> [args]");
    eprintln!("commands:");
    eprintln!("  set-locale <locale>");
    eprintln!("  set-keymap <keymap>");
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
                if args.len() != 2 {
                    return Err("usage: sigmaos-localectl set-locale <locale>".into());
                }
                localectl.set_locale(&args[1]).map_err(|e| e.to_string())?;
                save(&localectl)?;
                println!("set locale to {}", args[1]);
            }
            "set-keymap" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-localectl set-keymap <keymap>".into());
                }
                localectl.set_keymap(&args[1]).map_err(|e| e.to_string())?;
                save(&localectl)?;
                println!("set keymap to {}", args[1]);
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
                print!("{}", localectl.render_locale_conf());
            }
            "render-vconsole-conf" => {
                print!("{}", localectl.render_vconsole_conf());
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
