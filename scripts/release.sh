#!/usr/bin/env bash
# Builds target/dist/zorduzd-eran-<version>.zip. Run on a PC with the game installed (Linux or WSL).
# Optional: PRESETS=<folder> adds its .preset files to the zip. They are not in this repository.
set -euo pipefail
cd "$(dirname "$0")/.."
target=x86_64-pc-windows-gnu
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
grep -q "<Version>$version</Version>" src/zorduzd-eran.csproj
grep -q "PLUGIN_VERSION = \"$version\"" src/Plugin.cs

cargo test
dotnet run --project tests/plugin -- assets/aircraft_defaults.cfg
# Keep the builder's home folder out of the files.
RUSTFLAGS="--remap-path-prefix=$HOME=/build" cargo build --release --target $target
rm -rf target/plugin src/obj
dotnet build -c Release -p:PathMap="$PWD=/src" src/zorduzd-eran.csproj

# All files below BepInEx/plugins/zorduzd-eran: the mod managers and a manual extract both end up there.
root=target/dist/stage/BepInEx/plugins/zorduzd-eran
rm -rf target/dist
mkdir -p "$root/DCS World/bin" "$root/MOZA files/aircraft_database"
cp target/plugin/bin/Release/netstandard2.1/zorduzd-eran.dll README.md LICENSE.md "$root/"
cp target/$target/release/DCS.exe assets/aircraft_defaults.cfg "$root/DCS World/bin/"
cp moza_aircraft_database/*.json "$root/MOZA files/aircraft_database/"
if [ -n "${PRESETS:-}" ]; then
  mkdir "$root/MOZA files/presets"
  cp "$PRESETS"/*.preset "$root/MOZA files/presets/"
fi
python3 scripts/third_party_licenses.py $target > "$root/THIRD-PARTY-LICENSES.txt"
(cd target/dist/stage && python3 -m zipfile -c "../zorduzd-eran-$version.zip" BepInEx)
ls -l target/dist/*.zip
