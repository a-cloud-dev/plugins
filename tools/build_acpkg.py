import argparse
import hashlib
import io
import json
import os
import subprocess
import sys
import tarfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PLUGINS_DIR = ROOT / "plugins"
DESIGN_ENGINE_FILES = ("design-worker.js", "acloud_design_engine.js", "acloud_design_engine_bg.wasm")
ENGINE_FILES = (
    "worker.js",
    "worker-handler.js",
    "acloud_editor_wasm.js",
    "acloud_editor_wasm_bg.wasm",
)


def build_wasm_backends(plugin=None):
    packages = ["-p", f"acloud-plugin-{plugin}"] if plugin else ["--workspace"]
    subprocess.run(
        ["cargo", "build", "--locked", *packages, "--target", "wasm32-unknown-unknown", "--release"],
        cwd=ROOT,
        check=True,
    )


def build_web_bundles():
    subprocess.run(["npm", "run", "build:all"], cwd=ROOT, check=True)


def package_plugin(plugin_dir: Path, out_dir: Path, engines_dir: Path | None) -> dict:
    manifest_path = plugin_dir / "plugin.toml"
    manifest = tomllib.loads(manifest_path.read_text())
    plugin_id = manifest["id"]
    version = manifest["version"]
    crate_name = f"acloud_plugin_{plugin_id.replace('-', '_')}"
    wasm_path = ROOT / "target" / "wasm32-unknown-unknown" / "release" / f"{crate_name}.wasm"
    if not wasm_path.is_file():
        raise FileNotFoundError(f"Compiled WASM not found: {wasm_path}")

    for editor in manifest.get("contributes", {}).get("editors", []):
        if plugin_id != "design" and editor.get("mode") == "canvas" and not (plugin_dir / editor["entry"]).is_file():
            raise FileNotFoundError(f"Build the {plugin_id} editor before packaging")

    out_dir.mkdir(parents=True, exist_ok=True)
    acpkg_name = f"{plugin_id}-{version}.acpkg"
    acpkg_path = out_dir / acpkg_name

    tar_buf = io.BytesIO()
    with tarfile.open(fileobj=tar_buf, mode="w") as tar:
        seen: set[str] = set()

        def add_bytes(rel: str, data: bytes):
            if rel in seen:
                return
            seen.add(rel)
            info = tarfile.TarInfo(rel)
            info.size = len(data)
            info.mode = 0o644
            tar.addfile(info, io.BytesIO(data))

        add_bytes("manifest.toml", manifest_path.read_bytes())
        add_bytes("plugin.wasm", wasm_path.read_bytes())
        readme = plugin_dir / "README.md"
        if readme.is_file():
            add_bytes("README.md", readme.read_bytes())

        editors = manifest.get("contributes", {}).get("editors", [])
        engine_kind = next(
            (ed.get("id") for ed in editors if ed.get("mode") == "engine"),
            None,
        )
        if engine_kind and plugin_id != "design" and engines_dir is not None:
            src_engine = engines_dir / engine_kind
            if not src_engine.is_dir():
                raise FileNotFoundError(f"Real WASM engine dir missing: {src_engine}")
            for fname in ENGINE_FILES:
                fpath = src_engine / fname
                if not fpath.is_file():
                    raise FileNotFoundError(f"Missing engine file: {fpath}")
                add_bytes(f"assets/{fname}", fpath.read_bytes())

        assets_dir = plugin_dir / "assets"
        if assets_dir.is_dir():
            for file in sorted(assets_dir.rglob("*")):
                if file.is_file():
                    relative = file.relative_to(assets_dir).as_posix()
                    if (engine_kind and file.name == "editor.html") or (
                        plugin_id == "design" and (relative == "editor.html" or relative.startswith(("figcraft-licenses/", "media/")) or relative in DESIGN_ENGINE_FILES)
                    ):
                        continue
                    add_bytes(f"assets/{relative}", file.read_bytes())

        if plugin_id == "design":
            design_dist = os.environ.get("FIGCRAFT_ENGINE_DIST")
            if not design_dist:
                raise ValueError("Build the a.cloud headless Design engine and set FIGCRAFT_ENGINE_DIST to its output directory")
            generated = Path(design_dist)
            for filename in DESIGN_ENGINE_FILES:
                artifact = (generated / filename).read_bytes()
                if not artifact or (filename.endswith(".wasm") and not artifact.startswith(bytes.fromhex("0061736d01000000"))):
                    raise ValueError(f"Invalid headless Design artifact: {filename}")
                add_bytes(f"assets/{filename}", artifact)
            licenses = generated / "figcraft-licenses"
            for filename in ("LICENSE-APACHE", "LICENSE-MIT", "NOTICE", "ACLOUD.md"):
                if not (licenses / filename).is_file():
                    raise ValueError(f"Missing FigCraft redistribution notice: {filename}")
            for file in sorted(licenses.rglob("*")):
                if file.is_file():
                    add_bytes(f"assets/figcraft-licenses/{file.relative_to(licenses).as_posix()}", file.read_bytes())

        docs_dir = plugin_dir / "docs"
        if docs_dir.is_dir():
            for file in sorted(docs_dir.rglob("*")):
                if file.is_file() and file.suffix.lower() in (".webp", ".png", ".svg", ".mp4", ".webm"):
                    add_bytes(f"docs/{file.relative_to(docs_dir).as_posix()}", file.read_bytes())

    if plugin_id == "design" and tar_buf.tell() > 48 * 1024 * 1024:
        raise ValueError("Design package exceeds the plugin host's unpacked size limit")
    zst_bytes = subprocess.check_output(
        ["zstd", "-q", "-15", "-c"],
        input=tar_buf.getvalue(),
    )
    if plugin_id == "design" and len(zst_bytes) > 16 * 1024 * 1024:
        raise ValueError("Design package exceeds the plugin host 16 MiB upload cap")
    acpkg_path.write_bytes(zst_bytes)
    digest = hashlib.sha256(zst_bytes).hexdigest()
    return {
        "id": plugin_id,
        "name": manifest["name"],
        "version": version,
        "file": acpkg_name,
        "sha256": digest,
        "size_bytes": len(zst_bytes),
        "engine_kind": engine_kind,
    }


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--engines-dir", type=Path, default=None)
    parser.add_argument("--skip-build", action="store_true")
    parser.add_argument("--plugin", choices=["design"], help="Build and package only the self-contained Design editor")
    args = parser.parse_args()
    if not args.skip_build:
        build_wasm_backends(args.plugin)
        if not args.plugin:
            build_web_bundles()

    results = []
    dirs = [PLUGINS_DIR / args.plugin] if args.plugin else sorted(PLUGINS_DIR.iterdir())
    for plugin_dir in dirs:
        if not plugin_dir.is_dir() or not (plugin_dir / "backend" / "Cargo.toml").is_file():
            continue
        if not args.plugin and plugin_dir.name == "design" and not os.environ.get("FIGCRAFT_ENGINE_DIST"):
            print("Skipping Design: FIGCRAFT_ENGINE_DIST was not supplied; no fallback image is packaged.", file=sys.stderr)
            continue
        results.append(package_plugin(plugin_dir, args.out, args.engines_dir))
    print(json.dumps(results, indent=2))


if __name__ == "__main__":
    main()
