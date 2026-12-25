# Toxins, drugs and BTLs for gen_gear.py, a dose each: Core p.408-414 / GRW p.410-416.
# Both books print the same values, only the table row of deepweed is missing in Core.
from gen_common import q, texts, write

R, F = "restricted", "forbidden"
DISORIENTATION, NAUSEA, PARALYSIS, TRUTH = "disorientation", "nausea", "paralysis", "truth-serum"

FEATURES = [
    (DISORIENTATION, ("Disorientation: -2 dice for 10 minutes", 409), ("Desorientierung: -2 Würfel für 10 Minuten", 410)),
    (NAUSEA, ("Nausea: no actions for 3 Combat Turns if more Power is left than Willpower; wound modifiers doubled for 10 minutes", 409),
     ("Übelkeit: 3 Kampfrunden handlungsunfähig, wenn mehr Kraft übrig ist als Willenskraft; Verletzungsmodifikatoren 10 Minuten lang verdoppelt", 410)),
    (PARALYSIS, ("Paralysis for 1 hour: no physical actions if more Power is left than Reaction, else -2 dice", 409),
     ("Lähmung für 1 Stunde: keine körperlichen Handlungen, wenn mehr Kraft übrig ist als Reaktion, sonst -2 Würfel", 410)),
    (TRUTH, ("Truth serum: after that, Willpower -3 for another hour, at least 1", 410),
     ("Wahrheitsserum: danach eine weitere Stunde Willenskraft -3, mindestens 1", 412)),
    ("no-need-for-sleep", ("No need for sleep, no penalties for fatigue", 412),
     ("Kein Schlafbedürfnis, keine Modifikatoren durch Müdigkeit", 414)),
    ("long-haul-crash", ("Afterwards 8D6 hours of sleep; kept awake, disorientation (-2 dice)", 412),
     ("Danach 8W6 Stunden Schlaf; wach gehalten Desorientierung (-2 Würfel)", 414)),
    ("long-haul-again", ("A second dose afterwards: 1D6 / 2 more days awake, then 10 Stun damage, unresisted, and the sleep", 412),
     ("Eine zweite Dosis danach: weitere 1W6 / 2 Tage wach, dann 10 Geistiger Schaden ohne Widerstand und der Schlaf", 414)),
    ("forced-astral-perception", ("Awakened characters have to perceive astrally, even without the ability", 411),
     ("Erwachte müssen astral wahrnehmen, auch ohne die Fähigkeit", 413)),
    ("btl", ("Works at once, usually for 10 x 1D6 minutes, and only once", 413),
     ("Wirkt sofort, meist 10 x 1W6 Minuten, und nur einmal", 414)),
    ("btl-player", ("A chip needs a skilljack or datajack, or a sim deck or module changed for it; a download a commlink with a hot-sim module", 413),
     ("Ein Chip braucht eine Talent- oder Datenbuchse oder ein dafür verändertes SimSinn-Deck oder -Modul, ein Download ein Kommlink mit einem Modul für heißes Sim", 414)),
    *((f"inert-after-{n}", (f"Inert after {n} minute{'s' * (n > 1)} in air", 410),
       (f"Nach {n} Minute{'n' * (n > 1)} an der Luft wirkungslos", 412)) for n in (1, 2, 10)),
]

def modify(stat, by):
    return f"{{ modify = {{ stat = {stat}, by = {by} }} }}"

def attribute(name, by=1):
    return modify(f"{{ augmented = {q(name)} }}", by)

def limit(name, by=1):
    return modify(f"{{ limit = {q(name)} }}", by)

def dice(pool, by, when=None):
    when = f", when = {q('condition/' + when)}" if when else ""
    pool = f"pool = {pool}, " if pool else ""
    return f"{{ dice = {{ {pool}by = {by}{when} }} }}"

def all_limits(by):
    return modify(q("all-limits"), by)

def initiative(by):
    return modify(q("initiative-dice"), by)

def painless(by):
    return modify(q("high-pain-tolerance"), by)

def perception(by):
    return dice('{ skill = "skill/perception" }', by)

MINUTES, BOTH = q("tens-of-minutes"), "both"
PSYCHE, BODY = "psychological", "physiological"

def hours(n):
    return f"{{ hours = {n} }}"

def after(minutes):
    return f"{{ minutes = {minutes} }}"

def addiction(kind, rating, threshold):
    """`kind`: None where the books print none, `rating`: where it is no fixed number."""
    kind = f"kind = {q(kind)}, " if kind else ""
    rating = f"rating = {rating}, " if rating else ""
    return f"addiction = {{ {kind}{rating}threshold = {threshold} }}"

