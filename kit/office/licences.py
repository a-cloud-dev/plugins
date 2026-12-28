import hashlib
import json
import pathlib
import re
import subprocess
import sys
import tomllib

ENGINE = pathlib.Path(".engine").resolve()
NAMES = re.compile(r"^(licen[cs]e|copying|notice|copyright|ofl|unlicense)", re.I)
ABSENT = (
    re.compile(r"^- Ubuntu Light \(via the epaint_default_fonts crate\).*\n", re.M),
    re.compile(r"^Ubuntu-Light\.ttf is provided by epaint_default_fonts.*?^DEALINGS IN THE FONT SOFTWARE\.\n+", re.M | re.S),
)
HELD = re.compile(r"include_(?:bytes|str)!\s*\(\s*\"([^\"]+)\"")
STANDARD = {
    "symphonia": "terms/mpl.txt",
    "ratex": "ratex.txt",
    "accesskit": "terms/apache.txt",
    "ecolor": "terms/apache.txt",
    "emath": "terms/apache.txt",
    "i_overlay": "terms/apache.txt",
}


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
    return [packages[key] for key in seen if packages[key]["source"] or ENGINE in pathlib.Path(packages[key]["manifest_path"]).parents]


def changed():
    lines = "".join(path.read_text() for path in sorted(pathlib.Path("patches").glob("*.patch")))
    return {ENGINE / "crates" / name / "Cargo.toml" for name in re.findall(r"^\+\+\+ b/crates/([^/]+)/", lines, re.M)}


def titled(package):
    ours = ", changed by a.cloud" if pathlib.Path(package["manifest_path"]) in changed() else ""
    return f"{package['name']} {package['version']} ({package['license'] or 'see text'}){ours}"


def places(package):
    folder = pathlib.Path(package["manifest_path"]).parent
    found = texts(folder)
    root = folder
    while not found and root.parent != root and not (root / ".git").exists():
        root = root.parent
        found = [path for path in texts(root)] if (root / "Cargo.toml").exists() else []
    return found


def own(label):
    name = label.split()[0]
    path = pathlib.Path("licences", name + ".txt")
    if path.exists():
        return [path]
    return [pathlib.Path("licences", text) for start, text in STANDARD.items() if re.match(rf"{start}(-|$)", name)]


def inside(path, engines):
    held = path.read_bytes()
    middle = range(len(held) // 2, max(len(held) - 80, len(held) // 2 + 1))
    part = next((held[at:][:80] for at in middle if len(set(held[at:][:80])) > 20), b"")
    return bool(part) and any(part in engine for engine in engines)


def embedded(packages, engines):
    found = {}
    for package in packages:
        for source in pathlib.Path(package["manifest_path"]).parent.rglob("*.rs"):
            for name in HELD.findall(source.read_text(errors="replace")):
                path = (source.parent / name).resolve()
                if path.is_file() and path.stat().st_size > 200 and inside(path, engines):
                    found[path] = hashlib.sha256(path.read_bytes()).hexdigest()
    return found


def lying(assets):
    app = assets.parent.parent
    folders = (assets, assets / "fonts", assets / "words", app / "assets", app / "templates")
    made = {".js", ".wasm", ".txt"}
    return [path.resolve() for folder in folders for path in sorted(folder.iterdir()) if path.is_file() and path.suffix not in made]


def data(packages, assets):
    engines = [path.read_bytes() for path in sorted(assets.glob("*.wasm"))]
    folders = {package["name"]: pathlib.Path(package["manifest_path"]).parent for package in packages}
    named, parts = set(), []
    for entry in tomllib.loads(pathlib.Path("licences", "data.toml").read_text())["data"]:
        folder = folders[entry["package"]] if "package" in entry else pathlib.Path("licences")
        files = [path for name in entry["files"] for path in sorted((folder / name).parent.glob(pathlib.Path(name).name))]
        absent = [path.name for path in files if "package" in entry and not inside(path, engines)]
        if absent or not files:
            sys.exit(f"named but not shipped: {entry['name']} {absent}")
        named |= {hashlib.sha256(path.read_bytes()).hexdigest() for path in files}
        text = [(folder / entry["text"]).read_text().strip()] if "text" in entry and entry["licence"] != "public domain" else []
        parts.append("\n\n".join(["\n".join([entry["name"], entry["source"], entry["licence"]]), *text]))
    shipped = embedded(packages, engines) | {path: hashlib.sha256(path.read_bytes()).hexdigest() for path in lying(assets)}
    if unnamed := [path.name for path, key in shipped.items() if key not in named]:
        sys.exit(f"shipped but not named in licences/data.toml: {unnamed}")
    return parts


def main():
    names, output, modules = sys.argv[1].split(","), sys.argv[2], pathlib.Path(sys.argv[3])
    packages = rust(names)
    entries = [(titled(package), places(package)) for package in packages]
    for name in ("react", "react-dom", "scheduler", "lucide-react"):
        folder = modules / name
        about = json.loads((folder / "package.json").read_text())
        entries.append((f"{name} {about['version']} ({about['license']})", texts(folder)))
    for path in sorted(pathlib.Path("licences", "lists").glob("*.txt")):
        entries.append((f"The other word lists: {path.stem}", [path]))
    groups, missing = {}, []
    for label, files in entries:
        files = files or own(label)
        if not files:
            missing.append(label)
        for path in files:
            text = path.read_text(errors="replace")
            for passage in ABSENT:
                text = passage.sub("", text)
            text = text.strip()
            groups.setdefault(hashlib.sha256(" ".join(text.split()).encode()).hexdigest(), (text, set()))[1].add(label)
    parts = data(packages, pathlib.Path(output).parent)
    parts += ["\n".join(sorted(labels)) + "\n\n" + text for text, labels in sorted(groups.values(), key=lambda held: sorted(held[1]))]
    if missing:
        parts.append("Without a text of their own in their package:\n" + "\n".join(sorted(missing)))
    pathlib.Path(output).write_text(("\n\n" + "=" * 72 + "\n\n").join(parts) + "\n")
    print(len(entries), "packages,", len(groups), "texts,", len(missing), "without:", *sorted(missing))


main()
