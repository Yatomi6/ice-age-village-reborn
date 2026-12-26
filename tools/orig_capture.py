#!/usr/bin/env python3
"""Capture and safely control the original game running in Waydroid."""

import argparse
from contextlib import contextmanager
import json
import math
import os
from pathlib import Path
import shlex
import subprocess
import sys
import time


REPO = Path(__file__).resolve().parents[1]
WAYDROID_CLASS = "Waydroid"
WAYDROID_GAME_CLASS = "waydroid.com.gameloft.android.ANMP.GloftIAHM"
ABS_X_MAX = 1919
ABS_Y_MAX = 1079


class CaptureError(Exception):
    """A required desktop or input operation failed."""


def command(args, *, dry_run=False):
    if dry_run:
        print("$ " + shlex.join([str(arg) for arg in args]))
        return ""
    result = subprocess.run(args, capture_output=True, text=True)
    if result.returncode:
        detail = result.stderr.strip() or result.stdout.strip()
        raise CaptureError(f"{shlex.join(args)} failed: {detail}")
    return result.stdout.strip()


def json_command(*args):
    try:
        return json.loads(command(args))
    except json.JSONDecodeError as exc:
        raise CaptureError(f"{args[0]} returned invalid JSON: {exc}") from exc


def clients():
    return json_command("hyprctl", "clients", "-j")


def find_window(all_clients=None):
    matches = [
        client for client in (all_clients if all_clients is not None else clients())
        if client.get("class") in (WAYDROID_CLASS, WAYDROID_GAME_CLASS)
    ]
    if not matches:
        raise CaptureError("Waydroid window not found")
    if len(matches) != 1:
        raise CaptureError(f"expected one Waydroid window, found {len(matches)}")
    window = matches[0]
    if not window.get("mapped") or window.get("hidden"):
        raise CaptureError("Waydroid window is not mapped and visible")
    return window


def active_workspace():
    return json_command("hyprctl", "activeworkspace", "-j")


def active_window():
    return json_command("hyprctl", "activewindow", "-j")


def cursor_position():
    value = command(["hyprctl", "cursorpos"])
    try:
        x, y = value.split(",", 1)
        return int(float(x)), int(float(y))
    except (ValueError, TypeError) as exc:
        raise CaptureError(f"invalid cursor position: {value!r}") from exc


def workspace_id(window):
    try:
        return int(window["workspace"]["id"])
    except (KeyError, TypeError, ValueError) as exc:
        raise CaptureError("Waydroid window has no valid workspace") from exc


def window_pid(window):
    try:
        return int(window["pid"])
    except (KeyError, TypeError, ValueError) as exc:
        raise CaptureError("Waydroid window has no valid PID") from exc


def assert_target(window):
    current_ws = active_workspace()
    current_window = active_window()
    if int(current_ws.get("id", -1)) != workspace_id(window):
        raise CaptureError("Waydroid workspace is no longer active")
    if (current_window.get("class") != window.get("class")
            or int(current_window.get("pid", -1)) != window_pid(window)):
        raise CaptureError("Waydroid is not the active window")


def dispatch_workspace(number, *, dry_run=False):
    return command(
        ["hyprctl", "dispatch", f'hl.dsp.focus({{ workspace = "{number}" }})'],
        dry_run=dry_run,
    )


def require_external_path(path):
    output = Path(path).expanduser().resolve()
    if output == REPO or REPO in output.parents:
        raise CaptureError("output must stay outside the Git repository")
    return output


def geometry(window):
    try:
        x, y = map(int, window["at"])
        width, height = map(int, window["size"])
    except (KeyError, TypeError, ValueError) as exc:
        raise CaptureError("Waydroid window has invalid geometry") from exc
    if width <= 0 or height <= 0:
        raise CaptureError("Waydroid window has empty geometry")
    return x, y, width, height


def info():
    window = find_window()
    focused = active_window()
    workspace = active_workspace()
    return {
        "window": {
            "class": window["class"],
            "title": window.get("title", ""),
            "pid": window_pid(window),
            "workspace": workspace_id(window),
            "at": window.get("at"),
            "size": window.get("size"),
            "mapped": window.get("mapped"),
            "visible": window.get("visible"),
            "active": focused.get("class") == WAYDROID_CLASS
            and int(focused.get("pid", -1)) == window_pid(window),
        },
        "active_workspace": workspace,
        "active_window": {
            "class": focused.get("class"),
            "title": focused.get("title"),
            "pid": focused.get("pid"),
        },
        "cursor": cursor_position(),
        "monitors": [
            {key: monitor.get(key) for key in ("name", "width", "height", "scale", "x", "y")}
            for monitor in json_command("hyprctl", "monitors", "-j")
        ],
    }


