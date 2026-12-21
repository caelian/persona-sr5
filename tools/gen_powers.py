# Generates data/adept-powers.toml and its en/de text files.
# Usage: python -I tools/gen_powers.py .
# Pages: Core p.308-311 / GRW p.308-311 (heading pages). Costs in Power Points.
# Cost, choice, effects and unmodelled reach the data; activation and the notes of the
# still flagged powers wait here for 8f-3c2 and the play sheet. EN/DE differences (DE wins): attribute
# boost / improved physical attribute cap +4 from all sources (DE p.78, EN augmented
# max); improved potential and kinesics +1 per level (DE); voice control Social limit.
import sys, pathlib

root = pathlib.Path(sys.argv[1])

P = []
def p(id, en, de, cost, choice, unmodelled, activation, note):
    P.append((id, en, de, cost, choice, unmodelled, activation, note))

# cost: ("cost", n) one-off, ("per-level", n), ("levels", [total per level])
p("adrenaline-boost", ("Adrenaline Boost", 308), ("Adrenalinschub", 308), ("per-level", 0.25), None, True, "free", "+2 Initiative score per level this turn, Drain = level")
p("astral-perception", ("Astral Perception", 309), ("Astrale Wahrnehmung", 308), ("cost", 1), None, False, "simple", "astral perception; adepts need it for Assensing (Core p.69 / GRW p.70)")
p("attribute-boost", ("Attribute Boost (Attribute)", 309), ("Attributsschub (Attribut)", 308), ("per-level", 0.25), "attribute", True, "simple", "Magic + level test, +hits (dice only), Drain = level; Body/Agility/Reaction/Strength")
p("combat-sense", ("Combat Sense", 309), ("Kampfsinn", 309), ("per-level", 0.5), None, False, None, "+1 die per level on defense tests; Perception test before surprise")
p("critical-strike", ("Critical Strike (Skill)", 309), ("Kritischer Schlag (Fertigkeit)", 310), ("cost", 0.5), "skill", True, None, "+1 DV; Unarmed, Clubs, Blades, Astral Combat or one Exotic Melee Weapon")
p("danger-sense", ("Danger Sense", 309), ("Gefahrensinn", 309), ("per-level", 0.25), None, False, None, "+1 die per level on Surprise tests")
p("enhanced-perception", ("Enhanced Perception", 309), ("Verbesserte Wahrnehmung", 311), ("per-level", 0.5), None, False, None, "+1 die per level on Perception and Assensing")
p("enhanced-accuracy", ("Enhanced Accuracy (Skill)", 309), ("Erhöhte Präzision (Fertigkeit)", 308), ("cost", 0.25), "skill", True, None, "weapon Accuracy +1; Combat skill except Unarmed")
p("improved-ability", ("Improved Ability (Skill)", 309), ("Verbesserte Fertigkeit (Fertigkeit)", 311), ("per-level", 0.5), "skill", False, None, "+level skill rating; Combat/Physical/Social/Technical/Vehicle skill, no groups; cap ceil(1.5 x natural)")
p("improved-physical-attribute", ("Improved Physical Attribute", 309), ("Gesteigertes Körperliches Attribut", 309), ("per-level", 1), "attribute", False, None, "+level augmented; Body/Agility/Reaction/Strength")
p("improved-potential", ("Improved Potential (Limit)", 309), ("Erhöhtes Potenzial (Limit)", 309), ("per-level", 0.5), "limit", False, None, "+1 limit per level (DE)")
p("improved-reflexes", ("Improved Reflexes", 310), ("Gesteigerte Reflexe", 309), ("levels", [1.5, 2.5, 3.5]), None, False, None, "+level Reaction, +level D6 Initiative (max 5D6); no stacking")
p("improved-sense", ("Improved Sense", 310), ("Geschärfter Sinn", 309), ("cost", 0.25), "detail", True, None, "one sense each; Direction Sense +2 Navigation, Improved Tactile +2 tactile Perception")
p("killing-hands", ("Killing Hands", 310), ("Todeskralle", 310), ("cost", 0.5), None, True, "free", "unarmed attacks magical, Stun or Physical")
p("kinesics", ("Kinesics", 310), ("Körpersprache", 309), ("per-level", 0.25), None, False, None, "+1 die per level resisting Social tests and emotion reading")
p("light-body", ("Light Body", 310), ("Leichter Körper", 310), ("per-level", 0.25), None, False, None, "jump distance Agility + level, +1 die per level Gymnastics jumping, fall -level m")
p("missile-parry", ("Missile Parry", 310), ("Geschossparade", 309), ("per-level", 0.25), None, False, "interrupt -5", "+1 die per level defending against slow projectiles")
p("mystic-armor", ("Mystic Armor", 310), ("Mystischer Panzer", 310), ("per-level", 0.5), None, False, None, "+level Armor, also astral, no encumbrance")
p("natural-immunity", ("Natural Immunity", 311), ("Natürliche Immunität", 310), ("per-level", 0.25), None, False, None, "+1 die per level resisting toxins and disease")
p("pain-resistance", ("Pain Resistance", 311), ("Schmerzresistenz", 310), ("per-level", 0.5), None, False, None, "ignore level boxes for wound modifiers; +2 dice per level withstanding pain")
p("rapid-healing", ("Rapid Healing", 311), ("Beschleunigte Heilung", 308), ("per-level", 0.5), None, False, None, "+1 die per level on healing tests (own and applied)")
p("wall-running", ("Wall Running", 311), ("Wandlaufen", 311), ("cost", 0.5), None, True, "simple", "Running + Strength [Magic], hits = meters")
p("spell-resistance", ("Spell Resistance", 311), ("Magieresistenz", 310), ("per-level", 0.5), None, False, None, "+1 die per level resisting spells, preparations, rituals, Innate Spell")
p("traceless-walk", ("Traceless Walk", 311), ("Spurloser Schritt", 310), ("cost", 1), None, False, None, "narrative: -4 hearing Perception, -2 non-visual tracking against the adept")
p("voice-control", ("Voice Control", 311), ("Stimmkontrolle", 310), ("per-level", 0.5), None, False, None, "+level dice Impersonation + Charisma fooling; +1 Social limit per level while used")

