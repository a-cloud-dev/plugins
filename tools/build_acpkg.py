import argparse
import gzip
import hashlib
import io
import json
import subprocess
import tarfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PLUGINS_DIR = ROOT / "plugins"


def build_wasm_backends():
    subprocess.run(
        ["cargo", "build", "--workspace", "--target", "wasm32-unknown-unknown", "--release"],
        cwd=ROOT,
        check=True,
    )


def build_web_bundles():
    subprocess.run(["npm", "run", "build:all"], cwd=ROOT, check=True)


def package_plugin(plugin_dir: Path, out_dir: Path) -> dict:
    manifest_path = plugin_dir / "plugin.toml"
    manifest = tomllib.loads(manifest_path.read_text())
    plugin_id = manifest["id"]
    version = manifest["version"]
    crate_name = f"acloud_plugin_{plugin_id.replace('-', '_')}"
    wasm_path = ROOT / "target" / "wasm32-unknown-unknown" / "release" / f"{crate_name}.wasm"
    if not wasm_path.is_file():
        raise FileNotFoundError(f"Compiled WASM not found: {wasm_path}")

    out_dir.mkdir(parents=True, exist_ok=True)
    acpkg_name = f"{plugin_id}-{version}.acpkg"
    acpkg_path = out_dir / acpkg_name

    tar_buf = io.BytesIO()
    with tarfile.open(fileobj=tar_buf, mode="w") as tar:
        def add_bytes(rel: str, data: bytes):
            info = tarfile.TarInfo(rel)
            info.size = len(data)
            info.mode = 0o644
            tar.addfile(info, io.BytesIO(data))

        add_bytes("plugin.toml", manifest_path.read_bytes())
        add_bytes("plugin.wasm", wasm_path.read_bytes())
        readme = plugin_dir / "README.md"
        if readme.is_file():
            add_bytes("README.md", readme.read_bytes())

        assets_dir = plugin_dir / "assets"
        if assets_dir.is_dir():
            for file in sorted(assets_dir.rglob("*")):
                if file.is_file():
                    add_bytes(f"assets/{file.relative_to(assets_dir).as_posix()}", file.read_bytes())

        docs_dir = plugin_dir / "docs"
        if docs_dir.is_dir():
            for file in sorted(docs_dir.rglob("*")):
                if file.is_file() and file.suffix.lower() in (".webp", ".png", ".svg", ".mp4", ".webm"):
                    add_bytes(f"docs/{file.relative_to(docs_dir).as_posix()}", file.read_bytes())

    with acpkg_path.open("wb") as stream:
        with gzip.GzipFile(filename="", mode="wb", fileobj=stream, mtime=0) as gz:
            gz.write(tar_buf.getvalue())

    raw = acpkg_path.read_bytes()
    digest = hashlib.sha256(raw).hexdigest()
    return {
        "id": plugin_id,
        "name": manifest["name"],
        "version": version,
        "description": manifest["description"],
        "category": manifest.get("category", "productivity"),
        "runtime": manifest["runtime"],
        "author": manifest.get("author", "a-cloud-dev/plugins"),
        "homepage": manifest.get("homepage"),
        "file": acpkg_name,
        "sha256": digest,
        "size_bytes": len(raw),
        "wasm_bytes": wasm_path.stat().st_size,
        "min_zone": manifest.get("network", {}).get("default_min_zone", "public"),
        "scopes": manifest.get("capabilities", {}).get("scopes", []),
        "screenshots": manifest.get("screenshots", []),
        "video": manifest.get("video"),
    }


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--skip-build", action="store_true")
    args = parser.parse_args()
    if not args.skip_build:
        build_wasm_backends()
        build_web_bundles()

    results = []
    for plugin_dir in sorted(PLUGINS_DIR.iterdir()):
        if not plugin_dir.is_dir() or not (plugin_dir / "backend" / "Cargo.toml").is_file():
            continue
        results.append(package_plugin(plugin_dir, args.out))
    print(json.dumps(results, indent=2))


if __name__ == "__main__":
    main()
