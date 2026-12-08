"""Generate the new Keep a Changelog section from conventional squash commits."""

import re
import subprocess
import sys
import tomllib
from datetime import datetime, timezone
from pathlib import Path

CATEGORIES = ("Added", "Changed", "Deprecated", "Removed", "Fixed", "Security")


def commit_entries(base):
    with Path(".config/cliff.toml").open("rb") as config:
        exempt = re.compile(tomllib.load(config)["bump"]["no_increment_regex"])
    subjects = subprocess.check_output(
        ["git", "log", "--reverse", "--format=%s", f"{base}..HEAD"], encoding="utf-8"
    )
    entries = {category: [] for category in CATEGORIES}
    for subject in subjects.splitlines():
        match = re.fullmatch(r"([\w-]+)(?:\(([^)]+)\))?(!?): (.+)", subject)
        if not match:
            continue
        kind, scope, breaking, message = match.groups()
        if exempt.fullmatch(kind):
            continue
        category = {"security": "Security", "deprecation": "Deprecated", "removal": "Removed"}.get(scope)
        if not category:
            category = {"feat": "Added", "fix": "Fixed"}.get(kind, "Changed")
        message = re.sub(r" \(#\d+\)$", "", message)
        message = message[:1].upper() + message[1:]
        if not message.endswith((".", "!", "?")):
            message += "."
        if breaking:
            message = f"**Breaking change.** {message}"
        entries[category].append(f"- {message}")
    return entries


def compatibility():
    with Path("Cargo.toml").open("rb") as manifest:
        cargo = tomllib.load(manifest)
    bevy = cargo["workspace"]["dependencies"]["bevy"]["version"]
    vello = cargo["dependencies"]["vello"]
    rust = cargo["workspace"]["package"]["rust-version"]
    return f"This release supports Bevy {bevy} and Vello {vello} and has an [MSRV][] of {rust}."


def release_notes(unreleased, entries):
    # Keep any notes already on main, including multiline Markdown.
    sections = re.split(r"^### (" + "|".join(CATEGORIES) + r")[ \t]*$", unreleased, flags=re.M)
    notes = dict(zip(sections[1::2], sections[2::2]))
    blocks = [sections[0].strip() or compatibility()]
    for category in CATEGORIES:
        existing = notes.get(category, "").strip()
        added = [line for line in entries[category] if line not in existing.splitlines()]
        body = "\n".join(filter(None, [existing, *added]))
        if body:
            blocks.append(f"### {category}\n\n{body}")
    return "\n\n".join(blocks)


previous, version, base = sys.argv[1:]
day = datetime.now(timezone.utc).date().isoformat()
path = Path("CHANGELOG.md")
text = path.read_text()
repo = "https://github.com/linebender/bevy_vello"
latest = "The latest Bevy Vello release is "
heading = "## [Unreleased]"
compare = f"[Unreleased]: {repo}/compare/v{previous}...HEAD"
latest_line = next(line for line in text.splitlines() if line.startswith(latest))
start = text.index(heading + "\n") + len(heading)
end = text.index("\n## [", start)
notes = release_notes(text[start:end], commit_entries(base))
text = text[:start] + f"\n\n## [{version}] - {day}\n\n{notes}\n" + text[end:]
for before, after in [
    (latest_line, f"{latest}[{version}](#{version.replace('.', '')}---{day})."),
    (compare, f"[Unreleased]: {repo}/compare/v{version}...HEAD\n"
              f"[{version}]: {repo}/compare/v{previous}...v{version}"),
]:
    if text.count(before) != 1:
        sys.exit(f"Expected one occurrence of {before!r} in {path}")
    text = text.replace(before, after)
path.write_text(text)
