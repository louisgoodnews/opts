#!/usr/bin/env python3
"""Board markers against issue statuses (ISS-250): does each issue's own card in docs/planning/BOARD.md
carry the marker that its frontmatter status asks for?

A card is a board line that starts with `- [ ]`, `- [~]` or `- [x]`. Its own issue is the ISS number in
its bold title or, when the title names none, the issue file its first issue link points to. An issue
named only in the text of a card (a milestone row, a cross-reference) is not compared.

Markers: done -> [x]; dropped -> [x] with the word "dropped"; in-progress and blocked -> [~];
backlog and ready -> [ ]. An issue with several own cards is fine when one of them fits; otherwise
every one of them is listed.

Usage:
    python3 scripts/planning/board_status.py report   print every contradiction (exit 0)
    python3 scripts/planning/board_status.py check    exit 1 for a contradiction that is not listed in
                                                      docs/planning/board-status-known.txt, or for a
                                                      listed one that no longer applies

Standard library only.
"""

from __future__ import annotations

import pathlib
import re
import sys
from dataclasses import dataclass

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import planning  # noqa: E402

ROOT = planning.ROOT
BOARD = ROOT / "docs/planning/BOARD.md"
KNOWN = ROOT / "docs/planning/board-status-known.txt"
MARKS = {"done": "x", "dropped": "x", "in-progress": "~", "blocked": "~", "backlog": " ", "ready": " "}
CARD = re.compile(r"^- \[([ x~])\] (.*)$")
BOLD = re.compile(r"\*\*(.+?)\*\*")
LINK = re.compile(r"\[[^\]]*\]\(([^)]*)\)")
ISSUE_ID = re.compile(r"ISS-\d{3,}")
ISSUE_FILE = re.compile(r"(ISS-\d{3,})-[^/]*\.md$")
DROPPED = re.compile(r"\bdropped\b", re.IGNORECASE)


@dataclass
class Card:
    line: int
    marker: str
    text: str
    owners: list

    def fits(self, status: str) -> bool:
        return self.marker == MARKS[status] and (status != "dropped" or bool(DROPPED.search(self.text)))


def owners_of(text: str) -> list:
    """The issue a card belongs to: the ID its bold title starts with, else the issue file of its first link.
    An ID named later in the title (a follow-up of another issue) is a mention."""
    title = BOLD.search(text)  # the first bold text of the card is its title
    if title and (lead := re.match(r"ISS-\d{3,}\b", title.group(1))):
        return [lead.group(0)]
    for target in LINK.findall(text):
        found = ISSUE_FILE.search(target.split("#")[0])
        if found:
            return [found.group(1)]
    return []


def board_cards(path: pathlib.Path) -> list:
    cards = []
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        match = CARD.match(line)
        if match:
            text = match.group(2)
            cards.append(Card(number, match.group(1), text, owners_of(text)))
    return cards


def compare(items: list, cards: list) -> tuple:
    """`(problems, no_card)`: problems maps an issue ID to the reasons its own cards contradict its status;
    no_card lists the issues that have no own card, which nothing compares."""
    problems, no_card = {}, []
    for item in items:
        own = [card for card in cards if item.id in card.owners]
        if not own:
            no_card.append(item.id)
        elif not any(card.fits(item.status) for card in own):
            problems[item.id] = [card_reason(card, item.status) for card in own]
    return problems, no_card


def card_reason(card: Card, status: str) -> str:
    want = MARKS.get(status, "?")
    if card.marker != want:
        return f"line {card.line} [{card.marker}], status {status} needs [{want}]"
    return f"line {card.line} [x] has no word \"dropped\" (status dropped)"


def known(root: pathlib.Path) -> dict:
    """`ISS-NNN reason` per line; `#` lines are comments."""
    rules = {}
    path = root / KNOWN.relative_to(ROOT)
    if path.exists():
        for line in path.read_text(encoding="utf-8").splitlines():
            if line.strip() and not line.startswith("#"):
                issue, _, why = line.strip().partition(" ")
                rules[issue] = why.strip()
    return rules


def main(argv: list, root: pathlib.Path = ROOT) -> int:
    if len(argv) != 2 or argv[1] not in ("report", "check"):
        print(__doc__)
        return 2
    items = planning.load(root, [])
    problems, no_card = compare(items, board_cards(root / BOARD.relative_to(ROOT)))
    rules = known(root)
    unexplained = {k: v for k, v in problems.items() if k not in rules}
    stale = sorted(k for k in rules if k not in problems)
    status = {item.id: item.status for item in items}
    for issue, reasons in sorted(problems.items()):
        tag = " (known)" if issue in rules else ""
        print(f"{issue}{tag}: status {status[issue]}; " + "; ".join(reasons))
    for issue in stale:
        print(f"stale: {issue} is in board-status-known.txt but has no contradiction")
    print(f"{len(problems)} contradictions ({len(problems) - len(unexplained)} known); "
          f"{len(no_card)} issues have no own card (not compared)")
    if argv[1] == "check" and (unexplained or stale):
        print("board status: unexplained contradictions or stale known lines (fix the board or the "
              "issue, or explain them in docs/planning/board-status-known.txt)", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
