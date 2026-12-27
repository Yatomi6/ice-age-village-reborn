import os
from pathlib import Path
import subprocess
import tempfile
import unittest

SCRIPTS = Path(__file__).resolve().parent / "infra"


class Safety(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name, "main")
        self.root.mkdir()
        self.env = dict(os.environ, GIT_CONFIG_GLOBAL=os.devnull, GIT_AUTHOR_NAME="Test",
                        GIT_AUTHOR_EMAIL="test@example.org", GIT_COMMITTER_NAME="Test",
                        GIT_COMMITTER_EMAIL="test@example.org")
        self.cmd("git", "init", "-b", "main")
        (self.root / "file").write_text("initial")
        self.cmd("git", "add", "file")
        self.cmd("git", "commit", "-m", "init")

    def cmd(self, *args, status=0):
        proc = subprocess.run(args, cwd=self.root, env=self.env, stdout=subprocess.PIPE,
                              stderr=subprocess.STDOUT, text=True)
        self.assertEqual(proc.returncode, status, proc.stdout)
        return proc.stdout

    def test_only_staged_bytes_and_no_secret_output(self):
        token = "ghp_" + "Z" * 36
        (self.root / "file").write_text(token)
        self.cmd("python3", SCRIPTS / "guard.py")
        self.cmd("git", "add", "file")
        (self.root / "file").write_text("clean")
        report = self.cmd("python3", SCRIPTS / "guard.py", status=1)
        self.assertNotIn(token, report)
        self.assertIn("file", report)
        (self.root / "x.APK").touch()
        self.cmd("git", "add", ".")
        self.assertIn("x.APK", self.cmd("python3", SCRIPTS / "guard.py", status=1))

    def test_overlapping_committed_staged_and_new_paths(self):
        other = self.root.parent / "second"
        self.cmd("git", "worktree", "add", "-b", "agent/test", other)
        (other / "file").write_text("agent")
        self.cmd("git", "-C", other, "commit", "-am", "revision")
        self.cmd("python3", SCRIPTS / "agents.py", "conflicts")
        (self.root / "file").write_text("main")
        self.cmd("git", "add", "file")
        for path in (other, self.root):
            (path / "new file").touch()
        report = self.cmd("python3", SCRIPTS / "agents.py", "conflicts", status=1)
        self.assertIn("2 shared path(s)", report)

    def test_active_tasks_exclude_inherited_changes_but_keep_local_edits(self):
        old = self.root.parent / "old"
        done = self.root.parent / "done"
        for path in (old, done):
            self.cmd("git", "worktree", "add", "-b", "agent/" + path.name, path)
            (path / "file").write_text(path.name)
            self.cmd("git", "-C", path, "commit", "-am", path.name)
        self.cmd("git", "merge", "--ff-only", "agent/done")
        new = self.root.parent / "new"
        self.cmd("git", "worktree", "add", "-b", "agent/new", new)
        (new / "unrelated").touch()
        check = ("python3", SCRIPTS / "agents.py", "conflicts")
        report = self.cmd(*check, status=1)
        self.assertIn("main <>", report)
        self.assertIn("1 shared path(s)", report)
        self.assertIn("3 shared path(s)", self.cmd(*check, "--all", status=1))
        (done / "unrelated").touch()
        self.assertIn("agent/done <> agent/new  'unrelated'", self.cmd(*check, status=1))
        (new / "file").write_text("staged")
        self.cmd("git", "-C", new, "add", "file")
        (new / "file").write_text("done")
        self.assertIn("agent/new <> agent/old  'file'", self.cmd(*check, status=1))

    def test_integration_only_advances_main_after_checks(self):
        for task, result in (("bad", 1), ("good", 0)):
            branch = "agent/" + task
            self.cmd("git", "switch", "-c", branch)
            (self.root / "tools").mkdir(exist_ok=True)
            (self.root / "tools/check.sh").write_text(f"exit {result}\n")
            self.cmd("git", "add", "tools")
            self.cmd("git", "commit", "-m", task)
            self.cmd("git", "switch", "main")
            self.cmd("bash", SCRIPTS / "integrate.sh", task, status=result)
            self.assertEqual((self.root / "tools/check.sh").exists(), result == 0)

    def test_force_added_local_captures(self):
        (self.root / ".freepi").mkdir()
        (self.root / ".freepi/screen.png").touch()
        self.cmd("git", "add", "-f", ".freepi")
        self.assertIn("screen.png", self.cmd("python3", SCRIPTS / "guard.py", status=1))

    def test_finish_unrelated_to_conflict_and_reverted_staged_file(self):
        (self.root / "tools").mkdir()
        (self.root / "tools/check.sh").write_text("exit 0\n")
        self.cmd("git", "add", "tools")
        self.cmd("git", "commit", "-m", "checks")
        for task in ["left", "right"]:
            path = self.root.parent / task
            self.cmd("git", "worktree", "add", "-b", "agent/" + task, path)
            (path / "file").write_text(task)
            self.cmd("git", "-C", path, "add", "file")
            (path / "file").write_text("initial")
        self.cmd("git", "switch", "-c", "agent/independent")
        self.cmd("python3", SCRIPTS / "agents.py", "conflicts", status=1)
        self.cmd("python3", SCRIPTS / "agents.py", "conflicts", "--mine")
        report = self.cmd("python3", SCRIPTS / "agents.py", "finish")
        self.assertIn("./dev agent integrate independent", report)

    def test_stale_review_refused(self):
        self.cmd("git", "branch", "agent/reviewed")
        self.assertIn("reviewed SHA", self.cmd("bash", SCRIPTS / "integrate.sh",
                                              "reviewed", "0" * 40, status=1))
