# Starcord ledger

Resume from here. IDs are stable: F001-F120 roadmap, E001-E374 Equicord rows, command numbers in Commands.md.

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

All are text commands that need no new rights:

| ID | Acceptance check |
|---|---|
| F004 grapheme count | A family emoji counts as 1 |
| F005 reading time | 400 words at a documented 200 words per minute gives 2 min |
| F006 line frequencies | `a, b, a` gives a 2, b 1 |
| F008 expand tabs | `a<Tab>b` puts b at column 5 with 4-column stops |
| F009 NFC | `e` + U+0301 becomes U+00E9 |
| F010 sort checklist | Open items come before done items, order otherwise kept |
| F040 remove brackets | `<https://example.org>` becomes `https://example.org` |
| F091 Unix timestamp | `1700000000` becomes `<t:1700000000:F>` |