def q(s):
    return '"' + s.replace('"', '\\"') + '"'

assert len(P) == 25 and len({x[0] for x in P}) == 25

powers = ["# Adept powers (Core p.308-311, GRW p.308-311). Costs are in Power Points:\n"
          "# `cost` once, `per-level` for each level up to Magic (Core/GRW p.308), `levels` the\n"
          "# total for each level. `choice` is what the power is bought for (`attribute` = a\n"
          "# Physical attribute)."]
# Skills a `skill` choice may name (Core p.309 / GRW p.309-311).
SKILLS = {
    "critical-strike": ('[{ skill = "unarmed-combat" }, { skill = "clubs" }, { skill = "blades" }, '
                        '{ skill = "astral-combat" }, { skill = "exotic-melee-weapon" }]', None),
    "enhanced-accuracy": ('[{ category = "combat" }]', '["unarmed-combat"]'),
    "improved-ability": ('[{ category = "combat" }, { category = "physical" }, { category = "social" }, '
                         '{ category = "technical" }, { category = "vehicle" }]', None),
}
assert set(SKILLS) == {x[0] for x in P if x[4] == "skill"}

RULINGS = {
    "improved-ability": "# Ruling (user, 2026-12-20; book silent): may be bought again for another skill.\n"
                        "# Rating + level <= ceil(1.5 x rating) (GRW p.311); the rating is the natural one,\n"
                        "# bought with points or Karma incl. group and free base, not gear or magic (ruling Q3).",
    "improved-physical-attribute": "# Ruling (user, 2026-12-20; book silent): once per attribute.",
}

def per_level(n=1):
    return f"{{ per-level = {n} }}"

def dice(by=1, pool=None, when=None):
    fields = ([f"pool = {pool}"] if pool else []) + [f"by = {per_level(by)}"] + ([f"when = {q(when)}"] if when else [])
    return "{ dice = { " + ", ".join(fields) + " } }"

def modify(stat, by=1):
    return f"{{ modify = {{ stat = {stat}, by = {per_level(by)} }} }}"

