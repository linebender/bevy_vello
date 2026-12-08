"""Check that the proposed merge adds an entry to the unreleased changelog."""

import re
import subprocess
import sys
import tomllib
from pathlib import Path


def unreleased_entries(markdown):
    entries = set()
    in_unreleased = False
    visible_text = re.sub(r"<!--.*?(?:-->|\Z)", "", markdown, flags=re.DOTALL)
    for line in visible_text.splitlines():
        if line.startswith("## "):
            in_unreleased = line.rstrip() == "## [Unreleased]"
        elif in_unreleased and line.startswith("- "):
            entry = " ".join(line[2:].split())
            if entry:
                entries.add(entry)
    return entries


# The separate PR title check validates Conventional Commits syntax.
title = re.match(r"^(?P<type>[a-z]+)(?:\([^)]*\))?!?: ", sys.argv[2])
with Path(".config/cliff.toml").open("rb") as config:
    exempt_types = tomllib.load(config)["bump"]["no_increment_regex"]
if title and re.fullmatch(exempt_types, title["type"]):
    print("This PR title does not require a changelog entry.")
    sys.exit(0)

base = subprocess.check_output(
    ["git", "show", f"{sys.argv[1]}:CHANGELOG.md"], encoding="utf-8"
)
path = Path("CHANGELOG.md")
proposed = path.read_text(encoding="utf-8") if path.is_file() else ""
if not (unreleased_entries(proposed) - unreleased_entries(base)):
    sys.exit("::error file=CHANGELOG.md::Add a bullet describing this PR under ## [Unreleased].")
