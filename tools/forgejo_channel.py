#!/usr/bin/env python3
"""Point an update channel (the latest or beta release) at a new version.

The firmware reads .../releases/download/latest/update.json (stable channel)
and .../releases/download/beta/beta.json (beta channel). Each of these two
releases holds only that one file. They stay pre-releases, so that the API
/releases/latest (the firmware fallback) keeps returning the real stable
release.
"""
import argparse
import json
import os
import re
import shutil
import sys
import tempfile
import urllib.request

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from forgejo_release import JSON, call, upload  # noqa: E402


def version_key(tag):
    """v2.6.8 > v2.6.8-beta.2 > v2.6.8-beta.1 > v2.6.7; None if unparsable."""
    match = re.fullmatch(r"v?(\d+(?:\.\d+)*)(?:-(.+))?", tag or "")
    if not match:
        return None
    base = tuple(int(part) for part in match.group(1).split("."))
    if match.group(2) is None:
        return (base, 1, ())
    pre = tuple((0, int(p), "") if p.isdigit() else (1, 0, p) for p in match.group(2).split("."))
    return (base, 0, pre)


def published_tag(release, name):
    """The version the channel announces now, or None."""
    for asset in release.get("assets", []):
        if asset["name"] == name:
            req = urllib.request.Request(asset["browser_download_url"],
                                         headers={"User-Agent": "bdlminer-release"})
            try:
                with urllib.request.urlopen(req, timeout=30) as response:
                    return json.load(response).get("tag_name")
            except Exception as error:  # an unreadable file is simply replaced
                print(f"warning: cannot read the current {name}: {error}")
    return None


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--tag", required=True, help="channel release: latest or beta")
    parser.add_argument("--name", required=True, help="file name the firmware asks for")
    parser.add_argument("--file", required=True, help="update.json made by make_release.py")
    parser.add_argument("--only-if-newer", action="store_true",
                        help="keep the channel when it already announces a newer version")
    args = parser.parse_args()

    with open(args.file, encoding="utf-8") as handle:
        new = json.load(handle).get("tag_name")
    if not version_key(new):
        sys.exit(f"{args.file}: no usable tag_name ({new!r})")

    release = call("GET", f"/releases/tags/{args.tag}", missing_ok=True)
    if release is None:
        payload = {"tag_name": args.tag, "name": args.tag, "target_commitish": "main",
                   "prerelease": True, "body": f"Update channel: holds {args.name} only."}
        release = call("POST", "/releases", json.dumps(payload).encode(), JSON)
    elif not release.get("prerelease"):
        release = call("PATCH", f"/releases/{release['id']}",
                       json.dumps({"prerelease": True}).encode(), JSON)

    if args.only_if_newer:
        current = published_tag(release, args.name)
        if version_key(current) and version_key(new) < version_key(current):
            print(f"{args.tag}: keeps {current} (newer than {new})")
            return

    with tempfile.TemporaryDirectory() as tmp:
        path = os.path.join(tmp, args.name)
        shutil.copyfile(args.file, path)
        rid = release["id"]
        for asset in release.get("assets", []):
            if asset["name"] == args.name:
                call("DELETE", f"/releases/{rid}/assets/{asset['id']}")
        upload(rid, path)
    print(f"{args.tag}: now announces {new}")


if __name__ == "__main__":
    main()
