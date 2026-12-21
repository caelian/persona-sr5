# Prints every entry of a sourcebook with a field line starting "<key>:" as
# "book page|entry heading|field text", e.g. "Default:" for skills.
# Usage: python -I tools/find_field.py <pdf-dir> <book> <key>   (book: name in tools/books.toml)
# Reads the PDF in reading order: -layout interleaves two-column pages.
import pathlib, re, subprocess, sys, tomllib

pdf_dir, name, key = pathlib.Path(sys.argv[1]), sys.argv[2], sys.argv[3]
book = tomllib.loads((pathlib.Path(__file__).parent / "books.toml").read_text(encoding="utf-8"))[name]
text = subprocess.run(
    ["pdftotext", "-enc", "UTF-8", pdf_dir / book["pdf"], "-"], check=True, capture_output=True
).stdout.decode("utf-8")
lines = [
    (i + 1 - book["offset"], line.strip())
    for i, page in enumerate(text.split("\f"))
    for line in page.split("\n")
]
head = re.compile(r"^[A-ZÄÖÜ][A-ZÄÖÜ0-9 ,&'’\-/]+(\([A-ZÄÖÜa-zäöü ]+\))?$")
for idx, (_, line) in enumerate(lines):
    if line.startswith(key + ":"):
        # Field text runs until a blank line or the next heading.
        txt = line
        j = idx + 1
        while j < len(lines) and not head.match(lines[j][1]) and lines[j][1] and len(txt) < 600:
            txt += " " + lines[j][1]
            j += 1
        k = idx - 1
        while k >= 0 and not head.match(lines[k][1]):
            k -= 1
        h = lines[k][1]
        if k > 0 and h.startswith("("):
            h = lines[k - 1][1] + " " + h
        print(f"{lines[k][0]}|{h}|{txt}")
