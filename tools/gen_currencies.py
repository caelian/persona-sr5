# Generates data/currencies.toml and its en/de text files.
# Usage: python -I tools/gen_currencies.py .
# Pages: Run Faster p.173-174 / Schattenlaeufer p.177-178.
import sys, pathlib

sys.path.insert(0, str(pathlib.Path(__file__).parent))  # -I leaves tools/ off sys.path
from gen_common import q, write, texts

C = []
def c(id, rate, en, de):
    C.append((id, en, de, rate))

for id, rate, en, de in [
    ("ucas-dollar", 2, "UCAS dollar", "Dollar (UCAS)"),
    ("tir-ryal", 0.9, "Tír ryal", "Ryal (Tír Tairngire)"),
    ("southeast-asian-ringgit", 50, "Southeast Asian ringgit", "Ringgit (Südostasien)"),
    ("aztlan-peso", 60, "Aztlan peso", "Peso (Aztlan)"),
]:
    c(id, rate, (en, 174), (de, 178))
# The books name it without a rate: one euro is one nuyen (ruling, user 2026-12-27).
c("euro", 1, ("Euro", 173), ("Euro", 177))
for id, rate, name in [
    ("saeder-krupp", 0.8, "Saeder-Krupp"),
    ("shiawase", 1, "Shiawase"),
    ("mct", 1.01, "MCT"),
    ("wuxing", 3, "Wuxing"),
    ("ares", 3.5, "Ares"),
    ("evo", 5, "Evo"),
    ("renraku", 10, "Renraku"),
    ("horizon", 15, "Horizon"),
    ("aztechnology", 20, "Aztechnology"),
]:
    c(id + "-scrip", rate, (f"{name} scrip", 174), (f"{name}-Scrip", 178))
# No rate is printed, so the character's file has one.
c("proteus-scrip", None, ("Proteus scrip", 69, "sg-de"), ("Proteus-Scrip", 69, "sg-de"))

entries = ["# Currencies other than nuyen (Run Faster p.173-174, SL-DE p.177-178). `per-nuyen` is what one\n"
           "# nuyen is worth in it; without that the player names the rate."]
for id, _, _, rate in C:
    lines = ["[[currency]]", f"id = {q('currency/' + id)}"]
    if rate:
        lines.append(f"per-nuyen = {float(rate)}")
    entries.append("\n".join(lines))

write("data/currencies.toml", "\n\n".join(entries) + "\n")
write("data/lang/en/currencies.toml", texts(C, 1, "rf", kind="currency"))
write("data/lang/de/currencies.toml", texts(C, 2, "sl-de", kind="currency"))
print(len(C), "currencies")
