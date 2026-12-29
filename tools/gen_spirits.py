# Generates data/spirits.toml, data/critter-powers.toml and their en/de text files.
# Usage: python -I tools/gen_spirits.py .
# Pages: Core p.303-304, p.394-401 / GRW p.302-303, p.395-402; SG p.193-199 / SG-DE p.223-230;
# FA p.52-53 / VK p.53.
# EN/DE differences (DE wins): fire spirits have Running, not Flight; the Initiative of guardian
# spirits has 3 more than twice the Force, not 1, that of guidance spirits 2, not 0. Kept from EN:
# the Enhanced Senses of the spirits of beasts and of man, which DE leaves out. GRW errata
# (printings 1-5) p.303: the first printing headed the block of the water spirit "Geist des Menschen".
import sys, pathlib

sys.path.insert(0, str(pathlib.Path(__file__).parent))  # -I leaves tools/ off sys.path
from gen_common import q, strings, write, texts

P = []
def p(id, en, de, pages, street_grimoire=False):
    books = ("sg", "sg-de") if street_grimoire else ("sr5", "sr5-de")
    P.append((id, (en, pages[0], books[0]), (de, pages[1], books[1])))

p("accident", "Accident", "Unfall", (394, 400))
p("animal-control", "Animal Control", "Tierbeherrschung", (394, 400))
p("astral-form", "Astral Form", "Astrale Gestalt", (394, 395))
p("binding", "Binding", "Bindung", (395, 395))
p("concealment", "Concealment", "Verschleierung", (395, 401))
p("confusion", "Confusion", "Verwirrung", (395, 402))
p("divining", "Divining", "Weissagung", (194, 230), True)
p("elemental-attack", "Elemental Attack", "Elementarer Angriff", (396, 396))
p("energy-aura", "Energy Aura", "Energieaura", (396, 396))
p("engulf", "Engulf", "Verschlingen", (396, 401))
p("enhanced-senses", "Enhanced Senses", "Gesteigerte Sinne", (396, 397))
p("fear", "Fear", "Grauen", (397, 397))
p("guard", "Guard", "Schutz", (397, 400))
p("influence", "Influence", "Einfluss", (398, 396))
p("innate-spell", "Innate Spell", "Natürlicher Zauberspruch", (398, 399))
p("magical-guard", "Magical Guard", "Magischer Schutz", (196, 228), True)
p("materialization", "Materialization", "Materialisierung", (398, 398))
p("movement", "Movement", "Bewegung", (399, 395))
p("natural-weapon", "Natural Weapon", "Natürliche Waffe", (399, 399))
p("noxious-breath", "Noxious Breath", "Gifthauch", (399, 397))
p("psychokinesis", "Psychokinesis", "Psychokinese", (400, 399))
p("sapience", "Sapience", "Bewusstsein", (400, 395))
p("search", "Search", "Suche", (400, 400))
p("shadow-cloak", "Shadow Cloak", "Schatten", (198, 229), True)
p("silence", "Silence", "Stille", (199, 230), True)
p("skill", "Skill", "Fertigkeit", (193, 223), True)
p("venom", "Venom", "Gift", (401, 397))
p("weather-control", "Weather Control", "Wetterbeherrschung", (401, 402))

BOOKS = {"sr5": ("sr5", "sr5-de"), "sg": ("sg", "sg-de"), "fa": ("fa", "vk")}
S, STATS, DETAILS, CHOICES, NOTES = [], {}, {}, {}, {"en": {}, "de": {}}
def s(id, en, de, pages, book="sr5", stats=None, details=(), notes=(), senses=None, skill=()):
    """`details`: (power, en, de), what stands in brackets behind it. `notes`: (en, de) each.
    `senses`: ("all" or "one" of them, which), what Enhanced Senses covers. `skill`: the
    categories of which the power Skill gives one."""
    S.append((id, (en, pages[0], BOOKS[book][0]), (de, pages[1], BOOKS[book][1])))
    if stats:
        STATS[id] = stats
    DETAILS[id] = details
    CHOICES[id] = senses, skill
    for col, lang in enumerate(("en", "de")):
        if notes:
            NOTES[lang][id] = [note[col] for note in notes]

