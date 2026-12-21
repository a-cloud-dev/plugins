import argparse
import hashlib
import io
import json
import subprocess
import tarfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PLUGINS_DIR = ROOT / "plugins"
ENGINE_FILES = (
    "worker.js",
    "worker-handler.js",
    "acloud_editor_wasm.js",
    "acloud_editor_wasm_bg.wasm",
)


def package_plugin(plugin_dir: Path, out_dir: Path, engines_dir: Path | None) -> dict:
    manifest_path = plugin_dir / "plugin.toml"
    manifest = tomllib.loads(manifest_path.read_text())
    plugin_id = manifest["id"]
    version = manifest["version"]
    crate_name = f"acloud_plugin_{plugin_id.replace('-', '_')}"
    wasm_path = ROOT / "target" / "wasm32-unknown-unknown" / "release" / f"{crate_name}.wasm"
    if not wasm_path.is_file():
        raise FileNotFoundError(f"Compiled WASM not found: {wasm_path}")
    if wasm_path.read_bytes()[:8] != b"\x00asm\x01\x00\x00\x00":
        raise ValueError(f"Invalid WASM: {wasm_path}")

    for editor in manifest.get("contributes", {}).get("editors", []):
        if editor.get("mode") == "canvas":
            entry = plugin_dir / editor["entry"]
            if not entry.is_file() or entry.stat().st_size == 0:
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
        if engine_kind and engines_dir is None:
            raise FileNotFoundError(f"Real WASM engine assets required for {plugin_id}")
        if engine_kind and engines_dir is not None:
            src_engine = engines_dir / engine_kind
            if not src_engine.is_dir():
                raise FileNotFoundError(f"Real WASM engine dir missing: {src_engine}")
            for fname in ENGINE_FILES:
                fpath = src_engine / fname
                if not fpath.is_file():
                    raise FileNotFoundError(f"Missing engine file: {fpath}")
                if not fpath.stat().st_size:
                    raise ValueError(f"Empty engine file: {fpath}")
                if fname.endswith(".wasm") and fpath.read_bytes()[:8] != b"\x00asm\x01\x00\x00\x00":
                    raise ValueError(f"Invalid engine WASM: {fpath}")
                add_bytes(f"assets/{fname}", fpath.read_bytes())

        assets_dir = plugin_dir / "assets"
        if assets_dir.is_dir():
            for file in sorted(assets_dir.rglob("*")):
                if file.is_file():
                    if engine_kind and file.name == "editor.html":
                        continue
                    add_bytes(f"assets/{file.relative_to(assets_dir).as_posix()}", file.read_bytes())

        docs_dir = plugin_dir / "docs"
        if docs_dir.is_dir():
            for file in sorted(docs_dir.rglob("*")):
                if file.is_file() and file.suffix.lower() in (".webp", ".png", ".svg", ".mp4", ".webm"):
                    add_bytes(f"docs/{file.relative_to(docs_dir).as_posix()}", file.read_bytes())

    zst_bytes = subprocess.check_output(
        ["zstd", "-q", "-15", "-c"],
        input=tar_buf.getvalue(),
    )
    acpkg_path.write_bytes(zst_bytes)
    digest = hashlib.sha256(zst_bytes).hexdigest()
    acpkg_path.with_suffix(".acpkg.sha256").write_text(f"{digest}  {acpkg_name}\n")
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
    parser.add_argument("--plugin", action="append")
    args = parser.parse_args()
    results = []
    for plugin in sorted(set(args.plugin or [p.parent.name for p in PLUGINS_DIR.glob("*/plugin.toml")])):
        if not plugin or any(c not in "abcdefghijklmnopqrstuvwxyz0123456789-" for c in plugin):
            raise ValueError(f"Invalid plugin: {plugin}")
        plugin_dir = PLUGINS_DIR / plugin
        manifest = tomllib.loads((plugin_dir / "plugin.toml").read_text())
        if manifest["id"] != plugin:
            raise ValueError(f"Plugin ID mismatch: {plugin}")
        if not args.skip_build:
            cargo = tomllib.loads((plugin_dir / "backend" / "Cargo.toml").read_text())
            subprocess.run(
                ["cargo", "build", "--locked", "--release", "--target", "wasm32-unknown-unknown", "-p", cargo["package"]["name"]],
                cwd=ROOT, check=True,
            )
            web = plugin_dir / "web"
            if (web / "package.json").is_file():
                subprocess.run(["npm", "run", "build", "--prefix", str(web)], cwd=ROOT, check=True)
        results.append(package_plugin(plugin_dir, args.out, args.engines_dir))
    print(json.dumps(results, indent=2))


if __name__ == "__main__":
    main()
