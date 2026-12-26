import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path


class Agents(unittest.TestCase):
    def test_worktrees(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp, "demo project")
            (root / "tools").mkdir(parents=True)
            shutil.copy(Path(__file__).with_name("agent.sh"), root / "tools")
            env = dict(os.environ, XDG_STATE_HOME=tmp, GIT_CONFIG_GLOBAL=os.devnull,
                       GIT_AUTHOR_NAME="Test", GIT_AUTHOR_EMAIL="test@example.org",
                       GIT_COMMITTER_NAME="Test", GIT_COMMITTER_EMAIL="test@example.org")

            def cmd(*args, cwd=root):
                return subprocess.check_output(args, cwd=cwd, env=env, text=True,
                                               stderr=subprocess.STDOUT).strip()

            cmd("git", "init", "-b", "main")
            cmd("git", "add", "tools")
            cmd("git", "commit", "-m", "Init")
            profiles = set()
            for name in ["alpha", "beta"]:
                cmd("bash", "tools/agent.sh", "start", name)
                work = Path(tmp, "demo project-agents", name)
                profile, target = cmd("bash", "tools/agent.sh", "env", "printenv",
                                      "REBORN_SAVE", "CARGO_TARGET_DIR", cwd=work).splitlines()
                self.assertEqual(Path(target), work / "target")
                self.assertTrue(Path(profile).parent.is_dir())
                profiles.add(profile)
            self.assertEqual(len(profiles), 2)
            self.assertEqual(cmd("git", "branch", "--show-current"), "main")
            with self.assertRaises(subprocess.CalledProcessError):
                cmd("bash", "tools/agent.sh", "start", "../bad")
