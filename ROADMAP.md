# Roadmap of this fork

Goal: a client mod for Discord Phoenix on the level of Vencord, native, without a network proxy, private and light. Windows x86-64 comes first. What upstream Sunbird already does well stays as it is.

Each stage ends when its exit check passes, not on a date. Every change builds and passes the tests, and a change meant to make something faster or smaller shows numbers from before and after ([docs/performance.md](docs/performance.md)).

Standing rules:

- Upstream stays merged, and `crates/hook`, `crates/sigs` and `crates/sigscan` stay as upstream has them ([docs/fork.md](docs/fork.md)).
- No telemetry, no collecting of credentials, and nothing that gets around an access restriction or a paid feature.
- Working code is not rewritten for its language. Nothing ships as a stub, and a feature counts as supported on a platform only after it ran there.
- EUPL-1.2 and every notice stay. Code from GPL projects is not copied in.

## Stage 0: foundation (done)

- [x] Fork with upstream attached, CI on Windows, Linux and macOS, one setup script for Windows.
- [x] Unmodified code built and tested, with reference numbers for the real client, plugins, locators and size.
- [x] Audit of security, debt and dependencies ([docs/audit.md](docs/audit.md)).
- [x] Every Vencord plugin compared and classed ([docs/vencord-parity.md](docs/vencord-parity.md)).
- [x] Access gate, build expiry and staff patches out of the desktop runtime.
- [x] A Windows package that never replaces itself with Sunbird's build. It ran on Discord 2.0.102170 in an offline VM with every hook landed and 94 plugins on, and signed in with 44.

## Stage 1: trust (done)

1. ~~Sign the loader, launcher and plugin index with an offline key, bound to version and file name, and check the signature before anything is installed. CRC-32 stays as a check for damage only.~~ Done ([docs/releasing.md](docs/releasing.md)).
2. ~~Serve updates, `discord.json` and the plugin index from this fork's releases, and turn the updater back on.~~ Done with the first release, `v2027.01.01.1305-3d426b99`.
3. ~~Give each WebAssembly plugin a memory limit, and show a plugin that hits it as failed.~~ Done: 128 MiB.
4. ~~Settle the host code that stands in for paid or blocked access (audit, finding 6).~~ Removed on desktop. The phone code stays as upstream has it, and no phone build is published (finding 5).
5. ~~Keep the debug shell shut unless Developer Mode is on, and make its token from the OS's random source.~~ Done.

Exit: an unsigned, altered or older update is refused in a test, and a plugin that allocates without end takes only itself down. Both hold.

## Stage 2: keeping up with Discord

1. ~~Run the locator check, the plugin start check and the plugins' scenarios in CI on the pinned Windows build.~~ Done.
2. ~~Watch Discord's stable, PTB and canary manifests, and report the locators each new build loses.~~ Done. On 2027-01-01 canary 2.0.102346 lost 96 of 203, PTB 2.0.102154 none.
3. Run the Windows client in an offline VM for every release, as the first package was, and then signed in against Microcord, upstream's stand-in server, never against a real account.
4. Shorten the first start on a new Discord build, which shows no window for 15 to 31 s: look at it with a profiler first, tell the user it is working, and try shipping located results for the pinned build.
5. Then what costs most after it: the 120 MB that all plugins together take, the time they hold the gateway thread, and the 42 MB loader.

Exit: a new Discord build is reported within an hour with the features it loses, and a release that is slower or larger than the last by a set margin fails.

## Stage 3: plugin platform

1. Freeze `sunbird:plugin` at 1.0 and hold it with `plugin-pack wit-check` in CI.
2. TypeScript plugins: types and a template for the JavaScript host that exists, bundled with esbuild, and a heap of its own for each plugin. They keep the same permissions as WebAssembly plugins.
3. Author signatures in the plugin index, the permissions shown before an install, and written review rules.

Exit: someone outside the project writes, signs and ships a plugin without touching the core, once in Rust and once in TypeScript.

## Stage 4: Vencord's plugins

In this order, each with a scenario test for the behavior it copies:

1. Possible with today's API and used daily: MessageLinkEmbeds, MessageClickActions, QuickReply, VoiceDownload, DirectFileDownload, CopyFileContents, UserMessagesPronouns, ShowConnections, MutualGroupDMs, SpotifyControls, CustomRPC.
2. The rest of that list: ExpressionManager, IgnoreActivities, FriendInvites and the others.
3. One host hook that opens several plugins at once: the emoji autocomplete (FavoriteEmojiFirst, NoServerEmojis), the reply preview (ReplyTimestamp, ValidReply), links as they open (OpenInApp, AlwaysTrust), then the volume mixer (VolumeBooster).
4. Import of Vencord's settings for plugins that exist here. Its CSS themes do not carry over, since Phoenix has no CSS engine for Discord's classes.

Exit: every plugin in the first two classes of the comparison is there or has a written reason.

## Stage 5: themes

1. A theme editor with live preview over the element rules that exist (`docs/element-rules.md`).
2. Theme sharing through the signed index.
3. Selectors for the surfaces themes cannot reach yet, sent upstream.

Exit: a theme made in the editor installs from the index on another machine and looks the same.

## Stage 6: stable release

1. A signed Windows installer, rollback to the previous loader, and crash reports that stay on the machine until the user sends one.
2. Linux, then macOS, each after its own run on a real client.

Exit: two Discord updates in a row pass without a broken start.

## Not planned

- A network proxy. Requests, responses and both gateway directions are already hooked in the process.
- A layer that runs Vencord's own TypeScript plugins. They patch webpack modules Phoenix does not have.
- Android and iOS builds, until a private signing key and devices to test on exist.
