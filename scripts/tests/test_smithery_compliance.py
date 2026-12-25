"""Platform regressions for the MCPB package-script prerequisite."""
import contextlib
import importlib.util
import io
from pathlib import Path
import sys
import tempfile
import unittest
from unittest import mock


SCRIPT = Path(__file__).resolve().parents[1] / "check-smithery-compliance.py"
SPEC = importlib.util.spec_from_file_location("smithery_compliance", SCRIPT)
COMPLIANCE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(COMPLIANCE)


class PackageScriptValidationTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.script = Path(temporary.name) / "package-mcpb"
        patcher = mock.patch.object(COMPLIANCE, "PACKAGE_SCRIPT", self.script)
        patcher.start()
        self.addCleanup(patcher.stop)

    def assert_rejected(self, message):
        stderr = io.StringIO()
        with contextlib.redirect_stderr(stderr), self.assertRaises(SystemExit) as failure:
            COMPLIANCE.validate_script()
        self.assertEqual(failure.exception.code, 1)
        self.assertIn(message, stderr.getvalue())

    def write_script(self, mode):
        self.script.write_text("#!/usr/bin/env bash\nexit 0\n", encoding="utf-8")
        self.script.chmod(mode)

    def test_missing_script_is_rejected_on_every_platform(self):
        for platform in ("win32", "linux", "darwin"):
            with self.subTest(platform=platform), mock.patch.object(sys, "platform", platform):
                self.assert_rejected("must exist")

    def test_directory_is_not_a_package_script(self):
        self.script.mkdir()
        for platform in ("win32", "linux", "darwin"):
            with self.subTest(platform=platform), mock.patch.object(sys, "platform", platform):
                self.assert_rejected("must exist")

    def test_windows_accepts_a_script_without_unix_execute_bits(self):
        self.write_script(0o644)
        with mock.patch.object(sys, "platform", "win32"):
            COMPLIANCE.validate_script()

    @unittest.skipIf(sys.platform == "win32", "requires native Unix permission bits")
    def test_unix_rejects_a_non_executable_script(self):
        self.write_script(0o644)
        self.assert_rejected("executable")

    @unittest.skipIf(sys.platform == "win32", "requires native Unix permission bits")
    def test_unix_accepts_an_executable_script(self):
        self.write_script(0o755)
        COMPLIANCE.validate_script()


if __name__ == "__main__":
    unittest.main()
