"""Prints the licenses of the Rust crates that are linked into DCS.exe."""
import json
import pathlib
import subprocess
import sys

target = sys.argv[1]
meta = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--format-version=1", "--locked", "--filter-platform", target]))
packages = {p["id"]: p for p in meta["packages"]}
nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}

# Follow normal dependencies only: build and test tools are not part of the program.
todo, used = [meta["resolve"]["root"]], set()
while todo:
    current = todo.pop()
    if current in used:
        continue
    used.add(current)
    todo += [d["pkg"] for d in nodes[current]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]
used.remove(meta["resolve"]["root"])

texts, missing = {}, []
for package in sorted((packages[i] for i in used), key=lambda p: (p["name"], p["version"])):
    label = f'{package["name"]} {package["version"]} ({package["license"] or "see text"})'
    folder = pathlib.Path(package["manifest_path"]).parent
    files = [f for f in sorted(folder.iterdir())
             if f.is_file() and f.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE", "UNLICENSE"))]
    if not files:
        missing.append(f'{label}  {package["repository"] or ""}')
    for f in files:
        texts.setdefault(f.read_text(encoding="utf-8", errors="replace").strip(), []).append(label)

print("DCS.exe contains the open source Rust libraries below.\n")
if missing:
    print("Libraries whose package has no license file. The license is the one named here:\n")
    print("\n".join(missing), "\n")
for text, labels in texts.items():
    print("=" * 100)
    print("\n".join(dict.fromkeys(labels)), "\n")
    print(text, "\n")
