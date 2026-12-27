"""Compare worktree changes without modifying any checkout."""
import argparse
import itertools
from functools import cache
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
            branch = fields.get("branch", "detached").removeprefix("refs/heads/")
            yield Path(fields["worktree"]), branch, fields["HEAD"]


def touched(root, base):
    tracked = git("diff", "--name-only", "--no-renames", "-z", base, "--", cwd=root)
    staged = git("diff", "--cached", "--name-only", "--no-renames", "-z", base, "--", cwd=root)
    new = git("ls-files", "-z", "--others", "--exclude-standard", cwd=root)
    return set((tracked + staged + new).split("\0")) - {""}


def conflicts(scope=None, include_all=False):
    # Cache only within this invocation. Each worktree has its own index.
    paths = cache(touched)

    @cache
    def base(a, b):
        return a if a == b else git("merge-base", a, b).strip()

    work = list(trees())
    main_head = next((sha for _, branch, sha in work if branch == "main"), None)
    if not include_all and main_head:
        # Keep merged worktrees with local changes, including staged or new files.
        work = [(path, branch, sha) for path, branch, sha in work
                if not branch.startswith("agent/") or paths(path, base(sha, main_head))]

    count = 0
    for (a, left, x), (b, right, y) in itertools.combinations(work, 2):
        if scope is not None and scope not in (left, right):
            continue
        if not include_all and main_head and left.startswith("agent/") and right.startswith("agent/"):
            # Don't attribute changes inherited from main to a newer task.
            first, second = base(x, main_head), base(y, main_head)
        else:
            first = second = base(x, y)
        for name in sorted(paths(a, first) & paths(b, second)):
            print(f"{left} <> {right}  {name!r}")
            count += 1
    print(f"{count} shared path(s)")
    return int(bool(count))


def main(command):
    if command == "conflicts":
        parser = argparse.ArgumentParser()
        parser.add_argument("--mine", action="store_true")
        parser.add_argument("--all", action="store_true")
        args = parser.parse_args(sys.argv[2:])
        branch = git("branch", "--show-current").strip() if args.mine else None
        return conflicts(branch, args.all)
    if command == "status":
        for path, _, _ in trees():
            print(path, git("status", "-sb", cwd=path).rstrip(), sep="\n")
        return 0
    branch = git("branch", "--show-current").strip()
    if not branch.startswith("agent/"):
        sys.exit("Run finish from agent/<task>")
    if git("status", "--porcelain"):
        sys.exit("Review and commit or move outstanding changes first")
    if conflicts(branch):
        sys.exit("Coordinate overlapping files before handoff")
    revision = git("rev-parse", "HEAD").strip()
    subprocess.run(["bash", "tools/check.sh"], check=True)
    if git("status", "--porcelain"):
        sys.exit("Checks left changes in the worktree")
    if git("rev-parse", "HEAD").strip() != revision or git("branch", "--show-current").strip() != branch:
        sys.exit("Branch changed during checks, repeat finish")
    print("Ready for review", branch, revision)
    print("./dev agent integrate", branch.removeprefix("agent/"), revision)
    print(git("diff", "--stat", "main...HEAD"))


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
