import argparse
import gzip
import hashlib
import io
import json
import os
import re
import subprocess
import sys
import tarfile
import tomllib
from pathlib import Path
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parents[1]
ID = re.compile(r"[a-z0-9]+(?:-[a-z0-9]+)*")
SEMVER = re.compile(
    r"(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)"
    r"(?:-([0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*))?"
    r"(?:\+([0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*))?"
)


def git(*args, input=None):
    return subprocess.check_output(["git", *args], cwd=ROOT, input=input)


def version(value):
    match = SEMVER.fullmatch(value) if isinstance(value, str) else None
    if not match:
        raise ValueError(f"Invalid SemVer: {value!r}")
    prerelease = match[4]
    parts = prerelease.split(".") if prerelease else []
    if any(p.isdigit() and len(p) > 1 and p.startswith("0") for p in parts):
        raise ValueError(f"Invalid SemVer: {value!r}")
    return (
        *(int(match[i]) for i in (1, 2, 3)),
        not bool(parts),
        tuple((0, int(p)) if p.isdigit() else (1, p) for p in parts),
    )


def local_file(directory, value):
    if not isinstance(value, str) or not value:
        raise ValueError(f"Invalid asset path: {value!r}")
    path = directory / value
    if Path(value).is_absolute() or ".." in Path(value).parts:
        raise ValueError(f"Unsafe asset path: {value}")
    if not path.resolve().is_relative_to(directory.resolve()) or not path.is_file():
        raise ValueError(f"Missing asset: {value}")
    return path


def validate_extension_points(directory, owner):
    relative = "contracts/extension-points.toml"
    if not (directory / relative).exists():
        return
    metadata = tomllib.loads(local_file(directory, relative).read_text())
    points = metadata.get("extension_points")
    if set(metadata) != {"schema", "extension_points"} or type(metadata["schema"]) is not int or metadata["schema"] != 1 or not isinstance(points, list) or not points:
        raise ValueError(f"{owner}: invalid extension-point metadata")
    seen = set()
    for point in points:
        if not isinstance(point, dict) or set(point) != {"id", "version", "stability", "context"}:
            raise ValueError(f"{owner}: invalid extension-point fields")
        name = point["id"]
        if not isinstance(name, str) or not name.startswith(owner + ".") or not all(ID.fullmatch(part) for part in name.split(".")):
            raise ValueError(f"{owner}: extension-point ID must be owned by this plugin")
        version(point["version"])
        if name in seen or point["stability"] != "experimental":
            raise ValueError(f"{owner}: duplicate or unsupported extension point")
        seen.add(name)
        context = point["context"]
        if not isinstance(context, dict) or not context or any(
            not re.fullmatch(r"[a-z][A-Za-z0-9]*", field) or value not in ("string", "integer", "boolean")
            for field, value in context.items()
        ):
            raise ValueError(f"{owner}: invalid extension-point context")


def validate(directory):
    if directory.is_symlink() or directory.parent.is_symlink():
        raise ValueError(f"Symlinked plugin directory: {directory}")
    for path in directory.rglob("*"):
        if path.is_symlink():
            raise ValueError(f"{directory.name}: symlinks are not allowed: {path}")
    manifest = tomllib.loads(local_file(directory, "plugin.toml").read_text())
    for key in ("id", "name", "description", "version", "runtime", "icon"):
        if not isinstance(manifest.get(key), str) or not manifest[key].strip():
            raise ValueError(f"{directory.name}: missing {key}")
    if not ID.fullmatch(directory.name) or manifest["id"] != directory.name:
        raise ValueError(f"{directory.name}: invalid or mismatched id")
    version(manifest["version"])
    validate_extension_points(directory, manifest["id"])
    if manifest["runtime"] not in ("native", "wasm", "http"):
        raise ValueError(f"{directory.name}: unsupported runtime {manifest['runtime']!r}")
    icon = local_file(directory, manifest["icon"])
    if icon.suffix.lower() != ".svg" or "<svg" not in icon.read_text():
        raise ValueError(f"{directory.name}: invalid SVG icon")
    screenshots = manifest.get("screenshots", [])
    if not isinstance(screenshots, list):
        raise ValueError(f"{directory.name}: screenshots must be a list")
    for screenshot in screenshots:
        local_file(directory, screenshot)
    video = manifest.get("video")
    if video is not None:
        vpath = local_file(directory, video)
        if vpath.suffix.lower() not in (".mp4", ".webm"):
            raise ValueError(f"{directory.name}: unsupported video format {video}")
    readme = local_file(directory, "README.md").read_text()
    for target in re.findall(r"!?\[[^\]]*\]\(([^\s)]+)(?:\s+[^)]*)?\)", readme):
        parsed = urlsplit(target)
        if parsed.scheme in ("https", "http", "mailto") or target.startswith("#"):
            continue
        if parsed.scheme or parsed.netloc:
            raise ValueError(f"Unsupported README link: {target}")
        local_file(directory, unquote(parsed.path).removeprefix("./"))
    if manifest["runtime"] == "native":
        docs = directory / "docs"
        if not docs.is_dir() or not any(p.is_file() for p in docs.rglob("*")):
            raise ValueError(f"{directory.name}: missing documentation")
        source = directory / "src"
        if not any(source.rglob("*.rs")):
            raise ValueError(f"{directory.name}: missing Rust source")
        if not any(p.is_file() for ext in ("*.tsx", "*.jsx", "*.ts", "*.js") for p in source.rglob(ext)):
            raise ValueError(f"{directory.name}: missing frontend source")
    elif manifest["runtime"] == "wasm":
        has_wasm = (
            (directory / "plugin.wat").is_file()
            or (directory / "plugin.wasm").is_file()
            or (directory / "backend" / "Cargo.toml").is_file()
        )
        if not has_wasm:
            raise ValueError(f"{directory.name}: missing backend/Cargo.toml, plugin.wat, or plugin.wasm")
    return manifest


