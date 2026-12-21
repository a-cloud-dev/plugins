import argparse
import hashlib
import io
import re
import subprocess
import tarfile
import tomllib
from pathlib import Path, PurePosixPath

COMPRESSED_LIMIT = 16 * 1024 * 1024
EXPANDED_LIMIT = 48 * 1024 * 1024
ENTRY_LIMIT = 256
WASM = b"\x00asm\x01\x00\x00\x00"


def inspect(path):
    if path.stat().st_size > COMPRESSED_LIMIT:
        raise ValueError("Package exceeds size limit")
    process = subprocess.Popen(["zstd", "-d", "-q", "-c", str(path)], stdout=subprocess.PIPE)
    try:
        data = process.stdout.read(EXPANDED_LIMIT + 1)
        if len(data) > EXPANDED_LIMIT:
            raise ValueError("Uncompressed package exceeds size limit")
        if process.wait() != 0:
            raise ValueError("Invalid zstd package")
    finally:
        if process.poll() is None:
            process.kill()
        process.stdout.close()
        process.wait()
    files = {}
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:") as archive:
        for member in archive:
            if len(files) >= ENTRY_LIMIT:
                raise ValueError("Package exceeds entry limit")
            name = member.name
            parts = PurePosixPath(name).parts
            if member.type not in (tarfile.REGTYPE, tarfile.AREGTYPE) or member.size > EXPANDED_LIMIT or not parts or name.startswith("/") or ".." in parts or "\\" in name or name in files:
                raise ValueError(f"Invalid package member: {name}")
            files[name] = archive.extractfile(member).read()
    manifest = tomllib.loads(files["manifest.toml"].decode())
    pid, version = manifest["id"], manifest["version"]
    if not re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*", pid):
        raise ValueError("Invalid plugin ID")
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version):
        raise ValueError("Invalid release version")
    if path.name != f"{pid}-{version}.acpkg":
        raise ValueError("Package filename does not match manifest")
    if not files.get("plugin.wasm", b"").startswith(WASM):
        raise ValueError("Invalid plugin WASM")
    for editor in manifest.get("contributes", {}).get("editors", []):
        for template in editor.get("templates", []):
            name = f"assets/templates/{editor['id']}/{template['id']}/{template['main']}"
            if not files.get(name):
                raise ValueError(f"Missing template: {name}")
        if editor.get("mode") == "engine":
            for asset in ("worker.js", "worker-handler.js", "acloud_editor_wasm.js", "acloud_editor_wasm_bg.wasm"):
                content = files.get(f"assets/{asset}", b"")
                if not content or (asset.endswith(".wasm") and not content.startswith(WASM)):
                    raise ValueError(f"Missing or invalid engine asset: {asset}")
        elif editor.get("mode") == "canvas":
            if not files.get(editor["entry"]):
                raise ValueError("Missing canvas entry")
    return manifest


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("packages", nargs="+", type=Path)
    for path in parser.parse_args().packages:
        inspect(path)
        checksum = path.with_suffix(".acpkg.sha256").read_text().split()
        if checksum != [hashlib.sha256(path.read_bytes()).hexdigest(), path.name]:
            raise ValueError(f"Checksum mismatch: {path}")


if __name__ == "__main__":
    main()
