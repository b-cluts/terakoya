#!/usr/bin/env python3
"""Keeps track of which pages their master has read and signed off.

A sign-off is a line in signed-off.toml: the day, and a fingerprint of the
page as it was read. The fingerprint covers the page's own file and the
files of the devices it names (its terminal desk, practice desk and traces),
since those are part of what the student meets. If any of them is changed
afterwards, the page is shown as changed since it was signed, and wants
reading again.

    python3 tools/signoff.py                       what is signed, and what is not
    python3 tools/signoff.py todo                  only the pages still to read
    python3 tools/signoff.py sign 06-changes/01    sign pages off
    python3 tools/signoff.py unsign 06-changes/01  take a sign-off back

A page is named by the start of its path under pages/. So `06-changes/01`
is one page, `02-names/01-naming` is that page in both brushes,
`02-names/01-naming.rust` is one of them, and `06-changes/` is the whole
subject. Signing says which pages it took the name to mean.
"""

import datetime
import hashlib
import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAGES = ROOT / "pages"
BOOK = ROOT / "signed-off.toml"
DEVICE = re.compile(r'<tera-(term|desk|trace)\b[^>]*?\bname="([^"]+)"', re.S)
FOLDER = {"term": "assets/terms", "desk": "assets/desks", "trace": "assets/traces"}
HEAD = """\
# Pages their master has read and signed off. Written by tools/signoff.py;
# see the top of that file. Each fingerprint is of a file as it was read.
"""


def pages():
    """Every page, as its path under pages/, in the order it is taught."""
    return sorted(p.relative_to(PAGES).as_posix() for p in PAGES.glob("*/*.md"))


def print_of(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()[:16]


def files_of(page):
    """The files a sign-off of this page covers, each with its fingerprint."""
    source = PAGES / page
    found = {f"pages/{page}": print_of(source)}
    for kind, name in DEVICE.findall(source.read_text()):
        path = f"{FOLDER[kind]}/{name}.json"
        if (ROOT / path).exists():
            found[path] = print_of(ROOT / path)
    return found


def load():
    return tomllib.loads(BOOK.read_text()) if BOOK.exists() else {}


def save(book):
    out = [HEAD]
    for page in sorted(book):
        entry = book[page]
        out.append(f'["{page}"]\nsigned = "{entry["signed"]}"')
        out.extend(f'"{path}" = "{mark}"' for path, mark in sorted(entry["files"].items()))
        out.append("")
    BOOK.write_text("\n".join(out))


def flatten(book):
    """The book as read from the file: the day apart from the fingerprints."""
    return {
        page: {"signed": entry["signed"], "files": {k: v for k, v in entry.items() if k != "signed"}}
        for page, entry in book.items()
    }


def changed(entry, now):
    """The files that are not as they were when the page was signed."""
    was = entry["files"]
    return sorted(path for path in was.keys() | now.keys() if was.get(path) != now.get(path))


def chosen(names, among):
    picked = []
    for name in names:
        name = name.removeprefix("pages/")
        hits = [page for page in among if page.startswith(name)]
        if not hits:
            sys.exit(f"No page begins with '{name}'.")
        picked.extend(hit for hit in hits if hit not in picked)
    return picked


def report(book, only_todo):
    signed = stale = unread = 0
    subject = None
    for page in pages():
        entry = book.get(page)
        differs = changed(entry, files_of(page)) if entry else []
        if not entry:
            unread += 1
            line = f"  ·  {page.split('/')[1]}"
        elif differs:
            stale += 1
            line = f"  ~  {page.split('/')[1]}   signed {entry['signed']}, changed since: {', '.join(differs)}"
        else:
            signed += 1
            if only_todo:
                continue
            line = f"  ✓  {page.split('/')[1]}   signed {entry['signed']}"
        if page.split("/")[0] != subject:
            subject = page.split("/")[0]
            print(f"\n{subject}")
        print(line)
    gone = sorted(set(book) - set(pages()))
    if gone:
        print("\nSigned, but no longer a page (unsign them, or sign them under their new names):")
        for page in gone:
            print(f"  ?  {page}")
    print(f"\n{signed} signed off, {stale} changed since signing, {unread} not yet read.")
    print("  ✓ signed off   ~ changed since it was signed   · not yet read")


def main(args):
    book = flatten(load())
    if not args or args == ["todo"]:
        report(book, bool(args))
    elif args[0] == "sign" and len(args) > 1:
        today = datetime.date.today().isoformat()
        for page in chosen(args[1:], pages()):
            book[page] = {"signed": today, "files": files_of(page)}
            print(f"signed    {page}")
        save(book)
    elif args[0] == "unsign" and len(args) > 1:
        for page in chosen(args[1:], sorted(book)):
            del book[page]
            print(f"unsigned  {page}")
        save(book)
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main(sys.argv[1:])
