import hashlib
import json
import pathlib
import re
import subprocess
import sys
import tomllib

NAMES = re.compile(r"^(licen[cs]e|copying|notice|copyright|ofl|unlicense)", re.I)
HELD = re.compile(r"include_bytes!\s*\(\s*\"([^\"]+)\"")
ALIKE = {"cmyk.jpg"}


def lying(folder):
    return [path for path in sorted(folder.iterdir()) if path.is_file() and NAMES.match(path.name) and path.suffix != ".toml"]


def texts(folder):
    found = lying(folder)
    for name in ("licenses", "LICENSES"):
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
        found = lying(root) if (root / "Cargo.toml").exists() else []
        if "MIT" in (package["license"] or ""):
            found = [path for path in found if not path.name.upper().startswith("NOTICE")]
    return found


def inside(path, engines):
    held = path.read_bytes()
    part = held[len(held) // 2 :][:80]
    return any(part in engine for engine in engines)


def embedded(packages, engines):
    found = {}
    for package in packages:
        for source in pathlib.Path(package["manifest_path"]).parent.rglob("*.rs"):
            for name in HELD.findall(source.read_text(errors="replace")):
                path = (source.parent / name).resolve()
                if path.is_file() and path.stat().st_size > 200 and path.name not in ALIKE and inside(path, engines):
                    found[hashlib.sha256(path.read_bytes()).hexdigest()] = path
    return found


def data(packages, engines):
    folders = {package["name"]: pathlib.Path(package["manifest_path"]).parent for package in packages}
    found, named, parts = embedded(packages, engines), set(), []
    for entry in tomllib.loads(pathlib.Path("licences", "data.toml").read_text())["data"]:
        folder = folders[entry["package"]]
        files = [path for name in entry["files"] for path in sorted((folder / name).parent.glob(pathlib.Path(name).name))]
        absent = [path.name for path in files if not inside(path, engines)]
        if absent or not files:
            sys.exit(f"named but not shipped: {entry['name']} {absent}")
        named |= {hashlib.sha256(path.read_bytes()).hexdigest() for path in files}
        head = [entry["name"], entry["source"], entry["licence"], ", ".join(path.name for path in files)]
        text = [(folder / entry["text"]).read_text().strip()] if "text" in entry else []
        parts.append("\n".join(head) + "".join("\n\n" + part for part in text))
    if unnamed := [path.name for key, path in found.items() if key not in named]:
        sys.exit(f"shipped but not named in licences/data.toml: {unnamed}")
    return parts


def models(assets):
    text = pathlib.Path("licences", "reading", "tesseract.txt").read_text()
    if unnamed := [path.stem for path in sorted(assets.glob("*.bin")) if not re.search(rf"\b{path.stem}\b", text)]:
        sys.exit(f"language models not named in licences/reading/tesseract.txt: {unnamed}")


def main():
    names, output, modules = sys.argv[1].split(","), sys.argv[2], pathlib.Path(sys.argv[3])
    packages = rust(names)
    assets = pathlib.Path(output).parent
    engines = [path.read_bytes() for path in (assets / "view.wasm", assets / "editor.wasm")]
    models(assets)
    entries = [(f"{p['name']} {p['version']} ({p['license'] or 'see text'})", places(p)) for p in packages]
    for name in ("react", "react-dom", "scheduler", "lucide-react", "react-reconciler", "valibot"):
        folder = modules / name
        if not folder.exists():
            folder = (modules / "@a-cloud" / "ui").resolve() / "node_modules" / name
        about = json.loads((folder / "package.json").read_text())
        entries.append((f"{name} {about['version']} ({about['license']})", texts(folder)))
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
    parts = data(packages, engines)
    parts += ["\n".join(sorted(labels)) + "\n\n" + text for text, labels in sorted(groups.values(), key=lambda held: sorted(held[1]))]
    parts += [path.read_text().strip() for path in sorted(pathlib.Path("licences", "reading").glob("*.txt"))]
    if missing:
        parts.append("Without a text of their own in their package:\n" + "\n".join(sorted(missing)))
    pathlib.Path(output).write_text(("\n\n" + "=" * 72 + "\n\n").join(parts) + "\n")
    print(len(entries), "packages,", len(groups), "texts,", len(missing), "without:", *sorted(missing))


main()
