"""Check repository-relative Markdown file links, without network access."""
import re
import subprocess
import sys
from pathlib import Path
from urllib.parse import unquote, urlsplit

failed = False
root = Path.cwd()
paths = subprocess.check_output(["git", "ls-files", "-z", "*.md"]).decode().split("\0")
for name in filter(None, paths):
    path = Path(name)
    if not path.exists():
        continue
    for target in re.findall(r"\]\(([^\s)]+)\)", path.read_text()):
        url = urlsplit(target)
        if url.scheme or url.netloc or not url.path:
            continue
        dest = (path.parent / unquote(url.path)).resolve()
        if not dest.is_relative_to(root) or not dest.exists():
            print(f"{path}: missing local link {target!r}")
            failed = True
sys.exit(int(failed))
