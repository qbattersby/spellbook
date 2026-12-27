#!/usr/bin/env python3
"""Prepare, inspect, then publish a Spellbook release. Requires Python 3.11+."""

import argparse
import hashlib
import json
import os
import plistlib
import re
import shutil
import subprocess
import sys
import tempfile
import time
import tomllib
import xml.etree.ElementTree as ET
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
NATIVE = ROOT / "native"
REPO = "qbattersby/spellbook"
RELEASES = f"https://github.com/{REPO}/releases"
FEED = f"{RELEASES}/latest/download/appcast.xml"
BUNDLE = "com.battersby.Spellbook"
ACCOUNT = BUNDLE + ".updates"
SPARKLE = "{http://www.andymatuschak.org/xml-namespaces/sparkle}"
VERSION = r"(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)"
BROWSER_FILES = (
    "index.html", "book.css", "book.js", "catalog.js", "seal.svg",
    "native/fonts/BricolageGrotesque.ttf", "native/fonts/bricolagegrotesque-OFL.txt",
    "notices/SOURCES.md", "notices/KIT-SKILLS.txt",
)


def require(condition, message):
    if not condition:
        raise SystemExit(message)


def read(*args):
    return subprocess.check_output(args, cwd=ROOT, text=True).strip()


def run(*args, cwd=ROOT):
    subprocess.run(args, cwd=cwd, check=True)


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def numbers(version, build):
    require(re.fullmatch(VERSION, version), "Expected a version like 1.7.0")
    require(re.fullmatch(r"[1-9][0-9]*", build), "Build must be a positive integer")
    return tuple(map(int, version.split("."))), int(build)


def metadata():
    info = plistlib.loads((NATIVE / "Info.plist").read_bytes())
    version, build = info["CFBundleShortVersionString"], info["CFBundleVersion"]
    numbers(version, build)
    package = tomllib.loads((NATIVE / "Cargo.toml").read_text())["package"]
    locked = tomllib.loads((NATIVE / "Cargo.lock").read_text())["package"]
    local = [p["version"] for p in locked if p["name"] == "spellbook" and "source" not in p]
    require(package["name"] == "spellbook" and local == [package["version"]] == [version],
            "Local Cargo versions and Info.plist disagree")
    require(info["CFBundleIdentifier"] == BUNDLE and info["SUFeedURL"] == FEED
            and info["SURequireSignedFeed"] and info["SURequireFeedBundleIdentifier"]
            and info["SUVerifyUpdateBeforeExtraction"], "Unexpected update configuration")
    return version, build, info


def bump(version, build):
    old, prior, _ = metadata()
    new_v, new_b = numbers(version, build)
    old_v, old_b = numbers(old, prior)
    require(new_v > old_v and new_b > old_b, "Increase both version and build")
    # Compute every change first. The lockfile also contains an unrelated
    # registry package named spellbook, and the tour stays at its original URL.
    changes = {}
    for name in ("Cargo.toml", "Cargo.lock"):
        path = NATIVE / name
        pattern = rf'(^name = "spellbook"\nversion = "){re.escape(old)}"$(?!\nsource = )'
        changes[path], count = re.subn(pattern, rf'\g<1>{version}"', path.read_text(), flags=re.M)
        require(count == 1, f"Expected one local spellbook package in {name}")
    path = NATIVE / "Info.plist"
    xml = path.read_text()
    for key, value in [("CFBundleShortVersionString", version), ("CFBundleVersion", build)]:
        xml, count = re.subn(rf"(<key>{key}</key>\s*<string>)[^<]+", rf"\g<1>{value}", xml)
        require(count == 1, f"Expected one {key}")
    changes[path] = xml
    path = ROOT / "README.md"
    url = rf'{re.escape(RELEASES)}/download/v{re.escape(old)}/(?:Spellbook-{re.escape(old)}-(?:macOS-arm64|Browser)\.zip|SHA256SUMS\.txt)'
    changes[path], count = re.subn(url, lambda m: m[0].replace(old, version), path.read_text())
    require(count >= 3, "Missing expected README download links")
    path = ROOT / "notices/DEPENDENCIES.txt"
    changes[path], count = re.subn(rf'^Spellbook {re.escape(old)}\b', f"Spellbook {version}", path.read_text())
    require(count == 1, "Unexpected dependencies header")
    for path, text in changes.items():
        path.write_text(text)
    print(f"Updated Spellbook to {version} ({build}). Review and commit before preparing.")


def revision(version, build, *, publishing=False):
    require(read("git", "branch", "--show-current") == "main", "Check out main")
    require(not read("git", "status", "--porcelain"), "Start with a clean committed tree")
    tag = "v" + version
    tags = read("git", "tag", "--list", "v*").splitlines()
    require(publishing or tag not in tags, f"{tag} already exists")
    previous = [t for t in tags if t != tag and re.fullmatch("v" + VERSION, t)]
    if previous:
        last = max(previous, key=lambda t: numbers(t[1:], "1")[0])
        run("git", "merge-base", "--is-ancestor", last, "HEAD")
        prior = plistlib.loads(read("git", "show", f"{last}:native/Info.plist").encode())
        old_v, old_b = numbers(last[1:], prior["CFBundleVersion"])
        new_v, new_b = numbers(version, build)
        require(new_v > old_v and new_b > old_b, f"Version and build must advance past {last}")
    return read("git", "rev-parse", "HEAD")


