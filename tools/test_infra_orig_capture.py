"""Synthetic tests for the original-game capture and input harness."""

import math
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from tools import orig_capture


def window(*, pid=42, workspace=3, at=(445, 203), size=(1168, 730)):
    return {
        "class": "Waydroid",
        "title": "Waydroid",
        "pid": pid,
        "mapped": True,
        "hidden": False,
        "visible": True,
        "workspace": {"id": workspace, "name": str(workspace)},
        "at": list(at),
        "size": list(size),
    }


class CaptureHarnessTests(unittest.TestCase):
    def test_find_window_requires_exactly_one_visible_window(self):
        self.assertEqual(orig_capture.find_window([window()])["pid"], 42)
        game_class = window()
        game_class["class"] = orig_capture.WAYDROID_GAME_CLASS
        game_class["title"] = "Ice Age Village"
        self.assertEqual(orig_capture.find_window([game_class])["pid"], 42)
        for clients in ([], [window(), window(pid=43)]):
            with self.subTest(clients=clients), self.assertRaises(orig_capture.CaptureError):
                orig_capture.find_window(clients)
        hidden = window()
        hidden["hidden"] = True
        with self.assertRaises(orig_capture.CaptureError):
            orig_capture.find_window([hidden])

    def test_geometry_and_point_guards(self):
        game = window()
        self.assertEqual(orig_capture.geometry(game), (445, 203, 1168, 730))
        orig_capture.check_point(game, 445, 203)
        orig_capture.check_point(game, 1612, 932)
        for point in ((444, 203), (1613, 932), (-1, 300), (1920, 300)):
            with self.subTest(point=point), self.assertRaises(orig_capture.CaptureError):
                orig_capture.check_point(game, *point)

    def test_workspace_dispatch_uses_lua_syntax(self):
        with patch.object(orig_capture, "command", return_value="") as runner:
            orig_capture.dispatch_workspace(3)
        runner.assert_called_once_with(
            ["hyprctl", "dispatch", 'hl.dsp.focus({ workspace = "3" })'],
            dry_run=False,
        )

    def test_capture_guard_requires_workspace_and_window_focus(self):
        game = window()
        with patch.object(orig_capture, "active_workspace", return_value={"id": 3}), \
                patch.object(orig_capture, "active_window",
                              return_value={"class": "Waydroid", "pid": 42}):
            orig_capture.assert_target(game)
        game_class = window()
        game_class["class"] = orig_capture.WAYDROID_GAME_CLASS
        with patch.object(orig_capture, "active_workspace", return_value={"id": 3}), \
                patch.object(orig_capture, "active_window",
                               return_value={"class": orig_capture.WAYDROID_GAME_CLASS, "pid": 42}):
            orig_capture.assert_target(game_class)
        with patch.object(orig_capture, "active_workspace", return_value={"id": 2}), \
                patch.object(orig_capture, "active_window",
                              return_value={"class": "Waydroid", "pid": 42}):
            with self.assertRaisesRegex(orig_capture.CaptureError, "workspace"):
                orig_capture.assert_target(game)
        with patch.object(orig_capture, "active_workspace", return_value={"id": 3}), \
                patch.object(orig_capture, "active_window",
                              return_value={"class": "foot", "pid": 42}):
            with self.assertRaisesRegex(orig_capture.CaptureError, "active window"):
                orig_capture.assert_target(game)

    def test_focused_workspace_is_restored(self):
        game = window()
        workspaces = iter(({"id": 2}, {"id": 3}))
        commands = []

        with patch.object(orig_capture, "active_workspace", side_effect=lambda: next(workspaces)), \
                patch.object(orig_capture, "dispatch_workspace",
                             side_effect=lambda number, **kwargs: commands.append(number)), \
                patch.object(orig_capture, "assert_target"):
            with orig_capture.focused_waydroid(game):
                pass
        self.assertEqual(commands, [3, 2])

    def test_absent_window_refuses_before_desktop_actions(self):
        with patch.object(orig_capture, "clients", return_value=[]), \
                patch.object(orig_capture, "dispatch_workspace") as dispatch:
            with self.assertRaisesRegex(orig_capture.CaptureError, "not found"):
                orig_capture.shot("/tmp/orig_capture_test.png", dry_run=True)
        dispatch.assert_not_called()

    def test_output_inside_repository_is_refused(self):
        with self.assertRaisesRegex(orig_capture.CaptureError, "outside"):
            orig_capture.require_external_path(orig_capture.REPO / "proprietary.png")

    def test_record_rejects_nonfinite_or_nonpositive_timing(self):
        for duration, fps in ((0, 1), (1, 0), (math.nan, 1), (1, math.inf)):
            with self.subTest(duration=duration, fps=fps), \
                    self.assertRaisesRegex(orig_capture.CaptureError, "finite and positive"):
                orig_capture.record("/tmp/r15-invalid.mp4", duration, fps, dry_run=True)

    def test_key_names_accept_common_aliases(self):
        self.assertEqual(orig_capture.key_code("Escape"), (1, "KEY_ESC"))
        self.assertEqual(orig_capture.key_code("Return"), (28, "KEY_ENTER"))

    def test_dry_run_cli_prints_capture_plan_without_output(self):
        game = window()
        with tempfile.TemporaryDirectory() as temp, \
                patch.object(orig_capture, "find_window", return_value=game), \
                patch.object(orig_capture, "active_workspace", return_value={"id": 2}), \
                patch.object(orig_capture, "dispatch_workspace") as dispatch, \
                patch("builtins.print") as output:
            target = Path(temp) / "shot.png"
            self.assertEqual(orig_capture.main(["shot", str(target), "--dry-run"]), 0)
        dispatch.assert_any_call(3, dry_run=True)
        self.assertFalse(target.exists())
        self.assertTrue(any("grim -g" in str(call) for call in output.call_args_list))

    def test_key_dry_run_does_not_create_input_device(self):
        game = window()
        with patch.object(orig_capture, "find_window", return_value=game), \
                patch.object(orig_capture, "key_code", return_value=(1, "KEY_ESC")), \
                patch.object(orig_capture, "active_workspace", return_value={"id": 2}), \
                patch.object(orig_capture, "dispatch_workspace") as dispatch, \
                patch("builtins.print") as output:
            self.assertEqual(orig_capture.main(["key", "Escape", "--dry-run"]), 0)
        dispatch.assert_any_call(3, dry_run=True)
        self.assertTrue(any("KEY_ESC" in str(call) for call in output.call_args_list))


if __name__ == "__main__":
    unittest.main()