@contextmanager
def focused_waydroid(window, *, dry_run=False):
    original = int(active_workspace()["id"])
    target = workspace_id(window)
    switched = original != target
    try:
        if switched:
            dispatch_workspace(target, dry_run=dry_run)
            if dry_run:
                yield
                return
        assert_target(window)
        yield
    finally:
        if switched:
            dispatch_workspace(original, dry_run=dry_run)


def check_capture_guard(window):
    find_window()
    assert_target(window)


def capture_png(window, output, *, dry_run=False):
    x, y, width, height = geometry(window)
    output = require_external_path(output)
    temporary = output.with_name(output.name + ".capture.tmp.png")
    if dry_run:
        print(f"$ grim -g {shlex.quote(f'{x},{y} {width}x{height}')} "
              f"{shlex.quote(str(temporary))}")
        print(f"$ mv {shlex.quote(str(temporary))} {shlex.quote(str(output))}")
        return
    output.parent.mkdir(parents=True, exist_ok=True)
    try:
        check_capture_guard(window)
        command(["grim", "-g", f"{x},{y} {width}x{height}", str(temporary)])
        check_capture_guard(window)
        os.replace(temporary, output)
    finally:
        temporary.unlink(missing_ok=True)


def shot(output, *, dry_run=False):
    window = find_window()
    with focused_waydroid(window, dry_run=dry_run):
        capture_png(window, output, dry_run=dry_run)


def record(output, duration, fps, *, dry_run=False):
    output = require_external_path(output)
    if not math.isfinite(duration) or not math.isfinite(fps) or duration <= 0 or fps <= 0:
        raise CaptureError("duration and fps must be finite and positive")
    if output.suffix.lower() not in (".mp4", ".gif"):
        raise CaptureError("record output must end in .mp4 or .gif")
    window = find_window()
    frames_dir = output.with_name(output.stem + "-frames")
    count = math.ceil(duration * fps)
    if dry_run:
        with focused_waydroid(window, dry_run=True):
            for frame in range(count):
                frame_path = frames_dir / f"{frame:06d}.png"
                x, y, width, height = geometry(window)
                print(f"$ grim -g {shlex.quote(f'{x},{y} {width}x{height}')} "
                      f"{shlex.quote(str(frame_path))}")
        print(f"$ ffmpeg -framerate {fps} -i "
              f"{shlex.quote(str(frames_dir / '%06d.png'))} "
              f"{shlex.quote(str(output))}")
        return

    frames_dir.mkdir(parents=True, exist_ok=True)
    with focused_waydroid(window):
        start = time.monotonic()
        for frame in range(count):
            check_capture_guard(window)
            capture_png(window, frames_dir / f"{frame:06d}.png")
            if frame + 1 < count:
                due = start + (frame + 1) / fps
                time.sleep(max(0, due - time.monotonic()))
    args = [
        "ffmpeg", "-y", "-framerate", str(fps),
        "-i", str(frames_dir / "%06d.png"),
    ]
    if output.suffix.lower() == ".mp4":
        args += ["-pix_fmt", "yuv420p"]
    else:
        args += ["-filter_complex", "split[s0][s1];[s0]palettegen[p];[s1][p]paletteuse"]
    args.append(str(output))
    command(args)


def check_point(window, x, y):
    if not 0 <= x <= ABS_X_MAX or not 0 <= y <= ABS_Y_MAX:
        raise CaptureError(f"coordinates must be within 0..{ABS_X_MAX}, 0..{ABS_Y_MAX}")
    left, top, width, height = geometry(window)
    if not (left <= x < left + width and top <= y < top + height):
        raise CaptureError("coordinates are outside the Waydroid window")


def mouse_event(x, y, button=False, *, dry_run=False):
    if dry_run:
        action = "click" if button else "move"
        print(f"$ uinput absolute mouse {action} {x} {y} (range 0..1919, 0..1079)")
        return
    try:
        from evdev import UInput, ecodes
    except ImportError as exc:
        raise CaptureError("python3-evdev is required for mouse input") from exc
    events = {
        ecodes.EV_ABS: [
            (ecodes.ABS_X, (0, 0, ABS_X_MAX, 0, 0, 0)),
            (ecodes.ABS_Y, (0, 0, ABS_Y_MAX, 0, 0, 0)),
        ],
        ecodes.EV_KEY: [ecodes.BTN_LEFT],
    }
    with UInput(events=events, name="orig-capture-mouse") as device:
        device.write(ecodes.EV_ABS, ecodes.ABS_X, x)
        device.write(ecodes.EV_ABS, ecodes.ABS_Y, y)
        device.syn()
        time.sleep(0.18)
        if button:
            device.write(ecodes.EV_KEY, ecodes.BTN_LEFT, 1)
            device.syn()
            try:
                time.sleep(0.09)
            finally:
                device.write(ecodes.EV_KEY, ecodes.BTN_LEFT, 0)
                device.syn()


