# SigmaOS-localectl

Locale and keyboard configuration for SigmaOS.

## Description

SigmaOS component for managing system locale, keyboard layout, and console font settings. Provides CLI commands to set locale, keymap, and render configuration files.

## Features

- Locale configuration (LANG, LANGUAGE, LC_* variables)
- Keyboard layout configuration (vconsole, X11)
- Console font configuration
- Render locale.conf and vconsole.conf snippets
- JSON persistence at `$XDG_STATE_HOME/sigmaos/localectl.json`

## Usage

```bash
# Set locale
sigmaos-localectl set-locale de_DE.UTF-8

# Set keymap
sigmaos-localectl set-keymap de

# Show current locale
sigmaos-localectl show-locale

# Show current keymap
sigmaos-localectl show-keymap

# Render locale.conf
sigmaos-localectl render-locale-conf

# Render vconsole.conf
sigmaos-localectl render-vconsole-conf

# Save config
sigmaos-localectl save
```

## See Also

- [SigmaOS-arch-installer](https://github.com/AaryanSinghChauhan09/SigmaOS-arch-installer)
- [SigmaOS-keyboard](https://github.com/AaryanSinghChauhan09/SigmaOS-keyboard)
- [SigmaOS-arch-keyring](https://github.com/AaryanSinghChauhan09/SigmaOS-arch-keyring)
