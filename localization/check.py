"""Check that every fixed Rust UI string has a Simplified Chinese translation.

Run with ``python localization/check.py``. Dynamic messages must use
``pages::text_dynamic`` instead of looking up a formatted English string.
"""

import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "rust/crates/app/src"
CATALOG = json.loads((ROOT / "localization/zh-CN.json").read_text(encoding="utf-8"))
QUOTED = r'"(?:\\.|[^"\\])*"'
CALLS = [
    rf"\bself\.l\(\s*({QUOTED})",
    rf"\btr\(\s*(?:lang|self\.lang)\s*,\s*({QUOTED})",
    rf"\bt\(\s*\w+\s*,\s*({QUOTED})",
    rf"\bt\(\s*({QUOTED})\s*,",
    rf"\b(?:crate::)?pages::text\(\s*(?:lang|crate::current_language\(\))\s*,\s*({QUOTED})",
]
TRIPLES = rf"\(\s*({QUOTED})\s*,\s*{QUOTED}\s*,\s*{QUOTED}\s*\)"
DYNAMIC = re.compile(
    r"\b(?:self\.l|tr|t|(?:crate::)?pages::text)\(\s*(?:\w+(?:\.\w+)?\s*,\s*)?&format!\("
)


def key(raw: str) -> str:
    # Rust permits \0; JSON spells the same NUL as \u0000.
    return json.loads(raw.replace(r"\0", r"\u0000"))


def check() -> list[str]:
    errors = []
    seen = set()
    for path in SOURCE.glob("*.rs"):
        source = path.read_text(encoding="utf-8")
        patterns = CALLS + ([TRIPLES] if path.name == "pages.rs" else [])
        for pattern in patterns:
            for match in re.finditer(pattern, source, re.DOTALL):
                try:
                    english = key(match.group(1))
                except ValueError:
                    continue  # Rust escape sequence outside the small UI-string subset
                seen.add(english)
                if english and english not in CATALOG:
                    line = source.count("\n", 0, match.start()) + 1
                    errors.append(f"{path.name}:{line}: missing Chinese: {english}")
        for match in DYNAMIC.finditer(source):
            line = source.count("\n", 0, match.start()) + 1
            errors.append(f"{path.name}:{line}: formatted text passed to static translation")
    if not seen:
        errors.append("No UI strings found; check the audit patterns")
    for english, chinese in CATALOG.items():
        if not isinstance(chinese, str) or not chinese.strip():
            errors.append(f"Empty Chinese translation: {english}")
    return errors


if __name__ == "__main__":
    problems = check()
    if problems:
        raise SystemExit("\n".join(problems))
    print(f"Simplified Chinese catalog checked: {len(CATALOG)} entries")
