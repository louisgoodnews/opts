#!/usr/bin/env python3
"""Re-counts the OMSI 2 install figures that the knowledge hub and the format specs quote (OPTS-105, OPTS-107).

Read-only: it lists names and reads the `global.cfg` files of the maps (text only, to count `[map]` entries).
No asset content is opened or copied (ADR-0002). Stdlib only.

Two parts:
  files    counts of regular files whose name ends in each given suffix, whole install, no symlink following.
           Each suffix gets three numbers:
             all    name ends with the suffix, case-insensitive (the census key used by report 01)
             exact  name ends with the suffix in lower case only (a case-sensitive `find -name` view)
             upper  name ends with the suffix with at least one upper-case letter (the difference all - exact)
           A suffix may contain a dot, so `.map.prt` and `.o3d.hole` count names that end that way.
  tiles    for each map folder under `maps/` with a `global.cfg`: the `[map]` entries it lists (x, y, file),
           how many of the listed files exist in that folder (case-insensitive name match), and the number of
           `tile_<x>_<y>.map` files on disk. Entries whose file does not exist are listed as missing.

Usage:
  python3 scripts/install_counts.py --install PATH [--suffix .bus --suffix .osc ...] [--tiles] [--date YYYY-MM-DD]
With no --suffix and no --tiles it prints the files part for the default suffix list.
The `--check` flag is accepted for symmetry with knowledge_check.py and changes nothing.
"""
import argparse
import datetime
import os
import re
import sys

DEFAULT_SUFFIXES = [
    ".bus", ".osc", ".wav", ".rdy", ".prt", ".map.prt", ".terrain", ".hole", ".o3d.hole",
    ".dat", ".off", ".oft", ".zug", ".org", ".cti", ".hum", ".otp", ".sli", ".surf", ".rpc",
]

MAP_HEADER = re.compile(r"^\s*\[map\]\s*$", re.IGNORECASE)
TILE_NAME = re.compile(r"^tile_(-?\d+)_(-?\d+)\.map$", re.IGNORECASE)
TILE_REF = re.compile(r"tile_-?\d+_-?\d+\.map", re.IGNORECASE)
# Files that can name a tile without being a `global.cfg` list: timetables, lists, situations, Chrono text.
REF_EXT = (".ttp", ".ttl", ".ttr", ".txt", ".cfg", ".osn", ".dsc", ".owt")


def count_suffixes(install, suffixes):
    """Return {suffix: (all, exact, upper)} over every regular file under install."""
    counts = {s: [0, 0, 0] for s in suffixes}
    lowered = {s: s.lower() for s in suffixes}
    stack = [install]
    while stack:
        d = stack.pop()
        try:
            entries = list(os.scandir(d))
        except OSError:
            continue
        for e in entries:
            if e.is_dir(follow_symlinks=False):
                stack.append(e.path)
                continue
            if not e.is_file(follow_symlinks=False):
                continue
            name = e.name
            low = name.lower()
            for s in suffixes:
                if low.endswith(lowered[s]) and len(name) > len(s):
                    counts[s][0] += 1
                    if name.endswith(s):
                        counts[s][1] += 1
                    else:
                        counts[s][2] += 1
    return {s: tuple(v) for s, v in counts.items()}


def decode_cfg(raw):
    """Decode a `global.cfg`: UTF-16 with BOM, UTF-8 (with or without BOM), else CP1252."""
    if raw.startswith(b"\xff\xfe") or raw.startswith(b"\xfe\xff"):
        return raw.decode("utf-16", errors="replace")
    if len(raw) > 1 and raw[1:2] == b"\x00" and raw[0:1] != b"\x00":
        return raw.decode("utf-16-le", errors="replace")
    if len(raw) > 1 and raw[0:1] == b"\x00" and raw[1:2] != b"\x00":
        return raw.decode("utf-16-be", errors="replace")
    try:
        return raw.decode("utf-8-sig")
    except UnicodeDecodeError:
        return raw.decode("cp1252", errors="replace")


