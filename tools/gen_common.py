# Helpers shared by the gen_*.py generators (repo root = first argument).
import pathlib, sys

root = pathlib.Path(sys.argv[1])

def q(s):
    return '"' + s.replace('"', '\\"') + '"'

def per(n):
    return f"{{ per-rating = {n} }}"

def fits(kind):
    return f"fits = {{ kind = {q(kind)} }}"

def fits_item(id):
    return f"fits = {{ item = {q(id)} }}"

def write(rel, text):
    (root / rel).write_bytes(text.encode("utf-8"))

def texts(entries, col, book, choices={}):
    """One `[id]` table per entry with `name` and `source`. `entry[col]` is (name, page)
    in `book`, or (name, page, book) for an entry from another book. `choices`: entry id ->
    its named choices, each with its name in the same `col`."""
    def named(id):
        lines = [f"\n{c[0]} = {q(c[col])}" for c in choices.get(id, [])]
        return f"\n\n[{id}.choices]" + "".join(lines) if lines else ""
    return "\n\n".join(
        f"[{x[0]}]\nname = {q(x[col][0])}\nsource = {{ book = {q(x[col][2] if len(x[col]) > 2 else book)}, page = {x[col][1]} }}"
        + named(x[0])
        for x in entries
    ) + "\n"
