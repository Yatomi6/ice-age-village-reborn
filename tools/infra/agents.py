"""Compare worktree changes without modifying any checkout."""
import itertools
import os
import subprocess
import sys
from pathlib import Path


def git(*args, cwd=None):
    raw = subprocess.check_output(["git", *args], cwd=cwd)
    return os.fsdecode(raw)


def trees():
    records = git("worktree", "list", "--porcelain", "-z").split("\0\0")
    for record in records:
        fields = dict(line.partition(" ")[::2] for line in record.split("\0"))
        if "worktree" in fields and "bare" not in fields:
            yield Path(fields["worktree"]), fields.get("branch", "detached").removeprefix("refs/heads/")


def touched(root, base):
    tracked = git("diff", "--name-only", "--no-renames", "-z", base, "--", cwd=root)
    new = git("ls-files", "-z", "--others", "--exclude-standard", cwd=root)
    return set((tracked + new).split("\0")) - {""}


def conflicts():
    count = 0
    for (a, left), (b, right) in itertools.combinations(trees(), 2):
        base = git("merge-base", "HEAD", git("rev-parse", "HEAD", cwd=b).strip(), cwd=a).strip()
        for name in sorted(touched(a, base) & touched(b, base)):
            print(f"{left} <> {right}  {name!r}")
            count += 1
    print(f"{count} shared path(s)")
    return int(bool(count))


def main(command):
    if command == "conflicts":
        return conflicts()
    if command == "status":
        for path, _ in trees():
            print(path, git("status", "-sb", cwd=path).rstrip(), sep="\n")
        return 0
    branch = git("branch", "--show-current").strip()
    if not branch.startswith("agent/"):
        sys.exit("Run finish from agent/<task>")
    if git("status", "--porcelain"):
        sys.exit("Review and commit or move outstanding changes first")
    if conflicts():
        sys.exit("Coordinate overlapping files before handoff")
    subprocess.run(["bash", "tools/check.sh"], check=True)
    if git("status", "--porcelain"):
        sys.exit("Checks left changes in the worktree")
    print("Ready for review", branch, git("rev-parse", "HEAD").strip())
    print(git("diff", "--stat", "main...HEAD"))


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