def move_or_click(x, y, *, click=False, dry_run=False):
    window = find_window()
    check_point(window, x, y)
    previous_cursor = cursor_position()
    original_workspace = int(active_workspace()["id"])
    try:
        with focused_waydroid(window, dry_run=dry_run):
            if not dry_run:
                assert_target(window)
            mouse_event(x, y, button=click, dry_run=dry_run)
            if not dry_run:
                current = cursor_position()
                if abs(current[0] - x) > 2 or abs(current[1] - y) > 2:
                    raise CaptureError("cursor did not reach the requested coordinates")
                assert_target(window)
    finally:
        if not dry_run and cursor_position() != previous_cursor:
            mouse_event(*previous_cursor)
        if int(active_workspace()["id"]) != original_workspace:
            dispatch_workspace(original_workspace, dry_run=dry_run)


def key_code(name):
    try:
        from evdev import ecodes
    except ImportError as exc:
        raise CaptureError("python3-evdev is required for keyboard input") from exc
    normalized = name.upper()
    if not normalized.startswith("KEY_"):
        normalized = "KEY_" + normalized
    normalized = {
        "KEY_ESCAPE": "KEY_ESC",
        "KEY_RETURN": "KEY_ENTER",
    }.get(normalized, normalized)
    code = ecodes.ecodes.get(normalized)
    if not isinstance(code, int):
        raise CaptureError(f"unknown key: {name}")
    return code, normalized


def send_key(name, *, dry_run=False):
    window = find_window()
    code, normalized = key_code(name)
    with focused_waydroid(window, dry_run=dry_run):
        if dry_run:
            print(f"$ uinput keyboard press/release {normalized} ({code})")
            return
        try:
            from evdev import UInput, ecodes
        except ImportError as exc:
            raise CaptureError("python3-evdev is required for keyboard input") from exc
        with UInput({ecodes.EV_KEY: [code]}, name="orig-capture-keyboard") as device:
            device.write(ecodes.EV_KEY, code, 1)
            device.syn()
            try:
                time.sleep(0.05)
            finally:
                device.write(ecodes.EV_KEY, code, 0)
                device.syn()


def build_parser():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--dry-run", action="store_true", help="print actions without changing the desktop")
    subparsers = parser.add_subparsers(dest="action", required=True)

    def dry_run_option(subparser):
        subparser.add_argument("--dry-run", action="store_true", dest="sub_dry_run",
                               help=argparse.SUPPRESS)

    info_parser = subparsers.add_parser("info", help="show Waydroid window and desktop state")
    dry_run_option(info_parser)
    shot_parser = subparsers.add_parser("shot", help="save one Waydroid window screenshot")
    shot_parser.add_argument("output", type=Path)
    dry_run_option(shot_parser)
    record_parser = subparsers.add_parser("record", help="capture frames and assemble MP4/GIF")
    record_parser.add_argument("output", type=Path)
    record_parser.add_argument("--duration", type=float, required=True)
    record_parser.add_argument("--fps", type=float, default=10)
    dry_run_option(record_parser)
    for action in ("move", "click"):
        input_parser = subparsers.add_parser(action, help=f"move or click on Waydroid at absolute screen coordinates")
        input_parser.add_argument("x", type=int)
        input_parser.add_argument("y", type=int)
        dry_run_option(input_parser)
    key_parser = subparsers.add_parser("key", help="send one virtual key press")
    key_parser.add_argument("key")
    dry_run_option(key_parser)
    return parser


def main(argv=None):
    args = build_parser().parse_args(argv)
    dry_run = args.dry_run or getattr(args, "sub_dry_run", False)
    try:
        if args.action == "info":
            print(json.dumps(info(), indent=2, ensure_ascii=False))
        elif args.action == "shot":
            shot(args.output, dry_run=dry_run)
        elif args.action == "record":
            record(args.output, args.duration, args.fps, dry_run=dry_run)
        elif args.action in ("move", "click"):
            move_or_click(args.x, args.y, click=args.action == "click", dry_run=dry_run)
        elif args.action == "key":
            send_key(args.key, dry_run=dry_run)
    except (CaptureError, OSError, subprocess.SubprocessError) as exc:
        print(f"orig_capture: {exc}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
