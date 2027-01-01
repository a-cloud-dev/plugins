import datetime
import json
import os
import re
import sys
import tomllib
from pathlib import Path

APPS = ("calendar", "chat", "contacts", "documents", "forms", "latex", "mail", "office", "orgchart", "pdf", "photos", "projects", "whiteboard", "wiki")
HELD = ("calendar", "chat", "contacts", "office", "pdf", "projects", "wiki")
COMING = ()
SHARED = ("sdk.commit", "build.sh", "rust-toolchain.toml", "clippy.toml", "tsconfig.app.json")
PLAIN = {"en": "Small fixes and improvements.", "de": "Kleine Korrekturen und Verbesserungen."}
WAITING = re.compile(r'^\[\[changelog\]\]\nversion = "next"\ndate = "[^"\n]*"$', re.MULTILINE)


def read_json(path: Path) -> dict:
    return json.loads(path.read_text())


def version(app: Path) -> str:
    return tomllib.loads((app / "Cargo.toml").read_text())["package"]["version"]


def plain_entry(languages: list[str], released: str, today: str) -> str:
    missing = [code for code in languages if code not in PLAIN]
    if missing:
        sys.exit(f"Add a plain line for {', '.join(missing)} to .github/release.py.")
    lines = "".join(f"{code} = [{json.dumps(PLAIN[code], ensure_ascii=False)}]\n" for code in languages)
    return f'[[changelog]]\nversion = "{released}"\ndate = "{today}"\n\n[changelog.entries]\n{lines}\n'


def noted(listing: str, released: str, today: str) -> str:
    read = tomllib.loads(listing)
    if any(change["version"] == released for change in read.get("changelog", [])):
        return listing
    head = f'[[changelog]]\nversion = "{released}"\ndate = "{today}"'
    if WAITING.search(listing):
        return WAITING.sub(head, listing, count=1)
    at = listing.find("[[changelog]]")
    at = len(listing) if at < 0 else at
    return listing[:at] + plain_entry(list(read["names"]), released, today) + listing[at:]


def write_notes(root: Path, today: str) -> list[str]:
    written = []
    for app in sorted(path.parent for path in root.glob("plugins/*/listing.toml")):
        listing = app / "listing.toml"
        before = listing.read_text()
        after = noted(before, version(app), today)
        if after != before:
            listing.write_text(after)
            written.append(app.name)
    return written


def changed(paths: list[str]) -> list[str]:
    if any(path in SHARED for path in paths):
        return [*APPS, *COMING]
    found = {parts[1] for parts in (path.split("/") for path in paths) if parts[0] == "plugins"}
    if any(path.startswith("kit/") for path in paths):
        found |= {"office", "pdf"}
    return [app for app in (*APPS, *COMING) if app in found]


def main(arguments: list[str]) -> None:
    if arguments == ["notes"]:
        today = datetime.datetime.now(datetime.UTC).date().isoformat()
        print(*write_notes(Path.cwd(), today), sep="\n")
    elif arguments == ["changed"]:
        chosen = os.environ.get("CHOSEN", "")
        paths = sys.stdin.read().split()
        apps = [*APPS, *COMING] if chosen == "all" else [chosen] if chosen in (*APPS, *COMING) else changed(paths)
        print(f"apps={json.dumps(apps)}")
    else:
        sys.exit("usage: release.py notes|changed")


if __name__ == "__main__":
    main(sys.argv[1:])
