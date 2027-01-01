# Releasing

Installed copies update from this repository's GitHub releases and take only files that `SHA256SUMS` lists, once its signature in `SHA256SUMS.minisig` fits the public key built into them. The secret key signs on the owner's own machine and never goes to GitHub, CI or any other server.

## The key

`keys/update.pub` is the public half, and `scripts/package-windows.ps1` builds it into the binaries. The secret half was made on 2027-01-01 at `%USERPROFILE%\.rsign\sunbird-fork.key`, **without a password**: whoever can read that file can sign. Give it a password, which the command below asks for, and keep a copy of the file and the password offline.

```powershell
winget install jedisct1.minisign
minisign -C -s "$HOME\.rsign\sunbird-fork.key"
```

To make a new key, `cargo install rsign2 --locked`, then `rsign generate -E -p keys\update.pub -s <file>`.

Every installed copy trusts this one key for good:

- If the secret key is lost, no installed copy can update again. Users have to install a new build by hand.
- If it leaks, whoever has it and can also publish here can run code on every install. Make a new key, publish builds with it, and tell users to install one by hand.

## Each release

1. Start from a clean checkout of the commit to release, with CI green on it. Versions are the commit's date and hash, and a copy never goes back to an older one, so a bad release is fixed by a newer release and not by deleting it.
2. Build and lay out the files:

   ```powershell
   .\scripts\setup-windows.ps1
   .\scripts\package-windows.ps1 -Out D:\sunbird-fork -Release D:\sunbird-release
   ```

3. Try the package, at least in an offline VM ([performance.md](performance.md) says why not on your own account).
4. Sign the list, and check it with the committed key:

   ```powershell
   rsign sign -s "$HOME\.rsign\sunbird-fork.key" -x D:\sunbird-release\SHA256SUMS.minisig D:\sunbird-release\SHA256SUMS
   rsign verify -p keys\update.pub -x D:\sunbird-release\SHA256SUMS.minisig D:\sunbird-release\SHA256SUMS
   ```

5. Create a GitHub release with the tag `v<version>` and upload every file of `D:\sunbird-release` to it. Copies read `releases/latest`, so the release must not be a draft or a prerelease. The Prerelease channel reads a release tagged `prerelease-build` instead.

New users download `sunbird-windows-x86_64.exe`, which installs itself and fetches the rest.

## What the signature does not cover

- Discord's own packages. They come from Discord's servers and are checked against the SHA-256 in `discord.json`, which is signed.
- Plugins from Sunbird's registry and from repositories a user adds. Those are checked against the hash in their own index, run in the sandbox with the permissions shown, and their updates wait for a click.
- A server that keeps serving the same old release. Copies then simply don't update.
