import tempfile
import tomllib
import unittest
from pathlib import Path

import release

PUBLISHED = '''[[changelog]]
version = "1.0.0"
date = "2026-01-01"

[changelog.entries]
en = ["First."]
de = ["Erstes."]
'''

HEAD = '[names]\nen = "A"\nde = "A"\n\n'


def pending(line: str) -> str:
    return f'[[changelog]]\nversion = "next"\ndate = "2026-01-02"\n\n[changelog.entries]\nen = ["{line}"]\nde = ["Neu."]\n\n'


def entries(text: str) -> list[tuple[str, str, str]]:
    return [(c["version"], c["date"], c["entries"]["en"][0]) for c in tomllib.loads(text)["changelog"]]


class StoreNotes(unittest.TestCase):
    def test_waiting_notes_get_the_version_and_the_day(self) -> None:
        text = release.noted(HEAD + pending("New.") + PUBLISHED, "1.1.0", "2026-03-04")
        self.assertEqual(entries(text), [("1.1.0", "2026-03-04", "New."), ("1.0.0", "2026-01-01", "First.")])

    def test_a_release_without_notes_gets_a_plain_line_in_every_language(self) -> None:
        text = release.noted(HEAD + PUBLISHED, "1.0.1", "2026-03-04")
        self.assertEqual(entries(text)[0], ("1.0.1", "2026-03-04", "Small fixes and improvements."))
        self.assertEqual(tomllib.loads(text)["changelog"][0]["entries"]["de"], ["Kleine Korrekturen und Verbesserungen."])
        self.assertEqual(entries(text)[1][0], "1.0.0")

    def test_a_noted_version_stays_as_it_is(self) -> None:
        self.assertEqual(release.noted(HEAD + PUBLISHED, "1.0.0", "2026-03-04"), HEAD + PUBLISHED)

    def test_a_language_without_a_plain_line_is_refused(self) -> None:
        listing = HEAD.replace('en = "A"', 'en = "A"\nfr = "A"') + PUBLISHED
        with self.assertRaisesRegex(SystemExit, "fr"):
            release.noted(listing, "1.0.1", "2026-03-04")

    def test_only_released_apps_are_written(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            for app, version in (("same", "1.0.0"), ("newer", "1.1.0")):
                (root / "plugins" / app).mkdir(parents=True)
                (root / "plugins" / app / "Cargo.toml").write_text(f'[package]\nname = "{app}"\nversion = "{version}"\n')
                (root / "plugins" / app / "listing.toml").write_text(HEAD + PUBLISHED)
            self.assertEqual(release.write_notes(root, "2026-03-04"), ["newer"])
            self.assertEqual((root / "plugins" / "same" / "listing.toml").read_text(), HEAD + PUBLISHED)


class ChangedApps(unittest.TestCase):
    def test_an_app_folder_tests_that_app(self) -> None:
        self.assertEqual(release.changed(["plugins/mail/src/lib.rs", "README.md"]), ["mail"])

    def test_the_shared_engines_test_office_and_pdf(self) -> None:
        self.assertEqual(release.changed(["kit/shared/src/lib.rs"]), ["office", "pdf"])

    def test_what_every_build_uses_tests_all(self) -> None:
        for path in ("sdk.commit", "build.sh", "rust-toolchain.toml", "clippy.toml", "tsconfig.app.json"):
            self.assertEqual(release.changed([path]), [*release.APPS, *release.COMING], path)

    def test_notes_alone_test_nothing(self) -> None:
        self.assertEqual(release.changed(["README.md", "LICENSE"]), [])


class Configuration(unittest.TestCase):
    def test_every_app_is_released_with_the_version_of_its_crate(self) -> None:
        root = Path(__file__).parent.parent
        manifest = release.read_json(root / ".release-please-manifest.json")
        packages = release.read_json(root / "release-please-config.json")["packages"]
        self.assertEqual(sorted(packages), sorted(f"plugins/{app}" for app in release.APPS if app not in release.HELD))
        for app in release.APPS:
            released = manifest[f"plugins/{app}"]
            first = "0.1.0" if released == "0.0.0" else released
            self.assertEqual(first, release.version(root / "plugins" / app), app)
            if app not in release.HELD:
                self.assertEqual(packages[f"plugins/{app}"]["component"], app)
        self.assertIn(f"apps=({' '.join(release.APPS)})", (root / "build.sh").read_text())
        self.assertIn(f"coming=({' '.join(release.COMING)})", (root / "build.sh").read_text())


if __name__ == "__main__":
    unittest.main()
