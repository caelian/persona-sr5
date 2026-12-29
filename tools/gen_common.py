# Helpers shared by the gen_*.py generators (repo root = first argument).
import pathlib, sys

root = pathlib.Path(sys.argv[1])

def q(s):
    return '"' + s.replace('"', '\\"') + '"'

def strings(items):
    return f"[{', '.join(map(q, items))}]"

# Of spells and complex forms (Core p.282 / GRW p.280, p.250).
DURATIONS = {"I": "instant", "S": "sustained", "P": "permanent", "Special": "special"}

def per(n):
    return f"{{ per-rating = {n} }}"

def key(id):
    """A TOML key; an id with its kind needs quotes."""
    return q(id) if "/" in id else id

def fits(kind):
    return f"fits = {{ kind = {q(kind)} }}"

def fits_item(id):
    return f"fits = {{ item = {q(id)} }}"

def write(rel, text):
    (root / rel).write_bytes(text.encode("utf-8"))

def texts(entries, col, book=None, choices={}, notes={}, does={}, kind=None, further={}, choice_notes={}):
    """One `[id]` table per entry with `name` and `source`. `entry[col]` is (name, page)
    in `book`, or (name, page, book) for an entry from another book, or (name,) for what cites none. `choices`: entry id ->
    its named choices, each with its name in the same `col`. `notes`: entry id -> the rules
    no value shows, one per line. `does`: entry id -> what it does, in the same `col`.
    `choice_notes`: entry id -> its rules by the choice they hold for. `kind`: of the ids, where they don't have it. `further`: entry id -> (page, book) with
    more of it."""
    def full(id):
        return key(f"{kind}/{id}" if kind else id)
    def named(id):
        lines = [f"\n{c[0]} = {q(c[col])}" for c in choices.get(id, [])]
        return f"\n\n[{full(id)}.choices]" + "".join(lines) if lines else ""
    def noted(id):
        return "\nnotes = [\n" + "".join(f"    {q(n)},\n" for n in notes[id]) + "]" if id in notes else ""
    def noted_by_choice(id):
        lines = [f"\n{choice} = [\n" + "".join(f"    {q(n)},\n" for n in ns) + "]" for choice, ns in choice_notes.get(id, {}).items()]
        return f"\n\n[{full(id)}.choice-notes]" + "".join(lines) if lines else ""
    def doing(id):
        return f"\ndoes = {q(does[id][col])}" if id in does else ""
    def cited(page, book):
        return f"{{ book = {q('book/' + book)}, page = {page} }}"
    def more(id):
        return f"\nfurther = {cited(*further[id])}" if id in further else ""
    return "\n\n".join(
        f"[{full(x[0])}]\nname = {q(x[col][0])}"
        + (f"\nsource = {cited(x[col][1], x[col][2] if len(x[col]) > 2 else book)}" if len(x[col]) > 1 else "")
        + more(x[0]) + doing(x[0]) + noted(x[0]) + named(x[0]) + noted_by_choice(x[0])
        for x in entries
    ) + "\n"
