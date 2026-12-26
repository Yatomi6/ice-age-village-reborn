"""Inspect Git index blobs, never print matches or scan user resource folders."""
import os
import re
import subprocess
import sys

PRIVATE = re.compile(
    r"(^|/)(\.freepi|local-assets|saves|iav-cache|iav-extracted|iav-save|\.reborn-[^/]+)(/|$)"
    r"|(^|/)(\.env(\..*)?|IceAgeMap|IceAgePlayerVO|IceAgeQuestStatuses|IceAgeCollections|IceAgeNewAchievements)$"
    r"|\.(apk|obb|dex|amz|mpc|pack|bin|lang|wav|reborn\.json|jks|keystore|pem|idsig|ipa|so|AppImage)$", re.I)
SECRET = re.compile(rb"-----BEGIN (?:OPENSSH |RSA |EC |DSA |ENCRYPTED )?PRIVATE KEY-----"
                    rb"|gh[pousr]_[A-Za-z0-9]{36,}|github_pat_[A-Za-z0-9_]{60,}"
                    rb"|AKIA[A-Z0-9]{16}|sk-(?:proj-)?[A-Za-z0-9_-]{40,}")


def main():
    failed = False
    data = subprocess.check_output(["git", "ls-files", "--stage", "-z"])
    for row in data.split(b"\0"):
        if not row:
            continue
        meta, name = row.split(b"\t", 1)
        mode, digest, stage = meta.split()
        if mode == b"160000":
            continue
        path = os.fsdecode(name)
        if stage != b"0" or PRIVATE.search(path):
            print("Blocked index path", repr(path))
            failed = True
        elif SECRET.search(subprocess.check_output(["git", "cat-file", "blob", digest])):
            print("Possible credential in", repr(path))
            failed = True
    return int(failed)


if __name__ == "__main__":
    sys.exit(main())
