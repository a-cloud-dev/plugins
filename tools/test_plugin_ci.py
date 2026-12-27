import hashlib
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import plugin_ci
import plugin_release


class PluginTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.directory = self.root / "plugins" / "sample"
        for name, content in {
            "plugin.toml": 'id = "sample"\nname = "Sample"\ndescription = "Example"\nversion = "1.0.0"\nruntime = "native"\nicon = "assets/icon.svg"\nscreenshots = ["docs/example.webp"]\nvideo = "docs/demo.mp4"\n',
            "assets/icon.svg": "<svg></svg>",
            "docs/example.webp": "image",
            "docs/demo.mp4": "video",
            "README.md": "![Example](docs/example.webp)\n[Demo](docs/demo.mp4)",
            "src/lib.rs": "pub fn example() {}",
            "src/page.tsx": "export const Page = () => null",
        }.items():
            path = self.directory / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content)
        self.original_root = plugin_ci.ROOT
        plugin_ci.ROOT = self.root
        self.addCleanup(setattr, plugin_ci, "ROOT", self.original_root)
        self.git("init", "-q")
        self.git("config", "user.email", "test@example.invalid")
        self.git("config", "user.name", "Test")
        self.commit()

    def git(self, *args):
        return subprocess.check_output(["git", *args], cwd=self.root, text=True).strip()

    def commit(self):
        self.git("add", "plugins")
        self.git("commit", "-qm", "test")
        return self.git("rev-parse", "HEAD")

    def test_semver(self):
        values = ["1.0.0-alpha", "1.0.0-alpha.1", "1.0.0-alpha.beta", "1.0.0-beta", "1.0.0", "1.0.1"]
        self.assertEqual(values, sorted(values, key=plugin_ci.version))
        for value in ("01.0.0", "1.0", "1.0.0-01"):
            with self.assertRaises(ValueError):
                plugin_ci.version(value)
        self.assertEqual(plugin_ci.version("1.0.0+a"), plugin_ci.version("1.0.0+b"))

    def test_apps_built_by_build_sh_are_left_to_it(self):
        base = self.git("rev-parse", "HEAD")
        app = self.root / "plugins" / "app"
        app.mkdir()
        (app / "listing.toml").write_text('category = "work"\n')
        (app / "plugin.toml").write_text("[lookups]\n")
        head = self.commit()
        self.assertEqual(plugin_ci.check(base, head, self.root / "out"), [])

    def test_docs_do_not_require_release(self):
        base = self.git("rev-parse", "HEAD")
        (self.directory / "README.md").write_text("Updated")
        head = self.commit()
        self.assertEqual(plugin_ci.check(base, head, self.root / "out", require_bump=True), [])

    def test_source_requires_bump_and_archive_is_reproducible(self):
        base = self.git("rev-parse", "HEAD")
        (self.directory / "src/lib.rs").write_text("pub fn changed() {}")
        head = self.commit()
        with self.assertRaisesRegex(ValueError, "increase version"):
            plugin_ci.check(base, head, self.root / "out", require_bump=True)
        manifest = self.directory / "plugin.toml"
        manifest.write_text(manifest.read_text().replace("1.0.0", "1.1.0"))
        head = self.commit()
        output = self.root / "out"
        self.assertEqual(plugin_ci.check(base, head, output, require_bump=True), [{"id": "sample", "version": "1.1.0"}])
        package = output / "sample-1.1.0.tar.gz"
        digest = hashlib.sha256(package.read_bytes()).hexdigest()
        self.assertIn(digest, package.with_suffix(".gz.sha256").read_text())
        plugin_ci.check(base, head, output, require_bump=True)
        self.assertEqual(digest, hashlib.sha256(package.read_bytes()).hexdigest())

    def test_downgrade_and_symlinks_are_rejected(self):
        base = self.git("rev-parse", "HEAD")
        manifest = self.directory / "plugin.toml"
        manifest.write_text(manifest.read_text().replace("1.0.0", "0.9.0"))
        head = self.commit()
        with self.assertRaisesRegex(ValueError, "cannot decrease"):
            plugin_ci.check(base, head, self.root / "out")
        (self.directory / "src" / "link").symlink_to(self.root)
        with self.assertRaisesRegex(ValueError, "symlinks"):
            plugin_ci.validate(self.directory)

    def test_missing_assets_and_bad_video_fail(self):
        (self.directory / "docs/demo.mp4").unlink()
        with self.assertRaisesRegex(ValueError, "Missing asset"):
            plugin_ci.validate(self.directory)

    def test_plugin_owned_experimental_extension_point(self):
        path = self.directory / "contracts/extension-points.toml"
        path.parent.mkdir()
        metadata = (
            'schema = 1\n[[extension_points]]\nid = "sample.issue.sidebar"\n'
            'version = "0.1.0"\nstability = "experimental"\ncontext = { issueId = "integer" }\n'
        )
        path.write_text(metadata)
        plugin_ci.validate(self.directory)
        for old, replacement, error in (
            ("sample.issue.sidebar", "other.issue.sidebar", "owned"),
            ("0.1.0", "latest", "Invalid SemVer"),
            ("experimental", "stable", "unsupported"),
            ('"integer"', '"any"', "context"),
        ):
            with self.subTest(replacement=replacement):
                path.write_text(metadata.replace(old, replacement))
                with self.assertRaisesRegex(ValueError, error):
                    plugin_ci.validate(self.directory)

    def test_existing_release_repairs_missing_assets(self):
        out = self.root / "out"
        out.mkdir()
        (out / "sample-1.0.0.tar.gz").write_bytes(b"pkg")
        (out / "sample-1.0.0.acpkg").write_bytes(b"binary")
        (out / "sample-1.0.0.acpkg.sha256").write_text("checksum")
        (out / "sample-1.0.0.tar.gz.sha256").write_text("abc  sample-1.0.0.tar.gz\n")
        (out / "releases.json").write_text('[{"id":"sample","version":"1.0.0"}]')
        with mock.patch.object(plugin_release, "existing_assets", return_value={"sample-1.0.0.tar.gz"}):
            with mock.patch.object(plugin_release, "run") as run_mock:
                plugin_release.release(out, "0" * 40)
                run_mock.assert_called_once_with(
                    "gh", "release", "upload", "sample-v1.0.0",
                    str(out / "sample-1.0.0.tar.gz.sha256"),
                    str(out / "sample-1.0.0.acpkg"),
                    str(out / "sample-1.0.0.acpkg.sha256"), "--clobber",
                )


if __name__ == "__main__":
    unittest.main()
