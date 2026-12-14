"""Exercise the LARP launch wrapper with a stand-in executable, without game files."""

import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest


ROOT = Path(__file__).resolve().parent.parent
PWSH = os.environ.get("VICTORIA_TEST_PWSH") or shutil.which("pwsh")


@unittest.skipUnless(PWSH and os.name == "posix", "requires PowerShell on a POSIX host")
class PlayLarp(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        root = Path(self.tmp.name)
        self.script = root / "scripts" / "play-larp.ps1"
        self.script.parent.mkdir()
        shutil.copyfile(ROOT / "scripts" / "play-larp.ps1", self.script)
        self.game = root / "player's game"
        self.game.mkdir()
        (self.game / "game_scarlett_master.exe").touch()
        self.data = root / "data with spaces"
        self.output = root / "result.json"
        self.build_output = root / "build.json"
        self.trace = root / "trace.jsonl"
        self.cache = root / "cache"
        self.cache.mkdir()
        exe = root / "larp" / "target" / "x86_64-pc-windows-msvc" / "release" / "larp.exe"
        exe.parent.mkdir(parents=True)
        (root / "larp" / "Cargo.toml").touch()
        exe.write_text(
            "#!/usr/bin/env python3\n"
            "import json, os, sys\n"
            "with open(os.environ['VICTORIA_TEST_TRACE'], 'a') as f:\n"
            "    f.write(json.dumps({'args': sys.argv[1:], 'preload': os.environ.get('LARP_PRELOAD')}) + '\\n')\n"
            "if sys.argv[1:] == ['config', '--get', 'cache_dir']:\n"
            "    if os.environ.get('VICTORIA_TEST_CONFIG_NOISE'): print('[info] OptiScaler loaded')\n"
            "    print(os.environ['VICTORIA_TEST_CACHE'])\n"
            "    if os.environ.get('VICTORIA_TEST_CONFIG_NOISE'): print('[info] OptiScaler unloading')\n"
            "    sys.exit(0)\n"
            "if os.environ.get('LARP_PRELOAD') == '1':\n"
            "    if not os.environ.get('VICTORIA_TEST_INCOMPLETE'): print('VICTORIA_PRELOAD_COMPLETE')\n"
            "    sys.exit(int(os.environ.get('VICTORIA_TEST_PRELOAD_EXIT', '0')))\n"
            "with open(os.environ['VICTORIA_TEST_RESULT'], 'w') as f:\n"
            "    json.dump({'args': sys.argv[1:], 'env': {k: v for k, v in os.environ.items() if k.startswith('LARP_')}}, f)\n"
            "print('native stdout')\n"
            "print('native stderr', file=sys.stderr)\n"
            "sys.exit(37)\n",
            encoding="utf-8", newline="\n",
        )
        exe.chmod(0o755)
        fake_bin = root / "bin"
        fake_bin.mkdir()
        cargo = fake_bin / "cargo"
        cargo.write_text(
            "#!/usr/bin/env python3\n"
            "import json, os, sys\n"
            "with open(os.environ['VICTORIA_TEST_BUILD'], 'w') as f:\n"
            "    json.dump({'args': sys.argv[1:], 'cwd': os.getcwd()}, f)\n"
            "sys.exit(int(os.environ.get('VICTORIA_TEST_CARGO_EXIT', '0')))\n",
            encoding="utf-8", newline="\n",
        )
        cargo.chmod(0o755)
        self.env = os.environ.copy()
        self.env["VICTORIA_TEST_RESULT"] = str(self.output)
        self.env["VICTORIA_TEST_BUILD"] = str(self.build_output)
        self.env["VICTORIA_TEST_TRACE"] = str(self.trace)
        self.env["VICTORIA_TEST_CACHE"] = str(self.cache)
        self.env["PATH"] = str(fake_bin) + os.pathsep + self.env["PATH"]
        for name in list(self.env):
            if name.startswith("LARP_"):
                del self.env[name]

    def invoke(self, *args):
        return subprocess.run(
            [PWSH, "-NoProfile", "-File", str(self.script), "-Game", str(self.game), *args],
            env=self.env, capture_output=True, text=True, check=False,
        )

    def test_launch_passes_profile_paths_and_picture_options(self):
        result = self.invoke(
            "-Data", str(self.data), "-SeriesS", "-Dlss", "quality",
            "-FrameGen", "2", "-Resolution", "1440",
        )
        self.assertEqual(result.returncode, 37, result.stdout + result.stderr)
        recorded = json.loads(self.output.read_text(encoding="utf-8"))
        self.assertEqual(recorded["args"], [
            "run", str(self.game / "game_scarlett_master.exe"), "--execute", "--console", "series-s",
        ])
        build = json.loads(self.build_output.read_text(encoding="utf-8"))
        self.assertEqual(build["cwd"], str(self.script.parent.parent / "larp"))
        self.assertEqual(build["args"], [
            "build", "--locked", "--release", "-p", "larp", "--target", "x86_64-pc-windows-msvc",
            "--target-dir", str(self.script.parent.parent / "larp" / "target"),
        ])
        env = recorded["env"]
        self.assertEqual(env["LARP_GAME_DIR"], str(self.game))
        self.assertEqual(env["LARP_DATA_DIR"], str(self.data))
        self.assertEqual(env["LARP_UPSCALER"], "dlss")
        self.assertEqual(env["LARP_UPSCALER_SCALE"], "quality")
        self.assertEqual(env["LARP_FRAME_GENERATION"], "2x")
        self.assertEqual(env["LARP_RESOLUTION"], "1440p")

    def recorded_calls(self):
        return [json.loads(line) for line in self.trace.read_text().splitlines()]

    def test_preloads_before_game_and_restores_environment(self):
        result = self.invoke("-SeriesS")
        self.assertEqual(result.returncode, 37, result.stdout + result.stderr)
        calls = self.recorded_calls()
        self.assertEqual([c["args"][0] for c in calls], ["config", "run", "run"])
        self.assertEqual([c["preload"] for c in calls], [None, "1", None])
        self.assertEqual(calls[1]["args"], calls[2]["args"])
        self.assertEqual(calls[2]["args"][-1], "series-s")

    def test_skip_intro_only_reaches_the_playable_launch(self):
        result = self.invoke("-SkipIntro")
        self.assertEqual(result.returncode, 37, result.stdout + result.stderr)
        _, prepare, play = self.recorded_calls()
        self.assertEqual(play["args"], prepare["args"] + ["--", "-skipToIIS"])

    def test_explicit_preload_only_run_keeps_original_title_arguments(self):
        self.env["LARP_PRELOAD"] = " yEs "
        result = self.invoke("-SkipIntro")
        calls = self.recorded_calls()
        self.assertEqual(len(calls), 1, result.stdout + result.stderr)
        self.assertEqual(calls[0]["args"][-2:], ["--console", "series-x"])

    def test_worker_limit_reaches_the_runtime_and_respects_environment(self):
        for override, expected in [(None, "8"), ("4", "4")]:
            with self.subTest(override=override):
                if override is not None:
                    self.env["LARP_PRELOAD_THREADS"] = override
                result = self.invoke("-PipelineWorkers", "8", "-SkipPreload")
                self.assertEqual(result.returncode, 37, result.stdout + result.stderr)
                recorded = json.loads(self.output.read_text(encoding="utf-8"))
                self.assertEqual(recorded["env"]["LARP_PRELOAD_THREADS"], expected)

    def test_optiscaler_logging_does_not_hide_the_cache_path(self):
        self.env["VICTORIA_TEST_CONFIG_NOISE"] = "1"
        result = self.invoke()
        self.assertEqual(result.returncode, 37, result.stdout + result.stderr)
        self.assertEqual([c["args"][0] for c in self.recorded_calls()], ["config", "run", "run"])

    def test_preload_failure_does_not_start_game(self):
        self.env["VICTORIA_TEST_PRELOAD_EXIT"] = "17"
        result = self.invoke()
        self.assertEqual(result.returncode, 17, result.stdout + result.stderr)
        self.assertFalse(self.output.exists())
        self.assertEqual([c["args"][0] for c in self.recorded_calls()], ["config", "run"])

    def test_incomplete_preload_does_not_start_game(self):
        self.env["VICTORIA_TEST_INCOMPLETE"] = "1"
        result = self.invoke()
        self.assertNotEqual(result.returncode, 0)
        self.assertFalse(self.output.exists())
        self.assertEqual([c["args"][0] for c in self.recorded_calls()], ["config", "run"])

    def test_explicit_safe_mode_skips_preload(self):
        self.env["LARP_SAFE_MODE"] = "1"
        result = self.invoke()
        self.assertEqual(result.returncode, 37, result.stdout + result.stderr)
        self.assertEqual([c["args"][0] for c in self.recorded_calls()], ["run"])

    def test_skip_preload_switch(self):
        result = self.invoke("-SkipPreload")
        self.assertEqual(result.returncode, 37, result.stdout + result.stderr)
        self.assertEqual([c["args"][0] for c in self.recorded_calls()], ["run"])

    def test_crash_marker_preserves_safe_mode_for_game(self):
        (self.cache / "safe-mode.marker").write_text("previous crash")
        result = self.invoke()
        self.assertEqual(result.returncode, 37, result.stdout + result.stderr)
        calls = self.recorded_calls()
        self.assertEqual([c["args"][0] for c in calls], ["config", "run"])
        self.assertIsNone(calls[-1]["preload"])

    def test_log_preserves_native_output_and_exit_code(self):
        self.env["LOCALAPPDATA"] = str(self.script.parent.parent / "local")
        result = self.invoke()
        self.assertEqual(result.returncode, 37, result.stdout + result.stderr)
        self.assertIn("native stdout", result.stdout)
        self.assertIn("native stderr", result.stdout)
        self.assertNotIn("NativeCommandError", result.stdout + result.stderr)
        logs = list(Path(self.env["LOCALAPPDATA"]).rglob("play-*.log"))
        self.assertEqual(len(logs), 1)
        contents = logs[0].read_text(encoding="utf-8-sig")
        self.assertIn("native stdout", contents)
        self.assertIn("native stderr", contents)

    def test_missing_game_executable_is_rejected(self):
        (self.game / "game_scarlett_master.exe").unlink()
        result = self.invoke()
        self.assertNotEqual(result.returncode, 0)
        self.assertFalse(self.output.exists())
        self.assertFalse(self.build_output.exists())

    def test_failed_build_does_not_start_the_game(self):
        self.env["VICTORIA_TEST_CARGO_EXIT"] = "17"
        result = self.invoke()
        self.assertEqual(result.returncode, 17, result.stdout + result.stderr)
        self.assertFalse(self.output.exists())

    def test_series_x_can_disable_upscaling_and_frame_generation(self):
        result = self.invoke("-NoDlss", "-NoFrameGen")
        self.assertEqual(result.returncode, 37, result.stdout + result.stderr)
        recorded = json.loads(self.output.read_text(encoding="utf-8"))
        self.assertEqual(recorded["args"][-2:], ["--console", "series-x"])
        self.assertEqual(recorded["env"]["LARP_UPSCALER"], "off")
        self.assertEqual(recorded["env"]["LARP_FRAME_GENERATION"], "off")

    def test_fsr_frame_generation_enables_two_times_by_default(self):
        result = self.invoke("-FsrFrameGen")
        self.assertEqual(result.returncode, 37, result.stdout + result.stderr)
        env = json.loads(self.output.read_text(encoding="utf-8"))["env"]
        self.assertEqual(env["LARP_FRAME_GENERATOR"], "fsr")
        self.assertEqual(env["LARP_FRAME_GENERATION"], "2x")

    def test_release_uses_bundled_executable_without_cargo(self):
        root = self.script.parent.parent
        (root / "larp" / "Cargo.toml").unlink()
        (root / "bin").mkdir(exist_ok=True)
        src = root / "larp" / "target" / "x86_64-pc-windows-msvc" / "release" / "larp.exe"
        shutil.move(src, root / "bin" / "larp.exe")
        result = self.invoke()
        self.assertEqual(result.returncode, 37, result.stdout + result.stderr)
        self.assertTrue(self.output.exists())
        self.assertFalse(self.build_output.exists())

    def test_more_accepts_only_larp_variable_names(self):
        env = dict(self.env, VICTORIA_TEST_SCRIPT=str(self.script), VICTORIA_TEST_GAME=str(self.game))
        command = ("& $env:VICTORIA_TEST_SCRIPT -Game $env:VICTORIA_TEST_GAME "
                   "-More @{LARP_EXAMPLE='value with spaces'}; exit $LASTEXITCODE")
        result = subprocess.run(
            [PWSH, "-NoProfile", "-Command", command], env=env, capture_output=True, text=True, check=False,
        )
        self.assertEqual(result.returncode, 37, result.stdout + result.stderr)
        recorded = json.loads(self.output.read_text(encoding="utf-8"))
        self.assertEqual(recorded["env"]["LARP_EXAMPLE"], "value with spaces")

        self.output.unlink()
        self.build_output.unlink()
        for name in ("OTHER", "LARP_GAME_DIR", "LARP_DATA_DIR"):
            command = f"& $env:VICTORIA_TEST_SCRIPT -Game $env:VICTORIA_TEST_GAME -More @{{{name}='value'}}"
            result = subprocess.run(
                [PWSH, "-NoProfile", "-Command", command], env=env, capture_output=True, text=True, check=False,
            )
            self.assertNotEqual(result.returncode, 0)
            self.assertFalse(self.output.exists())
            self.assertFalse(self.build_output.exists())


if __name__ == "__main__":
    unittest.main()
