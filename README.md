# labdock

A minimal, auto-hiding dock for [labwc](https://labwc.github.io/), written in Rust
It shows the icons of your open windows and stays out of the way

## Requirements

- labwc
- Git and a C linker (on Debian: `sudo apt install git build-essential`)
- Rust 1.85 or newer, installed with [rustup](https://rustup.rs)

## Install

```sh
git clone https://github.com/adriantaf/labdock.git
cd labdock
sh install.sh
```

Log out and back in. No `sudo` is needed: the binary goes to `~/.local/bin`
and a line is added to your labwc `autostart` file

To try it right away without logging out:

```sh
~/.local/bin/labdock
```

## Update

```sh
cd labdock
git pull
sh install.sh
```

Log out and back in to run the new version

## Uninstall

```sh
sh uninstall.sh
```

## Author

Made by **Adrian Tafoya** ([@adriantaf](https://github.com/adriantaf)).

Repository: https://github.com/adriantaf/labdock

## License

[MIT](LICENSE)