def map_entries(text):
    """Return the `[map]` entries as (x, y, file) tuples, in file order.

    A `[map]` line is followed by three value lines: x, y and the tile file name. Blank lines between
    records are skipped. Entries with fewer than three values are returned with file None.
    """
    lines = [ln.strip() for ln in text.splitlines()]
    entries = []
    i = 0
    while i < len(lines):
        if MAP_HEADER.match(lines[i]):
            values = []
            j = i + 1
            while j < len(lines) and len(values) < 3:
                if lines[j] and not lines[j].startswith("["):
                    values.append(lines[j])
                elif lines[j].startswith("["):
                    break
                j += 1
            x = values[0] if len(values) > 0 else None
            y = values[1] if len(values) > 1 else None
            f = values[2] if len(values) > 2 else None
            entries.append((x, y, f))
            i = j
        else:
            i += 1
    return entries


def referenced_tiles(folder):
    """Lower-case tile names that a non-`global` text file under the map folder names (timetables, lists, Chrono).

    Used as the route-side proxy: a listed tile that is named elsewhere in the map is `referenced`, a listed
    tile that nothing names is `only listed`. The rule is a proxy, not OMSI's own route resolution.
    """
    found = set()
    for root, _dirs, files in os.walk(folder):
        for n in files:
            low = n.lower()
            if low.startswith("global") or not low.endswith(REF_EXT):
                continue
            try:
                with open(os.path.join(root, n), "rb") as fh:
                    text = decode_cfg(fh.read())
            except OSError:
                continue
            found.update(m.group(0).lower() for m in TILE_REF.finditer(text))
    return found


def tile_counts(install):
    """Return a list of per-map dicts with the listed, present and on-disk tile counts."""
    maps_dir = None
    for cand in ("maps", "Maps"):
        p = os.path.join(install, cand)
        if os.path.isdir(p):
            maps_dir = p
            break
    if maps_dir is None:
        return []
    rows = []
    for name in sorted(os.listdir(maps_dir), key=str.lower):
        folder = os.path.join(maps_dir, name)
        cfg = os.path.join(folder, "global.cfg")
        if not os.path.isdir(folder) or not os.path.isfile(cfg):
            continue
        with open(cfg, "rb") as fh:
            entries = map_entries(decode_cfg(fh.read()))
        present_names = {n.lower(): n for n in os.listdir(folder)}
        listed = len(entries)
        present = 0
        missing = []
        for x, y, f in entries:
            if f and f.lower() in present_names:
                present += 1
            else:
                missing.append(f or "(no file name)")
        on_disk = sum(1 for n in present_names.values() if TILE_NAME.match(n))
        named = referenced_tiles(folder)
        missing_named = sum(1 for m in missing if m.lower() in named)
        rows.append({"map": name, "listed": listed, "present": present, "missing": len(missing),
                     "missing_referenced": missing_named, "on_disk": on_disk})
    return rows


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--check", action="store_true", help="accepted for symmetry with knowledge_check.py")
    ap.add_argument("--install", required=True, metavar="PATH", help="OMSI 2 install (read-only)")
    ap.add_argument("--suffix", action="append", metavar=".ext", help="suffix to count (repeatable)")
    ap.add_argument("--tiles", action="store_true", help="count listed and present map tiles")
    ap.add_argument("--date", default=datetime.date.today().isoformat(), help="scan date to print")
    args = ap.parse_args(argv)
    if not os.path.isdir(args.install):
        print(f"error: no install directory at {args.install}", file=sys.stderr)
        return 2
    wanted = [s.lower() for s in (args.suffix or [])] or ([] if args.tiles else DEFAULT_SUFFIXES)
    suffixes = list(dict.fromkeys(wanted))  # one entry per suffix, in the order given
    print(f"scan date {args.date}; install {args.install}")
    if suffixes:
        print("suffix\tall(ci)\texact\tupper")
        for s, (a, e, u) in count_suffixes(args.install, suffixes).items():
            print(f"{s}\t{a}\t{e}\t{u}")
    if args.tiles:
        rows = tile_counts(args.install)
        total = {"listed": 0, "present": 0, "missing": 0, "missing_referenced": 0, "on_disk": 0}
        for r in rows:
            for k in total:
                total[k] += r[k]
            print(f"map\t{r['map']}\tlisted={r['listed']}\tpresent={r['present']}\tmissing={r['missing']}"
                  f"\tmissing_named_elsewhere={r['missing_referenced']}\ton_disk={r['on_disk']}")
        print(f"tiles total\tmaps={len(rows)}\tlisted={total['listed']}\tpresent={total['present']}"
              f"\tmissing={total['missing']}\tmissing_named_elsewhere={total['missing_referenced']}"
              f"\ton_disk={total['on_disk']}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
