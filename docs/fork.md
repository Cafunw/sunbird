# About this fork

This is a modified version of [Sunbird](https://github.com/sunbird-tools/sunbird), forked on 2027-01-01 at commit `71b30a98` (after v0.9.0). It stays under the EUPL-1.2, like Sunbird (see [LICENSE](../LICENSE)). The git history after that commit lists every change and its date. This fork is not affiliated with the Sunbird project, so report its bugs here and not to Sunbird.

Where it goes is in [ROADMAP.md](../ROADMAP.md), what was found in the code in [audit.md](audit.md), the reference numbers in [performance.md](performance.md) and the comparison with Vencord in [vencord-parity.md](vencord-parity.md).

## What is different

- The desktop runtime leaves Discord's access gate, build expiry and staff flag alone. An account or a build Discord refuses stays refused. Nothing stands in for Nitro, server boosts or Spotify Premium.
- DevTools needs Developer Mode, in Settings, Sunbird.
- `phoenix-inject.exe` with a `phoenix.dll` beside it starts Discord with that DLL. It installs nothing and never updates the loader, so a new version is downloaded by hand.
- Updates, the plugin catalog and `discord.json` come from this repository's releases, and only files signed with this fork's key are taken ([releasing.md](releasing.md)). Plugins from Sunbird's registry or from a repository you add still work, and their updates wait for a click.
- A build made without the key (`keys/update.pub`) takes no loader and no launcher, and reads Sunbird's site for the catalog and plugin updates.
- A plugin may use 128 MiB of memory. One that asks for more stops alone.
- Nothing is published for Android or iOS.

On Linux and macOS, `scripts/sunbird-linux.sh` and `scripts/sunbird-macos.sh` install Sunbird's own loader, not this fork's.

## The Windows package

Run `phoenix-inject.exe`. It finds Discord Phoenix, asks which one when there are several, and restarts it with Sunbird if it is open (`--discord <folder>` names one, `--no-runtime` starts it without Sunbird). Starting Discord any other way runs it unmodified. Plugins are in `plugins`: add one in Settings, Sunbird, from its `.wasm` file.

A client mod is against Discord's Terms of Service, and an account can be limited or banned for it.

## Staying close to upstream

Discord changes its binary often, and Sunbird's locators are what keeps up with it. Every local edit there makes the next merge harder.

- `crates/hook`, `crates/sigs` and `crates/sigscan` stay as upstream has them. Send a fix for them upstream first (Sunbird takes changes through Gerrit, see [CONTRIBUTING.md](../CONTRIBUTING.md)), and carry it here only while it waits there.
- Put new features in crates of their own, and keep the edits that connect them to upstream's files small.
- Merge upstream, never rebase onto it, so published history stays as it is.

```sh
git remote add upstream https://github.com/sunbird-tools/sunbird
git remote set-url --push upstream DISABLED
git fetch upstream
git merge upstream/main
```

This prints what the fork changed in the three crates, and should print nothing or only fixes that wait upstream:

```sh
git diff --stat upstream/main...HEAD -- crates/hook crates/sigs crates/sigscan
```

## Building on Windows

Requirements:

- Rust's `x86_64-pc-windows-msvc` toolchain, at the version `RUSTUP_TOOLCHAIN` names in [ci.yml](../.github/workflows/ci.yml).
- Visual Studio Build Tools with the C++ workload and a Windows SDK.
- `clang-cl`, from either the Visual Studio component "C++ Clang Compiler for Windows" or `winget install LLVM.LLVM`. `sunhook-sys` calls it by name, since MSVC's `cl` cannot assemble ShadowHook's `.S` files.

```powershell
.\scripts\setup-windows.ps1; cargo build --release -p phoenix-loader -p phoenix-inject
```

The setup script puts `clang-cl` on `PATH` for the session. It also repairs `sunhook-sys/shadowhook`, a git symlink that Cargo writes as a text file unless `core.symlinks` is on, which makes the build fail with missing C sources. Run it once per session, and again after `Cargo.lock` moves `sunhook-sys`.

`.\scripts\package-windows.ps1 -Out <folder>` builds the package above from a clean checkout. It also links the C runtime in, which a plain `cargo build` leaves to `VCRUNTIME140.dll`, and needs binaryen's `wasm-opt` for the plugins.

Linux needs `clang`, and macOS needs Xcode's command line tools. Plain `cargo build --release -p phoenix-loader` works on both.

## CI

[ci.yml](../.github/workflows/ci.yml) runs clippy with warnings denied, a build and the tests on Linux, Windows and macOS, plus `cargo audit` on both lockfiles. Its discord job downloads the Windows build [web/discord.json](../web/discord.json) pins, runs every locator on it, and runs the plugins' scenarios with its gateway events. It does not cover what upstream's circus also checks: Android and iOS builds, the pinned Linux and macOS clients, and the live tests on a real client.

[watch-discord.yml](../.github/workflows/watch-discord.yml) asks Discord every hour for the newest Windows build on stable, PTB and canary and runs the locators on each new one. A run that fails means a build loses some: its summary lists them, and GitHub mails the repository's owner if their notification settings say so. A green run means nothing new, or nothing lost. Start it by hand from the Actions tab, with "again" to check the newest builds once more. GitHub stops scheduled runs after 60 days without a commit.

`deploy-site.yml` and `discord.yml` publish Sunbird's site and upload to its Gerrit. They start only by hand, on a schedule or from Sunbird's own infrastructure, and are left in the tree so merges stay clean. Keep both disabled in this repository's Actions settings.