def sparkle_tools(directory):
    root = Path(directory) / "sdk"
    run("/bin/bash", "-euc", 'source native/sparkle.sh; spellbook_sparkle "$1"', "sparkle", root)
    return root / "bin"


def make_browser(path):
    with zipfile.ZipFile(path, "x", zipfile.ZIP_DEFLATED) as archive:
        for folder in ("", "native/", "native/fonts/", "notices/"):
            archive.mkdir("Spellbook-Browser/" + folder)
        for name in BROWSER_FILES:
            archive.write(ROOT / name, "Spellbook-Browser/" + name)


def check_app(archive, info):
    # Check a fresh extraction, including symlinks and nested signatures.
    with tempfile.TemporaryDirectory(dir=archive.parent.parent) as tmp:
        run("/usr/bin/ditto", "-x", "-k", archive, tmp)
        app = Path(tmp) / "Spellbook.app"
        contents = app / "Contents"
        run("/usr/bin/codesign", "--verify", "--deep", "--strict", app)
        require(plistlib.loads((contents / "Info.plist").read_bytes()) == info, "Wrong app metadata")
        executable = contents / "MacOS/Spellbook"
        require(os.fsencode(str(Path.home()) + "/") not in executable.read_bytes(),
                "Build contains a local home path. Check RUSTFLAGS.")
        require(read("lipo", "-archs", executable) == "arm64", "Expected an Apple silicon build")
        require("@rpath/Sparkle.framework/" in read("otool", "-L", executable)
                and (contents / "Frameworks/Sparkle.framework/Sparkle").is_file(),
                "Sparkle is missing from the packaged app")
        voices = contents / "Resources/Voices"
        expected = set(read("git", "ls-files", "native/voices/*.mp3").splitlines())
        require(len(expected) == 54 and {f.name for f in voices.iterdir()} == {Path(n).name for n in expected},
                "Expected exactly the 54 public recordings")
        for name in expected:
            clip = voices / Path(name).name
            require(not clip.is_symlink() and digest(clip) == digest(ROOT / name), f"Wrong clip: {name}")


def check_feed(feed, archive, version, build):
    run("xcrun", "swift", NATIVE / "verify-update.swift", NATIVE / "Info.plist", feed, archive)
    xml = ET.parse(feed)
    require(xml.findtext("channel/" + SPARKLE + "bundleIdentifier") == BUNDLE,
            "Unexpected appcast bundle identifier")
    items = xml.findall("channel/item")
    require(len(items) == 1, "Expected a single release in the appcast")
    item = items[0]
    require(item.findtext(SPARKLE + "version") == build
            and item.findtext(SPARKLE + "shortVersionString") == version
            and item.findtext("description", "").strip(), "Wrong appcast version or missing notes")
    enclosures = item.findall(".//enclosure")
    require(len(enclosures) == 1, "Expected a single ZIP and no deltas")
    enclosure = enclosures[0]
    require(enclosure.get("url") == f"{RELEASES}/download/v{version}/{archive.name}"
            and enclosure.get("length") == str(archive.stat().st_size), "Wrong appcast ZIP URL or size")


def filenames(version):
    return (f"Spellbook-{version}-macOS-arm64.zip", f"Spellbook-{version}-Browser.zip",
            "appcast.xml", "SHA256SUMS.txt")


def manifest(out, head, version, build):
    assets = out / "assets"
    names = filenames(version)
    require({p.name for p in assets.iterdir()} == set(names)
            and all(p.is_file() and not p.is_symlink() for p in assets.iterdir()),
            "Expected exactly four regular release assets")
    return {"head": head, "version": version, "build": build, "notes": digest(out / "notes.md"),
            "assets": {name: digest(assets / name) for name in names}}


def prepare(out, notes):
    version, build, info = metadata()
    head = revision(version, build)
    require(notes.is_absolute() and notes.read_text().strip(), "Provide an absolute, nonempty notes file")
    out.mkdir(mode=0o700, parents=True, exist_ok=False)
    assets = out / "assets"
    assets.mkdir()
    shutil.copyfile(notes, out / "notes.md")
    os.environ.setdefault("RUSTFLAGS", f"--remap-path-prefix={Path.home()}=/build")
    run(NATIVE / "build.sh", out / "build")
    mac, browser, feed, sums = filenames(version)
    # Only Sparkle's input ZIP and its matching notes enter this directory.
    with tempfile.TemporaryDirectory(dir=out) as tmp, tempfile.TemporaryDirectory() as sdk:
        tools = sparkle_tools(sdk)
        archive = Path(tmp) / mac
        run("/usr/bin/ditto", "-c", "-k", "--norsrc", "--keepParent",
            out / "build/Spellbook.app", archive)
        shutil.copyfile(out / "notes.md", archive.with_suffix(".md"))
        run(tools / "generate_appcast", "--account", ACCOUNT, "--maximum-deltas", "0",
            "--embed-release-notes", "--download-url-prefix", f"{RELEASES}/download/v{version}/", tmp)
        archive.rename(assets / mac)
        (Path(tmp) / feed).rename(assets / feed)
    check_feed(assets / feed, assets / mac, version, build)
    check_app(assets / mac, info)
    make_browser(assets / browser)
    (assets / sums).write_text("".join(f"{digest(assets / n)}  {n}\n" for n in (browser, mac, feed)))
    require(revision(version, build) == head, "HEAD changed during packaging")
    state = manifest(out, head, version, build)
    (out / "release.json").write_text(json.dumps(state, indent=2) + "\n")
    print(f"Prepared v{version} ({build}) at {head}. Inspect {assets} and {out / 'notes.md'}.")


