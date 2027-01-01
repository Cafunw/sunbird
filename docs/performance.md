# Reference numbers

Measured on 2027-01-01 on a Ryzen 7 9800X3D with Windows 11. Compare a change only with a run on the same machine, and say which Discord build it was.

What is not here: scrolling and frame times, voice, and anything over days of use. Those need the live tests against Microcord ([ROADMAP.md](../ROADMAP.md), stage 2).

## In the real client

Discord Phoenix 2.0.102170 in Windows Sandbox (8 CPUs, 4 GiB), with no network and no account, so it stands at its first screen. One run per row, each read 35 to 45 s after the start, for the main process. Times have steps of about half a second.

| Start | Window after | Private memory | Working set | CPU time |
|---|---|---|---|---|
| Discord alone | 0.8 s | 79 MB | 161 MB | 3.5 s |
| Discord alone, again | 0.8 s | 79 MB | 161 MB | 2.9 s |
| Upstream `71b30a98`, first start | 20.3 s | 90 MB | 671 MB | 74.4 s |
| Upstream, later start | 4.5 s | 84 MB | 195 MB | 4.0 s |
| This fork, first start | 30.7 s | 92 MB | 686 MB | 94.7 s |
| This fork, later start | 5.3 s | 84 MB | 196 MB | 4.9 s |
| This fork, later start, again | 2.9 s | 84 MB | 196 MB | 3.8 s |
| This fork, 94 plugins on | 2.9 s | 205 MB | 224 MB | 4.0 s |

- **Without plugins, the loader costs about 5 MB of private memory and 35 MB of working set.** Hooking took 0.23 to 0.31 s by the loader's own log.
- **The first start on a Discord build is slow**, because the locators read the 569 MB executable. It took 15 to 31 s over four runs, two of them not in the table, during which no window shows. The result is saved, so it comes once per Discord or Sunbird update. The difference between upstream and this fork is within that spread: the fork removed locators and added none.
- **All 94 plugins that support Windows cost about 120 MB more.** They all started and reported no error, without an account to work on.
- Every hook landed: 93 of 93 here and 97 of 97 upstream. The four missing ones are those this fork removed on purpose (`access_gate`, `notification_gate`, `build_expiry`, `staff`).

## Signed in

The same Discord build on the owner's own account and Windows, at commit `3d426b99`. One run per row, each read a minute after the window showed, so small differences are noise.

| Start | Window after | Private memory | Working set | CPU time |
|---|---|---|---|---|
| Discord alone | 1.6 s | 209 MB | 302 MB | 8.3 s |
| This fork, first start | 19.8 s | not read at a minute | | |
| This fork, later start | 2.6 s | 201 MB | 324 MB | 11.2 s |
| This fork, 44 plugins on | 4.0 s | 253 MB | 332 MB | 9.9 s |

All 91 hooks landed, and the 44 plugins, none of which may write to the account or reach the web, started without an error. Discord did not crash in about six minutes with the mod. What the plugins draw was not looked at.

## Plugins

Three runs of `phoenix-perf` on the 101 release plugins, with the real runtime and a stand-in for Discord. Each plugin runs alone in its own process. Medians over the three runs:

| | Lowest | Median | Highest |
|---|---|---|---|
| Runtime and plugin start, nothing compiled yet | 31 ms | 55 ms | 153 ms (hide-media) |
| Reload from the compiled copy | 1.0 ms | 1.6 ms | 5.4 ms (hide-media) |
| Private memory, runtime included | 4.2 MiB | 5.0 MiB | 7.2 MiB (hide-media) |
| Time a `MESSAGE_CREATE` holds the gateway thread, p50 | 1.2 us | 1.2 us | 64 us (example) |

81 of 98 leave `MESSAGE_CREATE` alone. The ones that hold it longest, apart from the example plugin:

| Plugin | p50 | p99 |
|---|---|---|
| valid-user | 52 us | 117 us |
| hide-media | 39 us | 84 us |
| no-blocked-messages | 31 us | 70 us |
| no-profile-themes | 31 us | 72 us |
| block-keywords | 30 us | 67 us |

With all 98 on in one process, over the three runs: 152 to 156 MiB of private memory, 164 to 167 us (p99 315 to 326 us) of the gateway thread and 0.92 to 1.01 ms of CPU time on all threads per message, and at most 0.3% of one core while idle.

## Size and locators

| | |
|---|---|
| `phoenix.dll`, as packaged | 42.3 MB, of which code is about 35 MB and constants 7 MB |
| `phoenix-inject.exe`, as packaged | 1.07 MB |
| 101 plugins | 4.1 MB, the largest 124 KB |
| `sigscan check` on `Discord.exe` 2.0.102170 | 203 of 203 found, 8.4 to 8.5 s, 53 s of CPU time, 733 MiB peak (three runs) |

`sigscan check` runs every locator without using saved results, so it is an upper bound for the work of a first start and not its time.

## Tests on the unmodified code

Rust 1.101.0 on Windows, sources equal to `71b30a98`: 748 workspace tests passed and 6 were ignored (they need Discord's phone packages), all 571 plugin scenarios passed as the Windows client with the events of 2.0.102170, and 98 plugins started, stopped and restarted on the stand-in, with 3 that do not support Windows.

## Measure again

```powershell
cargo build --release -p phoenix-perf -p stand-in -p sigscan -p plugin-pack
$t = "target\release"; $discord = "<folder>\Discord.exe"
& $t\plugin-pack.exe (Get-ChildItem plugins -Directory | Where-Object { Test-Path "$($_.FullName)\Cargo.toml" }).FullName --out $t\plugins
& $t\sigscan.exe $discord events | Set-Content $t\windows.events -Encoding ascii
& $t\phoenix-perf.exe $t\stand_in.dll $t\windows.events $t\plugins windows
```

`sigscan` only reads the executable. For the real client, use Windows Sandbox or another VM without an account. Phoenix keeps its login in Windows' credential store and not in its data folder, so a second data folder on the same user still signs in as that user.
