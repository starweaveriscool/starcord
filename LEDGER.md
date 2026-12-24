# Starcord ledger

Resume from here. IDs are stable: F001-F120 roadmap, E001-E374 Equicord rows, command numbers in Commands.md.

## 0.4.0, 2026-12-25

F004 `graphemes`, F005 `readtime`, F006 `freq`, F008 `tabs`, F009 `nfc`, F010 `checklist`, F040 `embed` and F091 `timestamp` are commands 115 to 122. The route is still POST only and `rights` is still empty.

| Check | Kind | Result |
|---|---|---|
| New tests before the code existed | unit, loader runtime | Failed as expected |
| Native tests | unit | 16 passed |
| Package in PhoeCord's runtime at bc45d021 | loader runtime | 5 passed |
| Bare Wasmtime component host | simulated host | 4 passed |
| 114 older examples compared with 0.3.0 | simulated host | Identical output |
| Setup tests on the packaged ZIP, with PhoeCord 1.5.9's CLI | simulated loader, real CLI | 26 passed |
| Upgrade from the published 0.3.0, then rollback | throwaway folder | Passed |
| Rebuild from a clean copy | build | Same plugin.wasm |
| Discord Phoenix | live | **Not run** |

- `plugin.wasm` grew from 158 KB to 329 KB, mostly Unicode tables.
- The Unicode crates put the builder's home folder into the binary. `build.py` removes it and fails if any is left. Do not ship a plain `cargo build`.

## 0.3.0, 2026-12-25

OrbitKit is now Starcord: plugin ID `starcord`, author `_starweaver_`. The 114 commands, their numbers and the `!ok` prefix are unchanged. New Windows setup with dry run, install, update, rollback, uninstall and migration from OrbitKit.

| Check | Kind | Result |
|---|---|---|
| Native tests | unit | 7 passed |
| Package in PhoeCord's runtime at bc45d021, with exact ID, name and author | loader runtime | 5 passed |
| Bare Wasmtime component host | simulated host | 4 passed |
| 114 commands compared with OrbitKit 0.2.0 | simulated host | Identical output |
| Setup tests in throwaway folders | simulated loader | 25 passed |
| Setup with PhoeCord 1.5.9's CLI, built from source | real CLI, throwaway folders | 1 passed |
| WIT, plugin runtime and config code, bc45d021 compared with 1.5.9 | source | Identical |
| Discord Phoenix | live | **Not run** |

Setup decisions:

- Setup does not download PhoeCord. A version that downloaded PhoeCord's installer, checked its digest and started it was blocked by Microsoft Defender as a trojan (false positive). Setup shows the official page and waits instead.
- Setup does not bypass Windows' block on downloaded scripts. It explains how to unblock the ZIP.
- PhoeCord's `plugins`, `enable` and `disable` commands cover built-in plugins only, so setup edits `config.toml` itself.

## 0.2.0, 2026-12-24 (as OrbitKit)

F001 `natural`, F002 `table` and F003 `wrap80` are done and runtime-tested. The route is still POST only and `rights` is still empty.

| Check | Result |
|---|---|
| 0.1.0 source rebuilt before any change | Same SHA-256 as the shipped 0.1.0 plugin.wasm |
| Native tests | 7 passed |
| PhoeCord runtime at bc45d021 (`harness/tests/phoecord_runtime.rs`) | 5 passed, also under heavy CPU load |
| Bare Wasmtime component host (`harness/tests/component.rs`) | 4 passed |
| 111 old commands, output compared with 0.1.0 | Identical |
| WIT compared with the pinned PhoeCord commit | Identical |
| Slowest command on a 6,600-byte input | About 3.5 ms of the 50 ms the host allows |
| Live test in Discord Phoenix | **Not run**: no PhoeCord install on the test PC |

## Sources checked

- PhoeCord: bc45d021 was the head of its default branch on 2026-12-24.
- Equicord: pinned 3da8577e was the head of `main`, so there were 0 additions and 0 removals. All 374 rows resolve to a source file with a matching name.
- Equicord on Phoenix: its README says it is being rewritten for Phoenix and will replace the current codebase. The repository has no Phoenix plugin interface to target yet.

## Files

- `audit/capabilities.csv`: host operation, evidence, rights, test, fallback and status for every F item.
- `audit/equicord-audit.csv`: all 374 rows. **First pass only**: it uses names, upstream descriptions and PhoeCord's plugin table. Cells marked `unreviewed` have not been assessed. Exclusions are judged from descriptions, and `none found by name` can miss an equivalent with another name.

## Known limits

- Packages cannot read the composer draft, open panels, navigate or restyle the client. This blocks most Composer, Navigation, Reading, Focus and Management items.
- The WASM sandbox has no clock, so items that need the current date cannot use one.
- Built-in PhoeCord plugins run before Starcord and may change `!ok` text first.
- A newline directly after a command name is not accepted and posts the raw text. This is unchanged from 0.1.0.

## Next batch

Not chosen. `audit/capabilities.csv` lists the remaining items as `supported, not started`. Write an acceptance check for each before coding.
