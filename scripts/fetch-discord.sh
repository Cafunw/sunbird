#!/usr/bin/env bash
# Downloads a Windows build of Discord Phoenix from Discord's updater, checks it,
# and prints the path of its executable. Needs curl, jq and brotli.
#
#   scripts/fetch-discord.sh <dir>                  the build web/discord.json pins
#   scripts/fetch-discord.sh <dir> <url> <sha256>   another one, as a manifest lists it
set -euo pipefail

dir=$1
if [ $# -eq 1 ]; then
   pin=$(jq -r '.distros["windows-x86_64"] | "\(.url) \(.sha256)"' "$(dirname "$0")/../web/discord.json")
   url=${pin% *} sha256=${pin#* }
else
   url=$2 sha256=$3
fi
if ! [[ $url =~ ^https://[a-z]+\.dl2\.discordapp\.net/distro/phoenix/[A-Za-z0-9._/-]+$ ]]; then
   echo "$url is not on Discord's CDN" >&2
   exit 1
fi

mkdir -p "$dir"
curl -fsS --retry 3 --max-time 900 -o "$dir/full.distro" "$url"
echo "$sha256  $dir/full.distro" | sha256sum --check --quiet >&2
brotli -dc "$dir/full.distro" | tar -x -C "$dir" --wildcards --no-anchored 'Discord*.exe'
rm "$dir/full.distro"
# Its helpers share the name. The client is hundreds of MB, they are a few.
find "$dir" -name '*.exe' -printf '%s %p\n' | sort -rn | sed -n '1s/^[0-9]* //p'