def changed_paths(base, head):
    return git("diff", "--no-renames", "--name-only", "-z", base, head, "--", "plugins").decode().split("\0")


def changed_plugins(base, head):
    result = set()
    for path in changed_paths(base, head):
        if path == "plugins":
            raise ValueError("The plugins directory cannot be replaced")
        parts = path.split("/")
        if len(parts) >= 2 and parts[0] == "plugins" and parts[1]:
            result.add(parts[1])
    return sorted(result)


def old_manifest(base, plugin):
    path = f"plugins/{plugin}/plugin.toml"
    if not git("ls-tree", "--name-only", base, "--", path).strip():
        return None
    return tomllib.loads(git("show", f"{base}:{path}").decode())


def archive(directory, manifest, output):
    output.mkdir(parents=True, exist_ok=True)
    name = f'{manifest["id"]}-{manifest["version"]}'
    data = io.BytesIO()
    with tarfile.open(fileobj=data, mode="w") as tar:
        for path in sorted(directory.rglob("*")):
            if not path.is_file():
                continue
            content = path.read_bytes()
            info = tarfile.TarInfo(f"{name}/{path.relative_to(directory).as_posix()}")
            info.size = len(content)
            info.mode = 0o644
            tar.addfile(info, io.BytesIO(content))
    package = output / f"{name}.tar.gz"
    with package.open("wb") as stream:
        with gzip.GzipFile(filename="", mode="wb", fileobj=stream, mtime=0) as compressed:
            compressed.write(data.getvalue())
    digest = hashlib.sha256(package.read_bytes()).hexdigest()
    package.with_suffix(package.suffix + ".sha256").write_text(f"{digest}  {package.name}\n")


def smoke_test(directory):
    src = directory / "src"
    rust_files = sorted(str(path) for path in src.rglob("*.rs")) if src.is_dir() else []
    if rust_files:
        subprocess.run(
            ["rustfmt", "--check", "--edition", "2024", "--config", "skip_children=true", *rust_files],
            check=True,
        )
    if directory.name in ("projects", "wiki") and (directory / "src").is_dir():
        environment = dict(os.environ, PLUGIN_SMOKE_DIR=str(directory))
        subprocess.run(
            ["node", "--experimental-strip-types", "--test", str(ROOT / "tools" / "plugin_smoke.mjs")],
            env=environment,
            check=True,
        )
    custom = directory / "tests" / "smoke.py"
    if custom.is_file():
        subprocess.run([sys.executable, str(custom)], cwd=directory, check=True)


def package_one(plugin, output, smoke=False):
    if not ID.fullmatch(plugin):
        raise ValueError(f"Invalid plugin directory: {plugin}")
    directory = ROOT / "plugins" / plugin
    if not directory.is_dir():
        raise ValueError(f"Unknown plugin: {plugin}")
    manifest = validate(directory)
    if smoke:
        smoke_test(directory)
    archive(directory, manifest, output)
    return [{"id": plugin, "version": manifest["version"]}]


def check(base, head, output, smoke=False, require_bump=False):
    releases = []
    paths = changed_paths(base, head)
    for plugin in changed_plugins(base, head):
        if not ID.fullmatch(plugin):
            raise ValueError(f"Invalid plugin directory: {plugin}")
        directory = ROOT / "plugins" / plugin
        if not directory.is_dir():
            raise ValueError(f"Plugin removal requires a separate release policy: {plugin}")
        manifest = validate(directory)
        previous = old_manifest(base, plugin)
        prefix = f"plugins/{plugin}/"
        release_changes = any(
            path.startswith(prefix)
            and path != prefix + "README.md"
            and not path.startswith(prefix + "docs/")
            for path in paths
        )
        if previous and version(manifest["version"]) < version(previous["version"]):
            raise ValueError(f"{plugin}: version cannot decrease")
        if require_bump and previous and release_changes and version(manifest["version"]) <= version(previous["version"]):
            raise ValueError(f"{plugin}: increase version for release-relevant changes")
        if smoke:
            smoke_test(directory)
        if not previous or version(manifest["version"]) > version(previous["version"]):
            archive(directory, manifest, output)
            releases.append({"id": plugin, "version": manifest["version"]})
    return releases


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--base")
    parser.add_argument("--head", default="HEAD")
    parser.add_argument("--plugin")
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--smoke", action="store_true")
    parser.add_argument("--require-bump", action="store_true")
    args = parser.parse_args()
    try:
        if args.plugin:
            releases = package_one(args.plugin, args.output, args.smoke)
        else:
            if not args.base:
                raise ValueError("--base or --plugin is required")
            base = args.base
            if not base.strip("0"):
                base = git("hash-object", "-w", "-t", "tree", "--stdin", input=b"").decode().strip()
            releases = check(base, args.head, args.output, args.smoke, args.require_bump)
        args.output.mkdir(parents=True, exist_ok=True)
        (args.output / "releases.json").write_text(json.dumps(releases))
        print(json.dumps(releases))
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        print(error, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
