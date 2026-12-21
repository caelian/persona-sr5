# Helpers shared by the gen_*.py generators (repo root = first argument).
import pathlib, sys

root = pathlib.Path(sys.argv[1])

def q(s):
    return '"' + s.replace('"', '\\"') + '"'

def write(rel, text):
    (root / rel).write_bytes(text.encode("utf-8"))

def texts(entries, col, book):
    """One `[id]` table per entry with `name` and `source`. `entry[col]` is (name, page)
    in `book`, or (name, page, book) for an entry from another book."""
    return "\n\n".join(
        f"[{x[0]}]\nname = {q(x[col][0])}\nsource = {{ book = {q(x[col][2] if len(x[col]) > 2 else book)}, page = {x[col][1]} }}"
        for x in entries
    ) + "\n"
