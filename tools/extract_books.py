# Extracts the text of every sourcebook in tools/books.toml, one page per form feed.
# Usage: python -I tools/extract_books.py <pdf-dir> <out-dir>
# out-dir must lie outside the repository: book text is never committed.
import pathlib, subprocess, sys, tomllib

pdf_dir, out_dir = map(pathlib.Path, sys.argv[1:3])
books = tomllib.loads((pathlib.Path(__file__).parent / "books.toml").read_text(encoding="utf-8"))
out_dir.mkdir(parents=True, exist_ok=True)
for name, book in books.items():
    pdf = pdf_dir / book["pdf"]
    if not pdf.exists():
        print(f"skip {name}: {pdf} not found")
        continue
    subprocess.run(["pdftotext", "-enc", "UTF-8", "-layout", pdf, out_dir / f"{name}.txt"], check=True)
    print(f"{name}.txt")
