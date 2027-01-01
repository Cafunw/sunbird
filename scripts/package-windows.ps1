<#
.SYNOPSIS
Builds this fork's Windows package: launcher, loader and plugins in one folder.

.DESCRIPTION
   .\scripts\setup-windows.ps1
   .\scripts\package-windows.ps1 -Out D:\sunbird-fork

Needs binaryen's wasm-opt on PATH or named in WASM_OPT, and the toolchain
plugins\rust-toolchain.toml names, which rustup fetches by itself.

The launcher loads the phoenix.dll beside it and never fetches another one.
Plugins are not installed by it: add the ones you want in Settings, Sunbird,
from their .wasm files.

-Release also lays out the files of a release, which installed copies update
from, in a second folder (docs/releasing.md). It needs the public update key in
keys\update.pub, or in SUNBIRD_UPDATE_KEY.
#>
param(
   [Parameter(Mandatory)] [string]$Out,
   [string]$Release
)

$ErrorActionPreference = "Stop"
$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
# These two can stand in for paid or blocked access (docs/audit.md, finding 6).
$LeftOut = "better-youtube-embeds", "spotify-tweaks"

foreach ($folder in @($Out, $Release) -ne "") {
   if ((Test-Path $folder) -and (Get-ChildItem $folder -Force | Select-Object -First 1)) { throw "$folder is not empty" }
}
$Out = (New-Item -ItemType Directory -Force $Out).FullName
if ($Release) { $Release = (New-Item -ItemType Directory -Force $Release).FullName }

$keyFile = Join-Path $RepoRoot "keys\update.pub"
if (-not $env:SUNBIRD_UPDATE_KEY -and (Test-Path $keyFile)) {
   # A comment line comes first.
   $env:SUNBIRD_UPDATE_KEY = (Get-Content $keyFile)[1].Trim()
}
if ($Release -and -not $env:SUNBIRD_UPDATE_KEY) { throw "a release needs the update key in $keyFile" }

# Linked in, since a Windows without the Visual C++ runtime has no VCRUNTIME140.dll.
$flags = $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS
$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = "$flags -Ctarget-feature=+crt-static".Trim()

Push-Location $RepoRoot
try {
   if (git status --porcelain) { throw "commit first, so the package names the source it was built from" }
   # Apart from the plugin packer, whose dependencies would add features to the loader's.
   cargo build --locked --release -p phoenix-loader -p phoenix-inject
   if ($LASTEXITCODE) { throw "the loader did not build" }
   cargo build --locked --release -p plugin-pack
   if ($LASTEXITCODE) { throw "plugin-pack did not build" }
   $built = Join-Path (cargo metadata --format-version 1 --no-deps --locked | ConvertFrom-Json).target_directory "release"

   $plugins = Get-ChildItem plugins -Directory |
      Where-Object { (Test-Path (Join-Path $_.FullName "Cargo.toml")) -and $_.Name -notin $LeftOut }
   $packed = & (Join-Path $built "plugin-pack.exe") @($plugins.FullName) --out (Join-Path $Out "plugins")
   if ($LASTEXITCODE) { throw "the plugins did not build" }
   if ($Release) {
      cargo build --locked --release -p phoenix-release
      if ($LASTEXITCODE) { throw "phoenix-release did not build" }
      $manifests = Join-Path $built "packed.jsonl"
      [IO.File]::WriteAllLines($manifests, [string[]]$packed)
   }
   # Unlisted plugins are for tests and examples.
   $packed | ConvertFrom-Json | Where-Object { $_.manifest.unlisted } |
      ForEach-Object { Remove-Item (Join-Path $Out "plugins\$($_.name).wasm") }

   Copy-Item (Join-Path $built "phoenix.dll"), (Join-Path $built "phoenix-inject.exe"), LICENSE $Out
   # The EUPL asks for a pointer to the source, and the README's links are relative to it.
   $source = "$((git remote get-url origin) -replace '\.git$')/blob/$(git rev-parse HEAD)"
   $readme = [IO.File]::ReadAllText("$RepoRoot\docs\fork.md") -replace '\]\(\.\./', "]($source/" -replace '\]\((?!https?:)', "]($source/docs/"
   [IO.File]::WriteAllText((Join-Path $Out "README.md"), $readme)
   if ($Release) {
      & (Join-Path $built "phoenix-release.exe") $Out $manifests web\discord.json $Release
      if ($LASTEXITCODE) { throw "the release was not laid out" }
   }
   "Built from $($source.Replace('/blob/', '/tree/'))" | Set-Content (Join-Path $Out "SOURCE.txt") -Encoding ascii
} finally {
   Pop-Location
   $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = $flags
}

$sums = Get-ChildItem $Out -Recurse -File | Sort-Object FullName | ForEach-Object {
   "{0}  {1}" -f (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLower(), $_.FullName.Substring($Out.Length + 1).Replace("\", "/")
}
# sha256sum -c reads a carriage return as part of the name.
[IO.File]::WriteAllText((Join-Path $Out "SHA256SUMS"), ($sums -join "`n") + "`n")
"packaged $($sums.Count) files in $Out"