ATTRIBUTES = ["body", "agility", "reaction", "strength", "willpower", "logic", "intuition", "charisma"]
def stats(more, initiative, skills, powers, optional):
    """`more`: what its attributes have more than the Force, as in ATTRIBUTES."""
    return dict(zip(ATTRIBUTES, more)), initiative, skills.split(), powers.split(), optional.split()

ANY_SENSE = ("one", ["hearing", "low-light-vision", "thermographic-vision", "smell"])

s("air", "Spirits of Air", "Luftgeist", (303, 303), stats=stats(
    (-2, 3, 4, -3, 0, 0, 0, 0), 4,
    "assensing astral-combat exotic-ranged-weapon perception running unarmed-combat",
    "accident astral-form concealment confusion engulf materialization movement sapience search",
    "elemental-attack energy-aura fear guard noxious-breath psychokinesis"),
  notes=[("+10 meters per hit when sprinting", "+10 Meter pro Erfolg beim Sprinten")])
s("beasts", "Spirits of Beasts", "Geist des Tieres", (303, 303), stats=stats(
    (2, 1, 0, 2, 0, 0, 0, 0), 0,
    "assensing astral-combat perception unarmed-combat",
    "animal-control astral-form enhanced-senses fear materialization movement sapience",
    "concealment confusion guard natural-weapon noxious-breath search venom"),
  details=[("natural-weapon", "DV Force P", "Schaden KS K")],
  senses=("all", ["hearing", "low-light-vision", "smell"]))
s("earth", "Spirits of Earth", "Erdgeist", (303, 302), stats=stats(
    (4, -2, -1, 4, 0, -1, 0, 0), -1,
    "assensing astral-combat exotic-ranged-weapon perception unarmed-combat",
    "astral-form binding guard materialization movement sapience search",
    "concealment confusion engulf elemental-attack fear"))
s("fire", "Spirits of Fire", "Feuergeist", (303, 302), stats=stats(
    (1, 2, 3, -2, 0, 0, 1, 0), 3,
    "assensing astral-combat exotic-ranged-weapon perception running unarmed-combat",
    "accident astral-form confusion elemental-attack energy-aura engulf materialization sapience",
    "fear guard noxious-breath search"),
  notes=[("Allergy (Water, Severe)", "Allergie (Wasser, Schwer)"),
         ("+5 meters per hit when sprinting", "+5 Meter pro Erfolg beim Sprinten")])
s("man", "Spirits of Man", "Geist des Menschen", (304, 303), stats=stats(
    (1, 0, 2, -2, 0, 0, 1, 0), 2,
    "assensing astral-combat perception spellcasting unarmed-combat",
    "accident astral-form concealment confusion enhanced-senses guard influence materialization sapience search",
    "fear innate-spell movement psychokinesis"),
  senses=("all", ["low-light-vision", "thermographic-vision"]),
  details=[("innate-spell", "one the summoner knows, Force up to its Magic",
            "einer, den der Beschwörer kennt, Kraftstufe bis zu seiner Magie")])
s("water", "Spirits of Water", "Wassergeist", (304, 303), stats=stats(
    (0, 1, 2, 0, 0, 0, 0, 0), 2,
    "assensing astral-combat exotic-ranged-weapon perception unarmed-combat",
    "astral-form concealment confusion engulf materialization movement sapience search",
    "accident binding elemental-attack energy-aura guard weather-control"),
  notes=[("Allergy (Fire, Severe)", "Allergie (Feuer, Schwer)"),
         ("Twice as fast in water", "Im Wasser doppelt so schnell")])

s("guardian", "Guardian Spirits", "Beschützergeist", (193, 223), "sg", stats(
    (1, 2, 3, 2, 0, 0, 0, 0), 3,
    "assensing astral-combat blades clubs counterspelling exotic-ranged-weapon perception unarmed-combat",
    "astral-form fear guard magical-guard materialization movement sapience",
    "animal-control concealment elemental-attack natural-weapon psychokinesis skill"),
  details=[("natural-weapon", "DV Force + 2", "Schaden KS + 2")], skill=["combat"])
s("guidance", "Guidance Spirits", "Ratgebergeist", (193, 224), "sg", stats(
    (3, -1, 2, 1, 0, 0, 0, 0), 2,
    "arcana assensing astral-combat counterspelling perception unarmed-combat",
    "astral-form confusion divining guard magical-guard materialization sapience search shadow-cloak",
    "engulf enhanced-senses fear influence"), senses=ANY_SENSE)
