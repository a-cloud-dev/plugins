import hashlib
import json
import pathlib
import re
import subprocess
import sys

NAMES = re.compile(r"^(licen[cs]e|copying|notice|copyright|ofl|unlicense)", re.I)
FONTS = re.compile(r"^OFL", re.I)


def texts(folder):
    found = [path for path in sorted(folder.iterdir()) if path.is_file() and NAMES.match(path.name)]
    for name in ("licenses", "LICENSES", "fonts", "assets"):
        if (folder / name).is_dir():
            found += [path for path in sorted((folder / name).rglob("*")) if path.is_file() and NAMES.match(path.name)]
    return found


def rust(names):
    call = ["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", "wasm32-unknown-unknown"]
    held = json.loads(subprocess.run(call, check=True, capture_output=True).stdout)
    packages = {package["id"]: package for package in held["packages"]}
    nodes = {node["id"]: node for node in held["resolve"]["nodes"]}
    waiting = [key for key, package in packages.items() if package["name"] in names]
    seen = set()
    while waiting:
        key = waiting.pop()
        if key in seen:
            continue
        seen.add(key)
        waiting += [dep["pkg"] for dep in nodes[key]["deps"] if any(kind["kind"] is None for kind in dep["dep_kinds"])]
    return [packages[key] for key in seen if packages[key]["source"]]


def places(package):
    folder = pathlib.Path(package["manifest_path"]).parent
    found = texts(folder)
    root = folder
    while not found and root.parent != root and not (root / ".git").exists():
        root = root.parent
        found = [path for path in texts(root)] if (root / "Cargo.toml").exists() else []
    return found


def main():
    names, output, modules = sys.argv[1].split(","), sys.argv[2], pathlib.Path(sys.argv[3])
    entries = [(f"{p['name']} {p['version']} ({p['license'] or 'see text'})", places(p)) for p in rust(names)]
    for name in ("react", "react-dom", "scheduler", "lucide-react"):
        folder = modules / name
        about = json.loads((folder / "package.json").read_text())
        entries.append((f"{name} {about['version']} ({about['license']})", texts(folder)))
    for name in ("Carlito 1.104", "Caladea 1.001", "Liberation 2.1.5"):
        entries.append((f"{name}, unchanged, packed as WOFF2 (OFL-1.1)", [pathlib.Path("licences", name.split()[0].lower() + ".txt")]))
    entries.append(("The German word list (CC-BY-SA-4.0)", [pathlib.Path("licences", "german.txt")]))
    entries.append(("The other word lists (MPL-2.0, Dutch BSD-3-Clause)", [pathlib.Path("licences", "lists.txt")]))
    for path in sorted(pathlib.Path("licences", "lists").glob("*.txt")):
        entries.append((f"The other word lists: {path.stem}", [path]))
    groups, missing = {}, []
    for label, files in entries:
        own = pathlib.Path("licences", label.split()[0] + ".txt")
        if not files and own.exists():
            files = [own]
        if not files:
            missing.append(label)
        for path in files:
            text = path.read_text(errors="replace").strip()
            groups.setdefault(hashlib.sha256(" ".join(text.split()).encode()).hexdigest(), (text, set()))[1].add(label)
    parts = ["\n".join(sorted(labels)) + "\n\n" + text for text, labels in sorted(groups.values(), key=lambda held: sorted(held[1]))]
    if missing:
        parts.append("Without a text of their own in their package:\n" + "\n".join(sorted(missing)))
    pathlib.Path(output).write_text(("\n\n" + "=" * 72 + "\n\n").join(parts) + "\n")
    print(len(entries), "packages,", len(groups), "texts,", len(missing), "without:", *sorted(missing))


main()
