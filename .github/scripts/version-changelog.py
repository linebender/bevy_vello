"""Move the unreleased notes under the new version and update the comparison links."""

import sys
from datetime import datetime, timezone
from pathlib import Path

previous, version = sys.argv[1:]
day = datetime.now(timezone.utc).date().isoformat()
path = Path("CHANGELOG.md")
text = path.read_text()
repo = "https://github.com/linebender/bevy_vello"
latest = "The latest Bevy Vello release is "
heading = "## [Unreleased]"
compare = f"[Unreleased]: {repo}/compare/v{previous}...HEAD"
latest_line = next(line for line in text.splitlines() if line.startswith(latest))
for before, after in [
    (latest_line, f"{latest}[{version}](#{version.replace('.', '')}---{day})."),
    (heading, f"{heading}\n\n## [{version}] - {day}"),
    (compare, f"[Unreleased]: {repo}/compare/v{version}...HEAD\n"
              f"[{version}]: {repo}/compare/v{previous}...v{version}"),
]:
    if text.count(before) != 1:
        sys.exit(f"Expected one occurrence of {before!r} in {path}")
    text = text.replace(before, after)
path.write_text(text)
