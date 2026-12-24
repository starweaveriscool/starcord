# Starcord: text formatting plugin for Discord Phoenix

Starcord by `_starweaver_`. A Rust and WebAssembly plugin for [PhoeCord](https://github.com/Nanda070/phoecord), a third-party mod loader for Discord Phoenix. Type `!ok`, a command and your text, and the message is formatted as you send it: 122 commands and presets for Markdown, lists, tables, sorting, letter case, message templates and code blocks. It does not run in stock Discord or in Equicord.

| You type | Discord gets |
|---|---|
| `!ok kebab Blue Sky` | `blue-sky` |
| `!ok bold hello` | `**hello**` |
| `!ok unembed https://example.org` | `<https://example.org>` |

Commands also work on several lines:

~~~text
!ok natural item10        !ok bug A|B|C
item2
item1

becomes                   becomes

item1                     **Observed** • A
item2                     **Expected** • B
item10                    **Steps** • C
~~~

It asks PhoeCord for no rights, stores nothing and has no telemetry. [See all 122 commands](Commands.md).

**Every result is public.** Discord receives the rewritten text as a normal message. There is no private preview. If a command is misspelled or refused, your raw `!ok ...` text is posted instead. Never use it on secrets.

Status: version 0.4.0 is tested in PhoeCord's own plugin runtime and with PhoeCord's command-line tool. It has not been tested live in Discord Phoenix.

## Install on Windows

You do not need Rust. You need PhoeCord; if it is missing, setup shows the official download, waits while you install it, and then carries on in the same window.

**From the release ZIP**

1. Download `Starcord-0.4.0-windows.zip` from [Releases](https://github.com/starweaveriscool/starcord/releases).
2. Right-click the ZIP, choose Properties, tick **Unblock**, then OK. Windows blocks unsigned scripts from the internet otherwise, and setup does not bypass that.
3. Extract the whole ZIP and double-click `Install.cmd`.

**From a clone**

~~~powershell
git clone https://github.com/starweaveriscool/starcord.git
cd starcord
.\Install.cmd
~~~

Setup lists its changes and asks before making them. Then start Discord Phoenix through PhoeCord and send `!ok bold hello` in a private channel. It should arrive as **hello**. [Commands.md](Commands.md) shows every command.

PhoeCord can change proxy and certificate settings, and client mods may break Discord's terms. Review it before you install it. Starcord never makes those choices and never downloads or installs PhoeCord for you.

### What setup does

- Finds PhoeCord and asks `phoecord paths` for its folders.
- Checks both plugin files against pinned SHA-256 hashes.
- Saves a backup in `Starcord-backups` beside PhoeCord's `config.toml`.
- Copies `plugin.toml` and `plugin.wasm` to `plugins\starcord` and turns on `[plugins.starcord]`. Other settings keep their exact text.
- Turns off OrbitKit, the old name of this plugin, in the same step, so that only one of them handles a message. OrbitKit's files stay.
- Undoes everything if a step fails, and stops without changes if `config.toml` is written in a way it does not recognize.

### Options

| Command | Effect |
|---|---|
| `.\Install.cmd -DryRun` | Shows the changes and makes none |
| `.\Install.cmd` | Installs, or updates an older version |
| `.\Install.cmd -Rollback` | Undoes the last setup change, including the switch from OrbitKit |
| `.\Install.cmd -Uninstall` | Removes Starcord's files and setting only |
| `-Yes` | Skips the confirmation question |
| `-PhoeCordPath "D:\Apps\PhoeCord"` | Uses a PhoeCord that setup cannot find |
| `-ConfigPath "...\config.toml" -PluginsPath "...\plugins"` | Uses these paths instead of detection |

### By hand

Back up `config.toml` (`phoecord paths` shows where it is). Copy `starcord/plugin.toml` and `starcord/plugin.wasm` to `plugins\starcord\`, then add this. If you used OrbitKit, set its `enabled` to `false`.

~~~toml
[plugins.starcord]
enabled = true
~~~

To remove Starcord, delete that section and the folder.

## Exact behavior

Put one space after the command name, then your text. Use Shift+Enter for more lines.

- **natural** sorts lines so that `item2` comes before `item10`. Lines are trimmed and blank lines dropped. Runs of the digits 0-9 compare by value at any length. Everything else compares by Unicode scalar value, so it is case-sensitive like `sort`. `a01` and `a1` are equal and keep their input order. Duplicates stay. Signs and decimals are not parsed: `1.10` sorts after `1.9`.
- **table** turns `A|B` lines into Markdown table text inside a code fence. The first line is the header. Write `\|` for a literal pipe; it stays escaped in the output. A pipe directly after any backslash counts as escaped, so put a space between a cell's final backslash and the separator. Empty cells are allowed. Columns are not padded. Rows with different cell counts, or text with three backticks, are refused.
- **wrap80** wraps each line at 80 characters. It counts Unicode scalar values, so some emoji count as more than one. Lines break only at whitespace, never at a no-break space, so an 81-character word stays whole. Your line breaks and blank lines stay; runs of spaces and indentation collapse.
- **graphemes** counts characters as a reader sees them, so a family emoji or an accented letter is 1. Spaces and line breaks count. `count` still counts Unicode scalar values.
- **readtime** counts words separated by spaces and divides by 200 words per minute, rounded up.
- **freq** lists each different line with how often it appears, most common first. Ties keep their first-seen order. Lines are trimmed, blank lines dropped, and case matters.
- **tabs** replaces tabs with spaces up to the next multiple of 4 columns. Each visible character counts as one column, so wide characters may not line up.
- **nfc** joins letters and separate accents into single characters (Unicode NFC). Look-alikes such as `ﬁ` stay.
- **checklist** moves open items above done items and otherwise keeps their order. It reads `☐`, `☑`, `[ ]` and `[x]`, with or without `- ` or `* ` in front. Indentation is dropped. If any line is not a checklist item, the text is refused.
- **embed** removes the `<` and `>` around `http` and `https` links, so Discord can show previews again. Mentions, emoji and timestamps stay. Text with no such link is refused.
- **timestamp** turns Unix seconds into a Discord time that each reader sees in their own time zone. It takes one whole number, from year 1 to 9999. Milliseconds are refused.

These pass through unchanged, which means **the raw text is posted**: unknown commands, blank text, any `@` in the text, commands over 8000 UTF-8 bytes, results over 2000 UTF-16 units, and refused input. Message edits and every other request are never touched.

Starcord uses one PhoeCord event, message creation (`POST /channels/*/messages`), and asks for no rights. It stores nothing, logs nothing and sends no extra messages.

## Build and test

Needs Rust 1.88 or newer with `rustup target add wasm32-wasip2`. Use a short folder path or set `CARGO_TARGET_DIR` to one; long paths fail with LNK1104 on Windows.

In `starcord/`, run `cargo fmt --check` and `cargo test --locked`. Then, from the main folder:

- `python build.py` builds `starcord/plugin.wasm`, keeps local folder names out of it, and updates the hashes in `install.ps1` and below.

- In `harness/`, `cargo test --locked` loads the package in PhoeCord's own runtime at commit bc45d021 and in a separate Wasmtime host. The first run downloads and builds dependencies.
- `python verify.py` runs all 122 examples and compares them with Commands.md. It needs the `wasmtime` package.
- `powershell -NoProfile -ExecutionPolicy RemoteSigned -File tests\installer.tests.ps1` tests setup in throwaway folders.
- `python package.py` builds the release ZIP and SHA256SUMS.

SHA-256 of the shipped files, built with Rust 1.100.1:

~~~text
e8d2c2457a4fed95384204d428ae007ff6a0f415f879ecf2a8898762c34c5d77  starcord/plugin.wasm
272258faffdba9846e2610b0836669da58c01f14fbfd6099292ad98dfb8ddd22  starcord/plugin.toml
~~~

[LEDGER.md](LEDGER.md) has the test evidence, known limits and the next batch. The `audit` folder has the feature table and the Equicord review.

## Credits and license

Starcord is GPL-3.0-or-later; see [LICENSE](LICENSE). It includes PhoeCord's plugin interface files (MIT, see [MIT-sdk.txt](MIT-sdk.txt)) and adapts the message handling pattern of [PhoeCord's ClearURLs example](https://github.com/Nanda070/phoecord/tree/bc45d021958c448f08639a0b204ac5c2ef3fdf7e/examples/plugins/clear_urls) by Cheterin Group and contributors. Plugin descriptions in `audit/equicord-audit.csv` come from [Equicord](https://github.com/Equicord/Equicord/tree/3da8577e4f10acaf1a170c0e4b2bcac9771b7f47/src) (GPL-3.0). No Equicord code is included. Unicode support comes from [unicode-segmentation](https://github.com/unicode-rs/unicode-segmentation), [unicode-normalization](https://github.com/unicode-rs/unicode-normalization) and [tinyvec](https://github.com/Lokathor/tinyvec); see [LICENSES-unicode.txt](LICENSES-unicode.txt).
