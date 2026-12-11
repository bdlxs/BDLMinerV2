#!/usr/bin/env python3
"""Create a Forgejo release and upload its files (replaces softprops/action-gh-release)."""
import argparse, json, mimetypes, os, sys, urllib.error, urllib.parse, urllib.request, uuid

API = os.environ.get("FORGEJO_API", "https://commons.fjord.host/api/v1/repos/chauvecrane2/BDLMinerV2")
TOKEN = os.environ["FORGEJO_TOKEN"]
JSON = {"Content-Type": "application/json"}


def call(method, path, data=None, headers=None, missing_ok=False):
    req = urllib.request.Request(API + path, data=data, method=method)
    req.add_header("Authorization", "token " + TOKEN)
    req.add_header("User-Agent", "bdlminer-release")
    for key, value in (headers or {}).items():
        req.add_header(key, value)
    try:
        with urllib.request.urlopen(req) as response:
            body = response.read()
            return json.loads(body) if body else {}
    except urllib.error.HTTPError as error:
        if missing_ok and error.code == 404:
            return None
        sys.exit(f"{method} {path}: HTTP {error.code} {error.read().decode(errors='replace')}")


def upload(release_id, path):
    name = os.path.basename(path)
    boundary = uuid.uuid4().hex
    with open(path, "rb") as handle:
        content = handle.read()
    kind = mimetypes.guess_type(name)[0] or "application/octet-stream"
    head = (f'--{boundary}\r\nContent-Disposition: form-data; name="attachment"; '
            f'filename="{name}"\r\nContent-Type: {kind}\r\n\r\n').encode()
    body = head + content + f"\r\n--{boundary}--\r\n".encode()
    call("POST", f"/releases/{release_id}/assets?name={urllib.parse.quote(name)}", body,
         {"Content-Type": "multipart/form-data; boundary=" + boundary})
    print("uploaded", name)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--tag", required=True)
    parser.add_argument("--name", required=True)
    parser.add_argument("--commit", required=True)
    parser.add_argument("--body-file", default="")
    parser.add_argument("--draft", action="store_true")
    parser.add_argument("--prerelease", action="store_true")
    parser.add_argument("files", nargs="+")
    args = parser.parse_args()
    body = ""
    if args.body_file and os.path.isfile(args.body_file):
        with open(args.body_file, encoding="utf-8") as handle:
            body = handle.read()
    payload = json.dumps({"tag_name": args.tag, "name": args.name, "target_commitish": args.commit,
                          "body": body, "draft": args.draft, "prerelease": args.prerelease}).encode()
    release = call("GET", "/releases/tags/" + urllib.parse.quote(args.tag, safe=""), missing_ok=True)
    if release is None:
        release = call("POST", "/releases", payload, JSON)
    else:  # re-run: update the release, then replace same-named files
        release = call("PATCH", f"/releases/{release['id']}", payload, JSON)
    existing = {asset["name"]: asset["id"] for asset in release.get("assets", [])}
    for path in args.files:
        if not os.path.isfile(path):
            continue
        name = os.path.basename(path)
        if name in existing:
            call("DELETE", f"/releases/{release['id']}/assets/{existing[name]}")
        upload(release["id"], path)


if __name__ == "__main__":
    main()