s("plant", "Plant Spirits", "Pflanzengeist", (193, 223), "sg", stats(
    (2, -1, 0, 1, 0, -1, 0, 0), 0,
    "assensing astral-combat counterspelling exotic-ranged-weapon perception unarmed-combat",
    "astral-form concealment engulf fear guard magical-guard materialization sapience silence",
    "accident confusion movement noxious-breath search"))
s("task", "Task Spirits", "Helfergeist", (193, 223), "sg", stats(
    (0, 0, 2, 2, 0, 0, 0, 0), 2,
    "artisan assensing astral-combat perception unarmed-combat",
    "accident astral-form binding materialization movement sapience search",
    "concealment enhanced-senses influence psychokinesis skill"),
  senses=ANY_SENSE, skill=["technical", "physical"])

# Without values yet. Necro spirits are summoned into a vessel by the Necro Summoning ritual.
s("corpse", "Corpse Spirits", "Leichengeist", (53, 53), "fa")
s("carcass", "Carcass Spirits", "Kadavergeist", (52, 53), "fa")
s("rot", "Rot Spirits", "Fäulnisgeist", (53, 53), "fa")
s("detritus", "Detritus Spirits", "Geröllgeist", (53, 53), "fa")
s("palefire", "Palefire Spirits", "Fahlfeuergeist", (53, 53), "fa")
# Only for who learns to (FA p.44, VK p.46).
s("shedim", "Shedim", "Shedim", (93, 97), "sg")
POSSESSION = {"corpse", "carcass", "rot", "detritus", "palefire", "shedim"}

known = {x[0] for x in P}
used = {x for _, _, _, powers, optional in STATS.values() for x in powers + optional}
assert used == known, used ^ known
for id, details in DETAILS.items():
    assert {x[0] for x in details} <= set(STATS[id][3] + STATS[id][4] if id in STATS else []), id

spirits = ["# Spirit types (SR5 p.303-304, GRW p.302-303; SG p.193, SG-DE p.223-224; necro spirits FA p.52-53,\n"
           "# VK p.53; shedim SG p.93, SG-DE p.97). In `stats`, which some lack yet, the `attributes` are\n"
           "# added to the Force, `initiative` to Force x 2. The skills have the Force as their rating.\n"
           "# Enhanced Senses covers all or one of the `senses`, the power Skill gives one of the categories\n"
           "# `skill-of`. `details` are the powers of which the texts say more."]
for id, *_ in S:
    lines = ["[[spirit]]", f"id = {q('spirit/' + id)}"]
    if id in POSSESSION:
        lines.append("possession = true")
    if id in STATS:
        attributes, initiative, skills, powers, optional = STATS[id]
        values = ", ".join(f"{a} = {n}" for a, n in attributes.items() if n)
        lines += ["[spirit.stats]", f"attributes = {{ {values} }}", f"initiative = {initiative}",
                  f"skills = {strings(['skill/' + x for x in skills])}",
                  f"powers = {strings(['critter-power/' + x for x in powers])}",
                  f"optional = {strings(['critter-power/' + x for x in optional])}"]
        senses, skill = CHOICES[id]
        assert bool(senses) == ("enhanced-senses" in powers + optional) and bool(skill) == ("skill" in optional), id
        if senses:
            lines.append(f"senses = {{ {senses[0]} = {strings(senses[1])} }}")
        if skill:
            lines.append(f"skill-of = {strings(skill)}")
        if DETAILS[id]:
            lines.append(f"details = {strings([x[0] for x in DETAILS[id]])}")
    spirits.append("\n".join(lines))
powers = ["# Powers of critters and spirits, by name only yet (Core p.394-401, GRW p.395-402; SG p.193-199,\n"
          "# SG-DE p.223-230)."] + [f"[[critter-power]]\nid = {q('critter-power/' + x[0])}" for x in P]

write("data/spirits.toml", "\n\n".join(spirits) + "\n")
write("data/critter-powers.toml", "\n\n".join(powers) + "\n")
for col, lang in ((1, "en"), (2, "de")):
    write(f"data/lang/{lang}/spirits.toml", texts(S, col, None, choices=DETAILS, notes=NOTES[lang], kind="spirit"))
    write(f"data/lang/{lang}/critter-powers.toml", texts(P, col, None, kind="critter-power"))
print(len(S), "spirits,", len(P), "powers")
