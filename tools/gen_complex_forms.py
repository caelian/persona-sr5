# Generates data/complex-forms.toml and its en/de text files.
# Usage: python -I tools/gen_complex_forms.py .
# Only the version reaches the data; target, duration (I/S/P) and fading (L + n) wait here
# for the play sheet. Pages: Core p.252-253 / GRW p.250-252.
# [Matrix attribute] forms: one per Matrix attribute, each learned on its own (Core p.252;
# GRW p.250 "Jede davon muss separat gelernt werden").
# EN/DE differences (DE wins, used in the fields below): every fading value but Transcendent
# Grid's is lower in DE (errata to GRW printings 1-5, p.250-252); Pulse Storm DE sustained (EN instant), Transcendent Grid DE special
# (EN instant).
import sys, pathlib

root = pathlib.Path(sys.argv[1])

F = []
def f(id, en, de, target, duration, fading, per_matrix_attribute=False):
    F.append((id, en, de, target, duration, fading, per_matrix_attribute))

# EN fading L + 1
f("cleaner", ("Cleaner", 252), ("Reiniger", 251), "persona", "P", -2)
# EN fading L + 1
f("diffusion-of-matrix-attribute", ("Diffusion of [Matrix Attribute]", 252), ("[Matrixattribut]-Senkung", 250), "device", "S", -2, True)
# EN fading L + 2
f("editor", ("Editor", 252), ("Editor", 250), "file", "P", -1)
# EN fading L + 1
f("infusion-of-matrix-attribute", ("Infusion of [Matrix Attribute]", 252), ("[Matrixattribut]-Steigerung", 250), "device", "S", -2, True)
# EN fading L - 1
f("static-veil", ("Static Veil", 252), ("Signalschleier", 252), "persona", "S", -3)
# EN duration I, fading L + 0
f("pulse-storm", ("Pulse Storm", 252), ("Signalsturm", 252), "persona", "S", -3)
# EN fading L + 4
f("puppeteer", ("Puppeteer", 252), ("Puppenspieler", 251), "device", "I", 1)
# EN fading L - 1
f("resonance-channel", ("Resonance Channel", 252), ("Resonanzkanal", 251), "device", "S", -3)
# EN fading L + 0
f("resonance-spike", ("Resonance Spike", 253), ("Resonanzspike", 251), "device", "I", -3)
# EN fading L - 1
f("resonance-veil", ("Resonance Veil", 253), ("Resonanzillusion", 251), "device", "S", -3)
# EN fading L + 2
f("static-bomb", ("Static Bomb", 253), ("Resonanznebel", 251), "self", "I", -1)
# EN fading L - 2
f("stitches", ("Stitches", 253), ("Zusammenflicken", 252), "sprite", "P", -3)
# EN duration I
f("transcendent-grid", ("Transcendent Grid", 253), ("Metagitter", 250), "self", "special", -3)
# EN fading L - 2
f("tattletale", ("Tattletale", 253), ("Petze", 250), "persona", "P", -3)

def q(s):
    return '"' + s.replace('"', '\\"') + '"'

assert len(F) == 14 and len({x[0] for x in F}) == 14

forms = ["# Complex forms (Core p.252-253, GRW p.250-252). `per-matrix-attribute`: one form per\n"
         "# Matrix attribute, each learned on its own (Core p.252 / GRW p.250)."]
for x in F:
    lines = ["[[complex-form]]", f"id = {q(x[0])}"]
    if x[6]:
        lines.append("per-matrix-attribute = true")
    forms.append("\n".join(lines))

def texts(col, book):
    return "\n\n".join(
        f"[{x[0]}]\nname = {q(x[col][0])}\nsource = {{ book = {q(book)}, page = {x[col][1]} }}" for x in F
    ) + "\n"

def write(rel, text):
    (root / rel).write_bytes(text.encode("utf-8"))

write("data/complex-forms.toml", "\n\n".join(forms) + "\n")
write("data/lang/en/complex-forms.toml", texts(1, "sr5"))
write("data/lang/de/complex-forms.toml", texts(2, "grw"))
print(len(F), "complex forms")
