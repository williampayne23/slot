#!/usr/bin/env python3
"""Turns Usagi's own API description (meta/usagi.lua) into the list the web editor completes from.

usage: api.py <usagi source>/meta/usagi.lua web/src/lib/usagiApi.json
"""
import json
import re
import sys

# The handheld has no mouse, so these would only mislead.
SKIP = re.compile(r"^input\.(KEY_|MOUSE_|SOURCE_|mouse)")

# The handheld has no keyboard either, but its lettered buttons count as the
# keys of the same letters, which is how a game reads X, Y, L and R.
LETTERS = {
    "A": "The A button on the handheld, and H on a keyboard here. A is also input.BTN1.",
    "B": "The B button on the handheld, and J on a keyboard here. B is also input.BTN2.",
    "X": "The X button on the handheld, and K on a keyboard here. X is also input.BTN3.",
    "Y": "The Y button on the handheld, and L on a keyboard here.",
    "L": "The left shoulder button on the handheld, and U on a keyboard here.",
    "R": "The right shoulder button on the handheld, and P on a keyboard here.",
}


def prose(doc):
    text = " ".join(line for line in doc if not line.startswith("@")).strip()
    return re.sub(r"\s+", " ", text)


def main(source, out):
    entries, doc, fields = [], [], []
    for raw in open(source, encoding="utf-8"):
        line = raw.rstrip("\n")
        if line.startswith("---"):
            body = line[3:].strip()
            field = re.match(r"@field\s+(\w+)\s+(\S+)\s*(.*)", body)
            if field:
                fields.append(field.groups())
            elif body.startswith("@class"):
                doc, fields = [], []
            else:
                doc.append(body)
            continue
        made = re.match(r"([\w.]+) = \{\}", line)
        called = re.match(r"function ([\w.]+)\((.*)\) end", line)
        if made:
            owner = made.group(1)
            for name, kind, note in fields:
                entries.append({"name": f"{owner}.{name}", "kind": "constant", "type": kind, "info": note})
            fields = []
        elif called:
            params = [p.strip() for p in called.group(2).split(",") if p.strip()]
            optional = {m.group(1) for d in doc if (m := re.match(r"@param\s+(\w+)\?", d))}
            entries.append({
                "name": called.group(1),
                "kind": "function",
                "params": params,
                "optional": [p for p in params if p in optional],
                "info": prose(doc),
            })
        if line.strip():
            doc = []
    for e in entries:
        letter = e["name"].removeprefix("input.KEY_")
        if e["name"].startswith("input.KEY_") and letter in LETTERS:
            e["info"] = LETTERS[letter]
    entries = [e for e in entries if not SKIP.match(e["name"]) or e.get("info") in LETTERS.values()]
    with open(out, "w", encoding="utf-8") as f:
        json.dump(entries, f, indent=1, ensure_ascii=False)
        f.write("\n")
    print(f"{len(entries)} entries")


if __name__ == "__main__":
    main(*sys.argv[1:3])
