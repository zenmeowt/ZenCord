"""Prepare the pinned Sunbird-derived Windows UI proof; never run a client."""
import argparse
import hashlib
import json
import subprocess
from pathlib import Path

def git(root, *args):
    return subprocess.check_output(["git", "-C", str(root), *args])

def blob_sha(data):
    return hashlib.sha1(b"blob " + str(len(data)).encode() + b"\0" + data).hexdigest()

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("checkout", type=Path)
    args = parser.parse_args()
    root = args.checkout.resolve()
    spec = json.loads(Path(__file__).with_name("patches.json").read_text(encoding="utf-8"))
    head = git(root, "rev-parse", "HEAD").decode().strip()
    if head != spec["upstream"]:
        raise SystemExit("Unexpected upstream revision; review required")
    if git(root, "status", "--porcelain").strip():
        raise SystemExit("Expected clean upstream checkout")
    pending = {}
    for name, entry in spec["files"].items():
        original = git(root, "show", "HEAD:" + name)
        if blob_sha(original) != entry["blob"]:
            raise SystemExit("Unexpected upstream blob: " + name)
        lines = original.decode("utf-8").splitlines(keepends=True)
        previous = len(lines) + 1
        for edit in sorted(entry["edits"], key=lambda e: e["start"], reverse=True):
            a, b = edit["start"], edit["end"]
            if not (1 <= a <= b < previous):
                raise SystemExit("Invalid or overlapping patch range: " + name)
            if lines[a-1].rstrip("\r\n") != edit["first"] or lines[b-1].rstrip("\r\n") != edit["last"]:
                raise SystemExit("Unexpected patch anchors: " + name)
            lines[a-1:b] = [edit["body"] + "\n"]
            previous = a
        pending[root / name] = "".join(lines).encode("utf-8")
    for path, content in pending.items():
        path.write_bytes(content)
        print("Prepared", path.relative_to(root))

if __name__ == "__main__":
    main()