# Core p.309-311 / GRW p.308-311; each is +1 (die) per level unless noted.
EFFECTS = {
    "combat-sense": [dice(pool='{ test = "defense" }')],
    "danger-sense": [dice(pool='{ test = "surprise" }')],
    "enhanced-perception": [dice(pool='{ skill = "perception" }'), dice(pool='{ skill = "assensing" }')],
    "improved-ability": [dice(pool='{ skill = "chosen" }')],
    "improved-physical-attribute": [modify('{ augmented = "chosen" }')],
    "improved-potential": [modify('{ limit = "chosen" }')],
    "improved-reflexes": [modify('{ augmented = "reaction" }'), modify('"initiative-dice"')],
    "kinesics": [dice(when="resisting-emotion-reading")],
    "light-body": [dice(pool='{ skill = "gymnastics" }', when="jumping")],
    "missile-parry": [dice(pool='{ test = "defense" }', when="parrying-slow-projectiles")],
    "mystic-armor": [modify('"armor"')],
    "natural-immunity": [dice(pool='{ test = "toxin-resistance" }'), dice(when="resisting-pathogens")],
    "pain-resistance": [modify('"wound-boxes-ignored"'), dice(2, when="resisting-pain")],
    "rapid-healing": [dice(when="healing")],
    "spell-resistance": [dice(when="resisting-spells-and-preparations")],
    "voice-control": [dice(pool='{ skill = "impersonation" }', when="imitating-voices")],
}
assert all(not x[5] for x in P if x[0] in EFFECTS)

COMMENTS = {
    "combat-sense": "# A Perception test before a possible surprise, alerted on success (Core p.309, GRW p.309):\n"
                    "# narrative, not on the sheet.",
    "improved-potential": "# EN +1 to the limit, DE +1 per level (GRW p.309); DE wins.",
    "kinesics": "# EN +1, DE +1 per level (GRW p.310); DE wins. EN also lists truthfulness tests.",
    "spell-resistance": "# Broader than the Magic Resistance quality: rituals, preparations, Innate Spell too.",
    "voice-control": "# EN tests Impersonation + Charisma [Mental], DE [Social] (GRW p.310); DE wins. The\n"
                     "# Social limit bonus while used is in the `imitating-voices` text.",
    "improved-reflexes": "# No combining with other Initiative increases (EN; DE: Initiative and Reaction)\n"
                         "# lands with stage 9 cyberware. EN caps at 5D6, DE is silent; level 3 gives 4D6.",
    "improved-sense": "# Senses are free text until stage 9 types cyber- and bioware senses. Direction Sense\n"
                      "# gives +2 Navigation, Improved Tactile +2 tactile Perception (Core p.310, GRW p.309).",
}

for x in P:
    lines = ["[[adept-power]]", f"id = {q(x[0])}"]
    if x[0] in RULINGS:
        lines.append(RULINGS[x[0]])
    if x[0] in COMMENTS:
        lines.append(COMMENTS[x[0]])
    kind, value = x[3]
    lines.append(f"{kind} = {value}")
    if x[4]:
        lines.append(f"choice = {q(x[4])}")
    if x[0] in SKILLS:
        skills, except_ = SKILLS[x[0]]
        lines.append(f"skills = {skills}")
        if except_:
            lines.append(f"except = {except_}")
    effects = EFFECTS.get(x[0], [])
    if len(effects) == 1:
        lines.append(f"effects = [{effects[0]}]")
    elif effects:
        lines.append("effects = [\n" + "".join(f"    {e},\n" for e in effects) + "]")
    if x[5]:
        lines.append("unmodelled = true")
    powers.append("\n".join(lines))

def texts(entries, col, book):
    return "\n\n".join(
        f"[{x[0]}]\nname = {q(x[col][0])}\nsource = {{ book = {q(book)}, page = {x[col][1]} }}" for x in entries
    ) + "\n"

def write(rel, text):
    (root / rel).write_bytes(text.encode("utf-8"))

write("data/adept-powers.toml", "\n\n".join(powers) + "\n")
write("data/lang/en/adept-powers.toml", texts(P, 1, "sr5"))
write("data/lang/de/adept-powers.toml", texts(P, 2, "grw"))
print(len(P), "adept powers")
