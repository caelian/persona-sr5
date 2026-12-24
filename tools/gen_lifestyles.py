# Generates data/lifestyles.toml, data/lifestyle-options.toml and their en/de text files.
# Usage: python -I tools/gen_lifestyles.py .
# Pages: Core p.95, 369-371 / GRW p.79, 372-375. Hospitalized is left out: nobody can own it.
import sys, pathlib

sys.path.insert(0, str(pathlib.Path(__file__).parent))  # -I leaves tools/ off sys.path
from gen_common import q, write, texts

# id, en, de, nuyen a month, starting nuyen (dice, times), the next higher one, extra lines.
L = [
    ("street", ("Street", 369), ("Straße", 372), 0, (1, 20), "squatter", ["no-options = true"]),
    ("squatter", ("Squatter", 369), ("Squatter", 372), 500, (2, 40), "low", []),
    ("low", ("Low", 369), ("Unterschicht", 372), 2000, (3, 60), "middle", []),
    ("middle", ("Middle", 369), ("Mittelschicht", 372), 5000, (4, 100), "high", []),
    ("high", ("High", 369), ("Oberschicht", 372), 10000, (5, 500), "luxury", ["covers-upkeep = true"]),
    ("luxury", ("Luxury", 369), ("Luxus", 372), 100000, (6, 1000), None, ["covers-upkeep = true"]),
]

# id, en, de, what it adds to the cost, notes in English and German.
O = [
    ("special-work-area", ("Special Work Area", 370), ("Spezieller Arbeitsbereich", 374), "cost = 1000",
     "Limit +2 on skill tests that fit the work area, made there",
     "Limit +2 bei dort abgelegten Fertigkeitsproben, die zum Arbeitsbereich passen"),
    ("extra-secure", ("Extra Secure", 370), ("Besonders sicher", 374), "percent = 20",
     "Security responds as if the area were one level better",
     "Sicherheitskräfte reagieren wie in einer um eine Stufe besseren Gegend"),
    ("obscure", ("Obscure/Difficult to Find", 370), ("Schwer zu finden", 374), "percent = 10",
     "Others have -2 dice on Sneaking tests near the home",
     "Andere haben -2 Würfel auf Schleichen-Proben in der Nähe der Wohnung"),
    ("cramped", ("Cramped", 370), ("Beengt", 374), "percent = -10",
     "Limit -2, at least 1, on Logic skill tests made there",
     "Limit -2, mindestens 1, bei dort abgelegten Fertigkeitsproben mit Logik"),
    ("dangerous-area", ("Dangerous Area", 370), ("Gefährliche Gegend", 374), "percent = -20",
     "Security responds as if the area were one level worse",
     "Sicherheitskräfte reagieren wie in einer um eine Stufe schlechteren Gegend"),
]

lifestyles = ["# Core p.95, p.369 / GRW p.79, p.372. `cost` in nuyen a month, `next`: the next higher one,\n"
              "# `covers-upkeep`: pays for what symbiotes need (Core p.460 / GRW p.466)."]
for id, _, _, cost, (dice, times), above, extra in L:
    lines = ["[[lifestyle]]", f"id = {q(id)}", f"cost = {cost}",
             f"starting-nuyen = {{ dice = {dice}, times = {times} }}"]
    if above:
        lines.append(f"next = {q(above)}")
    lifestyles.append("\n".join(lines + extra))

options = ["# Core p.370 / GRW p.374. `percent` of the lifestyle's own cost, `cost` in nuyen a month."]
for id, _, _, adds, _, _ in O:
    options.append(f"[[lifestyle-option]]\nid = {q(id)}\n{adds}")

write("data/lifestyles.toml", "\n\n".join(lifestyles) + "\n")
write("data/lifestyle-options.toml", "\n\n".join(options) + "\n")
for lang, col, book in (("en", 1, "sr5"), ("de", 2, "sr5-de")):
    write(f"data/lang/{lang}/lifestyles.toml", texts(L, col, book))
    notes = {x[0]: [x[col + 3]] for x in O}
    write(f"data/lang/{lang}/lifestyle-options.toml", texts(O, col, book, notes=notes))
print(len(L), "lifestyles,", len(O), "options")
