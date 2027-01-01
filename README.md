# termicon

Colorful file and folder icons for the macOS terminal, inspired by PowerShell's [Terminal-Icons](https://github.com/devblackops/Terminal-Icons).

## Install

```sh
brew install agaafar7/tap/termicon
```

The default icons need a [Nerd Font](https://www.nerdfonts.com) (v3). For example:

```sh
brew install --cask font-meslo-lg-nerd-font
```

Then select that font in your terminal's settings. No Nerd Font? Use `termicon --emoji`.

## Usage

| Command | What it does |
| --- | --- |
| `termicon` | List the current folder |
| `termicon src` | List another folder |
| `termicon -l` | Long listing: permissions, owner, size, date |
| `termicon -a` | Include hidden files |
| `termicon -t -L 2` | Tree view, 2 levels deep |
| `ls -1 \| termicon` | Add icons to a list of names |
| `termicon icon main.rs` | Print one file's icon |

## Shortcuts

Add this to `~/.zshrc` to get `l`, `ll`, `la` and `lt`. Your normal `ls` is left alone.

```sh
eval "$(termicon init zsh)"
```

For bash, use `termicon init bash` in `~/.bashrc`. For fish, add `termicon init fish | source` to `config.fish`.

## Colors

Terminals that set `COLORTERM=truecolor` get the exact theme colors. Others get the nearest of 256 colors.

## Build from source

```sh
git clone https://github.com/agaafar7/termicon.git
cd termicon
cargo build --release
```

## License and credits

MIT, see [LICENSE](LICENSE). Icon and color themes come from Terminal-Icons by Brandon Olin, see [THIRD_PARTY_LICENSES](THIRD_PARTY_LICENSES).
