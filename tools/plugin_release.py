import argparse
import json
import subprocess
from pathlib import Path


def run(*args, capture=False):
    return subprocess.run(args, check=True, text=True, capture_output=capture)


def existing_assets(tag):
    result = subprocess.run(
        ["gh", "release", "view", tag, "--json", "assets"],
        text=True,
        capture_output=True,
    )
    if result.returncode != 0:
        return None
    data = json.loads(result.stdout or "{}")
    return {asset["name"] for asset in data.get("assets", [])}


def release(directory, commit, tag_separator="-v"):
    releases = json.loads((directory / "releases.json").read_text())
    for item in releases:
        plugin, version = item["id"], item["version"]
        tag = f"{plugin}{tag_separator}{version}"
        package = directory / f"{plugin}-{version}.tar.gz"
        checksum = package.with_suffix(package.suffix + ".sha256")
        binary = directory / f"{plugin}-{version}.acpkg"
        binary_checksum = binary.with_suffix(binary.suffix + ".sha256")
        assets = [package, checksum, binary, binary_checksum]
        if not all(path.is_file() for path in assets):
            raise ValueError(f"Missing release assets for {plugin}")
        present = existing_assets(tag)
        if present is not None:
            missing = [str(p) for p in assets if p.name not in present]
            if missing:
                run("gh", "release", "upload", tag, *missing, "--clobber")
            continue
        existing = subprocess.run(
            ["git", "rev-parse", "--verify", f"refs/tags/{tag}^{{commit}}"],
            text=True,
            capture_output=True,
        )
        if existing.returncode == 0:
            if existing.stdout.strip() != commit:
                raise ValueError(f"Tag {tag} already points to a different commit")
        else:
            run(
                "gh", "api", "repos/{owner}/{repo}/git/refs", "-X", "POST",
                "-f", f"ref=refs/tags/{tag}", "-f", f"sha={commit}",
            )
        run(
            "gh", "release", "create", tag, *(str(path) for path in assets),
            "--verify-tag", "--title", f"{plugin} {version}",
            "--notes", f"Source release for {plugin} {version}.",
            *(["--prerelease"] if "-" in version.split("+", 1)[0] else []),
        )


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--directory", type=Path, required=True)
    parser.add_argument("--commit", required=True)
    parser.add_argument("--tag-separator", default="-v")
    args = parser.parse_args()
    release(args.directory, args.commit, args.tag_separator)


if __name__ == "__main__":
    main()
