"""Compare the upstream skills behind the Rust skills with the commits we reviewed.

Read-only by default. Standard library only. Downloads no skill text, runs no upstream code.

  python check_upstream.py                     report changes
  python check_upstream.py --json              same, machine readable
  python check_upstream.py --accept R2 <sha>   after review: move R2's baseline to that commit

Exit code: 0 nothing changed, 1 something changed, 2 a check could not be completed.
"""
import argparse
import datetime
import json
import os
import re
import shutil
import subprocess
import sys
import urllib.error
import urllib.request
from pathlib import Path

MANIFEST = Path(__file__).resolve().parent.parent / "references" / "upstream.json"
API = "https://api.github.com"
AGENT = "rust-app-builder-upstream-check"


def github_token():
    token = os.environ.get("GH_TOKEN") or os.environ.get("GITHUB_TOKEN")
    gh = shutil.which("gh") or r"C:\Program Files\GitHub CLI\gh.exe"
    if not token and os.path.exists(gh):
        done = subprocess.run([gh, "auth", "token"], capture_output=True, text=True)
        token = done.stdout.strip() if done.returncode == 0 else None
    return token


def get(url, token=None):
    headers = {"User-Agent": AGENT}
    if token and url.startswith(API + "/"):
        headers["Authorization"] = f"Bearer {token}"
    with urllib.request.urlopen(urllib.request.Request(url, headers=headers), timeout=30) as reply:
        return json.load(reply)


class Repo:
    def __init__(self, name, token):
        self.base, self.token, self.trees = f"{API}/repos/{name}", token, {}

    def commit(self, ref="HEAD"):
        data = get(f"{self.base}/commits/{ref}", self.token)
        return data["sha"], data["commit"]["tree"]["sha"], data["commit"]["committer"]["date"][:10]

    def object_at(self, tree, path):
        """Git object id of a file or folder, or None. Walks level by level, so big repos are safe."""
        for part in path.split("/"):
            if tree not in self.trees:
                data = get(f"{self.base}/git/trees/{tree}", self.token)
                if data.get("truncated"):
                    raise RuntimeError("GitHub truncated a folder listing")
                self.trees[tree] = {entry["path"]: entry["sha"] for entry in data["tree"]}
            tree = self.trees[tree].get(part)
            if tree is None:
                return None
        return tree

    def changed_files(self, old, new, paths):
        try:
            data = get(f"{self.base}/compare/{old}...{new}", self.token)
        except urllib.error.HTTPError:
            return None  # history rewritten: review the whole folder
        files = [f["filename"] for f in data.get("files", [])]
        hits = [f for f in files if any(f == p or f.startswith(p + "/") for p in paths)]
        return hits if len(files) < 300 else hits + ["(GitHub lists 300 files at most; there may be more)"]


def check(source, token):
    repo = Repo(source["repo"], token)
    head, tree, date = repo.commit()
    result = {"head": head, "date": date, "changed": [], "missing": [], "license": [], "files": []}
    if head != source["commit"]:
        for path, old in source["paths"].items():
            new = repo.object_at(tree, path)
            if new != old:
                result["missing" if new is None else "changed"].append(path)
        for path, old in source["license_files"].items():
            if repo.object_at(tree, path) != old:
                result["license"].append(path)
        if result["changed"]:
            result["files"] = repo.changed_files(source["commit"], head, result["changed"])
    flags = [name for name, key in (("MISSING_OR_MOVED", "missing"), ("LICENSE_CHANGED", "license"), ("CHANGED", "changed")) if result[key]]
    result["status"] = "+".join(flags) or "unchanged"
    result["compare"] = f"https://github.com/{source['repo']}/compare/{source['commit']}...{head}"
    return result


def accept(manifest, key, sha, token):
    if key not in manifest["sources"]:
        sys.exit(f"unknown source {key}")
    if not re.fullmatch(r"[0-9a-f]{40}", sha):
        sys.exit("give the full 40-character commit you reviewed")
    source = manifest["sources"][key]
    repo = Repo(source["repo"], token)
    _, tree, _ = repo.commit(sha)
    for group in ("paths", "license_files"):
        new = {path: repo.object_at(tree, path) for path in source[group]}
        gone = [path for path, value in new.items() if value is None]
        if gone:
            sys.exit(f"not in that commit: {gone}. Fix the path in upstream.json first.")
        source[group] = new
    source["commit"] = sha
    source["reviewed"] = datetime.date.today().isoformat()
    MANIFEST.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    print(f"{key} baseline is now {sha[:12]}. Add a line to the change log in upstream.md.")


def main():
    global MANIFEST
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--manifest", type=Path, default=MANIFEST)
    parser.add_argument("--json", action="store_true")
    parser.add_argument("--accept", nargs=2, metavar=("ID", "SHA"))
    args = parser.parse_args()
    MANIFEST = args.manifest
    manifest = json.loads(MANIFEST.read_text(encoding="utf-8"))
    token = github_token()
    if args.accept:
        return accept(manifest, *args.accept, token)

    report, failed = {"sources": {}, "crates": {}}, False
    for key, source in manifest["sources"].items():
        try:
            report["sources"][key] = check(source, token)
        except (OSError, RuntimeError, KeyError, ValueError) as error:
            failed = True
            report["sources"][key] = {"status": "CHECK_FAILED", "error": str(error)}
    for name, tested in manifest["crates_tested"].items():
        try:
            latest = get(f"https://crates.io/api/v1/crates/{name}")["crate"]["max_stable_version"]
        except (OSError, KeyError, ValueError) as error:
            failed, latest = True, f"CHECK_FAILED {error}"
        report["crates"][name] = {"tested": tested, "latest": latest}

    changed = any(r["status"] not in ("unchanged", "CHECK_FAILED") for r in report["sources"].values())
    if args.json:
        print(json.dumps(report, indent=2))
    else:
        for key, result in report["sources"].items():
            source = manifest["sources"][key]
            print(f"{key} {source['repo']}: {result['status']}")
            if result["status"] == "CHECK_FAILED":
                print(f"   {result['error']}")
            elif result["status"] != "unchanged":
                print(f"   head {result['head']} ({result['date']})\n   {result['compare']}")
                print(f"   update: {', '.join(source['feeds'])}")
                for label in ("missing", "license"):
                    if result[label]:
                        print(f"   {label}: {', '.join(result[label])}")
                files = result["files"]
                if files is None:
                    print("   file list unavailable (history rewritten): review the whole folder")
                elif files:
                    more = f" +{len(files) - 15} more" if len(files) > 15 else ""
                    print(f"   files: {', '.join(files[:15])}{more}")
        print("Crates (tested -> latest stable):")
        for name, row in report["crates"].items():
            print(f"   {name} {row['tested']}" + ("" if row["tested"] == row["latest"] else f" -> {row['latest']}"))
    return 2 if failed else int(changed)


if __name__ == "__main__":
    sys.exit(main())
