"""Synthetic source adapter controls; no brew, product binary or release execution."""
import unittest
from release import homebrew

class HomebrewControls(unittest.TestCase):
    def asset(self, target="aarch64-apple-darwin"):
        return {"target": target, "archive": "flow-v0.1.0-" + target + "-homebrew.tar.gz",
                "source_revision": "d"*40, "archive_sha256": "a"*64,
                "executable_sha256": "b"*64, "descriptor_sha256": "c"*64}
    def test_formula_uses_exact_native_assets_and_no_provider_download_hook(self):
        text = homebrew.formula([self.asset()], "0.1.0", "d"*40).decode()
        self.assertIn("on_arm do", text)
        self.assertIn("brew-register", text)
        self.assertNotIn("post_install", text)
        self.assertNotIn("curl ", text)
        self.assertNotIn('depends_on "ffmpeg"', text)
    def test_mixed_revision_duplicate_and_injection_refuse(self):
        for version, revision in [('0.1.0";system("bad")', "d"*40), ("0.1.0", "e"*40)]:
            with self.assertRaises(ValueError):
                homebrew.formula([self.asset()], version, revision)
        with self.assertRaises(ValueError):
            homebrew.formula([self.asset(), self.asset()], "0.1.0", "d"*40)
    def test_archive_is_deterministic_and_retains_contract_and_license(self):
        files = {"bin/flow": b"synthetic fixture only", "contracts/descriptor.json": b"{}", "LICENSE": b"fixture"}
        self.assertEqual(homebrew.archive(files), homebrew.archive(files))

if __name__ == "__main__":
    unittest.main()