# What else is addictive and no item with a price: Core p.414 / GRW p.416.
ADDICTIONS = [
    ("alcohol", ("Alcohol", 414), ("Alkohol", 416), addiction(None, 3, 2)),
    # The living persona helps to resist it (Core p.251, GRW p.249).
    ("hot-sim", ("Hot sim", 414), ("Heißes Sim", 416), addiction(None, 3, 1), "resonance = true"),
    ("simsense", ("Legal simsense", 414), ("Legales SimSinn", 416), addiction(None, 2, 1)),
    ("soykaf", ("Soykaf", 414), ("Soykaf", 416), addiction(None, 1, 2)),
    # "psychisch und spirituell" (GRW p.319), "mental and spiritual" (Core p.319).
    ("foci", ("Foci", 414), ("Foki", 416), addiction(PSYCHE, None, 2), "foci = true"),
    # Rating: the critter's Magic. Kind: Core p.397, GRW p.396.
    ("essence-drain", ("Essence Drain", 414), ("Essenzentzug", 416), addiction(PSYCHE, None, 2)),
]
write("data/addictions.toml", """# Addictive things that are no items; drugs, BTLs and the like say it in gear.toml.
# `addiction` as there, its `rating` absent where it depends: with `foci` the Force of all in use.
# `resonance`: technomancers add theirs to the Addiction Test.

""" + "\n\n".join("\n".join([f"[[addiction]]\nid = {q('addiction/' + id)}", *lines]) for id, _, _, *lines in ADDICTIONS) + "\n")
write("data/lang/en/addictions.toml", texts(ADDICTIONS, 1, "sr5", kind="addiction"))
write("data/lang/de/addictions.toml", texts(ADDICTIONS, 2, "sr5-de", kind="addiction"))

GAS = ("contact", "inhalation")

def doses(*vectors):
    """What holds a dose of a substance with one of the vectors."""
    return f"doses = [{', '.join(map(q, vectors))}]"

# DMSO carries anything through the skin; a patch is as good (ruling, user 2026-12-25).
ANY_DOSE = doses("contact", "ingestion", "inhalation", "injection")

