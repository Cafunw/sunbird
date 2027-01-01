# Audit of the forked code

State of `71b30a98`, the commit this fork starts from, read on 2027-01-01. "Done" marks what this branch already changed. Stages are those of [ROADMAP.md](../ROADMAP.md).

This is a reading of the riskiest paths (updater, launcher, plugin hosts, debug shell, access patches) and of tool output. It is not a proof for each of the 2,608 `unsafe` blocks, and nobody outside the project has reviewed it.

## Security

| # | Finding | Evidence | Weight | Plan |
|---|---|---|---|---|
| 1 | Loader and launcher updates are not signed. What the site serves is accepted when it starts with `MZ`, carries the `phoenix-version:` marker and matches a CRC-32 from the same site, then runs inside Discord. Whoever controls the site or its DNS and certificate runs code on every install. | `is_loader` in `crates/inject/src/main.rs`, the CRC check in `crates/runtime/src/update.rs` | High | Done: a release's files are checked against its signed list (`crates/trust`, [releasing.md](releasing.md)). A build without the key takes no loader and no launcher |
| 2 | Plugin updates have the same trust, and apply on start without asking. They run in the sandbox with the grants the plugin already had, and a wider grant needs the user. | `check_and_apply_plugins`, `crates/runtime/src/update.rs`, called from `crates/runtime-desktop/src/lib.rs` | Medium | Done: only plugins from a signed release apply on their own. Without a key they still come from Sunbird's site, and wait for a click |
| 3 | A WebAssembly plugin has a CPU budget and a stack limit but no memory limit. The store is made without a limiter, so one plugin can grow to 4 GiB inside Discord. | `store` in `crates/runtime/src/wasm/session.rs` | Medium | Done: 128 MiB for all of a plugin's memories (`crates/runtime/src/wasm/memory.rs`). One that asks for more stops alone with that reason |
| 4 | Every JavaScript plugin shares one runtime and one 128 MiB heap, so one plugin can starve the others. | `HEAP_LIMIT` in `crates/runtime/src/js/mod.rs` | Medium | Stage 3 |
| 5 | The desktop runtime opened Discord's access gate for refused accounts, kept expired builds connecting and could show staff pages. | `open_access_gate`, `remove_build_expiry`, `staff.rs` | Policy | Done on desktop. The Android and iOS code still does it (`crates/runtime-mobile/src/{gate,staff,socket}.rs`, `crates/patcher`), so this fork publishes nothing for phones |
| 6 | Some opt-in features stood in for paid or blocked access: a Premium Spotify profile for Listen Along, Go Live's Nitro and boost qualities, Nitro-locked emojis and stickers, and YouTube embeds their owners keep off other sites. | the tweaks `spotify-free-listen-along`, `unlock-stream-quality` and `youtube-embed-unblock`, `emoji.rs` and `sticker.rs` in `crates/runtime-desktop` | Policy | Done on desktop: the code is gone, and a plugin that asks for it is refused. The phone code still unlocks emojis (`crates/runtime-mobile/src/patches/emoji.rs`), and is not published |
| 7 | The Android signing key is public, in the repository. Anyone can sign an APK that installs over one made here. | `crates/patcher/keys/phoenix.pk8` | High for phones | No phone builds before a private key exists |
| 8 | The debug shell runs JavaScript with the Discord session. On desktop it starts only with DevTools and wants a per-start token. On Android it has a switch, off by default, and no token. | `crates/runtime/src/remote.rs` | Low on desktop | Done on desktop: it stays shut until the user turns on Developer Mode, and closes when they turn it off |
| 9 | The shell's token comes from `RandomState`, which the standard library does not promise is fit for secrets. | `random_token`, `crates/runtime/src/remote.rs` | Low | Done: the token comes from the OS's random source |
| 10 | Plugins in the registry are checked against a SHA-256 from the registry itself. Nothing ties a plugin to its author. | `crates/runtime/src/plugin_registry.rs` | Medium | Stage 3 |

Held up on reading: telemetry of Sunbird's own was not found, `authorization` and cookie headers are masked in the DevTools network list, secret settings are scrubbed from the console, `SUNBIRD_SITE` takes only HTTPS or loopback, and native plugin code needs the user's consent per library hash. `cargo audit` reports no known vulnerability in either lockfile, and one yanked package (`pin-project-lite` 0.2.18).

## Technical debt

- **Locators are the running cost.** In an earlier test, source from 2026-12-15 missed 44 of 140 locators on build 2.0.102170, and source from 2026-12-21 missed 45 of 173. The network hooks survived both. Upstream's fixes are what keeps the fork alive, hence the rule in [fork.md](fork.md).
- **New Discord builds.** Done: CI runs the locators and the plugins' scenarios on the pinned Windows build, and an hourly check reports builds that lose locators ([fork.md](fork.md)). Upstream's live test on a real client still has no counterpart here.
- **Large files:** `runtime-desktop/src/modal.rs` (7,504 lines), `runtime-desktop/src/js/ui.rs` (4,591), `sigs/src/locate.rs` (4,585), `runtime/src/wasm/imports.rs` (4,582). Splitting them here would make every merge harder, so leave that to upstream.
- **Whole responses are buffered** when a plugin hooks them, which loses streaming for large ones (`crates/runtime-desktop/src/discord.rs`).
- **The plugin API is `sunbird:plugin@0.1.0`**, without a promise to stay compatible. `plugin-pack wit-check` compares two versions and is the tool to hold one.
- **Windows needs setup by hand** for `clang-cl` and a git symlink. Done: `scripts/setup-windows.ps1`.

The sources hold no TODO or FIXME, clippy's pedantic and nursery groups pass with warnings denied, and 2,618 `SAFETY` comments stand beside the 2,608 `unsafe` blocks.

## Dependencies

Each crate's declared dependencies were searched for in its sources, by package and library name. All of them are used, so none was removed.

| | Packages |
|---|---|
| Root `Cargo.lock` | 269 |
| In the Windows loader | 149 |
| In the Windows launcher | 16 |

Crates present in two versions in the Windows loader: `block-buffer`, `cpufeatures`, `crypto-common`, `digest`, `hashbrown`, `miniz_oxide`, `sha2`, `syn` and `wasmparser`. Most come in through wasmtime, and go when it updates. What weighs most is wasmtime with Cranelift and the component model. It is also the plugin sandbox, so the way to a smaller loader is precompiled plugins that need no compiler on the user's machine, measured first (stage 2), and not dropping it.