def verify_downloads(tag, hashes):
    urls = {f"{RELEASES}/download/{tag}/{name}": sha for name, sha in hashes.items()}
    urls[FEED] = hashes["appcast.xml"]
    with tempfile.TemporaryDirectory() as tmp:
        file = Path(tmp) / "download"
        for url, sha in urls.items():
            for delay in (0, 2, 5, 10, 20):
                time.sleep(delay)
                result = subprocess.run(["curl", "-q", "-fsSL", "--proto", "=https",
                                         "--proto-redir", "=https", "--max-time", "180",
                                         "-o", file, url])
                if result.returncode == 0 and digest(file) == sha:
                    print("Verified", url)
                    break
            else:
                raise SystemExit(f"Could not verify {url}. Check the release before retrying.")


def publish(out):
    version, build, info = metadata()
    head = revision(version, build, publishing=True)
    state = json.loads((out / "release.json").read_text())
    require(state == manifest(out, head, version, build), "Source, notes or assets changed after prepare")
    assets = out / "assets"
    mac, _, feed, _ = filenames(version)
    check_feed(assets / feed, assets / mac, version, build)
    check_app(assets / mac, info)

    remote = read("git", "remote", "get-url", "--push", "--all", "origin")
    require(remote.removesuffix(".git") in (f"https://github.com/{REPO}", f"git@github.com:{REPO}"), "Wrong push destination")
    user = read("gh", "api", "--hostname", "github.com", "user", "--jq", ".login")
    require(user == REPO.split("/")[0], f"Unexpected GitHub account: {user}")
    tag = "v" + version
    gh = ["gh", "release"]
    repo = ["--repo", f"github.com/{REPO}"]
    releases = json.loads(read(*gh, "list", *repo, "--limit", "100", "--json", "tagName,isDraft"))
    existing = next((r for r in releases if r["tagName"] == tag), None)
    # A rerun after an interrupted upload must not replace a release or a tag.
    if existing:
        require(not existing["isDraft"], f"Inspect the existing draft for {tag} before retrying")
    ref = f"refs/tags/{tag}"
    remote_tag = read("git", "ls-remote", "--refs", remote, ref).split()
    local = read("git", "tag", "--list", tag)
    if local:
        require(read("git", "cat-file", "-t", ref) == "tag" and read("git", "rev-list", "-1", ref) == head,
                "Existing tag does not annotate this commit")
    if remote_tag:
        require(local and remote_tag[0] == read("git", "rev-parse", ref), "Unexpected remote tag")
    else:
        require(not existing, "Release exists without its expected tag")
        if not local:
            run("git", "tag", "-a", tag, "-m", f"Spellbook {version}", head)
        run("git", "push", "--atomic", "--no-follow-tags", "origin", f"{head}:refs/heads/main", ref)
    if not existing:
        run(*gh, "create", tag, *repo, "--verify-tag", "--latest", "--title", f"Spellbook {version}",
            "--notes-file", out / "notes.md", *filenames(version), cwd=assets)
    published = json.loads(read(*gh, "view", tag, *repo, "--json", "isDraft,isPrerelease,assets"))
    require(not published["isDraft"] and not published["isPrerelease"]
            and {a["name"] for a in published["assets"]} == set(filenames(version)),
            "Check the published release and its assets")
    verify_downloads(tag, state["assets"])
    print(f"Verified {RELEASES}/tag/{tag} at {head}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    actions = parser.add_subparsers(dest="action", required=True)
    edit = actions.add_parser("bump", help="update version references without committing")
    edit.add_argument("version")
    edit.add_argument("build")
    stage = actions.add_parser("prepare", help="build and sign locally in a new directory")
    stage.add_argument("--out", type=Path, required=True)
    stage.add_argument("--notes", type=Path, required=True)
    upload = actions.add_parser("publish", help="push main and its tag, publish and verify downloads")
    upload.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    if args.action == "bump":
        bump(args.version, args.build)
    elif args.action == "prepare":
        prepare(args.out.resolve(), args.notes)
    else:
        publish(args.out.resolve())


if __name__ == "__main__":
    try:
        main()
    except (OSError, KeyError, ValueError, ET.ParseError, subprocess.CalledProcessError) as exc:
        sys.exit(str(exc))