def add(g, feature):
    for id, en, de, page, de_page, vectors, speed, penetration, power, damage, effects, avail, legality, cost in [
        ("cs-tear-gas", "CS/tear gas", "CS-/Tränengas", 409, 411, GAS, 1, 0, 8, "stun",
         [DISORIENTATION, NAUSEA, "inert-after-2"], 4, R, 20),
        ("gamma-scopolamine", "Gamma-scopolamine", "Gamma-Skopolamin", 410, 412, ["injection"], 0, 0, 12, None,
         [PARALYSIS, TRUTH], 14, F, 200),
        ("narcoject", "Narcoject", "Narcoject", 410, 412, ["injection"], 0, 0, 15, "stun", [], 8, R, 50),
        ("nausea-gas", "Nausea gas", "Brechreiz-Gas", 410, 411, ["inhalation"], 3, 0, 9, None,
         [DISORIENTATION, NAUSEA, "inert-after-2"], 6, R, 25),
        ("neuro-stun-viii", "Neuro-Stun VIII", "Neuro-Stun VIII", 410, 412, GAS, 1, 0, 15, "stun",
         [DISORIENTATION, "inert-after-10"], 12, R, 60),
        ("neuro-stun-ix", "Neuro-Stun IX", "Neuro-Stun IX", 410, 412, GAS, 1, 0, 15, "stun",
         [DISORIENTATION, "inert-after-1"], 13, R, 60),
        ("neuro-stun-x", "Neuro-Stun X", "Neuro-Stun X", 410, 412, GAS, 1, -2, 15, "stun",
         [DISORIENTATION, "inert-after-1"], 14, R, 100),
        ("pepper-punch", "Pepper punch", "Pepper Punch", 410, 412, GAS, 1, 0, 11, "stun", [NAUSEA], 0, None, 5),
        ("seven-7", "Seven-7", "Seven-7", 410, 412, GAS, 1, -2, 12, "physical",
         [DISORIENTATION, NAUSEA, "inert-after-10"], 20, F, 1000),
    ]:
        values = [f"power = {power}"]
        values += [f"penetration = {penetration}"] * bool(penetration) + [f"speed = {speed}"] * bool(speed)
        values += [f"damage = {q(damage)}"] if damage else []
        g(id, (en, page), (de, de_page), "toxins", cost, avail, legality,
          extra=[f"vectors = [{', '.join(map(q, vectors))}]", f"toxin = {{ {', '.join(values)} }}"]
          + ([feature(*effects)] if effects else []))

    # Zen's "physical actions" are tests with a Physical attribute, as for the allergies.
    for id, name, page, de_page, vectors, speed, duration, addicts, avail, legality, cost, effects, afterwards, crash, about in [
        ("bliss", "Bliss", 411, 413, ["inhalation", "injection"], 1, hours(6), (BOTH, 5, 3), 3, F, 15,
         [attribute("reaction", -1), "{ threshold = { pool = \"all\", by = 1 } }", all_limits(-1), painless(3)], [], 0, []),
        ("cram", "Cram", 411, 413, ["ingestion", "inhalation"], after(10), hours(12), (PSYCHE, 4, 3), 2, R, 10,
         [attribute("reaction"), initiative(1)], [], 6, []),
        ("deepweed", "Deepweed", 411, 413, ["ingestion", "inhalation"], 0, hours(6), (BODY, 5, 2), 8, F, 400,
         [attribute("willpower"), limit("mental"), limit("physical", -1)], [dice(q("all"), -1), all_limits(-1)], 0,
         ["forced-astral-perception"]),
        ("jazz", "Jazz", 411, 413, ["inhalation"], 0, MINUTES, (BOTH, 8, 3), 2, R, 75,
         [attribute("reaction"), limit("physical"), initiative(2)], [dice(q("actions"), -2)], 0, []),
        ("kamikaze", "Kamikaze", 412, 413, ["inhalation"], 0, MINUTES, (BODY, 9, 3), 4, R, 100,
         [attribute("body"), attribute("agility"), attribute("strength", 2), attribute("willpower"),
          limit("physical", 2), initiative(2), painless(3)],
         [attribute("reaction", -1), attribute("willpower", -1), all_limits(-2)], 6, []),
        ("long-haul", "Long Haul", 412, 414, ["injection"], after(10), "{ days = 4 }", (PSYCHE, 2, 1), 0, None, 50,
         [], [], 0, ["no-need-for-sleep", "long-haul-crash", "long-haul-again"]),
        ("nitro", "Nitro", 412, 414, ["inhalation"], 1, MINUTES, (BOTH, 9, 3), 2, R, 50,
         [attribute("strength", 2), attribute("willpower", 2), perception(2), limit("physical", 2), painless(6)],
         [all_limits(-2)], 9, []),
        ("novacoke", "Novacoke", 412, 414, ["inhalation", "injection"], 1, hours(10), (BOTH, 7, 2), 2, R, 10,
         [attribute("reaction"), attribute("charisma"), perception(1), limit("social"), painless(1)],
         [*(modify(f"{{ reduced-to-one = {q(a)} }}", 1) for a in ("charisma", "willpower")), all_limits(-1)], 0, []),
        ("psyche", "Psyche", 412, 414, ["ingestion"], after(10), hours(12), (PSYCHE, 6, 2), 0, None, 200,
         [attribute("intuition"), attribute("logic"), limit("mental"), dice(None, 1, "sustaining-on-psyche")], [], 0, []),
        ("zen", "Zen", 412, 414, ["inhalation"], after(5), MINUTES, (PSYCHE, 3, 1), 4, R, 5,
         [attribute("reaction", -2), attribute("willpower"), dice('{ attributes = "physical" }', -1)], [], 0, []),
    ]:
        values = [f"speed = {speed}"] * bool(speed) + [f"duration = {duration}"]
        values += [f"effects = [{', '.join(effects)}]"] if effects else []
        values += [f"afterwards = [{', '.join(afterwards)}]"] if afterwards else []
        values += [f"crash = {crash}"] * bool(crash)
        g(id, (name, page), (name, de_page), "drugs", cost, avail, legality,
          extra=[f"vectors = [{', '.join(map(q, vectors))}]", f"drug = {{ {', '.join(values)} }}", addiction(*addicts)]
          + ([feature(*about)] if about else []))
    for id, en, de, cost, rating, threshold in [
        ("dreamchip", "Dreamchip", "Dreamchip", 20, 6, 1),
        ("moodchip", "Moodchip", "Moodchip", 50, 6, 2),
        ("personafix", "Personafix", "Personafix", 200, 7, 2),
        ("tripchip", "Tripchip", "Tripchip", 100, 8, 3),
    ]:
        g(id, (en, 413), (de, 414), "btls", cost, 4, F,
          extra=[addiction(PSYCHE, rating, threshold), feature("btl", "btl-player")])
