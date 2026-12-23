# SigmaOS-localectl

Locale and keyboard configuration for SigmaOS — manages
`/etc/locale.conf` and `/etc/vconsole.conf` plus a SigmaOS-side state
file.

- **Category:** System
- **Language:** Rust
- **Provides:** `sigmaos-localectl`

## Model

`Localectl` state persists at
`$XDG_STATE_HOME/sigmaos/localectl.json` (fallback
`/var/lib/sigmaos/localectl.json`). `conf.rs` handles the real `/etc`
files: `load_locale_conf`/`load_vconsole_conf` parse them,
`write_locale_conf`/`write_vconsole_conf` write **atomically**
(temp + rename), and `render_*` produce the file contents for review.

`set-locale` merges `LANG` into the existing `locale.conf` so unrelated
`LC_*` settings survive; `set-keymap` updates `vconsole.conf`. Both
accept `--etc DIR` to target a different root (useful for chroots and
the installer).

## CLI

```
sigmaos-localectl set-locale <locale|LANG=locale> [--etc DIR]
sigmaos-localectl set-keymap <keymap>             [--etc DIR]
sigmaos-localectl status   [--etc DIR]            # effective locale/keymap
sigmaos-localectl show-locale / show-keymap
sigmaos-localectl render-locale-conf / render-vconsole-conf
sigmaos-localectl save / load / path
```

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

Part of the SigmaOS multi-repository component ecosystem.

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-localectl](https://github.com/AaryanSinghChauhan09/SigmaOS-localectl) — locale data
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers
