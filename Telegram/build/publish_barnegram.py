"""Publish only the verified Windows installer from the current Actions run."""

import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile


def gh(*args):
    return subprocess.check_output(["gh", *args], text=True, encoding="utf-8")


def api(repo, path, *args):
    return json.loads(gh("api", f"repos/{repo}/{path}", *args))


def require(condition, reason):
    if not condition:
        raise SystemExit(reason)


def check_tag(repo, tag, sha):
    require(api(repo, f"commits/{tag}")["sha"] == sha,
            "The release tag does not point to this workflow commit.")


def verify_files(folder, tag, sha):
    installer = f"BarneGram-{tag[1:]}-x64-setup.exe"
    names = {installer, "SHA256SUMS", "COMMIT"}
    require({p.name for p in folder.iterdir()} == names, "Unexpected artifact contents.")
    for name in names:
        path = folder / name
        require(path.is_file() and not path.is_symlink(), f"Invalid file: {name}")
    require((folder / "COMMIT").read_text("ascii").strip() == sha, "Commit mismatch.")
    with (folder / installer).open("rb") as stream:
        require(stream.read(2) == b"MZ", "Missing Windows executable header.")
    digests = {}
    for name in (installer, "SHA256SUMS"):
        digest = hashlib.sha256()
        with (folder / name).open("rb") as stream:
            for chunk in iter(lambda: stream.read(1024 * 1024), b""):
                digest.update(chunk)
        digests[name] = "sha256:" + digest.hexdigest()
    expected = f"{digests[installer][7:]}  {installer}"
    require((folder / "SHA256SUMS").read_text("ascii").splitlines() == [expected],
            "Installer checksum mismatch.")
    return digests


def publish():
    repo = os.environ["GITHUB_REPOSITORY"]
    tag = os.environ["RELEASE_TAG"]
    sha = os.environ["GITHUB_SHA"]
    actor = os.environ["GITHUB_ACTOR"]
    require(repo == "Barn4FN/BarneGram" and os.environ["GITHUB_REF"] == "refs/heads/main",
            "Only the BarneGram main branch can publish.")
    require(re.fullmatch(r"v[0-9]+\.[0-9]+\.[0-9]+", tag), "Invalid release tag.")
    check_tag(repo, tag, sha)
    drafts = [r for r in api(repo, "releases?per_page=100") if r["tag_name"] == tag]
    require(len(drafts) == 1, "Expected one prepared release draft.")
    draft = drafts[0]
    require(draft["draft"] and not draft["prerelease"] and draft["author"]["login"] == actor,
            "The workflow initiator must own this unpublished stable draft.")
    endpoint = f"releases/{draft['id']}"
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        gh("run", "download", os.environ["GITHUB_RUN_ID"], "--repo", repo,
           "--name", "BarneGram-x64-release", "--dir", tmp)
        digests = verify_files(folder, tag, sha)
        existing = {a["name"]: a.get("digest") for a in draft["assets"]}
        require(existing.items() <= digests.items(), "The draft already has different assets.")
        missing = [str(folder / name) for name in digests if name not in existing]
        if missing:
            gh("release", "upload", tag, *missing, "--repo", repo)
        latest = api(repo, endpoint)
        require(latest["draft"] and latest["tag_name"] == tag and not latest["prerelease"]
                and latest["author"]["login"] == actor, "The release changed during upload.")
        require({a["name"]: a.get("digest") for a in latest["assets"]} == digests,
                "GitHub did not confirm both file digests.")
        check_tag(repo, tag, sha)
        result = api(repo, endpoint, "--method", "PATCH", "-F", "draft=false")
        require(not result["draft"] and result["tag_name"] == tag, "Release was not published.")
        print(result["html_url"])


if __name__ == "__main__":
    publish()
