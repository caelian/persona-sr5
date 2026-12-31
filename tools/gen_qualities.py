# Generates data/qualities.toml and its en/de text files: metatype traits, then the
# core rulebook positive and negative qualities, then Street Grimoire's, the mastery
# qualities of Forbidden Arcana and those of the books after them.
# Usage: python -I tools/gen_qualities.py .
import sys, pathlib

sys.path.insert(0, str(pathlib.Path(__file__).parent))  # -I leaves tools/ off sys.path
from gen_common import root, write, texts

TRAITS_RULES = '''[[quality]]
id = "quality/low-light-vision"
kind = "positive"

[[quality]]
id = "quality/thermographic-vision"
kind = "positive"

[[quality]]
id = "quality/pathogen-toxin-resistance"
kind = "positive"
effects = [
    { dice = { pool = { test = "toxin-resistance" }, by = 2 } },
    { dice = { when = "condition/resisting-pathogens", by = 2 } },
]

[[quality]]
id = "quality/reach"
kind = "positive"
effects = [{ modify = { stat = "reach", by = 1 } }]

[[quality]]
id = "quality/dermal-armor"
kind = "positive"
effects = [{ modify = { stat = "armor", by = 1 } }]
'''

TRAITS = [  # id, (en name, page), (de name, book, page)
    ("low-light-vision", ("Low-Light Vision", 66), ("Restlichtverstärkung", 448)),
    ("thermographic-vision", ("Thermographic Vision", 66), ("Infrarotsicht", 69)),
    ("pathogen-toxin-resistance", ("Pathogen and Toxin Resistance", 66), ("Pathogen- und Toxinwiderstand", 69)),
    ("reach", ("Reach", 66), ("Reichweite", 69)),
    ("dermal-armor", ("Dermal Armor", 66), ("Natürliche Panzerung", 69)),
]

EXCEPTIONAL_EFFECTS = '''effects = [
    { choose = { attribute = [
        "body", "agility", "reaction", "strength", "willpower",
        "logic", "intuition", "charisma", "magic", "resonance",
    ], then = [{ modify = { stat = { attribute-max = "chosen" }, by = 1 } }] } },
]'''

MAGIC = '"magic"'
# A drake without a magic type is no mundane either (ruling, user 2026-12-22).
DRAKE = '{ quality = "quality/drake" }'
ARRESTERS = '{ quality = "quality/arcane-arrester-1" }, { quality = "quality/arcane-arrester-2" }'
NOT_WEAK = '{ not = { quality = "quality/weak-immune-system" } }'

# id, kind, cost line, requires, extra (raw TOML lines), unmodelled note (None = modelled),
# (en name, page), (de name, page)
Q = []
def q(id, kind, cost, en, de, requires=None, extra=None, note=None):
    Q.append((id, kind, cost, requires, extra, note, en, de))
def without(*requirements):
    return f"{{ not = {{ any = [{', '.join(requirements)}] }} }}"
def qualities(*ids):
    return [f'{{ quality = "quality/{id}" }}' for id in ids]
# A real SIN and none rule each other out, and so do two real ones.
def only_sin(id):
    return without(*qualities(*(other for other in ["sinner-layered", "volks-sin", "ex-con", "erased"] if other != id)))

P, N = "positive", "negative"
q("ambidextrous", P, "karma = 4", ("Ambidextrous", 71), ("Beidhändigkeit", 83),
  extra='# More than once only with Shiva Arms (RF p.118, SL-DE p.95).\nrepeatable = "per-hand"\neffects = ["no-off-hand"]')
q("analytical-mind", P, "karma = 5", ("Analytical Mind", 72), ("Analytischer Geist", 83),
  extra='effects = [{ dice = { pool = { attribute = "logic" }, by = 2, when = "condition/analysing-clues" } }]')
q("aptitude", P, "karma = 14", ("Aptitude", 72), ("Talentiert", 86),
  extra='''# One skill may reach 7 at creation (Core p.72 / GRW p.86); 13 later is career play.
# Ruling (user, 2026-12-20): knowledge and language skills too, also 7 at creation
# (Core p.88 / GRW p.72 and the (13) column of Core p.107 / GRW p.107 over the
# plain knowledge cap of Core p.91 / GRW p.75).
effects = [{ modify = { stat = { skill-max = "chosen" }, by = 1 } }]''')
q("astral-chameleon", P, "karma = 10", ("Astral Chameleon", 72), ("Astrales Chamäleon", 83),
  requires=MAGIC)
q("bilingual", P, "karma = 5", ("Bilingual", 72), ("Zweisprachig", 87),
  extra='# Core p.72 / GRW p.87.\ncreation-only = true\neffects = [{ modify = { stat = "native-languages", by = 1 } }]')
q("blandness", P, "karma = 8", ("Blandness", 72), ("Unauffälligkeit", 86),
  requires='{ not = { quality = "quality/distinctive-style" } }')
q("catlike", P, "karma = 7", ("Catlike", 72), ("Katzenhaft", 84),
  extra='effects = [{ dice = { pool = { skill = "skill/sneaking" }, by = 2 } }]')
q("codeslinger", P, "karma = 10", ("Codeslinger", 72), ("Programmiergenie", 85),
  extra='effects = [{ dice = { pool = { matrix-action = "chosen" }, by = 2 } }]')
q("double-jointed", P, "karma = 6", ("Double-Jointed", 72), ("Gummigelenke", 84),
  extra='effects = [{ dice = { pool = { skill = "skill/escape-artist" }, by = 2 } }]')
q("exceptional-attribute", P, "karma = 14", ("Exceptional Attribute", 72),
  ("Außergewöhnliches Attribut", 83),
  requires='{ not = { quality = "quality/lucky" } }', extra=EXCEPTIONAL_EFFECTS)
q("first-impression", P, "karma = 11", ("First Impression", 74), ("Soziales Chamäleon", 86),
  extra='effects = [{ dice = { pool = { category = "social" }, by = 2, when = "condition/first-meeting" } }]')
# Core p.74 / GRW p.84. Ruling (user): Spellcasting available (Adept Spell opens it) or technomancer.
q("focused-concentration", P, "ratings = [4, 8, 12, 16, 20, 24]", ("Focused Concentration", 74),
  ("Erhöhte Konzentrationsfähigkeit", 84),
  requires='{ any = [{ skill = "skill/spellcasting" }, { magic-type = "magic-type/technomancer" }] }',
  extra='effects = [{ modify = { stat = "sustain-free", by = [1, 2, 3, 4, 5, 6] } }]')
q("gearhead", P, "karma = 11", ("Gearhead", 74), ("Rennpilot", 85),
  # Handling and Speed are the limits of the tests. DE: either is +1 (GRW p.85 errata), EN: Speed +20%.
  extra='effects = [{ limit = { pool = { category = "vehicle" }, when = "condition/coaxing-a-vehicle", by = 1 } }, { dice = { pool = { category = "vehicle" }, when = "condition/coaxed-vehicle-stunts", by = 2 } }]')
q("guts", P, "karma = 10", ("Guts", 74), ("Mut", 85),
  extra='effects = [{ dice = { when = "condition/resisting-fear", by = 2 } }]')
# Not with Pain Resistance (Core p.74, GRW p.84), pain editor or damage compensators. Ruling (user, 2026-12-24): ignores boxes on each monitor.
q("high-pain-tolerance", P, "ratings = [7, 14, 21]", ("High Pain Tolerance", 74),
  ("Hohe Schmerztoleranz", 84), requires='{ not = { any = [{ adept-power = "adept-power/pain-resistance" }, { gear = "bio/pain-editor" }, { gear = "bio/damage-compensators" }] } }',
  extra='effects = [{ modify = { stat = "high-pain-tolerance", by = [1, 2, 3] } }]')
HOME_GROUND = ["astral-acclimation", "you-know-a-guy", "digital-turf", "the-transporter",
               "on-the-lam", "street-politics"]
q("home-ground", P, "karma-parts.category = [\n    "
  + ",\n    ".join(f'{{ id = "{c}", karma = 10 }}' for c in HOME_GROUND) + ",\n]",
  ("Home Ground", 74), ("Vertrautes Terrain", 87),
  extra='''# Once per category (Core p.75, GRW p.87); `detail` may name the place or host.
repeatable = "per-part"
# The Transporter: chase tests and Sneaking per GRW p.87; Core p.75 says Evasion tests (DE wins).
effects = [
    { dice = { when = "condition/in-home-ground-host", by = { category = { digital-turf = 2 } } } },
    { dice = { when = "condition/chasing-on-home-ground", by = { category = { the-transporter = 2 } } } },
    { dice = { pool = { skill = "skill/sneaking" }, by = { category = { the-transporter = 2 } }, when = "condition/evading-on-home-ground" } },
    { dice = { when = "condition/finding-a-hideout", by = { category = { on-the-lam = 2 } } } },
    { dice = { pool = "knowledge", when = "condition/gang-knowledge", by = { category = { street-politics = 2 } } } },
    # They are friendly (social modifiers, Core p.140, GRW p.140).
    { dice = { pool = { category = "social" }, when = "condition/dealing-with-home-ground-people", by = { category = { you-know-a-guy = 2 } } } },
    # Street Cred, which raises the limit (Core p.368, GRW p.371).
    { limit = { pool = { skill = "skill/negotiation" }, when = "condition/negotiating-on-home-ground", by = { category = { you-know-a-guy = 2 } } } },
]''',
  note="Astral Acclimation (background count).")
q("human-looking", P, "karma = 6", ("Human-Looking", 75), ("Menschliches Aussehen", 85),
  requires='{ any = [{ metatype = "metatype/elf" }, { metatype = "metatype/dwarf" }, { metatype = "metatype/ork" }] }')
# The pick's `limits` split the levels over the limits (Core p.75, GRW p.84).
q("indomitable", P, "ratings = [8, 16, 24]", ("Indomitable", 75), ("Durchsetzungskraft", 84),
  extra='effects = [{ modify = { stat = { limit = "chosen" }, by = 1 } }]')
# Technical skills per GRW p.86; Core p.75 says Mechanical tests (DE wins).
q("juryrigger", P, "karma = 10", ("Juryrigger", 75), ("Technisches Improvisationstalent", 86),
  extra='''effects = [
    { dice = { pool = { category = "technical" }, by = 2, when = "condition/juryrigging" } },
    { threshold = { pool = { category = "technical" }, by = -1, when = "condition/juryrigging" } },
]''')
q("lucky", P, "karma = 12", ("Lucky", 76), ("Glück", 84),
  requires='{ not = { quality = "quality/exceptional-attribute" } }',
  extra='effects = [{ modify = { stat = { attribute-max = "edge" }, by = 1 } }]')
q("magic-resistance", P, "ratings = [6, 12, 18, 24]", ("Magic Resistance", 76),
  ("Magieresistenz", 85), requires=f'{{ not = {{ any = ["magic", {DRAKE}, {ARRESTERS}] }} }}',
  extra='effects = [{ dice = { when = "condition/resisting-spells", by = [1, 2, 3, 4] } }]')
# Awakened only per the mentor spirit rules (Core p.320 / GRW p.319), not the quality text.
q("mentor-spirit", P, "karma = 5", ("Mentor Spirit", 76), ("Schutzgeist", 86), requires=MAGIC,
  extra='mentor = "any"')
q("natural-athlete", P, "karma = 7", ("Natural Athlete", 76), ("Bewegungstalent", 84),
  extra='''effects = [
    { dice = { pool = { skill = "skill/running" }, by = 2 } },
    { dice = { pool = { skill = "skill/gymnastics" }, by = 2 } },
]''')
q("natural-hardening", P, "karma = 10", ("Natural Hardening", 76), ("Natürliche Härte", 85),
  extra='effects = [{ modify = { stat = "biofeedback-filtering", by = 1 } }]')
q("natural-immunity", P, 'karma-parts.kind = [{ id = "natural", karma = 4 }, { id = "synthetic", karma = 10 }]', ("Natural Immunity", 76),
  ("Natürliche Immunität", 85), requires=NOT_WEAK)
q("photographic-memory", P, "karma = 6", ("Photographic Memory", 76),
  ("Fotografisches Gedächtnis", 84),
  extra='effects = [{ dice = { pool = { test = "memory" }, by = 2 } }]')
q("quick-healer", P, "karma = 3", ("Quick Healer", 77), ("Schnellheilung", 85),
  extra='effects = [{ dice = { when = "condition/healing", by = 2 } }]')
q("resistance-to-pathogens-toxins", P, 'karma-parts.resists = [{ id = "pathogens", karma = 4 }, { id = "toxins", karma = 4 }, { id = "both", karma = 8 }]', ("Resistance to Pathogens/Toxins", 77),
  ("Pathogen- und Toxinresistenz", 85), requires=NOT_WEAK,
  extra='''effects = [
    { dice = { pool = { test = "toxin-resistance" }, by = { resists = { toxins = 1, both = 1 } } } },
    { dice = { when = "condition/resisting-pathogens", by = { resists = { pathogens = 1, both = 1 } } } },
]''')
# Core p.77 / GRW p.84; `spirit` names the type. Watchers and minions are no spirit type here.
q("spirit-affinity", P, "karma = 7", ("Spirit Affinity", 77), ("Freundliche Geister", 84),
  requires=MAGIC, extra='''effects = [
    { dice = { pool = { spirit = { skill = "skill/binding", type = "chosen" } }, by = 1 } },
    { modify = { stat = { spirit-services = "chosen" }, by = 1 } },
]''')
q("toughness", P, "karma = 9", ("Toughness", 77), ("Zähigkeit", 87),
  extra='effects = [{ dice = { pool = { test = "damage-resistance" }, by = 1 } }]')
q("will-to-live", P, "ratings = [3, 6, 9]", ("Will to Live", 77), ("Überlebenswille", 86),
  extra='effects = [{ modify = { stat = "overflow", by = [1, 2, 3] } }]')

q("addiction", N, 'karma-parts.severity = [{ id = "mild", karma = 4 }, { id = "moderate", karma = 9 }, { id = "severe", karma = 20 }, { id = "burnout", karma = 25 }]', ("Addiction", 77), ("Abhängigkeit", 88),
  extra='''# Core p.77-78 / GRW p.88. Ruling (user, 2026-12-19): "all Social Tests" = Social skills
# plus the Charisma-based tests. Withdrawal hits Mental or Physical tests by the kind of
# dependency. Once for each thing one is addicted to (p.414 / GRW p.416).
repeatable = "per-detail"
effects = [
    { dice = { pool = { category = "social" }, by = { severity = { severe = -2, burnout = -3 } } } },
    { dice = { pool = { test = "composure" }, by = { severity = { severe = -2, burnout = -3 } } } },
    { dice = { pool = { test = "judge-intentions" }, by = { severity = { severe = -2, burnout = -3 } } } },
    { dice = { pool = "dependency", by = { severity = { mild = -2, moderate = -4, severe = -4, burnout = -6 } }, when = "condition/in-withdrawal" } },
]''')
# Ruling: Physical Tests = tests using a Physical attribute (GRW p.89); while exposed (GRW p.89, DE wins).
q("allergy", N, 'karma-parts.prevalence = [{ id = "uncommon", karma = 2 }, { id = "common", karma = 7 }]\n'
  'karma-parts.severity = [{ id = "mild", karma = 3 }, { id = "moderate", karma = 8 }, { id = "severe", karma = 13 }, { id = "extreme", karma = 18 }]\ndetails = ["pollutants", "sunlight"]', ("Allergy", 78), ("Allergie", 88),
  extra='''effects = [
    { dice = { pool = { attributes = "physical" }, by = { severity = { mild = -2, moderate = -4 } }, when = "condition/allergen-exposure" } },
    { dice = { by = { severity = { severe = -4, extreme = -6 } }, when = "condition/allergen-exposure" } },
    { dice = { pool = { test = "damage-resistance" }, by = { severity = { mild = -1, moderate = -2, severe = -3, extreme = -4 } }, when = "condition/allergen-attack" } },
    { dice = { pool = { test = "toxin-resistance" }, by = { severity = { mild = -1, moderate = -2, severe = -3, extreme = -4 } }, when = "condition/allergen-attack" } },
]''')
q("astral-beacon", N, "karma = 10", ("Astral Beacon", 78), ("Astrales Leuchtfeuer", 89),
  requires=MAGIC)
q("bad-luck", N, "karma = 12", ("Bad Luck", 79), ("Unglück", 95))
q("bad-rep", N, "karma = 7", ("Bad Rep", 79), ("Berüchtigt", 89))
# Run Faster p.22-32 / Schattenläufer p.22-32: id, en, de.
RF_CODES = [
    ("samurai", "Path of the Samurai", "Weg des Samurai"),
    ("omerta", "Omertà", "Omertà"),
    ("streets", "Code of the Streets", "Kodex der Straße"),
    ("shaman", "Harmony with Nature (Shaman's Code)", "Harmonie mit der Natur (Kodex des Schamanen)"),
    ("hackers", "White Hats (Code of the Hacker)", "White Hats (Kodex der Hacker)"),
    ("wuxia", "Code of Wuxia", "Kodex des Wuxia"),
    ("paladin", "Paladin's Code", "Kodex des Paladins"),
    ("hippocratic", "Hippocratic Oath", "Hippokratischer Eid"),
    ("soldier", "Soldier's Code", "Kodex des Soldaten"),
    ("akichita", "Akichita Code", "Akichita-Kodex"),
    ("bushido", "Bushido 2.0", "Bushido 2.0"),
    ("corporate-hackers", "Code of the White Hat", "Kodex der Konzernhacker"),
    ("good-cop", "Code of the Good Cop", "Kodex des Guten Bullen"),
    ("hermetic", "Hermetic Code", "Hermetischer Kodex"),
]
# The group is any the gamemaster accepts; other codes than the printed ones are house rules.
q("code-of-honor", N, 'karma-parts.code = [{ id = "protected-group", karma = 15, detail = true }, { id = "assassins-creed", karma = 15 }, { id = "warriors-code", karma = 15 }'
  + "".join(f',\n    {{ id = "{id}", karma = 15, book = "book/rf" }}' for id, _, _ in RF_CODES) + "]", ("Code of Honor", 79), ("Ehrenkodex", 89))
q("codeblock", N, "karma = 10", ("Codeblock", 80), ("Programmierniete", 92),
  extra='''# Not on actions the character is never likely to take (Core p.80 / GRW p.92):
# left to the GM, not checked.
effects = [{ dice = { pool = { matrix-action = "chosen" }, by = -2 } }]''')
q("combat-paralysis", N, "karma = 12", ("Combat Paralysis", 80), ("Kampflähmung", 92),
  extra='''# Initiative halved on the first combat turn, rounded down per GRW p.92 (Core p.80
# rounds up; DE wins). Applied by the play sheet; also in astral and Matrix combat (GRW).
effects = [
    { dice = { pool = { test = "surprise" }, by = -3 } },
    { threshold = { pool = { test = "composure" }, by = 1, when = "condition/in-combat" } },
]''')
q("dependents", N, 'karma-parts.commitment = [{ id = "occasional-nuisance", karma = 3 }, { id = "regular-inconvenience", karma = 6 }, { id = "close-family", karma = 9 }]', ("Dependents", 80), ("Verpflichtungen", 95),
  extra='# Training: the texts name skills only, Core p.103 and the examples (Core p.106, GRW p.106)\n# attributes as well.\n'
        'effects = [{ modify = { stat = "lifestyle-cost", by = { commitment = { occasional-nuisance = 10, regular-inconvenience = 20, close-family = 30 } } } }, { training = { of = "ratings", percent = 50 } }]')
q("distinctive-style", N, 'karma = 5\ndetails = ["glamour"]', ("Distinctive Style", 80), ("Auffälliger Stil", 89),
  requires='{ not = { quality = "quality/blandness" } }')
q("elf-poser", N, "karma = 6", ("Elf Poser", 81), ("Elfenposer", 90),
  requires='{ metatype = "metatype/human" }')
q("gremlins", N, "ratings = [4, 8, 12, 16]", ("Gremlins", 81), ("Gremlins", 91),
  extra='effects = [{ glitch = { by = [-1, -2, -3, -4], when = "condition/using-devices-with-gremlins" } }]')
# Core p.81 / GRW p.92: one active skill group, never one the character can't use.
q("incompetent", N, "karma = 5", ("Incompetent", 81), ("Inkompetenz", 92),
  extra="""effects = [
    { unaware = { group = "chosen" } },
    { forbid-skills = { group = "chosen" } },
]""")
# Levels: 10 / 15 Karma (Core p.81, GRW p.92).
q("insomnia", N, "ratings = [10, 15]", ("Insomnia", 81), ("Schlaflosigkeit", 92))
q("loss-of-confidence", N, "karma = 10", ("Loss of Confidence", 82), ("Verunsichert", 96),
  extra='''# Core p.82 / GRW p.96. No Edge on the skill's tests is a note.
# Ruling (user, 2026-12-20): any skill rated 4+, knowledge and language skills too.
skill-min = 4
effects = [{ dice = { pool = { skill = "chosen" }, by = -2 } }, "no-specialization"]''')
q("low-pain-tolerance", N, "karma = 9", ("Low Pain Tolerance", 82),
  ("Niedrige Schmerztoleranz", 92),
  extra='effects = [{ modify = { stat = "wound-interval", by = -1 } }]')
q("ork-poser", N, "karma = 6", ("Ork Poser", 82), ("Orkposer", 92),
  requires='{ any = [{ metatype = "metatype/human" }, { metatype = "metatype/elf" }] }')
q("prejudiced", N, 'karma-parts.group = [{ id = "common", karma = 5 }, { id = "specific", karma = 3 }]\n'
  'karma-parts.degree = [{ id = "biased", karma = 0 }, { id = "outspoken", karma = 2 }, { id = "radical", karma = 5 }]', ("Prejudiced", 82), ("Vorurteile", 96),
  extra='''# "All Social Tests" as for Addiction. What the other side gets in negotiations is a note.
effects = [
    { dice = { pool = { category = "social" }, by = { degree = { biased = -2, outspoken = -4, radical = -6 } }, when = "condition/dealing-with-the-disliked" } },
    { dice = { pool = { test = "composure" }, by = { degree = { biased = -2, outspoken = -4, radical = -6 } }, when = "condition/dealing-with-the-disliked" } },
    { dice = { pool = { test = "judge-intentions" }, by = { degree = { biased = -2, outspoken = -4, radical = -6 } }, when = "condition/dealing-with-the-disliked" } },
]''')
q("scorched", N, 'karma = 10\ndetails = ["short-term-memory", "long-term-memory", "blackout", "migraines", "paranoia"]', ("Scorched", 83), ("Gezeichnet", 90),
  extra='''# Not checked, as the cause is not recorded: BTL requires a BTL addiction, Black or Psychotropic
# IC a decker or technomancer. IC: Composure (4) test or panic (GRW p.91 errata). `Test::Scorched`
# is the test for the effect.
effects = [
    { dice = { pool = { test = "damage-resistance" }, by = -2, when = "condition/damage-from-scorching-ic" } },
    { threshold = { pool = { test = "memory" }, by = { detail = { short-term-memory = 1, long-term-memory = 1 } }, when = "condition/after-meeting-scorching-ic" } },
    { dice = { by = { detail = { migraines = -2 } }, when = "condition/scorched-migraines" } },
]''')
q("sensitive-system", N, "karma = 12", ("Sensitive System", 83), ("Immunabstoßung", 92),
  # `Test::SensitiveSystem` is its test before Drain or Fading.
  extra="effects = [{ cyberware-essence = 2 }, \"no-bioware\"]")
q("simsense-vertigo", N, "karma = 5", ("Simsense Vertigo", 83), ("Simsinn-Desorientierung", 93),
  extra='effects = [{ dice = { by = -2, when = "condition/using-ar-vr-simsense" } }]')
q("sinner-layered", N, 'karma-parts.sin = [{ id = "national", karma = 5 }, { id = "criminal", karma = 10 }, { id = "corporate-limited", karma = 15 }, { id = "corporate", karma = 25 }]\ndetails = ["prison"]', ("SINner (Layered)", 84), ("SIN-Mensch", 93),
  requires=only_sin("sinner-layered"))
q("social-stress", N, "karma = 8", ("Social Stress", 85), ("Sozialstress", 94),
  extra='''effects = [
    { glitch = { pool = { skill = "skill/leadership" }, by = -1 } },
    { glitch = { pool = { skill = "skill/etiquette" }, by = -1 } },
]''')
# Magic users only per GRW p.90; Core p.85 is silent (DE wins). `spirit` names the type.
q("spirit-bane", N, "karma = 7", ("Spirit Bane", 85), ("Feindliche Geister", 90), requires=MAGIC,
  extra='''effects = [
    { dice = { pool = { spirit = { skill = "skill/summoning", type = "chosen" } }, by = -2 } },
    { dice = { pool = { spirit = { skill = "skill/binding", type = "chosen" } }, by = -2 } },
    { opposed = { pool = { spirit = { skill = "skill/banishing", type = "chosen" } }, by = 2 } },
]''')
q("uncouth", N, "karma = 14", ("Uncouth", 85), ("Ungehobelt", 95),
  extra='''# Core p.85 / GRW p.95: every cost of Social skills doubles, points and Karma,
# specializations included.
effects = [
    { cost = { skills = { category = "social" }, factor = 2, skill-points = true, specializations = true } },
    { forbid-groups = { category = "social" } },
    { unaware = { category = "social" } },
    { dice = { by = -2, when = "condition/resisting-impulsive-acts" } },
]''')
q("uneducated", N, "karma = 8", ("Uneducated", 87), ("Ungebildet", 94),
  extra='''# Core p.87 / GRW p.94 (errata: "Karmakosten" -> "(Karma-)Kosten"): points and Karma
# double for skills, groups and specializations. Ruling (user, 2026-12-20): a group
# counts as Technical if any member is, e.g. Outdoors via Navigation; Chummer agrees.
effects = [
    { cost = { skills = { category = "technical" }, factor = 2, skill-points = true, specializations = true } },
    { cost = { skills = { knowledge = ["academic", "professional"] }, factor = 2, skill-points = true, specializations = true } },
    { unaware = { category = "technical" } },
    { unaware = { knowledge = ["academic", "professional"] } },
]''')
q("unsteady-hands", N, "karma = 7", ("Unsteady Hands", 87), ("Händezittern", 91),
  extra='effects = [{ dice = { pool = { attribute = "agility" }, by = -2, when = "condition/unsteady-hands-episode" } }]')
q("weak-immune-system", N, "karma = 10", ("Weak Immune System", 87),
  ("Schwaches Immunsystem", 93),
  requires='{ not = { any = [{ quality = "quality/natural-immunity" }, { quality = "quality/resistance-to-pathogens-toxins" }] } }')

# Street Grimoire (SG p.176-178, p.199 / SG-DE p.206-209, p.230-231).
def sg(id, kind, cost, en, de, **more):
    q(id, kind, cost, (*en, "sg"), (*de, "sg-de"), **more)

ADEPTS = '{ any = [{ magic-type = "magic-type/adept" }, { magic-type = "magic-type/mystic-adept" }] }'
# Improved Ability's skills per Way: active skills only.
IMPROVED = 'id = "adept-power/improved-ability", skills = '

def way(id, cost, en, de, powers=(), before="", after="", mentor=None, effects=None, note=None):
    """A Way: `powers` are ids or raw `{ ... }` bodies; `before` a comment for the list,
    `after` other raw `way` keys."""
    keys = ["powers = [\n" + "".join(
        "    { " + (p if "=" in p else f'id = "adept-power/{p}"') + " },\n" for p in powers) + "]"] if powers else []
    lines = ([f'mentor = "{mentor}"'] if mentor else []) + ([effects] if effects else [])
    lines += [before] if before else []
    lines += [f"way.{k}" for k in keys + ([after] if after else [])] or ["way = {}"]
    sg(id, P, f"karma = {cost}", en, de, requires=ADEPTS, extra="\n".join(lines), note=note)

way("artisans-way", 20, ("The Artisan's Way", 176), ("Der Weg des Handwerkers", 208),
    ["analytics", "enhanced-perception", "heightened-concentration",
     IMPROVED + '[{ category = "technical" }, { category = "vehicle" }]',
     'id = "adept-power/improved-potential", limits = ["mental"]', "metabolic-control", "three-dimensional-memory"],
    after='qi-foci = [{ category = "technical" }, { category = "vehicle" }]',
    note="Adept Centering for Vehicle and Technical skills (stage 10).")
way("artists-way", 20, ("The Artist's Way", 176), ("Der Weg des Künstlers", 209),
    ["astral-perception", "cool-resolve", "enhanced-perception", IMPROVED + '[{ skill = "skill/artisan" }]',
     "kinesics-mastery", "metabolic-control", "voice-control"],
    before="# EN also lists Three-Dimensional Memory; DE wins.", after='qi-foci = [{ skill = "skill/artisan" }]',
    note="Adept Centering for artistic Performance and Artisan tests (stage 10).")
way("athletes-way", 20, ("The Athlete's Way", 176), ("Der Weg des Athleten", 207),
    ["improved-ability", "improved-physical-attribute", "improved-potential", "pain-resistance",
     "rapid-healing", "skate", "spirit-ram", "wall-running"],
    before="# EN also lists Light Body (errata: was Great Leap); DE wins.",
    note="+1 initiate grade for Adept Centering with the Athletics group (stage 10).")
way("beasts-way", 20, ("The Beast's Way", 176), ("Der Weg des Tiers", 209),
    ["astral-perception", "berserk", "combat-sense", "elemental-strike", "enhanced-perception",
     "killing-hands", "magic-sense", "motion-sense", "mystic-armor", "traceless-walk"],
    before="# One power off the list: dropped by the EN errata, not in DE.", mentor="animal",
    effects='''effects = [
    { dice = { pool = { skill = "skill/animal-handling" }, by = 1, when = "condition/handling-animals-not-prey" } },
    { dice = { pool = { skill = "skill/animal-handling" }, by = 4, when = "condition/handling-mentors-animal" } },
]''')
way("burnouts-way", 15, ("The Burnout's Way", 177), ("Der Weg des Ausgebrannten", 207),
    after="standard-as-alphaware = true\nway.keeps-metamagics = true\nway.magic-lost = 2\nway.magic-regained = 2")
way("invisible-way", 20, ("The Invisible Way", 177), ("Der Unsichtbare Weg", 209),
    ["blind-fighting", "combat-sense", "critical-strike", "enhanced-perception", "killing-hands",
     "motion-sense", "nerve-strike", "skate", "three-dimensional-memory", "traceless-walk", "wall-running"],
    before="# EN also lists Light Body (errata: was Great Leap); DE wins.",
    after='qi-foci = [{ category = "physical" }]')
way("magicians-way", 20, ("The Magician's Way", 178), ("Der Weg des Zauberers", 209),
    after='except = ["adept-power/improved-reflexes"]', note="Every metamagic is open (SG-DE errata; stage 10).")
way("speakers-way", 20, ("The Speaker's Way", 178), ("Der Weg des Sprechers", 209),
    ["analytics", "cool-resolve", "enhanced-perception", IMPROVED + '[{ category = "social" }]',
     'id = "adept-power/improved-potential", limits = ["mental", "social"]', "kinesics-mastery",
     "three-dimensional-memory", "voice-control"],
    after='qi-foci = [{ category = "social" }]',
    note="+1 die with Flexible Signature and Masking (stage 10).")
way("spiritual-way", 20, ("The Spiritual Way", 178), ("Der Geisterweg", 208),
    ["astral-perception", "elemental-strike", "elemental-weapon", "enhanced-perception",
     "killing-hands", "magic-sense", "mystic-armor"], after="other-way = true", mentor="any",
    effects='''effects = [
    { dice = { pool = { skill = "skill/summoning" }, by = 1 } },
    { dice = { pool = { skill = "skill/binding" }, by = 1 } },
    { dice = { pool = { skill = "skill/banishing" }, by = 1 } },
    { dice = { pool = { category = "social" }, by = 2, when = "condition/same-mentor-spirit" } },
]''')
way("warriors-way", 20, ("The Warrior's Way", 178), ("Der Weg des Kriegers", 208),
    ["blind-fighting", "combat-sense", "counterstrike", "critical-strike",
     IMPROVED + '[{ category = "combat" }]', 'id = "adept-power/improved-potential", limits = ["physical"]',
     "killing-hands", "missile-mastery", "motion-sense", "rapid-draw"],
    before="# Improved Ability: EN any skill, DE combat skills; DE wins.", after='foci = ["focus/weapon"]')
sg("spirit-champion", P, "karma = 14", ("Spirit Champion", 199), ("Held der Geisterwelt", 231), requires=MAGIC,
  extra='''effects = [
    { dice = { pool = { skill = "skill/summoning" }, by = 1, when = "condition/summoning-with-extra-reagents" } },
    { dice = { pool = { skill = "skill/binding" }, by = 1 } },
]''', note="Binding takes only Force × 20 drams of reagents.")
sg("spirit-pariah", N, "karma = 14", ("Spirit Pariah", 199), ("Ausgestoßener der Geisterwelt", 230), requires=MAGIC,
  extra='effects = [{ dice = { pool = { skill = "skill/binding" }, by = -1 } }]',
  note="Summoning takes Force × 5 drams of reagents, Binding Force × 30.")

# Mastery qualities (Forbidden Arcana p.30-42 / Verbotene Künste p.32-44), in EN order; DE
# wins. All need Magic. Effects are mostly for the play sheet, hence the notes.
def rated(skill, *min, specs=()):
    """A skill at `min` (one per level) with one of `specs`."""
    specs = f", specializations = {toml_ids(specs)}" if specs else ""
    return f'{{ skill-rating = {{ id = "skill/{skill}", min = {list(min)}{specs} }} }}'

def knows(skill, min):
    return f'{{ knowledge-rating = {{ id = "knowledge-skill/{skill}", min = [{min}] }} }}'

def toml_ids(ids):
    return "[" + ", ".join(f'"{i}"' for i in ids) + "]"

def spells(count, *ids):
    return f"{{ spells-among = {{ ids = {toml_ids(f'spell/{i}' for i in ids)}, count = {count} }} }}"

def power(id):
    return f'{{ adept-power = "adept-power/{id}" }}'

def can(skill):
    return f'{{ skill = "skill/{skill}" }}'

def either(*requires):
    return "{ any = [\n        " + ",\n        ".join(requires) + ",\n    ] }"

def every(*requires):
    return "{ all = [" + ", ".join(requires) + "] }"

def forbid(*skills):
    return "effects = [" + ", ".join(f'{{ forbid-skills = {{ skill = "skill/{s}" }} }}' for s in skills) + "]"

# A tradition in the quality's brackets covers its branches too (ruling, user 2026-12-22).
BLACK_MAGIC = ["black-magic", "black-magic-traditional"]
BUDDHISM = ["buddhist", "buddhist-traditionalist"]
CHAOS = ["chaos"]
HERMETIC = ["hermetic"]
ISLAMIC = ["islamic", "islamic-alchemist", "islamic-quranic", "islamic-djinn"]
SHAMAN = ["shamanic", "shamanic-traditionalist", "shamanic-ancestor"]
SIOUX = ["sioux"]
WICCA = ["wicca-goddess", "wicca-gardnerian"]
WUXING = ["wuxing"]

def mastery(id, karma, en, de, *requires, traditions=(), levels=1, aspected=None, discount=None, extra=None, choices=None, note=None):
    """`karma` per level; `requires` must all hold; `discount` is Karma off each spell; `choices`: what it lets choose."""
    cost = f"karma = {karma}" if levels == 1 else f"ratings = {[karma * n for n in range(1, levels + 1)]}"
    keys = [f"traditions = {toml_ids(f'tradition/{t}' for t in traditions)}"] if traditions else []
    keys += [f"aspected-karma = {aspected}"] if aspected else []
    keys += [f"spell-discount = {discount}"] if discount else []
    lines = ["mastery = { " + ", ".join(keys) + " }" if keys else "mastery = {}"] + ([extra] if extra else [])
    lines += [f"choices = {{ {choices} }}"] if choices else []
    q(id, P, cost, (*en, "fa"), (*de, "vk"), extra="\n".join(lines), note=note,
      requires="{ all = [\n    " + ",\n    ".join([MAGIC, *requires]) + ",\n] }")

def options(*ids):
    """The `of` of choices; an option is an id, or an id and what it requires."""
    pairs = [(o, None) if isinstance(o, str) else o for o in ids]
    listed = [f'{{ id = "{id}"' + (f", requires = {needs}" if needs else "") + " }" for id, needs in pairs]
    return "of = { options = [\n    " + ",\n    ".join(listed) + ",\n] }"

SPIRITS = 'of = "spirits"'
PER_LEVEL = 'count = "per-level"'

NOT_YET = '"unavailable"'
AURAS, HEALTH, MANIPULATION, COMBAT = ["aura-reading"], ["health-spells"], ["manipulation-spells"], ["combat-spells"]
SHAPES = ["shapechange", "critter-form"]
SPELL_CATEGORIES = ["combat", "detection", "health", "illusion", "manipulation"]

mastery("adept-healer", 10, ("Adept Healer", 31), ("Heiladept", 37), power("empathic-healing"),
        note="Empathic Healing: each hit heals 3 boxes and costs the adept 2.")
mastery("alchemical-armorer", 15, ("Alchemical Armorer", 31), ("Alchemischer Waffenbauer", 33),
        rated("alchemy", 4), rated("armorer", 4), NOT_YET,
        note="Needs the Advanced Alchemy metamagic (stage 10). Brings the spell Alter Ballistics for free.")
mastery("alchemical-bomb-maker", 10, ("Alchemical Bomb Maker", 31), ("Alchemischer Bombenbauer", 33),
        rated("alchemy", 4, specs=COMBAT), NOT_YET,
        choices=options("command", "contact", "time"),
        note="Needs the Advanced Alchemy metamagic (stage 10). Bigger area preparations for Drain; -1 Drain for one trigger type.")
mastery("animal-familiar", 5, ("Animal Familiar", 31), ("Tiervertrauter", 42), rated("animal-handling", 5),
        note="A mundane animal bonded as by Attune Animal. The Beast's Way costs 3 less.")
mastery("apt-pupil", 5, ("Apt Pupil", 32), ("Gelehriger Schüler", 36), rated("arcana", 6), knows("magical-theory", 4),
        extra='effects = [{ training = { of = "magic", percent = -25 } }]')
mastery("arcane-bodyguard", 20, ("Arcane Bodyguard", 32), ("Arkane Leibwache", 34), rated("counterspelling", 4),
        note="Twice the spell defense dice and protected people; at most a third (rounded up, DE) for oneself.")
mastery("arcane-improviser", 5, ("Arcane Improviser", 32), ("Arkane Improvisationskunst", 34),
        rated("spellcasting", 6), rated("counterspelling", 6), rated("arcana", 7, specs=["spell-design"]),
        *(f'{{ spells-of = {{ category = "{c}", count = 4 }} }}' for c in SPELL_CATEGORIES),
        traditions=CHAOS, note="Once a week, 1 Edge: cast an unknown spell with Reckless Spellcasting's Drain.")
mastery("archivist", 10, ("Archivist", 32), ("Archivar", 33), rated("arcana", 5),
        "# Academic skills on magical studies; the subject is the gamemaster's call.\n"
        "    { academic-skills = { count = 2, min = 4 } }",
        note="Magic +1 per 2 such skills to tell Stun from Physical Drain.")
mastery("astral-bouncer", 10, ("Astral Bouncer", 32), ("Astraler Rausschmeißer", 34),
        "# DE also wants astral perception: so does the Assensing skill.\n    " + rated("assensing", 4, specs=AURAS),
        note="Every 2 hits (DE) when assensing also reveal one more fact.")
mastery("astral-infiltrator", 15, ("Astral Infiltrator", 32), ("Astraler Infiltrator", 34),
        rated("astral-combat", 5, specs=["mana-barriers"]), NOT_YET,
        note="Needs initiate grade 1 (stage 10). Barriers passed lose Force equal to the grade.")
# "Must be an Adept": mystic adepts too (ruling, user 2026-12-22).
mastery("barehanded-adept", 10, ("Barehanded Adept", 33), ("Zauberfaust", 43), ADEPTS, rated("unarmed-combat", 6),
        traditions=BUDDHISM, note="Learns and casts Magic / 2 (rounded up, DE) touch spells with Unarmed Combat, doubled Drain.")
mastery("blood-necromancer", 15, ("Blood Necromancer", 33), ("Blutnekromant", 35),
        rated("spellcasting", 6, specs=HEALTH), NOT_YET,
        note="Needs blood magic (stage 10). Revives the newly dead.")
mastery("chain-breaker", 10, ("Chain Breaker", 33), ("Kettensprenger", 38), can("summoning"),
        traditions=SHAMAN, aspected=5, extra=forbid("binding"), choices=f"{SPIRITS}, count = {{ fixed = 2 }}",
        note="Two more spirit types to summon; Spirit Index counts differently.")
mastery("chakra-interrupter", 10, ("Chakra Interrupter", 34), ("Chakra-Unterbrecher", 35),
        "# Or Unarmed Combat 6 (martial art) with the Dim Mak technique, once martial arts exist.\n    "
        + power("nerve-strike"), rated("assensing", 4, specs=AURAS),
        note="Melee hits on an assensed target lower its Magic by 1 per 2 net hits.")
mastery("charlatan", 10, ("Charlatan", 34), ("Scharlatan", 41),
        either(rated("palming", 3, specs=["legerdemain"]), rated("performance", 3, specs=["magic"])), rated("assensing", 5),
        note="Stage magic hides spellcasting and penalizes assensing.")
mastery("chosen-follower", 10, ("Chosen Follower", 35), ("Auserwählter Jünger", 34),
        "# The two Ways bring a mentor spirit of their own.\n    "
        + either(*(f'{{ quality = "quality/{i}" }}' for i in ["mentor-spirit", "beasts-way", "spiritual-way"])),
        note="The mentor teaches at solstices and equinoxes (career).")
mastery("close-combat-mage", 5, ("Close Combat Mage", 35), ("Zauberarchitekt", 43), rated("spellcasting", 4, 8, 12), NOT_YET,
        levels=3, choices=f"{options('radius', 'penalty', 'spared-area')}, {PER_LEVEL}", note="Needs the Spell Shaping metamagic (stage 10); one benefit to it per level.")
mastery("dark-ally", 10, ("Dark Ally", 35), ("Unwilliger Verbündeter", 42), rated("binding", 7), rated("ritual-spellcasting", 9),
        note="`detail` names the spirit. Binds one specific kind of spirit after a Calling ritual.")
DEALS_SPELLS = rated("spellcasting", 4, specs=COMBAT)
DEALS_BLOWS = every(power("critical-strike"), "{ rating-max = 1 }")
mastery("death-dealer", 15, ("Death Dealer", 35), ("Todbringer", 42),
        "# Adepts only one level.\n    " + either(DEALS_SPELLS, DEALS_BLOWS), levels=3,
        choices=f"{options(('magician', DEALS_SPELLS), ('adept', DEALS_BLOWS))}, mystic-adepts = true",
        note="Combat spells +1 damage and Drain per level; for adepts Critical Strike +1 damage.")
mastery("dedicated-conjurer", 10, ("Dedicated Conjurer", 36), ("Leidenschaftlicher Beschwörer", 38), can("summoning"),
        aspected=5, extra=forbid("spellcasting"),
        choices=f'{SPIRITS}, count = {{ per-ranks = {{ skill = "skill/summoning", ranks = 2 }} }}',
        note="One more spirit type per 2 ranks of Summoning; Magic +1 to tell Stun from Physical Drain when conjuring.")
# DE drops EN's free spells for the Spellcasting ranks held on purchase; DE wins (ruling,
# user 2026-12-22).
mastery("dedicated-spellslinger", 10, ("Dedicated Spellslinger", 36), ("Leidenschaftlicher Hexer", 38), can("spellcasting"),
        aspected=5, discount=1, extra=forbid("summoning", "binding"),
        note="A free spell with every later rank or specialization of Spellcasting (career).")
mastery("dual-natured-defender", 5, ("Dual-Natured Defender", 36), ("Dualer Verteidiger", 35), rated("astral-combat", 3), NOT_YET,
        note="Needs the Dual Natured quality (not in the catalogue). Can stop perceiving astrally for Magic minutes a day.")
mastery("durable-preparations", 5, ("Durable Preparations", 36), ("Haltbare Erzeugnisse", 37), rated("alchemy", 6),
        note="Preparations keep their potency for potency × 3 hours.")
# "Related to" an element is not defined further: our lists (ruling, user 2026-12-22). The versions of the first four name their
# element in free text, so they count for every element.
ANY_ELEMENT = ["element-aura", "element-wall", "clean-element", "shape-material"]
ELEMENTS = {
    "air": ["blast", "lightning-bolt", "ball-lightning", "oxygenate", "element-grenade"],
    "earth": ["comet", "petrify"],
    "fire": ["flamethrower", "fireball", "ignite", "firewater", "napalm", "comet", "pyrohemetics",
             "element-grenade", "flame-burst", "napalm-wall"],
    "water": ["ice-sheet", "ice-spear", "ice-storm", "ice-veins", "mist", "element-grenade", "napalm-wall"],
}
mastery("elemental-master", 20, ("Elemental Master", 36), ("Elementmeister", 36),
        either(*(spells(5, *ANY_ELEMENT, *ids) for ids in ELEMENTS.values()),
               rated("summoning", 4, specs=[f"spirits-of-{e}" for e in ELEMENTS])),
        traditions=WUXING, note="`detail` names the element. Half damage from it, no secondary effects.")
mastery("flesh-sculpter", 10, ("Flesh Sculpter", 37), ("Gestaltformer", 37), rated("spellcasting", 4, specs=MANIPULATION),
        knows("zoology", 5), spells(1, *SHAPES), levels=3,
        note="Animal forms with Body 2 more or less per level.")
mastery("healer", 10, ("Healer", 37), ("Meisterheiler", 38), rated("spellcasting", 4, specs=HEALTH), rated("first-aid", 3),
        note="Health spells turn permanent faster; penalties for low Essence halved.")
mastery("illusionist", 10, ("Illusionist", 37), ("Illusionist", 37), rated("spellcasting", 4, specs=["illusion-spells"]),
        levels=3, choices=f"{options('physical', 'mana')}, {PER_LEVEL}, again = true",
        note="Sustains one Illusion spell per level (Physical or Mana) without penalty.")
mastery("items-of-power", 25, ("Items of Power", 38), ("Mächtige Gegenstände", 38), rated("artificing", 6),
        extra='effects = [{ modify = { stat = "focus-addiction", by = 3 } }]')
mastery("mage-hunter", 15, ("Mage Hunter", 38), ("Magierjäger", 38), rated("spellcasting", 4, 7, 9, specs=COMBAT), levels=3,
        note="Combat spells: spell defense -2 per level for +1 Drain.")
mastery("missile-deflector", 10, ("Missile Deflector", 38), ("Geschossumlenkung", 37), power("missile-parry"), power("counterstrike"),
        note="Counterstrike throws a caught missile back at once.")
mastery("mystic-foreman", 10, ("Mystic Foreman", 38), ("Mystischer Bauleiter", 39), rated("spellcasting", 4, specs=MANIPULATION),
        rated("industrial-mechanic", 4), rated("chemistry", 4),
        note="Shape [Material]: Force as a penalty to Object Resistance, Force × 2 Structure per turn.")
mastery("mystic-pitcher", 10, ("Mystic Pitcher", 38), ("Mystischer Werfer", 39), spells(1, "fling"),
        rated("spellcasting", 4, specs=MANIPULATION), note="Fling: range one category better, called shots +1 die.")
mastery("pacifist-adept", 5, ("Pacifist Adept", 39), ("Pazifistenadept", 39), power("cool-resolve"),
        '{ quality = "quality/pacifist" }', "{ notoriety-max = 1 }", note="Violence nearby loses limit.")
mastery("potion-maker", 15, ("Potion Maker", 39), ("Trankmischer", 42), rated("alchemy", 4), rated("chemistry", 4),
        note="No extra Drain from basic triggers with a liquid lynchpin.")
mastery("practiced-alchemist", 5, ("Practiced Alchemist", 39), ("Versierter Alchemist", 43), rated("alchemy", 6),
        traditions=ISLAMIC, note="Preparations last twice as long and trigger with +1 + initiate grade dice.")
mastery("puppet-master", 10, ("Puppet Master", 39), ("Puppenspieler", 40), knows("psychology", 5),
        rated("spellcasting", 4, specs=MANIPULATION), traditions=BLACK_MAGIC, levels=3,
        note="Sustains one Mental Manipulation spell per level without penalty.")
mastery("reckless-spell-master", 10, ("Reckless Spell Master", 39), ("Schnellzaubermeister", 41), rated("spellcasting", 6),
        levels=6, note="Reckless Spellcasting without extra Drain once a day per level.")
mastery("renaissance-ritualist", 8, ("Renaissance Ritualist", 40), ("Renaissance-Ritualist", 41), rated("arcana", 4),
        knows("magical-traditions", 5), rated("ritual-spellcasting", 4), traditions=CHAOS,
        note="Magic + initiate grade participants of other traditions without penalty.")
mastery("revenant-adept", 5, ("Revenant Adept", 40), ("Adeptenregeneration", 33), power("rapid-healing"),
        note="Regeneration until healed, up to four times a year.")
mastery("shock-mage", 15, ("Shock Mage", 40), ("Schockmagier", 41), rated("spellcasting", 6),
        "# DE a spell, EN a skill; [Element] Aura and Wall may be electricity.\n    "
        + spells(1, "lightning-bolt", "ball-lightning", "element-aura", "element-wall"),
        note="Combat spells that hurt also cost net hits / 2 Initiative Score.")
mastery("skinwalker", 5, ("Skinwalker", 40), ("Hautwechsler", 37), rated("spellcasting", 4, specs=MANIPULATION),
        knows("zoology", 2), spells(1, "critter-form"), traditions=SIOUX, levels=3,
        note="Own animal forms with Body 6 more or less per level, given the pelt.")
mastery("spectral-warden", 15, ("Spectral Warden", 40), ("Geisterwärter", 36), can("binding"),
        traditions=HERMETIC, extra=forbid("summoning"),
        note="Summons only while binding, an optional power per 2 Force; Binding for Minion rituals.")
mastery("spell-jammer", 20, ("Spell Jammer", 40), ("Zauberstörer", 44), rated("counterspelling", 6),
        note="Complex Action: Counterspelling against Magic / 2 casters, net hits off their Spellcasting.")
mastery("spirit-hunter", 20, ("Spirit Hunter", 40), ("Geisterjäger", 36),
        either(rated("banishing", 4, 8, 12), rated("astral-combat", 4, 8, 12, specs=["spirits"]),
               every(power("killing-hands"), rated("astral-combat", 0, 6, 8))),
        levels=3, note="Spirits hit or banished lose their powers for 2 Combat Turns per level.")
mastery("spiritual-lodge", 5, ("Spiritual Lodge", 41), ("Spirituelles Refugium", 41), rated("ritual-spellcasting", 6),
        rated("artisan", 3), note="A lodge by meditation, 1 Force per hour.")
mastery("spiritual-pilgrim", 5, ("Spiritual Pilgrim", 41), ("Spiritueller Pilger", 41), rated("assensing", 4),
        knows("magical-theory", 3), traditions=BUDDHISM, note="Gets used to 1 point of background count every 3 days.")
mastery("sprawl-tamer", 10, ("Sprawl Tamer", 41), ("Sprawl-Zähmer", 41), rated("animal-handling", 6),
        note="Critters learn more tricks, resist dominance less and train at threshold -1.")
mastery("stalwart-ally", 15, ("Stalwart Ally", 42), ("Treuer Verbündeter", 42), rated("binding", 4), NOT_YET,
        note="Needs an ally spirit (stage 10). Shares Edge and Drain Resistance with it.")
mastery("taboo-transformer", 15, ("Taboo Transformer", 42), ("Tabu-Verwandler", 42), rated("spellcasting", 4, specs=MANIPULATION),
        knows("zoology", 5), spells(1, *SHAPES), traditions=WICCA,
        note="Shapechange and [Critter] Form on unwilling targets.")
mastery("vexcraft", 7, ("Vexcraft", 42), ("Fokusstörer", 36),
        "# For Suppress Focus; Grounding Focus takes Disenchanting 10.\n    " + rated("disenchanting", 6),
        note="Disenchanting suppresses or overloads foci at range.")
mastery("worship-leader", 5, ("Worship Leader", 42), ("Vorbeter", 43), rated("leadership", 4), rated("ritual-spellcasting", 5),
        note="Mundane believers add dice and limit to rituals.")
assert sum(1 for e in Q if "mastery = " in (e[4] or "")) == 51

# Hard Targets p.191 / Harte Ziele p.184. DE lets Elemental Focus and Practice be taken again
# for another element or skill, which `detail` names.
def ht(id, kind, karma, en, de, **more):
    q(id, kind, f"karma = {karma}", (en, 191, "ht"), (de, 184, "hz"), **more)

ht("barrens-rat", P, 5, "Barrens Rat", "Slumratte",
   extra='effects = [{ modify = { stat = "hidden-items", by = -1 } }]')
ht("elemental-focus", P, 10, "Elemental Focus", "Konzentriertes Element", requires=MAGIC,
   extra='detail-element = true\nrepeatable = "per-detail"\n'
   'effects = [{ dice = { when = "condition/casting-the-focused-element", by = 2 } }]',
   note="Drain from these spells is elemental damage with its secondary effects.")
ht("poisoner", P, 5, "Poisoner", "Giftmischer",
   extra='effects = [{ modify = { stat = "toxin-power", by = 1 } }]')
ht("practice-practice-practice", P, 2, "Practice, Practice, Practice", "Übung, Übung, Übung",
   extra='repeatable = "per-detail"', note="Limit +1 with the one non-combat skill `detail` names.")
ht("code-of-honor-avenging-angel", N, 8, "Code of Honor: Avenging Angel", "Ehrenkodex: Racheengel",
   extra='effects = [{ dice = { when = "condition/killed-the-undeserving", by = -1 } }]')
# EN Social tests, DE tests with Social skills; DE wins.
ht("faceless", N, 6, "Faceless", "Gesichtslos",
   extra='effects = [{ dice = { pool = { category = "social" }, by = -2, when = "condition/face-not-hidden" } }]')
ht("impassive", N, 7, "Impassive", "Mitleidlos", note="Social limit -1 except with Intimidation.")

# Better Than Bad p.139, p.160-162 / Schattenhelden p.144-145, p.166-168.
def btb(id, kind, cost, en, de, **more):
    q(id, kind, cost, (*en, "btb"), (*de, "sh"), **more)

TECHNOMANCER = '{ magic-type = "magic-type/technomancer" }'
# Neither Awakened, technomancer nor drake (rulings, user 2026-12-22).
MUNDANE = f'{{ not = {{ any = ["magic", {TECHNOMANCER}, {DRAKE}] }} }}'
FOUR_LICENSES = '    { id = "identity/fake-license", rating = 3, factory = true },\n' * 4
btb("social-chameleon", P, "karma = 7", ("Social Chameleon", 139), ("Gern gesehen", 144),
    extra='effects = [{ dice = { pool = { skill = "skill/etiquette" }, by = 2 } }]')
btb("hair-trigger", P, "karma = 2", ("Hair Trigger", 160), ("Virtuellkinetischer Blitz", 167), requires=TECHNOMANCER,
    note="Enters hot-sim as a Free Action; with a control rig, jumps in as a Simple Action.")
btb("hi-rez", P, "karma = 4", ("Hi-Rez", 160), ("Hochauflösend", 166), requires=TECHNOMANCER,
    extra='effects = [{ dice = { pool = { matrix-action = "matrix-action/matrix-perception" }, by = 2 } }]',
    note="Looks for hidden icons as a Free Action once per Combat Turn.")
btb("instinctive-hack", P, "karma = 2", ("Instinctive Hack", 160), ("Instinktives Hacking", 167),
    note="One of four Matrix actions before the first Initiative, unless surprised.")
btb("prototype-materials", P, "karma = 5", ("Prototype Materials", 160), ("Prototypenteile", 167), requires=MUNDANE,
    extra="# Also takes the gamemaster's approval. Opens level 3 of Special Modifications.")
btb("rabble-rouser", P, "karma = 6", ("Rabble Rouser", 161), ("Aufrührer", 166),
    extra='effects = [{ dice = { pool = { category = "social" }, by = 2, when = "condition/influencing-a-crowd" } }]')
btb("shoot-first", P, "karma = 2", ("Shoot First, Don't Ask Questions", 161), ("Erst schießen, dann nicht fragen", 166),
    extra='effects = [{ threshold = { pool = { category = "combat" }, by = -1, when = "condition/quick-drawing" } }]',
    note="Hits (DE: net hits) on a won Surprise test raise the Initiative Score for a turn.")
btb("special-modifications", P, "ratings = [5, 10, 15]", ("Special Modifications", 161), ("Spezialmodifikationen", 167),
    requires=every(MUNDANE, '{ any = [{ rating-max = 2 }, { quality = "quality/prototype-materials" }] }'),
    extra="# EN: with Strength-based damage may also subtract 1 per rank, without a damage value takes something\n"
          "# else, or +1 if the gamemaster allows it. DE has none of that; DE wins.\n"
          'effects = [{ modify = { stat = "weapon-modifications", by = [2, 4, 6] } }]')
btb("elemental-attunement", P, "karma = 5", ("Elemental Attunement", 161), ("Elementare Einstimmung", 167),
    requires=every(*map(power, ["killing-hands", "elemental-strike", "elemental-body"])), extra="mastery = {}",
    note="Elemental Body costs 1 unresisted box of Drain, Stun or Physical, instead of its usual Drain.")
btb("resonant-discordance", P, "karma = 13", ("Resonant Discordance", 161), ("Resonante Diskordanz", 168),
    requires=every(TECHNOMANCER, NOT_YET), extra="mastery = {}",
    note="Needs submersion grade 1 (stage 10). Cold-sim with the hot-sim bonus; hot-sim adds 2 dice to "
         "Compiling, Decompiling and threading.")
btb("quadriplegic", N, "karma = 25", ("Quadriplegic", 139), ("Schwere Querschnittslähmung", 145),
    extra='effects = [{ modify = { stat = "lifestyle-cost", by = 30 } }]',
    note="Physical attributes but Body are 0 and can't be enhanced, no movement.")
btb("dead-sin", N, "karma = 20", ("Dead SIN", 162), ("Tote SIN", 168),
    extra=f"gear = [{{ id = \"identity/fake-sin\", rating = 3, factory = true, with = [\n{FOUR_LICENSES}] }}]")
btb("hard-luck", N, "karma = 5", ("Hard Luck", 162), ("Pech im Leben", 168),
    extra='effects = [{ modify = { stat = "lifestyle-level", by = 1 } }]')

# State of the Art ADL p.147-148; German only, the English names are ours.
def adl(id, cost, en, de, page, **more):
    q(id, N, cost, (en, page, "sota-adl"), (de, page, "sota-adl"), **more)

adl("arcology-fever", "karma = 10", "Arcology Fever", "Arkologiekoller", 147,
    extra='effects = [{ dice = { when = "condition/gripped-by-arcology-fever", by = -3 } }]')
adl("volks-sin", 'karma-parts.sin = [{ id = "normal", karma = 3 }, { id = "criminal", karma = 10 }]',
    "VolksSIN", "VolksSIN", 148, requires=only_sin("volks-sin"))

# Howling Shadows p.163-164 / Critterkompendium p.159-160.
LATENT = '{ quality = "quality/latent-dracomorphosis" }'
def hs(id, karma, en, de, **more):
    q(id, P, f"karma = {karma}", (*en, "hs"), (*de, "ck"), **more)

# Technomancers: Magic and Resonance exclude each other (ruling, user 2026-12-22).
hs("drake", 75, ("Drake", 163), ("Drake", 159),
   requires=f'{{ not = {{ any = [{LATENT}, {TECHNOMANCER}] }} }}',
   extra='drake = { magic = 1, element = "element/fire", element-karma = 15 }\n'
         'effects = [{ grant = { quality = "quality/wanted", detail = "drake" } }]')
hs("latent-dracomorphosis", 5, ("Latent Dracomorphosis", 164), ("Latente Dracomorphose", 160),
   requires=f'{{ not = {DRAKE} }}',
   extra="# Nor with Infected or Changeling qualities, once the data has them.",
   note="The gamemaster decides on the dracomorphosis, in play (stage 10).")

# Run Faster p.159 / Schattenläufer p.133. A drake has it for no Karma (HS p.163).
q("wanted", N, 'karma = 10\ndetails = ["drake"]', ("Wanted", 159, "rf"), ("Gesucht", 133, "sl-de"), requires=f'{{ not = {DRAKE} }}')

# Racial traits of the metavariants (RF p.111-122, p.158 / SL-DE p.89-100, p.136). Without a
# price they only come with the metatype; as metagenic qualities changelings can buy them.
def racial(id, kind, en, de, **more):
    q(id, kind, None, (*en, "rf"), (*de, "sl-de"), **more)
def effects(*each):
    if len(each) == 1:
        return f"effects = [{each[0]}]"
    return "effects = [\n" + "".join(f"    {effect},\n" for effect in each) + "]"
def dice(by, pool=None, when=None):
    pool = f"pool = {pool}, " if pool else ""
    when = f', when = "condition/{when}"' if when else ""
    return f"{{ dice = {{ {pool}by = {by}{when} }} }}"
def modify(stat, by):
    return f"{{ modify = {{ stat = {stat}, by = {by} }} }}"
def skill(id):
    return f'{{ skill = "skill/{id}" }}'
def gear(*ids):
    return [f'{{ gear = "{id}" }}' for id in ids]
def arrester(by):
    return effects(dice(by, when="resisting-spells"), dice(by, when="unresisted-spells"))

SOCIAL = '{ category = "social" }'
# The "Freaks" box, RF p.123 / SL-DE p.100: one die less each, for every three the Social limit too.
STIGMA = [dice(-1, SOCIAL), modify('"stigma"', 1)]
SKIN_GEAR = gear("cyber/dermal-plating", "bio/orthoskin", "bio/skin-pocket")

racial("arcane-arrester-1", P, ("Arcane Arrester (1)", 111), ("Arkaner Blitzableiter (1)", 89), extra=arrester(2))
racial("arcane-arrester-2", P, ("Arcane Arrester (2)", 111), ("Arkaner Blitzableiter (2)", 89), extra=arrester(4))
racial("bark-skin", P, ("Dermal Alteration (Bark Skin)", 113), ("Hautveränderung (Rindenhaut)", 92),
  extra=effects(modify('"armor"', 2)),
  requires=without(*SKIN_GEAR, *qualities("photometabolism", "striking-skin-pigmentation")))
racial("celerity", P, ("Celerity", 113), ("Schnelligkeit", 95),
  extra=effects(modify('"walk-rate"', 1), modify('"run-rate"', 2), modify('"sprint-per-hit"', 1)),
  requires=without(*qualities("satyr-legs"), '{ gear-of = "cyberlimbs" }',
                   *gear("cyber/muscle-replacement", "bio/muscle-augmentation", "bio/muscle-toner")))
racial("elongated-limbs", P, ("Elongated Limbs", 114), ("Verlängerte Gliedmaßen", 96),
  extra=effects(modify('"reach"', 1), modify('"clothing-cost"', 10)))
racial("fangs", P, ("Fangs", 115), ("Fangzähne", 91),
  extra='weapon = { skill = "skill/unarmed-combat", accuracy = "physical", damage = { value = 1, plus = "strength" }, reach = -1 }')
# Every Social skill but Intimidation.
racial("glamour", P, ("Glamour", 115), ("Feenglanz", 91),
  extra=effects('{ grant = { quality = "quality/distinctive-style", detail = "glamour" } }',
                modify('{ limit = "social" }', 2),
                *(dice(1, skill(id)) for id in ["con", "etiquette", "impersonation", "instruction", "leadership",
                                                "negotiation", "performance"])))
racial("goring-horns", P, ("Goring Horns", 115), ("Spitze Hörner", 95),
  extra='weapon = { skill = "skill/exotic-melee-weapon", accuracy = "physical", damage = { value = 2, plus = "strength" }, ap = -1 }')
racial("keen-eared", P, ("Keen-Eared", 116), ("Hellhörig", 92),
  extra=effects(dice(1, skill("perception"), "noticing-by-hearing")))
# EN gives +1 without fitting shoes, barefoot too; DE only in shoes that don't fit (DE wins).
racial("monkey-paws", P, ("Monkey Paws", 116), ("Affenfüße", 89),
  extra=effects(dice(2, skill("gymnastics"), "gripping-with-the-feet"),
                dice(1, skill("gymnastics"), "gripping-with-the-feet-in-shoes")))
racial("ogre-stomach", P, ("Ogre Stomach", 117), ("Ogermagen", 94),
  extra=effects(modify('"lifestyle-cost"', -20), dice(2, '{ test = "toxin-resistance" }', "resisting-ingested-toxins")))
racial("photometabolism", P, ("Photometabolism", 117), ("Photometabolismus", 94),
  extra=effects(modify('"lifestyle-cost"', -10), dice(-1, SOCIAL, "at-night-or-in-the-shade")),
  requires=without(*SKIN_GEAR, *qualities("nocturnal", "bark-skin", "striking-skin-pigmentation", "unusual-hair")))
# Balancing, climbing and jumping are all Gymnastics.
racial("prehensile-tail", P, ("Functional Tail (Prehensile)", 115), ("Funktionaler Schwanz (Greifschwanz)", 91),
  extra=effects(dice(1, skill("gymnastics")), dice(-1, '"actions"', "sitting-on-the-tail"),
                dice(-4, when="manipulating-with-the-tail"), *STIGMA))
racial("satyr-legs", P, ("Satyr Legs", 118), ("Satyrbeine", 94),
  extra=effects(modify('"run-rate"', 2), modify('"sprint-per-hit"', 1), modify('"kick-damage"', 2), *STIGMA),
  requires=without(*qualities("celerity")))
racial("shiva-arms", P, ("Shiva Arms", 118), ("Shiva-Arme", 95), extra=effects(modify('"second-arms"', 1), *STIGMA))
racial("underwater-vision", P, ("Underwater Vision", 118), ("Unterwassersicht", 96),
  requires=without(*qualities("night-blindness")))
racial("webbed-digits", P, ("Webbed Digits", 119), ("Schwimmhäute", 95),
  extra=effects(dice(2, skill("swimming")), dice(-1, when="manipulating-with-webbed-digits")))
racial("cyclopean-eye", N, ("Cyclopean Eye", 120), ("Zyklopenauge", 100),
  extra=effects(dice(-1, '{ category = "combat" }'), dice(-1, skill("gunnery")),
                dice(-1, '{ category = "physical" }', "requiring-precision"),
                dice(-1, '{ category = "technical" }', "requiring-precision"), *STIGMA),
  requires=without(*qualities("night-blindness")))
# Social stigma in English only, so there is none (DE wins).
racial("neoteny", N, ("Neoteny", 121), ("Neotenie", 98),
  extra=effects(modify('"physical-monitor"', -2), modify('"lifestyle-cost"', 10)))
# One effect per attribute: a test with two of them loses two dice.
racial("nocturnal", N, ("Nocturnal", 121), ("Nachtaktiv", 98),
  extra=effects(*(dice(-1, f'{{ attribute = "{a}" }}', "in-daylight-hours")
                  for a in ["willpower", "logic", "intuition", "charisma"])),
  requires=without(*qualities("photometabolism")))
# EN rules out bioware on the skin only, DE every change of the skin (DE wins).
racial("striking-skin-pigmentation", N, ("Striking Skin Pigmentation", 122), ("Auffällige Hautpigmentierung", 97),
  requires=without(*SKIN_GEAR, *qualities("bark-skin", "photometabolism")))
# EN has no amount for the residents, DE +1 (DE wins). In trouble like a mild Allergy.
racial("symbiosis", N, ("Symbiosis", 122), ("Symbiose", 99),
  extra=effects(*(dice(1, skill(id), "in-the-attuned-area") for id in ["navigation", "survival", "tracking"]),
                dice(1, SOCIAL, "residents-of-the-attuned-area"),
                dice(1, when="healing-in-the-peaceful-attuned-area"),
                dice(-2, '{ attributes = "physical" }', "attuned-area-in-trouble"),
                dice(-1, '{ test = "attunement" }', "resisting-attunement")))
racial("unusual-hair", N, ("Unusual Hair", 122), ("Ungewöhnliches Haar", 100), requires=without(*qualities("photometabolism")))

# Run Faster p.145-159 / Schattenläufer p.123-137.
def rf(id, kind, cost, en, de, **more):
    q(id, kind, cost, (*en, "rf"), (*de, "sl-de"), **more)
def limit(by, pool, when):
    return f'{{ limit = {{ pool = {pool}, by = {by}, when = "condition/{when}" }} }}'
# Each option with its Karma, or that and what it requires.
def parts(**options):
    def option(id, karma):
        karma, requires = karma if isinstance(karma, tuple) else (karma, None)
        requires = f", requires = {requires}" if requires else ""
        return f'{{ id = "{id}", karma = {karma}{requires} }}'
    return "\n".join(f"karma-parts.{part} = [{', '.join(option(*each) for each in options_of.items())}]"
                     for part, options_of in options.items())
PHYSICAL = ["body", "agility", "reaction", "strength"]
OUTDOORS = ["navigation", "survival", "tracking"]
# Every way to perceive: astral and in the Matrix too.
PERCEIVING = [skill("perception"), skill("assensing"), '{ matrix-action = "matrix-action/matrix-perception" }']
THINKING = '{ any-attribute = ["logic", "intuition"] }'
MENTAL = ["willpower", "logic", "intuition", "charisma"]

rf("adrenaline-surge", P, "karma = 12", ("Adrenaline Surge", 145), ("Adrenalinschub", 123))
# EN with Awakened species, DE only those without sapience (DE wins).
rf("animal-empathy", P, "karma = 3", ("Animal Empathy", 145), ("Tierempathie", 129),
   extra=effects(dice(2, when="influencing-animals")))
rf("black-market-pipeline", P, "karma = 10", ("Black Market Pipeline", 145), ("Schwarzmarktkanal", 128), requires="{ contact = 1 }")
rf("born-rich", P, "karma = 5", ("Born Rich", 145), ("Reiche Eltern", 128),
   extra="creation-only = true\n" + effects(modify('"gear-karma"', 40)))
rf("city-slicker", P, "karma = 7", ("City Slicker", 145), ("Großstädter", 126),
   extra=effects(*(dice(1, skill(id), "in-urban-areas") for id in OUTDOORS),
                 *(dice(-1, skill(id), "outside-urban-areas") for id in ["perception", "survival"])))
# Half price: free points and Karma alike, by the sum of the kind (ruling, user 2026-12-31).
def schooled(kind, *more):
    return effects(f'{{ half-price = "{kind}" }}',
                   f'{{ rank-discount = {{ skills = {{ knowledge = ["{kind}"] }}, from = 3, karma = 1 }} }}', *more)
rf("college-education", P, "karma = 4", ("College Education", 145), ("College-Abschluss", 124), extra=schooled("academic"))
rf("common-sense", P, "karma = 3", ("Common Sense", 145), ("Gesunder Menschenverstand", 125))
rf("daredevil", P, "karma = 6", ("Daredevil", 146), ("Draufgänger", 125))
# A real SIN, or a fake one of at least this Rating.
SINS = qualities("sinner-layered", "volks-sin", "ex-con")
def with_sin(rating):
    return f"{{ any = [{', '.join([*SINS, f'{{ fake-sin = {rating} }}'])}] }}"
rf("digital-doppelganger", P, "karma = 7", ("Digital Doppelganger", 146), ("Digitaler Doppelgänger", 125), requires=with_sin(4))
# Treated as by Prejudiced people: -2 (Core p.140, GRW p.140).
rf("disgraced", P, "karma = 2", ("Disgraced", 146), ("In Ungnade", 126),
   extra=effects(dice(2, skill("intimidation"), "intimidating-criminals"),
                 dice(-2, skill("etiquette"), "dealing-with-upright-citizens")))
# They "had a SIN": no real one now, nor any records of it.
rf("erased", P, "karma = 8", ("Erased", 146), ("Gelöscht", 125),
   requires=without(*SINS, *qualities("records-on-file")), extra=effects(modify('"erased"', 1)))
# DE: the +2 of the nation holds outside the home sprawl (DE wins).
def by_fame(values):
    return f"{{ fame = {{ {', '.join(f'{id} = {n}' for id, n in values.items())} }} }}"
def famous(place, limits, dices):
    return limit(by_fame(limits), SOCIAL, place), dice(by_fame(dices), SOCIAL, place)
rf("fame", P, parts(fame={"local": 4, "national": 8, "megacorporate": 12, "global": 16}), ("Fame", 146), ("Berühmt", 123),
   requires=with_sin(3), extra=effects(
       *famous("famous-in-the-home-sprawl", {"local": 1, "national": 1, "megacorporate": 1}, {"local": 1, "national": 2, "megacorporate": 1}),
       *famous("famous-in-the-home-nation", {"national": 2, "megacorporate": 1}, {"national": 1, "megacorporate": 1}),
       *famous("famous-in-the-own-megacorporation", {"megacorporate": 2}, {"megacorporate": 2}),
       *famous("famous-worldwide", {"global": 3}, {"global": 3}),
       modify('"public-awareness"', by_fame({"local": 2, "national": 3, "megacorporate": 5, "global": 8})),
       modify('"salary-factor"', by_fame({"local": 2, "national": 4, "megacorporate": 6, "global": 10}))))
rf("friends-in-high-places", P, "karma = 8", ("Friends in High Places", 147), ("Hochgestellte Freunde", 126),
   extra=effects(modify('"high-contacts"', 4)))
# Street Cred raises the Social limit (ruling, user 2026-12-28). DE names the skills, EN "skills".
# "Electronic vision enhancements" rule out only what is implanted: with glasses it just doesn't help.
NATURAL_EYES = ['{ gear-of = "eyeware" }', *gear("bio/cats-eyes")]
rf("hawk-eye", P, "karma = 3", ("Hawk Eye", 147), ("Adlerauge", 123),
   extra=effects(dice(1, skill("perception"))), requires=without(*NATURAL_EYES, *qualities("night-blindness")))
rf("inspired", P, parts(skill={"artisan": 4, "performance": 4}), ("Inspired", 147), ("Inspiriert", 126),
   extra=effects(*(dice(f"{{ skill = {{ {id} = 1 }} }}", skill(id)) for id in ["artisan", "performance"]),
                 limit(2, SOCIAL, "among-fellow-artists")))
rf("jack-of-all-trades", P, "karma = 2", ("Jack of All Trades, Master of None", 147), ("Ein bisschen von Allem", 125),
   extra=effects('{ rank-discount = { skills = "all", from = 1, to = 5, karma = 1 } }',
                 '{ rank-discount = { skills = "all", from = 6, karma = -2 } }'))
rf("lightning-reflexes", P, "karma = 20", ("Lightning Reflexes", 148), ("Blitzreflexe", 124),
   extra=effects(modify('"lightning-reflexes"', 1), dice(1, '{ test = "defense" }')))
rf("linguist", P, "karma = 4", ("Linguist", 148), ("Sprachtalent", 128),
   extra=schooled("language", dice(1, '"language"'), '{ training = { of = "languages", percent = -50 } }'))
rf("made-man", P, "karma = 5", ("Made Man", 148), ("Mafiasoldat", 127),
   note="The syndicate as a free group contact comes with the contacts of Run Faster.")
rf("night-vision", P, "karma = 2", ("Night Vision", 148), ("Nachtsicht", 127),
   extra=effects('{ grant = { quality = "quality/low-light-vision" } }'),
   requires=without(*NATURAL_EYES, *qualities("night-blindness")))
rf("outdoorsman", P, "karma = 3", ("Outdoorsman", 148), ("Naturmensch", 127),
   extra=effects(*(dice(2, skill(id), "in-the-country-or-wilderness") for id in OUTDOORS),
                 *(dice(-1, skill(id), "in-urban-areas") for id in ["perception", "survival"])))
rf("overclocker", P, "karma = 5", ("Overclocker", 148), ("Übertakter", 129), extra=effects(modify('"overclocking"', 1)))
rf("perceptive", P, "ratings = [5, 10]", ("Perceptive", 148), ("Aufmerksamkeit", 123),
   extra=effects(*(dice("[1, 2]", pool) for pool in PERCEIVING)))
rf("perfect-time", P, "karma = 5", ("Perfect Time", 148), ("Innere Uhr", 126),
   extra=effects(dice(1, skill("performance"), "performing-to-a-rhythm")))
rf("poor-link", P, "karma = 8", ("Poor Link", 148), ("Schwache Verbindung", 128),
   extra=effects(dice(2, when="resisting-rituals")))
# "Corporate" without saying which: both kinds.
rf("privileged-family-name", P, "karma = 7", ("Privileged Family Name", 149), ("Angesehener Familienname", 123),
   requires='{ quality-option = { id = "quality/sinner-layered", options = ["national", "corporate-limited", "corporate"] } }')
# On the right of the table's slash: military and law enforcement.
RANKS = {"rank-1": 5, "rank-2": 10, "rank-3": 15, "force-1": 20, "force-2": 25, "force-3": 30}
rf("rank", P, parts(rank=RANKS), ("Rank", 86), ("Rang", 171),
   extra=effects(limit(f"{{ rank = {{ {', '.join(f'{id} = {id[-1]}' for id in RANKS)} }} }}", SOCIAL, "within-the-own-organization"),
                 limit("{ rank = { force-1 = 1, force-2 = 2, force-3 = 3 } }", SOCIAL, "with-the-public-under-the-authority")))
rf("restricted-gear", P, "karma = 10", ("Restricted Gear", 149), ("Spezialausrüstung", 128),
   extra='karma-max = 30\ncreation-karma-max = 10\nrepeatable = "per-detail"\n' + effects(modify('"restricted-gear"', 1)))
rf("school-of-hard-knocks", P, "karma = 4", ("School of Hard Knocks", 149), ("Die harte Schule des Lebens", 125),
   extra=schooled("street"))
rf("sense-of-direction", P, "karma = 3", ("Sense of Direction", 149), ("Orientierungssinn", 128),
   extra=effects(dice(1, skill("navigation"))))
rf("sensei", P, parts(teaches={"skill": 5, "group": 5}), ("Sensei", 149), ("Sensei", 128), requires="{ contact = 3 }")
# "Reputation" is Street Cred (ruling, user 2026-12-31).
rf("solid-legendary-rep", P, "ratings = [2, 4]", ("Solid/Legendary Rep", 149), ("Guter/Legendärer Ruf", 126),
   extra=effects(limit("[1, 2]", SOCIAL, "with-the-group-of-the-rep")))
rf("speed-reading", P, "karma = 2", ("Speed Reading", 149), ("Schnelllesen", 128))
# EN up to 3, DE up to 2 (DE wins).
rf("spike-resistance", P, "ratings = [10, 20]", ("Spike Resistance", 150), ("Biofeedback-Resistenz", 124),
   extra=effects(dice("[1, 2]", '{ test = "biofeedback-damage" }')))
rf("spirit-whisperer", P, "karma = 8", ("Spirit Whisperer", 150), ("Geisterflüsterer", 125),
   extra=effects(f"{{ opposed = {{ pool = {skill('summoning')}, by = 1 }} }}"))
rf("steely-eyed-wheelman", P, "karma = 2", ("Steely Eyed Wheelman", 150), ("Meisterfahrer", 127))
rf("technical-school-education", P, "karma = 4", ("Technical School Education", 150), ("Abschluss einer Berufsfachschule", 123),
   extra=schooled("professional"))
# Up to 4 boxes, at most 3 of them on one monitor.
TOUGHNESS = {f"physical-{p}-stun-{s}": (p, s) for n in range(1, 5) for p in range(n, -1, -1) for s in [n - p] if max(p, s) <= 3}
def boxes(monitor):
    return f"{{ boxes = {{ {', '.join(f'{id} = {n[monitor]}' for id, n in TOUGHNESS.items() if n[monitor])} }} }}"
rf("tough-as-nails", P, parts(boxes={id: 5 * sum(n) for id, n in TOUGHNESS.items()}), ("Tough as Nails", 150), ("Knallhart", 126),
   extra=effects(modify('"physical-monitor"', boxes(0)), modify('"stun-monitor"', boxes(1))))
rf("trustworthy", P, "karma = 15", ("Trustworthy", 151), ("Glaubwürdig", 126),
   extra=effects(*(dice(1, skill(id)) for id in ["etiquette", "leadership", "negotiation"]),
                 limit(2, SOCIAL, "being-trusted")))
def fund(lifestyle, nuyen, dice=0):
    return f'{{ lifestyle = "lifestyle/{lifestyle}", nuyen = {nuyen}{f", dice = {dice}" if dice else ""} }}'
FUNDS = {"middle": fund("middle", 500), "low-deal": fund("low", 2000, 3), "high": fund("high", 1000), "middle-deal": fund("middle", 3000, 6)}
rf("trust-fund", P, parts(fund={id: 5 * n for n, id in enumerate(FUNDS, 1)}), ("Trust Fund", 151), ("Treuhandfonds", 129),
   requires='{ quality-option = { id = "quality/sinner-layered", options = ["national", "corporate-limited", "corporate"] } }',
   extra=effects(f"{{ trust-fund = {{ {', '.join(f'{id} = {each}' for id, each in FUNDS.items())} }} }}"))
# Handling is a limit, as with Gearhead.
rf("vehicle-empathy", P, "karma = 7", ("Vehicle Empathy", 151), ("Fahrzeugempathie", 125),
   extra=effects(dice(1, '{ category = "vehicle" }', "steering-by-hand-or-cable"),
                 limit(1, '{ category = "vehicle" }', "steering-by-hand-or-cable")))
rf("water-sprite", P, "karma = 6", ("Water Sprite", 151), ("Wasserratte", 129),
   extra=effects(dice(2, skill("diving")), dice(2, skill("swimming"))))
rf("witness-my-hate", P, "karma = 7", ("Witness My Hate", 151), ("Spürt meinen Zorn", 129),
   requires=skill("spellcasting"))

CYBEREYES = '{ gear = "cyber/cybereyes" }'
rf("albinism", N, parts(eyes={"natural-eyes": (8, f"{{ not = {CYBEREYES} }}"), "cybereyes": (4, CYBEREYES)}),
   ("Albinism", 151), ("Albinismus", 129), requires=without(*qualities("night-blindness")),
   extra=effects(dice(-1, '"actions"', "in-weak-glare"), dice(-3, '"actions"', "in-moderate-glare")))
rf("amnesia", N, parts(loss={"surface-loss": 4, "neural-deletion": 8}), ("Amnesia", 152), ("Amnesie", 130))
rf("asthma", N, "karma = 8", ("Asthma", 152), ("Asthma", 130),
   extra=effects(dice(-1, when="physical-actions-while-wheezing"),
                 dice(-1, '"actions"', "from-2-boxes-of-fatigue"), dice(-1, '"actions"', "from-8-boxes-of-fatigue"),
                 *(limit(-1, SOCIAL, f"from-{boxes}-of-fatigue") for boxes in ["1-box", "2-boxes", "8-boxes"])))
rf("bi-polar", N, "karma = 7", ("Bi-Polar", 152), ("Manisch-Depressiv", 134),
   extra=effects(dice(1, '{ any-attribute = ["agility", "reaction"] }', "in-a-manic-phase"),
                 dice(-2, THINKING, "in-a-manic-phase"),
                 dice(-2, '{ any-attribute = ["agility", "reaction", "logic", "intuition"] }', "in-a-depressive-phase")))
rf("big-regret", N, "karma = 5", ("Big Regret", 153), ("Dunkles Geheimnis", 131),
   extra=effects(limit(-3, SOCIAL, "with-those-who-know-the-secret")))
# Blind Fire and Total Darkness are both -6 (Core p.175, GRW p.176). DE: 5 Karma for all who can have astral
# perception, so for every magic user.
rf("blind", N, parts(sight={"mundane": (15, f"{{ not = {MAGIC} }}"), "awakened": (5, MAGIC)}), ("Blind", 153), ("Blind", 131),
   requires=without(CYBEREYES, *qualities("night-blindness"), '{ quality-option = { id = "quality/reduced-sense", options = ["sight"] } }'),
   extra=effects(dice(-4, skill("perception"), "perceiving-with-several-senses"), dice(-3, '{ test = "surprise" }'),
                 dice("{ sight = { mundane = -6 } }", '{ category = "combat" }'),
                 dice("{ sight = { awakened = -6 } }", '{ category = "combat" }', "without-astral-perception"),
                 dice("{ sight = { awakened = -2 } }", '"actions"', "acting-physically-while-perceiving-astrally")))
rf("borrowed-time", N, "karma = 20", ("Borrowed Time", 153), ("Geborgte Zeit", 132))
rf("computer-illiterate", N, "karma = 7", ("Computer Illiterate", 153), ("Computer-Analphabet", 131),
   extra=effects(dice(-4, when="using-electronics")))
rf("creature-of-comfort", N, parts(lifestyle={"middle": 10, "high": 17, "luxury": 25}),
   ("Creature of Comfort", 153), ("Luxusgeschöpf", 134),
   extra=effects(*(dice(-1, pool, "below-the-usual-lifestyle")
                   for pool in [SOCIAL, '{ test = "stun-recovery" }', '{ test = "physical-recovery" }'])))
rf("day-job", N, "ratings = [5, 10, 15]", ("Day Job", 154), ("Fester Job", 132), requires=with_sin(4),
   extra=effects(modify('"salary"', [1000, 2500, 5000])))
rf("deaf", N, "karma = 15", ("Deaf", 154), ("Taub", 137),
   requires='{ not = { quality-option = { id = "quality/reduced-sense", options = ["hearing"] } } }',
   extra=effects(dice(-2, skill("perception"), "perceiving-with-several-senses"), dice(-3, '{ test = "surprise" }')))
rf("did-you-just-call-me-dumb", N, "karma = 3", ("Did You Just Call Me Dumb?", 154), ("Wie hast du mich genannt?", 137))
rf("dimmer-bulb", N, "ratings = [5, 10, 15]", ("Dimmer Bulb", 154), ("Keine große Leuchte", 133),
   extra=effects(dice("[-1, -2, -3]", THINKING)))
rf("driven", N, 'karma = 2\ndetails = ["destruction"]', ("Driven", 154), ("Getriebener", 133),
   extra=effects(dice(1, '{ attribute = "willpower" }', "pursuing-the-obsession")))
rf("emotional-attachment", N, "karma = 5", ("Emotional Attachment", 154), ("Lieblingsspielzeug", 133),
   extra=effects(dice(-1, when="without-the-favorite-item")))
# Its criminal SIN brings no Karma, so it can't be picked beside it.
rf("ex-con", N, "karma = 15", ("Ex-Con", 155), ("Ex-Knacki", 131),
   requires=f'{{ all = [{only_sin("ex-con")}, "legal-augmentations"] }}',
   extra=effects('{ grant = { quality = "quality/sinner-layered", detail = "prison", parts = { sin = "criminal" } } }'))
rf("flashbacks", N, parts(frequency={"every-other-run": 7, "every-session": 15}), ("Flashbacks", 155), ("Flashbacks", 132))
# One effect per attribute: each of them counts as 2 lower.
rf("hobo-with-a-shotgun", N, "karma = 10", ("Hobo with a Shotgun", 155), ("Penner mit Knarre", 135),
   extra=effects(*(dice(-2, f'{{ attribute = "{a}" }}', "above-squatter") for a in MENTAL)))
rf("hung-out-to-dry", N, "karma = 8", ("Hung Out to Dry", 155), ("Kalte Schulter", 133))
# EN: the Social limit is 1 lower for good, DE only with those who know (DE wins).
rf("illiterate", N, "karma = 5", ("Illiterate", 155), ("Analphabet", 130),
   extra=effects(limit(-1, SOCIAL, "with-those-who-know-of-the-illiteracy"), dice(-2, when="using-the-electronics-of-others"),
                 '{ cost = { skills = "reading", factor = 2 } }'))
# The nuyen besides the Karma of the quality.
rf("in-debt", N, f"ratings = {list(range(1, 16))}", ("In Debt", 156), ("Verschuldet", 137),
   extra=effects(modify('"borrowed-nuyen"', list(range(5000, 80000, 5000)))))
rf("incomplete-deprogramming", N, "karma = 10", ("Incomplete Deprogramming", 156), ("Unvollständige Deprogrammierung", 137))
rf("infirm", N, "ratings = [5, 10, 15, 20, 25]", ("Infirm", 156), ("Körperliche Schwäche", 133),
   extra=effects(*(modify(f'{{ attribute-max = "{a}" }}', [-1, -2, -3, -4, -5]) for a in PHYSICAL), modify('"frail"', 1)))
rf("liar", N, "karma = 7", ("Liar", 156), ("Lügner", 133), extra=effects(dice(-1, SOCIAL)))
# Not with anything else about the eyes; the vision of a metatype is no quality it has chosen.
rf("night-blindness", N, "karma = 6", ("Night Blindness", 156), ("Nachtblindheit", 134),
   requires=without(*gear("cyber/cybereyes", "cyber/low-light-vision", "bio/cats-eyes"),
                    *qualities("hawk-eye", "night-vision", "albinism", "blind", "cyclopean-eye", "underwater-vision"),
                    '{ quality-option = { id = "quality/reduced-sense", options = ["sight"] } }'))
rf("oblivious", N, "ratings = [6, 10]", ("Oblivious", 157), ("Unaufmerksamkeit", 137),
   extra=effects(*(dice(-2, pool) for pool in PERCEIVING),
                 *(f"{{ threshold = {{ pool = {pool}, by = [0, 1] }} }}" for pool in PERCEIVING)))
rf("pacifist", N, "ratings = [10, 15]", ("Pacifist", 157), ("Pazifist", 134),
   extra=effects(dice("[0, -1]", '{ attributes = "mental" }', "after-own-violence"),
                 dice("[0, -2]", '{ attributes = "mental" }', "after-killing-someone")))
rf("paranoia", N, "karma = 7", ("Paranoia", 157), ("Paranoia", 134),
   extra=effects(dice(-2, SOCIAL, "with-strangers-or-loose-contacts")))
rf("paraplegic", N, "karma = 10", ("Paraplegic", 157), ("Querschnittsgelähmt", 135),
   extra=effects(modify('"wheelchair"', 1), modify('"lifestyle-cost"', 10), modify('"vehicle-cost"', 5)))
rf("phobia", N, parts(frequency={"uncommon": 2, "common": 5}, severity={"mild": 3, "moderate": 5, "severe": 10}),
   ("Phobia", 157), ("Phobie", 135),
   extra=effects(dice("{ severity = { mild = -1, moderate = -3, severe = -6 } }", '"actions"', "facing-the-phobia")))
rf("pie-iesu-domine", N, "karma = 2", ("Pie Iesu Domine. Dona Eis Requiem.", 158), ("Flagellant", 132),
   extra=effects(modify('"high-pain-tolerance"', 1)))
# Each form is a quality of its own, once.
def poor_self_control(id, cost, en, de):
    rf(f"poor-self-control-{id}", N, cost, (f"Poor Self Control ({en})", 158), (f"Schlechte Selbstbeherrschung ({de})", 136))
poor_self_control("braggart", "karma = 5", "Braggart", "Aufschneider")
poor_self_control("combat-monster", "karma = 10", "Combat Monster", "Kampfmonster")
# Twice the threshold, and more for how much it touches.
poor_self_control("compulsive", parts(
    threshold={f"threshold-{n}": 2 * n for n in range(1, 5)},
    scope={"personal": 2, "public-single": 3, "public-broad": 4}), "Compulsive", "Zwanghaft")
poor_self_control("thrill-seeker", "karma = 4", "Thrill-Seeker", "Adrenalinjunkie")
poor_self_control("vindictive", "karma = 5", "Vindictive", "Rachsucht")
rf("records-on-file", N, f"ratings = {list(range(1, 11))}", ("Records on File", 158), ("Dossier", 131),
   requires=without(*qualities("erased")))
# EN up to 29, the sum of all six, DE up to 25 (DE wins).
rf("reduced-sense", N, parts(sense={"smell": 2, "taste": 2, "hearing": (5, without(*qualities("deaf"))),
                                      "sight": (5, without(*qualities("blind", "night-blindness"))), "astral-sight": 5, "touch": 10}) + "\nkarma-max = 25",
   ("Reduced Sense", 159), ("Schwacher Sinn", 136),
   extra='repeatable = "per-part"\n' + effects(
       *(dice(f"{{ sense = {{ {sense} = -2 }} }}", skill("perception"), f"noticing-by-{sense}")
         for sense in ["smell", "taste", "hearing", "sight", "touch"]),
       dice("{ sense = { astral-sight = -2 } }", skill("assensing"))))
rf("sensory-overload-syndrome", N, "karma = 15", ("Sensory Overload Syndrome", 159), ("Reizüberflutungs-Syndrom", 136))
rf("signature", N, "karma = 10", ("Signature", 159), ("Markenzeichen", 134))
rf("vendetta", N, "karma = 7", ("Vendetta", 159), ("Vendetta", 137))

# Notoriety per quality (see the header comment it writes).
NOTORIETY = {id: -1 for id in ["blandness", "first-impression", "lucky"]}
NOTORIETY |= {id: 1 for id in [
    "addiction", "bad-luck", "combat-paralysis", "elf-poser", "gremlins", "incompetent",
    "ork-poser", "scorched", "spirit-bane", "uncouth", "uneducated", "weak-immune-system",
]}
CRIMINAL_SIN = "{ sin = { criminal = 1 } }"
# A criminal VolksSIN is a criminal SIN as in SIN-Mensch (ADL p.148).
NOTORIETY |= {"bad-rep": 3, "sinner-layered": CRIMINAL_SIN, "volks-sin": CRIMINAL_SIN}

def with_notoriety(id, extra):
    if id not in NOTORIETY:
        return extra
    effect = f'{{ modify = {{ stat = "notoriety", by = {NOTORIETY[id]} }} }}'
    if not extra:
        return f"effects = [{effect}]"
    head, sep, body = extra.partition("effects = [")
    body = body.removesuffix("]").strip().rstrip(",")
    return head + "effects = [\n    " + body + ",\n    " + effect + ",\n]"

# Names of the karma parts and their options, and under `detail` of what the pick's free
# text names: id, en, de.
SEVERITY = [("severity", "Severity", "Schwere"), ("mild", "Mild", "Leicht"),
            ("moderate", "Moderate", "Mittel"), ("severe", "Severe", "Schwer")]
FURTHER_SPIRIT = ("choice", "Further spirit type", "Weitere Geisterart")
CHOICES = {
    "home-ground": [
        ("category", "Category", "Kategorie"),
        ("astral-acclimation", "Astral Acclimation", "Astrale Akklimatisierung"),
        ("you-know-a-guy", "You Know a Guy", "Gute Bekannte"),
        ("digital-turf", "Digital Turf", "Digitales Territorium"),
        ("the-transporter", "The Transporter", "Transporter"),
        ("on-the-lam", "On the Lam", "Unauffindbar"),
        ("street-politics", "Street Politics", "Straßenpolitik"),
        ("detail", "Place", "Ort")],
    "natural-immunity": [
        ("kind", "Kind", "Art"), ("natural", "Natural", "Natürlich"),
        ("synthetic", "Synthetic", "Synthetisch"),
        ("detail", "Toxin or disease", "Toxin oder Krankheit")],
    "resistance-to-pathogens-toxins": [
        ("resists", "Resists", "Gegen"), ("pathogens", "Pathogens", "Pathogene"),
        ("toxins", "Toxins", "Toxine"), ("both", "Both", "Beides")],
    "addiction": [*SEVERITY, ("burnout", "Burnout", "Ausgebrannt"),
                  ("detail", "Addicted to", "Süchtig nach")],
    "allergy": [
        ("prevalence", "Prevalence", "Häufigkeit"), ("uncommon", "Uncommon", "Selten"),
        ("common", "Common", "Häufig"), *SEVERITY, ("extreme", "Extreme", "Extrem"),
        ("detail", "Allergen", "Allergen"), ("pollutants", "Pollutants", "Schadstoffe"),
        ("sunlight", "Sunlight", "Sonnenlicht")],
    "dependents": [
        ("commitment", "Commitment", "Verpflichtung"),
        ("occasional-nuisance", "Occasional nuisance", "Gelegentlich lästig"),
        ("regular-inconvenience", "Regular inconvenience", "Regelmäßig störend"),
        ("close-family", "Close family", "Nahe Angehörige"),
        ("detail", "Person", "Person")],
    "prejudiced": [
        ("group", "Target group", "Zielgruppe"), ("common", "Common", "Weit verbreitet"),
        ("specific", "Specific", "Besondere"), ("degree", "Degree", "Intensität"),
        ("biased", "Biased", "Voreingenommen"), ("outspoken", "Outspoken", "Offen"),
        ("radical", "Radical", "Radikal"), ("detail", "Against", "Gegenüber")],
    "sinner-layered": [
        ("sin", "SIN", "SIN"), ("national", "National", "Staatlich"),
        ("criminal", "Criminal", "Kriminell"),
        ("corporate-limited", "Corporate limited", "Eingeschränkte Konzern-SIN"),
        ("corporate", "Corporate", "Konzernbürger"), ("detail", "Issuer", "Aussteller"),
        ("prison", "Local prison corporation", "Lokaler Gefängnisanbieter")],
    "volks-sin": [("sin", "SIN", "SIN"), ("normal", "Normal", "Normal"),
                  ("criminal", "Criminal", "Kriminell")],
    "code-of-honor": [
        ("code", "Code", "Kodex"), ("protected-group", "Protected group", "Geschützte Gruppe"),
        ("assassins-creed", "Assassin's Creed", "Credo des Assassinen"),
        ("warriors-code", "Warrior's Code", "Kriegerkodex"), *RF_CODES,
        ("detail", "Group", "Gruppe")],
    "distinctive-style": [("detail", "Style", "Stil"), ("glamour", "Glamour", "Feenglanz")],
    "scorched": [
        ("detail", "Effect", "Auswirkung"),
        ("short-term-memory", "Short-term memory loss", "Schaden am Kurzzeitgedächtnis"),
        ("long-term-memory", "Long-term memory loss", "Schaden am Langzeitgedächtnis"),
        ("blackout", "Blackout", "Blackout"), ("migraines", "Migraines", "Migräne"),
        ("paranoia", "Paranoia/Anxiety", "Paranoia/Angstneurose")],
    "social-stress": [("detail", "Trigger", "Auslöser")],
    "wanted": [("detail", "Reason", "Grund"), ("drake", "Being a drake", "Drake zu sein")],
    "alchemical-bomb-maker": [
        ("choice", "Trigger", "Auslöser"), ("command", "Command", "Befehl"),
        ("contact", "Contact", "Kontakt"), ("time", "Time", "Zeit")],
    "animal-familiar": [("detail", "Animal", "Tier")],
    "chain-breaker": [FURTHER_SPIRIT],
    "close-combat-mage": [
        ("choice", "Benefit", "Verbesserung"), ("radius", "Radius", "Radius"),
        ("penalty", "Dice pool penalty", "Würfelpoolmalus"),
        ("spared-area", "Area left out", "Ausgesparter Bereich")],
    "dark-ally": [("detail", "Spirit", "Geist")],
    "death-dealer": [
        ("choice", "Applies as", "Gilt als"), ("magician", "Magician", "Zauberer"),
        ("adept", "Adept", "Adept")],
    "dedicated-conjurer": [FURTHER_SPIRIT],
    "elemental-master": [("detail", "Element", "Element")],
    "elemental-focus": [("detail", "Element", "Element")],
    "illusionist": [
        ("choice", "Spell type", "Zauberart"), ("physical", "Physical", "Physisch"),
        ("mana", "Mana", "Mana")],
    "practice-practice-practice": [("detail", "Skill", "Fertigkeit")],
    "inspired": [("skill", "Skill", "Fertigkeit"), ("artisan", "Artisan", "Handwerk"), ("performance", "Performance", "Vorführung")],
    "black-market-pipeline": [("detail", "Contact and goods", "Connection und Warenkategorie")],
    "rank": [("rank", "Rank", "Rang"),
             ("rank-1", "Level 1, such as a manager", "Stufe 1, z. B. Manager"),
             ("rank-2", "Level 2, such as an area manager", "Stufe 2, z. B. Bereichsleiter"),
             ("rank-3", "Level 3, such as a regional manager", "Stufe 3, z. B. Regionalleiter"),
             ("force-1", "Military or police, level 1, such as a lieutenant", "Militär oder Polizei, Stufe 1, z. B. Leutnant"),
             ("force-2", "Military or police, level 2, such as a captain", "Militär oder Polizei, Stufe 2, z. B. Hauptmann"),
             ("force-3", "Military or police, level 3, such as a major", "Militär oder Polizei, Stufe 3, z. B. Major"),
             ("detail", "Organization", "Organisation")],
    "restricted-gear": [("detail", "Item", "Gegenstand")],
    "sensei": [("teaches", "Teaches", "Lehrt"), ("skill", "A skill", "Eine Fertigkeit"),
               ("group", "A skill group", "Eine Fertigkeitsgruppe"), ("detail", "Name", "Name")],
    "digital-doppelganger": [("detail", "SIN", "SIN")],
    "fame": [("fame", "Known", "Bekannt"), ("local", "Local", "Lokal"), ("national", "National", "National"),
             ("megacorporate", "Megacorporate", "Im Megakonzern"), ("global", "Global", "Weltweit"),
             ("detail", "Sprawl, nation, corporation", "Sprawl, Land, Konzern")],
    "trust-fund": [("fund", "Pays each month", "Zahlt jeden Monat"),
                   ("middle", "Middle lifestyle and 500¥", "Lebensstil Mittelschicht und 500 ¥"),
                   ("low-deal", "Low lifestyle and 2,000¥ + 3D6 × 100¥", "Lebensstil Unterschicht und 2.000 ¥ + 3W6 × 100 ¥"),
                   ("high", "High lifestyle and 1,000¥", "Lebensstil Oberschicht und 1.000 ¥"),
                   ("middle-deal", "Middle lifestyle and 3,000¥ + 6D6 × 100¥", "Lebensstil Mittelschicht und 3.000 ¥ + 6W6 × 100 ¥")],
    "day-job": [("detail", "Job", "Arbeit")],
    "made-man": [("detail", "Syndicate", "Syndikat")],
    "tough-as-nails": [("boxes", "More boxes", "Mehr Kästchen"),
                       *((id, ", ".join(f"{n} {name}" for n, name in zip(each, ("Physical", "Stun")) if n),
                          ", ".join(f"{n} {name}" for n, name in zip(each, ("Körperlich", "Geistig")) if n))
                         for id, each in TOUGHNESS.items())],
    "albinism": [("eyes", "Eyes", "Augen"), ("natural-eyes", "Natural eyes", "Natürliche Augen"),
                 ("cybereyes", "Cybereyes", "Cyberaugen")],
    "blind": [("sight", "Astral sight", "Astrale Wahrnehmung"), ("mundane", "Impossible", "Unmöglich"),
              ("awakened", "Possible", "Möglich")],
    "privileged-family-name": [("detail", "Home sprawl", "Heimatsprawl")],
    "solid-legendary-rep": [("detail", "Group", "Gruppe")],
    "amnesia": [("loss", "Loss", "Verlust"), ("surface-loss", "Surface loss", "Oberflächliche Gedächtnislücken"),
                ("neural-deletion", "Neural deletion", "Gedächtnislöschung")],
    "big-regret": [("detail", "Regret", "Geheimnis")],
    "creature-of-comfort": [("lifestyle", "Used to", "Gewöhnt an"), ("middle", "Middle", "Mittelschicht"),
                            ("high", "High", "Oberschicht"), ("luxury", "Luxury", "Luxus")],
    "driven": [("detail", "Obsession", "Besessenheit"),
               ("destruction", "Destroying something that matters", "Etwas Bedeutendes zerstören")],
    "emotional-attachment": [("detail", "Item", "Gegenstand")],
    "flashbacks": [("frequency", "Frequency", "Häufigkeit"), ("every-other-run", "About every other run", "Unregelmäßig"),
                   ("every-session", "Every game session", "Jede Spielsitzung"), ("detail", "Trigger", "Auslöser")],
    "phobia": [("frequency", "Frequency", "Häufigkeit"), ("uncommon", "Uncommon", "Selten"), ("common", "Common", "Häufig"),
               *SEVERITY, ("detail", "Trigger", "Auslöser")],
    "poor-self-control-compulsive": [
        ("threshold", "Composure threshold", "Schwellenwert der Selbstbeherrschung"),
        *((f"threshold-{n}", str(n), str(n)) for n in range(1, 5)), ("scope", "Concerns", "Betrifft"),
        ("personal", "Personal surroundings", "Eigene Umgebung"),
        ("public-single", "One thing in public", "Ein bestimmtes Merkmal in der Öffentlichkeit"),
        ("public-broad", "Something everywhere in public", "Ständig Vorkommendes in der Öffentlichkeit"),
        ("detail", "Compulsion", "Zwang")],
    "reduced-sense": [("sense", "Sense", "Sinn"), ("smell", "Smell", "Geruch"), ("taste", "Taste", "Geschmack"),
                      ("hearing", "Hearing", "Gehör"), ("sight", "Sight", "Gesichtssinn"),
                      ("astral-sight", "Astral sight", "Astrale Wahrnehmung"), ("touch", "Touch", "Tastsinn")],
    "signature": [("detail", "Calling card", "Erkennungszeichen")],
    "vendetta": [("detail", "Foe", "Erzfeind")],
}
TAKES_DETAIL = {id for id, names in CHOICES.items() if any(name[0] == "detail" for name in names)}
TAKES_DETAIL -= {"code-of-honor"}  # only with one of its options

# What no value shows, in our own words; line by line the same in German.
NOTES = {
    "low-light-vision": ["Partial Light and Dim Light count as Full Light"],
    "thermographic-vision": ["Visibility and light conditions count as one row better"],
    "analytical-mind": ["Solves such problems in half the time (rounded up)"],
    "astral-chameleon": ["The character's astral signatures last only half as long (rounded up)", "Others get -2 dice to assense them"],
    "blandness": ["Memory tests about details of the character have a threshold 1 higher", "In populated places others get -2 dice to shadow or find the character, or to ask around by looks; not by magic or in the Matrix", "Doesn't hold while the character stands out, such as by visible tattoos, scars or obvious cyberware"],
    "double-jointed": ["May squeeze into small, cramped spaces where others can't"],
    "gearhead": ["Lasts 1D6 minutes, and up to 1D6 more if wanted: for each of those the vehicle takes 1 box of damage, not resisted"],
    "human-looking": ["Passes for human in most situations; human NPCs react neutrally, even those biased against metahumans", "Metahuman NPCs prejudiced against humans may be hostile"],
    "juryrigger": ["What it achieves is only temporary"],
    "magic-resistance": ["Always on, against helpful spells such as Heal too; spells that need a voluntary subject fail"],
    "natural-immunity": ["One dose or exposure every 6 hours does nothing; any more in that time work as usual, but recovery takes half as long (rounded up)", "Can still infect others with the disease"],
    "spirit-affinity": ["These spirits may be reluctant to attack the character; if forced to, they rather use nonlethal means"],
    "astral-beacon": ["The character's astral signatures last twice as long", "Others have a threshold 1 lower to assense them"],
    "bad-luck": ["Roll 1D6 when using Edge: on a 1 the point is spent, but does the exact opposite", "Strikes only once per game session; after that there is no roll"],
    "bad-rep": ["This Notoriety only goes away once its cause is resolved; only then can the quality be bought off"],
    "combat-paralysis": ["In the first Combat Turn the Initiative Score is halved (rounded down), in astral and Matrix combat too"],
    "dependents": ["Long-term projects take 50% longer too"],
    "elf-poser": ["Can pass for an elf and so avoid the Social modifiers for not being one", "An elf who finds out is likely to be hostile; prejudiced humans may see a traitor"],
    "gremlins": ["May need a test even for what a device would simply do", "Useless for sabotage: what the character tries to break this way works perfectly"],
    "incompetent": ["Gear gives no bonus on these skills, and even simple tasks may need a test"],
    "insomnia": ["Before resting to heal Stun damage: Intuition + Willpower (4) test; on a failure the rest takes twice as long, at level 2 it heals nothing", "After a failure no Edge comes back for 24 hours, else 1 point after 8 hours of sleep"],
    "loss-of-confidence": ["No Edge on tests with this skill"],
    "ork-poser": ["Can pass for an ork", "An ork who finds out is either hostile or asks for a hazing ritual; prejudiced humans and elves may see a traitor"],
    "scorched": ["On entering VR or slotting a BTL chip: Body + Willpower (4) test; on a failure the effect lasts 6 hours, after a glitch 24 hours", "If IC caused it: Composure (4) test to face such IC without panic", "Can be bought off only after medical treatment; another bad encounter brings it back"],
    "social-stress": ["More Social tests may be called for, above all when the trigger comes up"],
    "spirit-bane": ["These spirits harass the character and are reluctant to obey", "Ordered to attack, they go for the character first, always with lethal force"],
    "uncouth": ["May need a test in social situations that are no problem for others"],
    "uneducated": ["May need a test for everyday tasks that others take for granted"],
    "unsteady-hands": ["After a stressful encounter such as combat: Agility + Body (4) test; on a failure the episode lasts for the rest of the run"],
    "addiction": ["To buy it off: stay clean for as many weeks as the Addiction Rating, then pass an Addiction Test"],
    "dead-sin": ["Comes with a fake SIN and four fake licenses, all with Rating 3", "Counts as dead; a scanner exposes this SIN on a tie too", "Once it is exposed, the quality has to be bought off at once, with Karma debt if need be"],
    "special-modifications": ["They work only for the owner; another weapon of the same model can replace a lost one after a month of work and its lifestyle costs"],
    "sensitive-system": ["Magic users and technomancers: if a Body + Willpower (4) test before Drain or Fading fails, its value rises by 2"],
    "sinner-layered": ["Has a real SIN and has to broadcast it by law"],
    "distinctive-style": ["Others get +2 dice to identify, trace or find the character or to learn about them by legwork", "Memory tests about the character have a threshold 1 lower, at least 1"],
    "nocturnal": ["In daylight hours the Mental attributes are 1 lower: this also lowers Initiative by 1 and the Mental and Social limits that go by them"],
    "poor-self-control-vindictive": ["Pays back every slight at once unless a Composure (2) test succeeds; even then the offender goes on the hit list"],
    "prehensile-tail": ["The tail picks up and holds things with half the natural Strength (rounded down) and can carry the character's whole weight; it gives no extra attack", "Clothing has to leave room for it"],
    "striking-skin-pigmentation": ["Others get +2 dice to search for, identify or find the character, in the Matrix too"],
    "symbiosis": ["Attunement test every month in the main home; once it succeeds the character is attuned to everything within Essence × 100 meters", "The bond ends only when the test succeeds in a new home, after a full month there"],
    "underwater-vision": ["Sees under water as well as with diving goggles or a mask"],
    "unusual-hair": ["Others get +1 die to search for, identify or find the character, in the Matrix too"],
    "weak-immune-system": ["Diseases have +2 Power on every Resistance test"],
    "volks-sin": ["A real national SIN, valid only in Berlin and recognized by the ADL", "Taxes: 10% of the gross income", "Comes with a free VolksKOMM"],
    "artisans-way": ["Adept Centering also offsets dice pool penalties on tests with Vehicle and Technical skills"],
    "artists-way": ["Adept Centering also offsets dice pool penalties on tests for an artistic performance or to create a work of art with Artisan"],
    "athletes-way": ["Adept Centering for skills of the Athletics group: the initiate grade counts as 1 higher"],
    "burnouts-way": ["Only for implants the adept got after burning out (at creation: all), and only their Essence cost, not their price", "Lost once Magic has been raised by 2 points; the implants keep the Essence they cost", "Implants must have cost at least 2 points of Magic before; in play it costs no Karma"],
    "magicians-way": ["Open to every metamagic whose requirements are met, even those not meant for adepts"],
    "speakers-way": ["+1 die when using the metamagics Flexible Signature and Masking"],
    "spirit-champion": ["Binding takes only Force × 20 drams of reagents"],
    "spirit-pariah": ["Summoning takes Force × 5 drams of reagents, besides those for the limit; without them it fails", "Binding takes Force × 30 drams of reagents"],
    "barrens-rat": ["For items hidden on the body or under clothing, at most Agility / 2 (rounded up) at the same time"],
    "elemental-focus": ["Drain from these spells is damage of the element and may bring its secondary effects"],
    "practice-practice-practice": ["Limit +1 when using the skill, which can't be a Combat skill"],
    "code-of-honor-avenging-angel": ["Kills on purpose, and takes contracts to kill, only where the character thinks the target deserves it"],
    "impassive": ["Social limit -1, except with Intimidation"],
    "hair-trigger": ["Switches to hot-sim as a Free Action, or to cold-sim with the echo for it", "With a control rig, as an implant or echo: jumps into a drone as a Simple Action, as if already in VR"],
    "hi-rez": ["Once per Combat Turn: Matrix Perception as a Free Action to look for hidden icons"],
    "instinctive-hack": ["Unless surprised, one action before the first Initiative of a fight, in the Matrix or outside: Brute Force, Data Spike, Hack on the Fly or Matrix Perception", "If several characters have this quality, the highest Edge goes first, then Reaction, then Intuition, then a coin toss"],
    "prototype-materials": ["Allows Special Modifications at level 3"],
    "shoot-first": ["After a successful Surprise test: its net hits are added to the Initiative Score, only for the first Combat Turn", "A later Surprise test in the same fight counts from the next Initiative Pass on"],
    "elemental-attunement": ["Elemental Body: at the start of the Combat Turn after it is activated 1 box of Drain, not resisted, in place of the usual Drain; Physical or Stun, as the adept likes each time"],
    "resonant-discordance": ["Can use the Matrix in cold-sim and keeps the +2 dice on Matrix actions there", "In hot-sim +2 dice to compile, decompile and thread complex forms"],
    "quadriplegic": ["Every Physical attribute but Body is 0, and nothing can improve it", "Doesn't move, except with a device or vehicle, at its speed", "Needs help with the simplest tasks"],
    "arcology-fever": ["If the test fails and the character stays there: Composure (2) test; on a failure attacks people or things nearby or their own body", "Both tests may come up again if it lasts longer or happens again soon"],
    "drake": ["Can shift into a dracoform and has at least Magic 1; if Magic ever falls to 0, all of this is lost", "Every dracoform has Elemental Attack (Fire), Hardened Armor 2 and Hardened Mystic Armor 2, and more by its type", "Part of the Karma may be owed at creation, but no shifting until it is paid"],
    "latent-dracomorphosis": ["The gamemaster decides when the character becomes a drake, and which kind", "Magic then rises to at least 1, Resonance is lost and 140 Karma is due, if need be out of later rewards", "With less than 1 Essence at that moment the chance is gone"],
    "wanted": ["There is a bounty of at least 25,000¥ on the character, who often meets bounty hunters and blackmailers", "Once the bounty no longer holds, the quality has to be bought off"],
    "arcane-arrester-1": ["Also against spells the character casts on themself"],
    "arcane-arrester-2": ["Also against spells the character casts on themself"],
    "elongated-limbs": ["Armor not made for this body loses 10% of its rating (rounded up)"],
    "glamour": ["Intelligent beings react with wonder, respect and friendliness, as long as the character isn't hostile to them"],
    "neoteny": ["Is easily taken for a child, which may make Social tests easier or harder"],
    "ogre-stomach": ["Digests what others can't, such as raw meat and grass"],
    "photometabolism": ["Sunlight replaces part of the food, never all of it"],
    "shiva-arms": ["Holds and carries twice as many items, but still has only one main hand; more with Ambidextrous, taken again for each", "The extra hands can join in Multiple Attacks, with the dice pool split as usual"],
    "adept-healer": ["Empathic Healing: each hit heals 3 boxes of damage and costs the adept 2"],
    "alchemical-armorer": ["Brings the spell Alter Ballistics for free"],
    "alchemical-bomb-maker": ["Preparations with an area in line of sight: +2 damage or +10 meters radius for each +1 Drain", "The chosen type of trigger causes 1 less Drain (at least 0); it can't be changed later"],
    "animal-familiar": ["Bonds with one mundane animal as by the ritual Attune [Animal], until one of them dies; for a new familiar the quality has to be bought again", "Shares emotions with the animal and commands it by thought; no other senses are shared", "Knows where the animal is within Magic × 50 meters", "The Beast's Way costs adepts with a familiar 3 Karma less"],
    "arcane-bodyguard": ["Twice as many spell defense dice, but at most a third of them (rounded up) for oneself, even with no one else to protect", "Protects twice as many people at the same time"],
    "arcane-improviser": ["Once a week, for 1 point of Edge: casts any spell the character hasn't learned, as a Complex Action but with the Drain of Reckless Spellcasting"],
    "archivist": ["For every 2 Academic knowledge skills on magical studies at 4 or higher, Magic counts as 1 higher to tell whether Drain is Stun or Physical"],
    "astral-bouncer": ["Assensing a living being: every 2 hits also reveal one of these: all positive qualities, all negative qualities, the Physical attributes, the Mental attributes, the initiate grade, a metamagic, an adept power or Edge"],
    "astral-infiltrator": ["An astral barrier the character gets through loses Force equal to the initiate grade, only once per barrier", "At Force 0 it is destroyed and its maker knows; the character may leave it at Force 1 instead"],
    "barehanded-adept": ["Can learn touch spells at the usual cost, up to Magic / 2 (rounded up), and casts them with Unarmed Combat + Magic [Force]", "Any bare skin will do, touching the target or its clothing", "Force at most Magic / 3 (rounded up); twice the Drain, resisted with Body + Willpower"],
    "blood-necromancer": ["Can bring back someone whose overflow is full, within their Essence - 1 minutes (rounded up)", "The revived loses 1 point of Essence per minute they were dead; if that leaves none, it is impossible", "Then both the revived and the character: Composure (4) test; on a failure a negative quality for each missing hit. Critters: threshold 2 with Sapience, else 1"],
    "chain-breaker": ["Can summon two more types of spirit, besides those of the tradition", "The first point of Astral Reputation takes twice the Spirit Index, each later one only 10", "When a mage binds a spirit nearby: Composure (2) test; on a failure attacks them with words or fists, teammates too", "From Astral Reputation 3 on the extra spirits are lost and this counts as a negative quality, until atoned for or bought off for twice its cost", "Ranks bought in the skill before stay as a Knowledge skill"],
    "chakra-interrupter": ["Melee hits with Nerve Strike, or called shots to an arm or leg, also lower the target's Magic by 1 per 2 net hits, for as many Combat Turns as the character's Unarmed Combat rating", "Only against a target assensed before with at least 2 net hits"],
    "charlatan": ["While performing a mundane illusion, the rating in Performance or Palming is added to Spellcasting for the threshold to notice the character's spells", "Who watches gets that rating as a penalty to assense the character, their spells and magical gear, during the show and for Charisma minutes after"],
    "chosen-follower": ["At each solstice and equinox the mentor spirit grants one kind of help, each kind only once a year:", "Learning: two spells or rituals, a magical active skill from 1 to 3, or an Academic knowledge skill on magic from 1 to 4", "Training: half the time for a magical active skill, skill group or specialization, or for Magic", "Crafting one focus or sealing one ritual: glitches are ignored, critical glitches count as glitches", "Ally spirit formula: threshold only Force × 3"],
    "close-combat-mage": ["Improves Spell Shaping, in another way with each level"],
    "dark-ally": ["Can bind this kind of spirit after calling it with its Calling ritual, which has to be learned as usual; Force at most Magic", "It counts toward the limit of bound spirits, and its services are only for Manipulation spells", "It resists being bound with the quality Restless"],
    "dedicated-conjurer": ["Can summon and bind one more type of spirit for every 2 full ranks in Summoning, besides those of the tradition", "With Conjuring skills, Magic counts as 1 higher to tell whether Drain is Stun or Physical", "Ranks bought in the skill before stay as a Knowledge skill"],
    "dedicated-spellslinger": ["Learning a new spell costs 1 Karma less", "Each time Spellcasting is raised: a new spell for free; a new specialization brings one too, which has to fit it", "Ranks bought in these skills before stay as Knowledge skills"],
    "dual-natured-defender": ["Can stop perceiving astrally as a Free Action, for up to Magic minutes in 24 hours; every minute beyond costs 1 point of Magic for good", "Meanwhile -2 dice on everything and no powers, but others get -2 dice to perceive the character astrally", "Once unconscious, the character is back on the astral plane at once"],
    "durable-preparations": ["Preparations keep their full potency for potency × 3 hours instead of × 2"],
    "elemental-master": ["Damage from this element is halved (rounded up) before it is resisted, for the character and the gear they wear", "Immune to its secondary effects"],
    "flesh-sculpter": ["Shapechange and [Critter] Form: per level, the animal's Body may be 2 further above or below what the spell allows, on oneself and on voluntary subjects"],
    "healer": ["Each net hit used for it makes a Health spell permanent 2 Combat Turns sooner instead of 1", "Dice pool penalties of Health spells for the patient's lowered Essence are halved (rounded down)"],
    "illusionist": ["Sustains one Illusion spell per level without penalty; each level is for either Physical or Mana spells, chosen when it is bought", "Not while sustaining any spell with a Force above Magic"],
    "mage-hunter": ["Combat spells: up to -2 dice per level on the target's spell defense, for +1 Drain per level used"],
    "missile-deflector": ["Counterstrike as an Interrupt Action: throws an object just caught with Missile Parry at once, at any target within normal throwing range"],
    "mystic-foreman": ["Shape [Material]: the material's Object Resistance test gets the spell's Force as a dice pool penalty", "Shape [Material] lowers the Structure of reinforced material by Force × 2 per Combat Turn instead of Force"],
    "mystic-pitcher": ["Fling: range modifiers count as one category better, on top of other such bonuses; or it uses the ranges of aerodynamic grenades instead", "Called shots with Fling have a penalty 1 lower"],
    "pacifist-adept": ["With Pacifist for 10 Karma: attacks for Physical damage within Magic meters have a limit 2 lower; +1 die and limit +1 on opposed Social tests and Knowledge tests to avoid violence; attacks by or on the character glitch with one 1 fewer", "With Pacifist for 15 Karma: attacks for any damage within Magic × 2 meters have a limit 4 lower; +3 dice and limit +3 on those tests; attacks by or on the character glitch with three 1s fewer", "Holds for attackers without Essence too, but not for attacks on targets without Essence"],
    "potion-maker": ["Basic triggers add no Drain if the preparation's lynchpin is a liquid with an ingredient that fits the spell, one for each of its elements", "Unless the trigger is a timer, all of the liquid has to be drunk by or poured over the target first"],
    "practiced-alchemist": ["Preparations keep their full potency twice as long", "Preparations get 1 + initiate grade more dice when triggered"],
    "puppet-master": ["Sustains one Mental Manipulation spell per level without penalty", "Not while sustaining any spell with a Force above Magic"],
    "reckless-spell-master": ["Once a day per level: Reckless Spellcasting without its extra Drain", "Comes back only after eight hours of uninterrupted rest"],
    "renaissance-ritualist": ["As leader of a ritual: up to Magic + initiate grade participants may be of other traditions without penalty"],
    "revenant-adept": ["Up to four times a year: the power Regeneration, until all injuries are healed", "Then not again before the next solstice or equinox, and at least 30 days"],
    "shock-mage": ["Combat spells that do damage also lower the target's Initiative Score by half the net hits (rounded up), on top of other effects that lower it"],
    "skinwalker": ["[Critter] Form on oneself: per level, the animal's Body may be 6 higher or lower than one's own, given its skin or pelt"],
    "spectral-warden": ["Summons spirits only as part of binding them; they get an optional power for every 2 full points of Force instead of 3", "Can use Binding instead of Ritual Spellcasting for Minion rituals", "The ritual Atonement costs twice the Karma to get rid of Astral Reputation", "Ranks bought in the skill before stay as a Knowledge skill"],
    "spell-jammer": ["Complex Action: Counterspelling + Magic [Astral] against Spellcasting + Magic [Astral] of up to Magic / 2 targets (rounded up) in sight; net hits are their penalty on Spellcasting tests, for as many Combat Turns"],
    "spirit-hunter": ["A spirit can't use its powers for 2 Combat Turns per level after the character removes a service by Banishing or damages it in astral combat or with Killing Hands"],
    "spiritual-lodge": ["Creates a magical lodge by meditation, without materials: +1 Force per hour, radius Force in meters", "Magicians of the same tradition who all have this quality add 1 Force per hour each; at most twice the highest Magic among them", "Active once the meditation ends, until the next sunrise or sunset; it has no physical form"],
    "spiritual-pilgrim": ["Gets used to 1 point of background count every three days instead of every week"],
    "sprawl-tamer": ["Critters can learn up to Logic × 2 tricks from the character, domesticated ones Logic × 3", "Critters resist being dominated with only Willpower × 2", "Any training of critters has a threshold 1 lower"],
    "stalwart-ally": ["Once a day either the character or the ally spirit gives the other 1 point of Edge, which lasts until the next sunrise or sunset", "Once a day, as a Complex Action, one adds their Magic or Force as dice to a Drain Resistance test of the other in the same Combat Turn"],
    "taboo-transformer": ["Can cast Shapechange and [Critter] Form on involuntary targets: Spellcasting + Magic [Force] against Body (+ Counterspelling), with a Force of at least the target's Body", "Each net hit lowers the animal's Physical attributes by 1 (at least 1); the target keeps its Mental attributes"],
    "vexcraft": ["Suppress Focus, in line of sight: Disenchanting + Magic [Astral] against the focus's Force + its owner's Magic; the focus is off for net hits Combat Turns", "Grounding Focus, needs Disenchanting 10: the same test; the owner takes Force + net hits as Stun damage, not resisted, or Physical for 1 point of Edge. Works on fetishes too (Force 0) and destroys them", "Drain: the hits of the other side, Physical if the Force is above Magic; impossible above twice Magic"],
    "worship-leader": ["As leader of a ritual: +1 die and limit +1 on its spells and its sealing for every 60 / Charisma mundane participants who believe in the tradition, at most the rating in Ritual Spellcasting"],
    "adrenaline-surge": ["Unless surprised: goes first in the first Initiative Pass of a fight, whatever the Initiative Score", "Several with this quality, or who seize the initiative with Edge, go in order of their Initiative Scores"],
    "black-market-pipeline": ["What the contact sells of these goods is 10% cheaper, with +2 dice on the Availability Test", "The contact buys them for Loyalty × 7% of their value instead of 5%"],
    "restricted-gear": ["Taken in play: one item of Availability up to 18 with a single call, for 30% more"],
    "sensei": ["Teaches for free: a skill with rating 13 and 10 dice [7], a skill group with rating 12 and 12 dice [8]", "Each hit on the test takes a day off the training time", "Is a contact of Connection 3 or higher"],
    "in-debt": ["Owes one and a half times the nuyen borrowed, and 10% more every month", "A missed payment, at least the 10%: 1 box of Physical damage for every 20,000¥ owed, not resisted, and it doesn't heal until the character pays", "Buying it off takes the Karma and the money; with the money alone, other negative qualities of at least the same Karma replace it", "The creditors ask for cheap work and favors"],
    "common-sense": ["Up to Edge times per game session the gamemaster has to warn of a foolish idea"],
    "daredevil": ["An exceptionally daring action gives back 2 points of Edge instead of 1"],
    "made-man": ["The syndicate buys stolen goods for 30% of their value", "It sells stolen and restricted goods 10% cheaper, with +1 die on the Availability Test", "Takes about 20 hours of work for the syndicate a week"],
    "perfect-time": ["Always knows the time to the minute, unless isolated for long, unconscious, or misled by drugs, chips or a long stay in the Matrix", "One more Free Action in every Action Phase"],
    "poor-link": ["Others get -2 dice to seal a ritual aimed at the character, a helpful one too"],
    "privileged-family-name": ["In the home sprawl the name settles minor offenses, such as carrying a weapon or driving without a license", "Minor NPCs there get -2 dice on tests with Social skills against the character", "Is easy to identify for people who don't care about the name"],
    "sense-of-direction": ["Always knows where north is and, while alert, how far they have come, to within a few meters", "With Survival 1 or more: always finds their own way back"],
    "solid-legendary-rep": ["The group forgives a lot: it takes misdeeds for a misunderstanding"],
    "speed-reading": ["Reads a page in about 5 seconds, 800 pages in an hour, and gets the gist; remembers it all only with Photographic Memory", "Finding something specific in it: Logic + Intuition Extended Test"],
    "spirit-whisperer": ["A spirit that is summoned successfully has 1 more Force than chosen; everything else goes by the chosen Force", "These spirits are oddly curious about the character's past and won't say why"],
    "steely-eyed-wheelman": ["Terrain modifiers on Vehicle tests are 1 lower (at least 0)"],
    "water-sprite": ["Also to hold one's breath and tread water"],
    "witness-my-hate": ["Direct Combat spells against a single target: +2 damage and +2 Drain"],
    "asthma": ["Has to resist Fatigue damage twice as often", "From 4 boxes of Fatigue damage on, resists more of it with Willpower alone"],
    "bi-polar": ["The gamemaster rolls 1D6 at least once a day: 1-2 depressive, 3-4 manic, 5-6 stable", "Medication keeps the character stable: 500¥ a month with a prescription and a SIN, or 100¥ a day on the street; 12 hours without it bring the roll back"],
    "big-regret": ["Can be bought off only once it is public: then Notoriety +1, and no Karma for anything else until it is bought off"],
    "borrowed-time": ["The gamemaster secretly rolls 3D6 each game session: on three of a kind the character dies at a dramatic moment of it", "Can't be bought off; only when that moment comes, burning all Edge saves the character and ends the quality"],
    "illiterate": ["At creation, no knowledge skill that needs even a little reading", "Others, an agent or software on the commlink can read to the character"],
    "computer-illiterate": ["Under stress, may need a test even for what others simply do"],
    "deaf": ["Perception tests by hearing alone always fail"],
    "hawk-eye": ["In ranged combat, range counts as one row better for the environmental modifiers", "Only with the natural eyes, not through electronic vision enhancement; once they are augmented or replaced, the quality is lost without its Karma"],
    "lightning-reflexes": ["With anything else that gives Initiative Dice, by technology, drugs or magic, only that counts"],
    "night-vision": ["Blinding glare on a clear day, moderate glare under a light overcast; sunglasses help as usual", "Once the eyes are augmented or replaced, the quality is lost without its Karma"],
    "overclocker": ["The point can be moved to another attribute whenever the cyberdeck is reconfigured"],
    "vehicle-empathy": ["Only Handling and tests with Pilot skills, not Speed or Gunnery"],
    "albinism": ["In sunlight this is weak or moderate glare, and any other glare counts as one row worse; sunglasses and flare compensation help as usual", "Sunburn: Resistance tests twice as often", "Whoever gets cybereyes in play has to pay the difference as soon as possible, and nothing else before"],
    "blind": ["Perception tests by sight alone always fail", "In combat it counts as blind fire or total darkness, in place of other modifiers for light and visibility; Gunnery by hand too", "No cybereyes: the nerves are the cause"],
    "infirm": ["No maximum falls below 1", "This holds for magic, implants and anything else"],
    "night-blindness": ["Modifiers for darkness and glare count as one row worse, except in full light without glare", "Has to be bought off before cyberware or bioware can correct it"],
    "paraplegic": ["Tasks that need the legs are impossible; stairs and curbs can be obstacles", "Has no effect in astral space and the Matrix", "Once the paralysis is healed, the quality has to be bought off"],
    "did-you-just-call-me-dumb": ["Every glitch on a test with a Social skill is a critical glitch"],
    "driven": ["At a clue or chance to get closer to it: Willpower + Logic (4) test; on a failure drops everything and pursues it at any price", "While pursuing it, Willpower is 1 higher, for the limits that go by it too"],
    "emotional-attachment": ["Always uses this item, even when there is a better one, and risks everything to get it back", "Once it is gone for good: buy off the quality at once, or take the penalty for six months, after which it goes to the replacement"],
    "flashbacks": ["On meeting the trigger: Composure (5) test; on a failure incapacitated for 5 - hits Combat Turns"],
    "hobo-with-a-shotgun": ["Won't stay anywhere better than Squatter", "If forced to, the Mental attributes are 2 lower until a day in a Squatter or Street lifestyle: this also lowers Initiative by 2 and the Mental and Social limits that go by them"],
    "hung-out-to-dry": ["Contacts don't answer and new ones withdraw, for a reason only the gamemaster knows; those of teammates who ask around may go silent too", "Once it is resolved: buy off the quality or replace it with others of at least the same Karma"],
    "incomplete-deprogramming": ["Under stress, such as an interrogation, combat or an injury: Composure (4) test; on a failure the cover identity takes over for 1D6 minutes or as long as the gamemaster likes", "Meanwhile the character is a harmless citizen without the runner's memories and skills; new stress brings a new test"],
    "liar": ["In every conversation the gamemaster rolls 1D6: on a 1 the other believes nothing and breaks it off; with someone who has lost trust before, on a 1 or 2", "The third time: Notoriety +1 and, for a contact, Loyalty -1; at 0 the contact is lost"],
    "pacifist": ["For 10 Karma: violence only in self-defense, once the character, the team or innocents have been attacked, nonlethal attacks too; no wetwork", "For 15 Karma: no violence whatever happens; after it, a penalty until a Charisma + Willpower (20, 1 day) Extended Test succeeds; after 7 days without success it ends, but Willpower or Charisma, the higher one, loses 1 point for good", "For 15 Karma, after killing someone, or believing so: the interval is 1 week, and the Mental limit is 1 lower for good"],
    "paranoia": ["Never tells anyone where they live, and moves every few months"],
    "pie-iesu-domine": ["Starts each day with 1 box of Physical damage; once it is healed, inflicts it anew as soon as possible"],
    "poor-self-control-braggart": ["Has to top any success of others, by lying if need be, unless a Composure (3) test succeeds"],
    "poor-self-control-combat-monster": ["Fights on until all opponents are out, unless a Composure (3) test succeeds to break off"],
    "poor-self-control-compulsive": ["Has to give in to the compulsion, unless a Composure test against the chosen threshold succeeds"],
    "poor-self-control-thrill-seeker": ["Always picks the most dangerous option, unless a Composure (2) test succeeds", "The rush gives Initiative Score +1 for 5 Combat Turns"],
    "digital-doppelganger": ["Matrix Searches for the character by this SIN have a threshold 2 higher", "Goes with this one SIN: a real one, or a fake one of Rating 4 or more"],
    "erased": ["Matrix searches about the character find nothing, only word of mouth does", "Can use no fake SIN, nor its licenses, for longer than three months", "After a month of a High lifestyle or better, at least a month of a Low one or worse; otherwise the character can be found by the Matrix again and may gain Public Awareness"],
    "fame": ["The dice only help to win someone over who knows of the fame", "Recognized with Intuition + Logic: (2), but (1) in the home sprawl from National on and in the character's own megacorporation; global fame also with any rank in a fitting Knowledge skill", "National: at least 4 ranks in the native language of the country", "Disguised: an Opposed Test, Disguise + Intuition [Mental] sets the threshold for Perception + Intuition [Mental]", "With a Day Job, 10% more hours from National on, 25% with Global"],
    "trust-fund": ["The lifestyle can't be paid from elsewhere, and nobody else can live there for long", "At the gamemaster's discretion the trustee holds the money back when the character is caught breaking the law"],
    "day-job": ["Hours a week: 10 / 20 / 40", "Neglected for a run: first a warning, the next time the job is lost, with 2 Street Cred and a month's salary", "With a fake SIN: once it is burned or tied to a crime, the police step in and the job is lost until that is cleared up"],
    "ex-con": ["The police and the prison corporation have a full file on the character, down to a material link", "Parole: reports twice a week by the Matrix and once in person; the parole officer can visit at any time", "Corporate contacts need Loyalty 4 or more, those in law enforcement 5 or more", "Once the parole is over or a new life begins: buy off the quality, or replace it with others worth as much"],
    "records-on-file": ["Per level one of the Big Ten has up-to-date records of the character: its agents get +2 dice to identify the character by them, and to find the character where the security rating is C or better"],
    "reduced-sense": ["Holds for every test with this sense; several reduced senses add up when a test takes them all", "If the sense is repaired, the quality has to be bought off at the same time"],
    "sensory-overload-syndrome": ["Among many AROs, or when using sensory enhancement: Willpower + Edge (4) test; on a failure a seizure for 5 - hits minutes", "Turning off the enhancements or the commlink, or running it silent, may avoid it"],
    "signature": ["Has to leave the calling card at every job: others get Street Cred + Public Awareness as extra dice to recognize the character's work or track them"],
    "vendetta": ["On meeting the foe: Composure (3) test; on a failure seeks a violent confrontation at once", "Once the foe is out of the way: buy off the quality, or a new foe takes over"],
}
NOTES_DE = {
    "low-light-vision": ["Teilbeleuchtung und Schwache Beleuchtung gelten als Gute Beleuchtung"],
    "thermographic-vision": ["Sichtverhältnisse und Beleuchtung gelten als 1 Kategorie besser"],
    "analytical-mind": ["Löst solche Aufgaben in der halben Zeit (aufgerundet)"],
    "astral-chameleon": ["Astrale Signaturen des Charakters halten nur halb so lange (aufgerundet)", "Andere erhalten -2 Würfel, um sie zu askennen"],
    "blandness": ["Erinnerungsproben zu Merkmalen des Charakters haben einen um 1 höheren Schwellenwert", "In belebter Umgebung erhalten andere -2 Würfel, um den Charakter zu verfolgen, zu finden oder sich nach seinem Aussehen durchzufragen; nicht mit Magie oder in der Matrix", "Gilt nicht, solange der Charakter auffällt, etwa durch sichtbare Tätowierungen, Narben oder offensichtliche Cyberware"],
    "double-jointed": ["Kann sich womöglich durch enge Öffnungen und in kleine Räume zwängen, wo andere scheitern"],
    "gearhead": ["Hält 1W6 Minuten, auf Wunsch bis zu 1W6 weitere: für jede davon erleidet das Fahrzeug 1 Kästchen Schaden ohne Widerstandsprobe"],
    "human-looking": ["Geht meist als Mensch durch; menschliche NSCs reagieren neutral, selbst mit Vorurteilen gegen Metamenschen", "Metamenschliche NSCs mit Vorurteilen gegen Menschen können feindselig sein"],
    "juryrigger": ["Was damit gelingt, hält nur vorübergehend"],
    "magic-resistance": ["Wirkt immer, auch gegen hilfreiche Zauber wie Heilen; Zauber, die ein Freiwilliges Ziel brauchen, schlagen fehl"],
    "natural-immunity": ["Eine Dosis oder Ansteckung alle 6 Stunden bleibt folgenlos; weitere in dieser Zeit wirken normal, aber die Genesung dauert nur halb so lange (aufgerundet)", "Kann andere trotzdem mit der Krankheit anstecken"],
    "spirit-affinity": ["Diese Geister greifen den Charakter womöglich nur widerwillig an; gezwungen nutzen sie eher nichttödliche Mittel"],
    "astral-beacon": ["Astrale Signaturen des Charakters halten doppelt so lange", "Andere haben einen um 1 niedrigeren Schwellenwert, um sie zu askennen"],
    "bad-luck": ["Beim Einsatz von Edge 1W6 würfeln: bei einer 1 ist der Punkt ausgegeben, bewirkt aber das genaue Gegenteil", "Tritt nur einmal pro Spielsitzung ein; danach wird nicht mehr gewürfelt"],
    "bad-rep": ["Dieser Schlechte Ruf verschwindet erst, wenn seine Ursache beseitigt ist; erst dann lässt sich der Nachteil abkaufen"],
    "combat-paralysis": ["In der ersten Kampfrunde wird das Initiativeergebnis halbiert (abgerundet), auch im Astral- und Matrixkampf"],
    "dependents": ["Auch Langzeitprojekte dauern 50 % länger"],
    "elf-poser": ["Kann als Elf durchgehen und so Soziale Modifikatoren für Nicht-Elfen umgehen", "Ein Elf, der es herausfindet, wird wahrscheinlich feindselig; Menschen mit Vorurteilen sehen womöglich einen Verräter"],
    "gremlins": ["Braucht womöglich selbst dann eine Probe, wenn ein Gerät sonst einfach funktioniert", "Taugt nicht zur Sabotage: was der Charakter so zerstören will, funktioniert einwandfrei"],
    "incompetent": ["Ausrüstung gibt keinen Bonus auf diese Fertigkeiten, und selbst einfache Aufgaben können eine Probe erfordern"],
    "insomnia": ["Vor einer Ruhephase zur Genesung von Geistigem Schaden: Probe auf Intuition + Willenskraft (4); misslingt sie, dauert die Genesung doppelt so lange, auf Stufe 2 heilt nichts", "Nach einem Misslingen kehrt 24 Stunden lang kein Edge zurück, sonst 1 Punkt nach 8 Stunden Schlaf"],
    "loss-of-confidence": ["Kein Edge bei Proben mit dieser Fertigkeit"],
    "ork-poser": ["Kann als Ork durchgehen", "Ein Ork, der es herausfindet, wird feindselig oder verlangt ein Aufnahmeritual; Menschen und Elfen mit Vorurteilen sehen womöglich einen Verräter"],
    "scorched": ["Beim Eintauchen in die VR oder Einschieben eines BTL-Chips: Probe auf Konstitution + Willenskraft (4); misslingt sie, hält die Auswirkung 6 Stunden an, nach einem Patzer 24 Stunden", "Wenn IC die Ursache war: Selbstbeherrschungsprobe (4), um solchem IC ohne Panik zu begegnen", "Lässt sich erst nach medizinischer Behandlung abkaufen; ein weiteres schlimmes Erlebnis bringt es zurück"],
    "social-stress": ["Es können mehr Soziale Proben nötig sein, vor allem wenn der Auslöser auftritt"],
    "spirit-bane": ["Diese Geister bedrängen den Charakter und gehorchen nur unwillig", "Sollen sie angreifen, stürzen sie sich zuerst auf den Charakter, immer mit tödlicher Gewalt"],
    "uncouth": ["Braucht womöglich Proben in sozialen Situationen, die anderen keine Mühe machen"],
    "uneducated": ["Braucht womöglich Proben für Alltägliches, das anderen selbstverständlich ist"],
    "unsteady-hands": ["Nach einer belastenden Erfahrung wie einem Kampf: Probe auf Geschicklichkeit + Konstitution (4); misslingt sie, hält das Zittern bis zum Ende des Runs an"],
    "addiction": ["Zum Abkaufen: so viele Wochen clean bleiben wie der Abhängigkeitswert, dann eine Abhängigkeitsprobe bestehen"],
    "dead-sin": ["Dazu gehören eine gefälschte SIN und vier gefälschte Lizenzen, alle auf Stufe 3", "Gilt als tot; ein Scanner entlarvt diese SIN auch bei Gleichstand", "Sobald sie auffliegt, muss der Nachteil sofort abgekauft werden, notfalls mit Karmaschulden"],
    "special-modifications": ["Wirken nur beim Besitzer; eine verlorene Waffe ersetzt eine baugleiche nach einem Monat Arbeit und den Lebensstilkosten"],
    "sensitive-system": ["Magieanwender und Technomancer: misslingt vor Entzug oder Schwund eine Probe auf Konstitution + Willenskraft (4), steigt dessen Wert um 2"],
    "sinner-layered": ["Hat eine echte SIN und muss sie von Gesetzes wegen senden"],
    "distinctive-style": ["Andere erhalten +2 Würfel, um den Charakter zu identifizieren, zu verfolgen, zu finden oder etwas über ihn zu erfahren", "Erinnerungsproben zum Charakter haben einen um 1 niedrigeren Schwellenwert, mindestens 1"],
    "nocturnal": ["Während der Tagesstunden sind die Geistigen Attribute um 1 niedriger: das senkt auch die Initiative um 1 und das Geistige und Soziale Limit, die von ihnen abhängen"],
    "poor-self-control-vindictive": ["Vergilt jede Kränkung sofort, wenn keine Selbstbeherrschungsprobe (2) gelingt; selbst dann kommt der Übeltäter auf die Abschussliste"],
    "prehensile-tail": ["Der Schwanz hebt und hält Gegenstände mit der halben natürlichen Stärke (abgerundet) und trägt das ganze Gewicht des Charakters; er gewährt keinen zusätzlichen Angriff", "Die Kleidung muss ihm Platz lassen"],
    "striking-skin-pigmentation": ["Andere erhalten +2 Würfel, um den Charakter zu suchen, zu identifizieren oder zu finden, auch in der Matrix"],
    "symbiosis": ["Jeden Monat eine Einstimmungsprobe am hauptsächlichen Wohnort; gelingt sie, ist der Charakter auf alles im Umkreis von Essenz × 100 Metern eingestimmt", "Die Bindung endet erst, wenn die Probe an einem neuen Wohnort gelingt, nach einem ganzen Monat dort"],
    "underwater-vision": ["Sieht unter Wasser so gut wie mit Taucherbrille oder Tauchermaske"],
    "unusual-hair": ["Andere erhalten +1 Würfel, um den Charakter zu suchen, zu identifizieren oder zu finden, auch in der Matrix"],
    "weak-immune-system": ["Krankheiten haben bei jeder Widerstandsprobe Kraft +2"],
    "volks-sin": ["Eine echte staatliche SIN, gültig nur in Berlin und von der ADL anerkannt", "Steuern: 10 % des Bruttoeinkommens", "Dazu gibt es ein kostenloses VolksKOMM"],
    "artisans-way": ["Adeptenzentrierung verringert auch Würfelpoolabzüge bei Proben mit Fahrzeug- und Technischen Fertigkeiten"],
    "artists-way": ["Adeptenzentrierung verringert auch Würfelpoolabzüge bei künstlerischen Vorführungen und beim Schaffen eines Kunstwerks mit Handwerk"],
    "athletes-way": ["Adeptenzentrierung für Fertigkeiten der Fertigkeitsgruppe Athletik: der Initiatengrad gilt als um 1 höher"],
    "burnouts-way": ["Nur für Implantate, die nach dem Ausbrennen dazukommen (bei der Erschaffung: alle), und nur für die Essenz, nicht für den Preis", "Geht verloren, sobald die Magie um 2 Punkte gesteigert wurde; die Essenzkosten der Implantate bleiben, wie sie sind", "Implantate müssen vorher mindestens 2 Punkte Magie gekostet haben; im Spiel kostet er kein Karma"],
    "magicians-way": ["Zugang zu allen metamagischen Fähigkeiten, deren Voraussetzungen erfüllt sind, auch denen für Nicht-Adepten"],
    "speakers-way": ["+1 Würfel bei den metamagischen Fähigkeiten Flexible Signatur und Maskierung"],
    "spirit-champion": ["Binden braucht nur Kraftstufe × 20 Dram Reagenzien"],
    "spirit-pariah": ["Herbeirufen braucht Kraftstufe × 5 Dram Reagenzien, zusätzlich zu denen für das Limit; ohne sie misslingt es", "Binden braucht Kraftstufe × 30 Dram Reagenzien"],
    "barrens-rat": ["Für Gegenstände, die am Körper oder unter der Kleidung versteckt sind, höchstens Geschicklichkeit / 2 (aufgerundet) gleichzeitig"],
    "elemental-focus": ["Der Entzug dieser Zauber ist Schaden durch das Element und kann dessen Nebenwirkungen haben"],
    "practice-practice-practice": ["Limit +1 beim Einsatz der Fertigkeit, die keine Kampffertigkeit sein darf"],
    "code-of-honor-avenging-angel": ["Tötet nur absichtlich und nimmt nur Mordaufträge an, wenn das Ziel es nach Meinung des Charakters verdient hat"],
    "impassive": ["Soziales Limit -1, außer mit Einschüchtern"],
    "hair-trigger": ["Wechselt mit einer Freien Handlung auf heißes Sim, oder auf kaltes Sim mit dem passenden Echo", "Mit einer Riggerkonsole, als Implantat oder Echo: springt mit einer Einfachen Handlung in eine Drohne, als wäre er bereits in der VR"],
    "hi-rez": ["Einmal pro Kampfrunde: Matrixwahrnehmung als Freie Handlung, um versteckte Icons zu entdecken"],
    "instinctive-hack": ["Wenn nicht überrascht, eine Handlung vor der ersten Initiative eines Kampfes, in der Matrix oder außerhalb: Brute Force, Datenspike, Eiliges Hacken oder Matrixwahrnehmung", "Haben mehrere Charaktere diesen Vorteil, entscheiden Edge, dann Reaktion, dann Intuition, dann ein Münzwurf, wer zuerst handelt"],
    "prototype-materials": ["Erlaubt Spezialmodifikationen auf Stufe 3"],
    "shoot-first": ["Nach einer gelungenen Überraschungsprobe: ihre Nettoerfolge erhöhen das Initiativeergebnis, nur für die erste Kampfrunde", "Eine spätere Überraschungsprobe im selben Kampf gilt ab dem nächsten Initiativedurchgang"],
    "elemental-attunement": ["Elementarer Körper: zu Beginn der Kampfrunde nach der Aktivierung 1 Kästchen Entzugsschaden ohne Widerstandsprobe, statt des üblichen Entzugs; jedes Mal nach Wahl Körperlich oder Geistig"],
    "resonant-discordance": ["Kann die Matrix mit kaltem Sim nutzen und behält dort die +2 Würfel auf Matrixhandlungen", "Mit heißem Sim +2 Würfel auf Kompilieren, Dekompilieren und das Weben Komplexer Formen"],
    "quadriplegic": ["Alle Körperlichen Attribute außer Konstitution sind 0, und nichts kann sie verbessern", "Bewegt sich nicht, außer mit einem Gerät oder Fahrzeug, mit dessen Bewegungsrate", "Braucht bei den einfachsten Verrichtungen Hilfe"],
    "arcology-fever": ["Misslingt die Probe und der Charakter bleibt dort: Selbstbeherrschungsprobe (2); misslingt sie, greift er Personen oder Dinge in der Nähe oder sich selbst an", "Beide Proben können sich wiederholen, wenn es länger dauert oder bald wieder vorkommt"],
    "drake": ["Kann sich in eine Dracoform verwandeln und hat mindestens Magie 1; sinkt die Magie je auf 0, geht all das verloren", "Jede Dracoform hat Elementarer Angriff (Feuer), Verstärkter Panzer 2 und Verstärkter Mystischer Panzer 2, dazu mehr je nach Drakeart", "Ein Teil des Karmas kann bei der Erschaffung offenbleiben, aber bis es bezahlt ist, keine Verwandlung"],
    "latent-dracomorphosis": ["Der Spielleiter entscheidet, wann der Charakter zum Drake wird, und zu welcher Drakeart", "Dann steigt die Magie auf mindestens 1, die Resonanz geht verloren, und 140 Karma werden fällig, notfalls aus späteren Belohnungen", "Mit weniger als 1 Essenz in diesem Moment ist die Chance vertan"],
    "wanted": ["Auf den Charakter ist ein Kopfgeld von mindestens 25.000 ¥ ausgesetzt, und er hat oft mit Kopfgeldjägern und Erpressern zu tun", "Gilt das Kopfgeld nicht mehr, muss der Nachteil abgekauft werden"],
    "arcane-arrester-1": ["Auch gegen Zauber, die der Charakter auf sich selbst wirkt"],
    "arcane-arrester-2": ["Auch gegen Zauber, die der Charakter auf sich selbst wirkt"],
    "elongated-limbs": ["Panzerung, die nicht für diesen Körperbau gemacht ist, verliert 10 % ihres Werts (aufgerundet)"],
    "glamour": ["Vernunftbegabte Wesen reagieren mit Staunen, Ehrerbietung und Freundlichkeit, solange der Charakter ihnen nicht feindlich begegnet"],
    "neoteny": ["Wird leicht für ein Kind gehalten, was Soziale Proben leichter oder schwerer machen kann"],
    "ogre-stomach": ["Verdaut, was andere nicht vertragen, etwa rohes Fleisch und Gras"],
    "photometabolism": ["Sonnenlicht ersetzt einen Teil der Nahrung, nie die ganze"],
    "shiva-arms": ["Hält und trägt doppelt so viele Gegenstände, hat aber weiterhin nur eine Haupthand; mehr mit Beidhändigkeit, je einmal pro Hand", "Die zusätzlichen Hände können an Mehrfachangriffen teilnehmen, mit wie üblich aufgeteiltem Würfelpool"],
    "adept-healer": ["Empathische Heilung: jeder Erfolg heilt 3 Kästchen Schaden und kostet den Adepten 2"],
    "alchemical-armorer": ["Bringt den Zauber Ballistik verändern kostenlos mit"],
    "alchemical-bomb-maker": ["Erzeugnisse mit Reichweite BF (F): Schaden +2 oder Radius +10 Meter für je +1 Entzug", "Die gewählte Art von Auslöser verursacht 1 weniger Entzug (mindestens 0); sie kann später nicht geändert werden"],
    "animal-familiar": ["Bindet ein mundanes Tier wie mit dem Ritual [Tier] einstimmen, bis der Tod sie trennt; für einen neuen Tiervertrauten muss der Vorteil erneut gekauft werden", "Ist mit dem Tier emotional verbunden und befiehlt ihm in Gedanken; andere Sinne werden nicht geteilt", "Weiß, wo das Tier ist, solange es innerhalb von Magie × 50 Metern ist", "Der Weg des Tiers kostet Adepten mit Tiervertrautem 3 Karma weniger"],
    "arcane-bodyguard": ["Doppelt so viele Zauberabwehrwürfel, aber höchstens ein Drittel davon (aufgerundet) für sich selbst, auch wenn sonst niemand zu schützen ist", "Schützt doppelt so viele Personen gleichzeitig"],
    "arcane-improviser": ["Einmal pro Woche, für 1 Punkt Edge: wirkt einen beliebigen nicht erlernten Zauber, als Komplexe Handlung, aber mit dem Entzug von Schnellzaubern"],
    "archivist": ["Je 2 Akademische Wissensfertigkeiten zu magischen Studien auf mindestens Stufe 4 gilt die Magie als um 1 höher, wenn es darum geht, ob Entzug Geistig oder Körperlich ist"],
    "astral-bouncer": ["Askennen eines Lebewesens: je 2 Erfolge verraten zusätzlich eines davon: alle Vorteile, alle Nachteile, die Körperlichen Attribute, die Geistigen Attribute, den Initiatengrad, eine Metamagie, eine Adeptenkraft oder Edge"],
    "astral-infiltrator": ["Eine astrale Barriere, durch die der Charakter dringt, verliert Kraftstufe in Höhe des Initiatengrads, nur einmal pro Barriere", "Bei Kraftstufe 0 wird sie zerstört, und ihr Erschaffer erfährt davon; der Charakter kann sie stattdessen auf Kraftstufe 1 belassen"],
    "barehanded-adept": ["Kann Berührungszauber zu den üblichen Kosten lernen, höchstens Magie / 2 (aufgerundet), und wirkt sie mit Waffenloser Kampf + Magie [Kraftstufe]", "Jede bloße Haut genügt, die das Ziel oder seine Kleidung berührt", "Kraftstufe höchstens Magie / 3 (aufgerundet); doppelter Entzug, dem mit Konstitution + Willenskraft widerstanden wird"],
    "blood-necromancer": ["Kann jemanden zurückholen, dessen Überzählige Schadenskästchen gefüllt sind, innerhalb von dessen Essenz - 1 Minuten (aufgerundet)", "Der Wiederbelebte verliert 1 Punkt Essenz pro Minute, die er tot war; bleibt keine übrig, ist es unmöglich", "Danach legen Wiederbelebter und Charakter eine Selbstbeherrschungsprobe (4) ab; misslingt sie, ein Nachteil pro fehlendem Erfolg. Critter: Schwellenwert 2 mit Bewusstsein, sonst 1"],
    "chain-breaker": ["Kann zwei weitere Geisterarten herbeirufen, zusätzlich zu denen der Tradition", "Der erste Punkt Schlechter Astraler Ruf braucht doppelt so viel Geisterschuld, jeder weitere nur 10", "Bindet ein Zauberer in der Nähe einen Geist: Selbstbeherrschungsprobe (2); misslingt sie, greift der Charakter ihn mit Worten oder Fäusten an, auch Teammitglieder", "Ab Schlechtem Astralen Ruf 3 sind die zusätzlichen Geister verloren, und dies gilt als Nachteil, bis er gesühnt oder zum doppelten Preis abgekauft ist", "Bisherige Stufen in der Fertigkeit bleiben als Wissensfertigkeit"],
    "chakra-interrupter": ["Nahkampftreffer mit Nervenschlag oder Angesagte Ziele auf Arm oder Bein senken auch die Magie des Ziels um 1 pro 2 Nettoerfolge, für so viele Kampfrunden wie die Stufe des Charakters in Waffenlosem Kampf", "Nur gegen ein Ziel, das zuvor mit mindestens 2 Nettoerfolgen askennt wurde"],
    "charlatan": ["Während einer mundanen Illusion zählt die Stufe in Vorführung oder Fingerfertigkeit zur Spruchzauberei hinzu, wenn der Schwellenwert zum Bemerken der eigenen Zauber bestimmt wird", "Wer zusieht, erhält diese Stufe als Würfelpoolmalus, um den Charakter, seine Zauber und seine magische Ausrüstung zu askennen, während der Vorführung und Charisma Minuten danach"],
    "chosen-follower": ["Zu jeder Sonnenwende und Tagundnachtgleiche gewährt der Schutzgeist eine Art von Hilfe, jede Art nur einmal im Jahr:", "Lernen: zwei Zauber oder Rituale, eine magische Aktionsfertigkeit von 1 auf 3 oder eine Akademische Wissensfertigkeit zu Magie von 1 auf 4", "Training: halbe Zeit für eine magische Aktionsfertigkeit, Fertigkeitsgruppe oder Spezialisierung, oder für die Magie", "Herstellen eines Fokus oder Besiegeln eines Rituals: Patzer werden ignoriert, Kritische Patzer gelten als Patzer", "Verbündetenformel: Schwellenwert nur Kraftstufe × 3"],
    "close-combat-mage": ["Verbessert Zauberformung, mit jeder Stufe auf eine andere Art"],
    "dark-ally": ["Kann diese Unterart von Geist binden, nachdem er sie mit ihrem Ritual gerufen hat, das wie üblich erlernt werden muss; Kraftstufe höchstens Magie", "Der Geist zählt gegen das Maximum an gebundenen Geistern, und seine Dienste gelten nur für Manipulationszauber", "Beim Binden erhält er den Vorteil Rastlos"],
    "dedicated-conjurer": ["Kann für je 2 volle Stufen in Herbeirufen eine weitere Geisterart herbeirufen und binden, zusätzlich zu denen der Tradition", "Mit Fertigkeiten der Gruppe Beschwören gilt die Magie als um 1 höher, wenn es darum geht, ob Entzug Geistig oder Körperlich ist", "Bisherige Stufen in der Fertigkeit bleiben als Wissensfertigkeit"],
    "dedicated-spellslinger": ["Ein neuer Zauber kostet 1 Karma weniger", "Bei jeder Steigerung von Spruchzauberei: ein neuer Zauber gratis; auch eine neue Spezialisierung bringt einen, der zu ihr passen muss", "Bisherige Stufen in diesen Fertigkeiten bleiben als Wissensfertigkeiten"],
    "dual-natured-defender": ["Kann mit einer Freien Handlung aufhören, astral wahrzunehmen, bis zu Magie Minuten in 24 Stunden; jede Minute darüber kostet dauerhaft 1 Punkt Magie", "Währenddessen -2 Würfel auf alles und keine Kräfte, dafür erhalten andere -2 Würfel, um den Charakter astral wahrzunehmen", "Wird der Charakter bewusstlos, ist er sofort wieder mit der Astralebene verbunden"],
    "durable-preparations": ["Erzeugnisse behalten ihre volle Wirksamkeit für Wirksamkeit × 3 Stunden statt × 2"],
    "elemental-master": ["Schaden durch dieses Element wird vor der Widerstandsprobe halbiert (aufgerundet), für den Charakter und seine getragene Ausrüstung", "Immun gegen dessen Nebenwirkungen"],
    "flesh-sculpter": ["Gestaltwandlung und Verwandlung in [Critter]: pro Stufe darf die Konstitution des Tiers um 2 weiter über oder unter dem liegen, was der Zauber erlaubt, bei sich selbst und bei freiwilligen Zielen"],
    "healer": ["Jeder dafür genutzte Nettoerfolg macht einen Heilzauber 2 Kampfrunden früher permanent statt 1", "Würfelpoolmali auf Heilzauber wegen verringerter Essenz des Patienten werden halbiert (abgerundet)"],
    "illusionist": ["Hält pro Stufe einen Illusionszauber ohne Malus aufrecht; jede Stufe gilt entweder für Physische oder für Manazauber, beim Erwerb gewählt", "Nicht, solange ein Zauber mit Kraftstufe über der Magie aufrechterhalten wird"],
    "mage-hunter": ["Kampfzauber: bis zu -2 Würfel pro Stufe auf die Zauberabwehr des Ziels, für +1 Entzug je genutzter Stufe"],
    "missile-deflector": ["Gegenangriff als Unterbrechungshandlung: wirft ein gerade mit Geschossparade gefangenes Objekt sofort auf ein beliebiges Ziel in normaler Wurfreichweite"],
    "mystic-foreman": ["[Material] formen: die Objektwiderstandsprobe des Materials erhält die Kraftstufe des Zaubers als Würfelpoolmalus", "[Material] formen senkt die Struktur verstärkten Materials um Kraftstufe × 2 pro Kampfrunde statt um die Kraftstufe"],
    "mystic-pitcher": ["Schleuder: Reichweitenmodifikatoren gelten als 1 Kategorie besser, zusätzlich zu anderen solchen Boni; oder es gelten stattdessen die Reichweiten aerodynamischer Granaten", "Angesagte Ziele mit Schleuder haben einen um 1 niedrigeren Malus"],
    "pacifist-adept": ["Mit Pazifist für 10 Karma: Angriffe mit Körperlichem Schaden innerhalb von Magie Metern haben ein um 2 niedrigeres Limit; +1 Würfel und Limit +1 auf Vergleichende Soziale Proben und Wissensproben, um Gewalt zu vermeiden; Angriffe von ihm oder auf ihn patzen bei einer Eins weniger", "Mit Pazifist für 15 Karma: Angriffe mit jeglichem Schaden innerhalb von Magie × 2 Metern haben ein um 4 niedrigeres Limit; +3 Würfel und Limit +3 auf diese Proben; Angriffe von ihm oder auf ihn patzen bei drei Einsen weniger", "Gilt auch für Angreifer ohne Essenz, aber nicht für Angriffe auf Ziele ohne Essenz"],
    "potion-maker": ["Gewöhnliche Auslöser erhöhen den Entzug nicht, wenn das Herzstück des Erzeugnisses eine Flüssigkeit mit einer zum Zauber passenden Zutat ist, einer für jedes seiner Elemente", "Außer bei einem Zeitzünder muss das Ziel erst die ganze Flüssigkeit trinken oder damit übergossen werden"],
    "practiced-alchemist": ["Erzeugnisse behalten ihre volle Wirksamkeit doppelt so lange", "Erzeugnisse erhalten beim Auslösen 1 + Initiatengrad zusätzliche Würfel"],
    "puppet-master": ["Hält pro Stufe einen Beherrschungszauber ohne Malus aufrecht", "Nicht, solange ein Zauber mit Kraftstufe über der Magie aufrechterhalten wird"],
    "reckless-spell-master": ["Einmal pro Tag und Stufe: Schnellzaubern ohne den zusätzlichen Entzug", "Kehrt erst nach acht Stunden ununterbrochener Ruhe zurück"],
    "renaissance-ritualist": ["Als Ritualleiter: bis zu Magie + Initiatengrad Teilnehmer dürfen ohne Malus anderen Traditionen angehören"],
    "revenant-adept": ["Bis zu viermal im Jahr: die Kraft Regeneration, bis alle Verletzungen geheilt sind", "Danach erst wieder ab der nächsten Sonnenwende oder Tagundnachtgleiche, frühestens nach 30 Tagen"],
    "shock-mage": ["Kampfzauber, die Schaden verursachen, senken auch das Initiativeergebnis des Ziels um die Hälfte der Nettoerfolge (aufgerundet), zusätzlich zu anderen Wirkungen, die es senken"],
    "skinwalker": ["Verwandlung in [Critter] auf sich selbst: pro Stufe darf die Konstitution des Tiers um 6 höher oder niedriger sein als die eigene, sofern seine Haut oder sein Pelz vorhanden ist"],
    "spectral-warden": ["Beschwört Geister nur als Teil des Bindens; sie erhalten eine Zusätzliche Kraft pro volle 2 Kraftstufen statt 3", "Kann bei Ritualen mit dem Merkmal Diener Binden statt Ritualzauberei einsetzen", "Das Ritual Sühne kostet doppelt so viel Karma, um Schlechten Astralen Ruf loszuwerden", "Bisherige Stufen in der Fertigkeit bleiben als Wissensfertigkeit"],
    "spell-jammer": ["Komplexe Handlung: Antimagie + Magie [Astral] gegen Spruchzauberei + Magie [Astral] von bis zu Magie / 2 Zielen (aufgerundet) im Blickfeld; die Nettoerfolge sind ihr Malus auf Spruchzauberei-Proben, für ebenso viele Kampfrunden"],
    "spirit-hunter": ["Ein Geist kann 2 Kampfrunden pro Stufe keine Kräfte einsetzen, nachdem der Charakter ihm mit Verbannen einen Dienst genommen oder ihn im Astralkampf oder mit Todeskralle verletzt hat"],
    "spiritual-lodge": ["Errichtet durch Meditation ein magisches Refugium ohne Materialien: +1 Kraftstufe pro Stunde, Radius Kraftstufe in Metern", "Zauberer derselben Tradition, die alle diesen Vorteil haben, steigern sie je um 1 pro Stunde; höchstens das Doppelte der höchsten Magie unter ihnen", "Aktiv, sobald die Meditation endet, bis zum nächsten Sonnenauf- oder -untergang; es hat keine physische Gestalt"],
    "spiritual-pilgrim": ["Gewöhnt sich alle drei Tage an 1 Punkt Hintergrundstrahlung statt jede Woche"],
    "sprawl-tamer": ["Critter können vom Charakter bis zu Logik × 2 Kommandos lernen, domestizierte Logik × 3", "Critter widerstehen dem Behaupten der Dominanz nur mit Willenskraft × 2", "Jede Art von Training mit Crittern hat einen um 1 niedrigeren Schwellenwert"],
    "stalwart-ally": ["Einmal am Tag gibt entweder der Charakter oder sein Verbündeter dem anderen 1 Punkt Edge, der bis zum nächsten Sonnenauf- oder -untergang bleibt", "Einmal am Tag, als Komplexe Handlung, gibt einer seine Magie oder Kraftstufe als Würfelbonus auf eine Entzugswiderstandsprobe des anderen in derselben Kampfrunde"],
    "taboo-transformer": ["Kann Gestaltwandlung und Verwandlung in [Critter] auf unfreiwillige Ziele wirken: Spruchzauberei + Magie [Kraftstufe] gegen Konstitution (+ Antimagie), mit einer Kraftstufe von mindestens der Konstitution des Ziels", "Jeder Nettoerfolg senkt die Körperlichen Attribute des Tiers um 1 (mindestens 1); das Ziel behält seine Geistigen Attribute"],
    "vexcraft": ["Fokus Unterdrücken, im Blickfeld: Entzaubern + Magie [Astral] gegen Kraftstufe des Fokus + Magie des Besitzers; der Fokus ist für Nettoerfolge Kampfrunden deaktiviert", "Fokus-Kurzschluss, braucht Entzaubern 10: dieselbe Probe; der Besitzer erleidet Kraftstufe + Nettoerfolge als Geistigen Schaden ohne Widerstandsprobe, für 1 Punkt Edge Körperlich. Geht auch gegen Fetische (Kraftstufe 0) und zerstört sie", "Entzug: die Erfolge der Gegenseite, Körperlich, wenn die Kraftstufe über der Magie liegt; über dem Doppelten der Magie unmöglich"],
    "worship-leader": ["Als Ritualleiter: +1 Würfel und Limit +1 auf Zauber des Rituals und das Besiegeln je 60 / Charisma mundane Teilnehmer, die an die Tradition glauben, höchstens die Stufe in Ritualzauberei"],
    "adrenaline-surge": ["Sofern nicht überrascht: handelt im ersten Initiativedurchgang eines Kampfs als Erster, egal wie hoch das Initiativeergebnis ist", "Mehrere mit diesem Vorteil, oder die mit Edge die Initiative ergreifen, handeln in Reihenfolge ihrer Initiativeergebnisse"],
    "black-market-pipeline": ["Was die Connection von diesen Waren verkauft, ist 10 % billiger, bei +2 Würfeln auf die Verfügbarkeitsprobe", "Die Connection kauft sie für Loyalität × 7 % des Neuwerts statt 5 %"],
    "restricted-gear": ["Im Spielverlauf gewählt: ein Gegenstand mit Verfügbarkeit bis 18 mit einem einfachen Anruf, für 30 % mehr"],
    "sensei": ["Unterrichtet umsonst: eine Fertigkeit mit Stufe 13 und 10 Würfeln [7], eine Fertigkeitsgruppe mit Stufe 12 und 12 Würfeln [8]", "Jeder Erfolg bei der Probe verkürzt die Trainingszeit um einen Tag", "Ist eine Connection mit Einfluss 3 oder mehr"],
    "in-debt": ["Schuldet das Anderthalbfache der geborgten Nuyen und jeden Monat 10 % mehr", "Eine versäumte Rate, mindestens die 10 %: 1 Kästchen Körperlicher Schaden je 20.000 ¥ Schulden, ohne Widerstand, und er heilt nicht, bis der Charakter zahlt", "Zum Entfernen braucht es das Karma und das Geld; mit dem Geld allein treten andere Nachteile mit mindestens demselben Karma an seine Stelle", "Die Gläubiger verlangen billige Dienste und Gefallen"],
    "common-sense": ["Bis zu Edge mal pro Spielsitzung muss der Spielleiter vor einer dummen Idee warnen"],
    "daredevil": ["Eine besonders mutige Tat bringt 2 Punkte Edge zurück statt 1"],
    "made-man": ["Das Syndikat kauft Diebesgut für 30 % des Listenpreises", "Es verkauft gestohlene und eingeschränkt erhältliche Ware 10 % billiger, mit +1 Würfel auf die Verfügbarkeitsprobe", "Kostet pro Woche etwa 20 Stunden Arbeit für das Syndikat"],
    "perfect-time": ["Kennt die Zeit immer auf die Minute genau, außer nach langer Isolation, Bewusstlosigkeit oder durch Drogen, Chips oder langen Aufenthalt in der Matrix", "Eine zusätzliche Freie Handlung in jeder Handlungsphase"],
    "poor-link": ["Andere erhalten -2 Würfel, um ein Ritual zu besiegeln, das auf den Charakter gerichtet ist, auch ein hilfreiches"],
    "privileged-family-name": ["Im Heimatsprawl erledigt der Name kleinere Vergehen wie unerlaubtes Waffentragen oder Fahren ohne Führerschein", "Unbedeutende NSCs von dort erhalten -2 Würfel auf Proben mit Sozialen Fertigkeiten gegen den Charakter", "Ist leicht zu identifizieren für Leute, die nichts auf den Namen geben"],
    "sense-of-direction": ["Weiß immer, wo Norden ist, und kann bei Aufmerksamkeit zurückgelegte Wege auf wenige Meter genau schätzen", "Mit Survival 1 oder mehr: findet immer den eigenen Weg zurück"],
    "solid-legendary-rep": ["Die Gruppe verzeiht viel: Schaden durch den Charakter hält sie für ein Missverständnis"],
    "speed-reading": ["Liest eine Seite in etwa 5 Sekunden, 800 Seiten in einer Stunde, und versteht das Wesentliche; merkt sich alles nur mit Fotografischem Gedächtnis", "Etwas Bestimmtes darin finden: Ausgedehnte Probe auf Logik + Intuition"],
    "spirit-whisperer": ["Ein erfolgreich herbeigerufener Geist hat 1 Kraftstufe mehr als gewählt; für alles andere gilt die gewählte", "Diese Geister sind seltsam neugierig auf die Vergangenheit des Charakters und sagen nicht, warum"],
    "steely-eyed-wheelman": ["Geländemodifikatoren bei Fahrzeugproben sind um 1 niedriger (mindestens 0)"],
    "water-sprite": ["Auch zum Luftanhalten und Wassertreten"],
    "witness-my-hate": ["Direkte Kampfzauber gegen ein einzelnes Ziel: Schaden +2 und Entzug +2"],
    "asthma": ["Muss Erschöpfungsschaden doppelt so oft widerstehen", "Ab 4 Kästchen Erschöpfungsschaden widersteht er weiterem nur mit Willenskraft"],
    "bi-polar": ["Der Spielleiter würfelt mindestens einmal am Tag 1W6: 1-2 depressiv, 3-4 manisch, 5-6 stabil", "Medikamente halten den Charakter stabil: 500 ¥ im Monat mit Rezept und SIN oder 100 ¥ am Tag auf der Straße; nach 12 Stunden ohne sie wird wieder gewürfelt"],
    "big-regret": ["Kann erst entfernt werden, wenn es öffentlich bekannt ist: dann Schlechter Ruf +1 und kein Karma für anderes, bis der Nachteil entfernt ist"],
    "borrowed-time": ["Der Spielleiter würfelt zu jeder Spielsitzung verdeckt 3W6: bei drei gleichen Zahlen stirbt der Charakter darin in einem dramatischen Moment", "Kann nicht mit Karma entfernt werden; erst wenn es so weit ist, rettet das Verheizen des gesamten Edge den Charakter und beendet den Nachteil"],
    "illiterate": ["Bei der Charaktererschaffung keine Wissensfertigkeiten, die auch nur ein wenig Lesefähigkeit voraussetzen", "Andere, ein Agent oder Software auf dem Kommlink können dem Charakter vorlesen"],
    "computer-illiterate": ["Unter Stress kann schon eine Probe nötig sein, was andere einfach tun"],
    "deaf": ["Wahrnehmungsproben allein mit dem Gehör misslingen immer"],
    "hawk-eye": ["Im Fernkampf gilt die Entfernung bei den Umweltmodifikatoren als eine Kategorie besser", "Nur mit den natürlichen Augen, nicht durch elektronische Sichtverstärkung; werden sie verstärkt oder ersetzt, geht der Vorteil ohne sein Karma verloren"],
    "lightning-reflexes": ["Gibt etwas anderes Initiativewürfel, ob Technik, Drogen oder Magie, zählt nur das"],
    "night-vision": ["Starke Blendung bei klarem Himmel, mittlere bei leichter Bewölkung; eine Sonnenbrille hilft wie üblich", "Werden die Augen verstärkt oder ersetzt, geht der Vorteil ohne sein Karma verloren"],
    "overclocker": ["Der Punkt kann bei jeder Umkonfiguration des Cyberdecks auf ein anderes Attribut wechseln"],
    "vehicle-empathy": ["Nur Handling und Proben auf Fahrzeugfertigkeiten zum Steuern, nicht Geschwindigkeit oder Geschütze"],
    "albinism": ["Bei Tageslicht ist das schwache oder mittlere Blendung, jede andere Blendung gilt als eine Kategorie stärker; Sonnenbrille und Blendkompensation helfen wie üblich", "Sonnenbrand: doppelt so oft Widerstandsproben", "Wer im Spiel Cyberaugen erhält, muss die Differenz so bald wie möglich bezahlen und vorher nichts anderes"],
    "blind": ["Wahrnehmungsproben allein mit dem Gesichtssinn misslingen immer", "Im Kampf gilt das als Blindes Feuern oder völlige Dunkelheit, anstelle anderer Modifikatoren für Licht und Sicht; auch bei Geschützen von Hand", "Keine Cyberaugen: Die Ursache liegt in den Nerven"],
    "infirm": ["Kein Maximum sinkt unter 1", "Das gilt für Magie, Bodytech und alles andere"],
    "night-blindness": ["Modifikatoren für Dunkelheit und Blendung gelten als eine Kategorie schlimmer, außer bei guter Beleuchtung ohne Blendung", "Muss entfernt werden, bevor Cyberware oder Bioware ihn ausgleichen kann"],
    "paraplegic": ["Was Beine braucht, ist unmöglich; Treppen und Bordsteine können Hindernisse sein", "Wirkt nicht im Astralraum und in der Matrix", "Ist die Lähmung geheilt, muss der Nachteil entfernt werden"],
    "did-you-just-call-me-dumb": ["Jeder Patzer bei einer Probe mit einer Sozialen Fertigkeit ist ein Kritischer Patzer"],
    "driven": ["Bei einem Hinweis oder einer Gelegenheit dazu: Probe auf Willenskraft + Logik (4); misslingt sie, lässt er alles stehen und liegen und geht der Sache um jeden Preis nach", "Solange er ihr nachgeht, ist die Willenskraft um 1 höher, auch für die Limits, die davon abhängen"],
    "emotional-attachment": ["Benutzt immer diesen Gegenstand, auch wenn es einen besseren gibt, und riskiert alles, um ihn zurückzubekommen", "Ist er endgültig verloren: den Nachteil sofort entfernen oder sechs Monate den Malus tragen; danach gilt der Nachteil für den Ersatz"],
    "flashbacks": ["Beim Auslöser: Selbstbeherrschungsprobe (5); misslingt sie, für 5 - Erfolge Kampfrunden handlungsunfähig"],
    "hobo-with-a-shotgun": ["Bleibt nirgends, wo es besser ist als Squatter", "Wird er gezwungen, sind die Geistigen Attribute um 2 niedriger bis nach einem Tag im Lebensstil Squatter oder Straße: das senkt auch die Initiative um 2 und die Geistigen und Sozialen Limits, die davon abhängen"],
    "hung-out-to-dry": ["Connections melden sich nicht, neue ziehen sich zurück; den Grund kennt nur der Spielleiter. Auch die von Teammitgliedern, die nachfragen, werden womöglich schweigsam", "Sobald es geklärt ist: den Nachteil entfernen oder durch andere mit mindestens demselben Karma ersetzen"],
    "incomplete-deprogramming": ["Bei Stress wie Verhör, Kampf oder Verletzung: Selbstbeherrschungsprobe (4); misslingt sie, übernimmt die Deckidentität für 1W6 Minuten oder so lange, wie der Spielleiter will", "Solange ist der Charakter ein harmloser Bürger ohne Erinnerungen und Fertigkeiten des Runners; neuer Stress bringt eine neue Probe"],
    "liar": ["In jedem Gespräch würfelt der Spielleiter 1W6: bei einer 1 glaubt das Gegenüber nichts und bricht ab; bei jemandem, der schon einmal das Vertrauen verloren hat, bei 1 oder 2", "Beim dritten Mal: Schlechter Ruf +1 und bei einer Connection Loyalität -1; bei 0 ist sie verloren"],
    "pacifist": ["Für 10 Karma: Gewalt nur zur Selbstverteidigung, wenn der Charakter, das Team oder Unschuldige bereits angegriffen wurden, auch nichttödliche; kein Wetwork", "Für 15 Karma: niemals Gewalt; danach ein Malus, bis eine Ausgedehnte Probe auf Charisma + Willenskraft (20, 1 Tag) gelingt; nach 7 Tagen ohne Erfolg endet er, aber Willenskraft oder Charisma, der höhere Wert, verliert dauerhaft 1 Punkt", "Für 15 Karma, nach einer Tötung, auch einer vermeintlichen: das Intervall beträgt 1 Woche, und das Geistige Limit ist dauerhaft um 1 niedriger"],
    "paranoia": ["Verrät niemandem die eigene Adresse und zieht alle paar Monate um"],
    "pie-iesu-domine": ["Beginnt jeden Tag mit 1 Kästchen Körperlichem Schaden; ist es geheilt, fügt er es sich so bald wie möglich wieder zu"],
    "poor-self-control-braggart": ["Muss jeden Erfolg anderer übertreffen, notfalls mit Lügen, außer eine Selbstbeherrschungsprobe (3) gelingt"],
    "poor-self-control-combat-monster": ["Kämpft, bis alle Gegner ausgeschaltet sind, außer eine Selbstbeherrschungsprobe (3) zum Abbrechen gelingt"],
    "poor-self-control-compulsive": ["Muss dem Zwang nachgeben, außer eine Selbstbeherrschungsprobe gegen den gewählten Schwellenwert gelingt"],
    "poor-self-control-thrill-seeker": ["Wählt immer die gefährlichste Möglichkeit, außer eine Selbstbeherrschungsprobe (2) gelingt", "Der Rausch gibt 5 Kampfrunden lang Initiativeergebnis +1"],
    "digital-doppelganger": ["Matrixsuchen nach dem Charakter über diese SIN haben einen um 2 höheren Schwellenwert", "Gehört zu dieser einen SIN: einer echten oder einer gefälschten ab Stufe 4"],
    "erased": ["Matrixsuchen nach dem Charakter finden nichts, nur Beinarbeit hilft", "Kann keine gefälschte SIN und keine ihrer Lizenzen länger als drei Monate benutzen", "Nach einem Monat mit Lebensstil Oberschicht oder besser mindestens ein Monat Unterschicht oder schlechter; sonst ist der Charakter über die Matrix wieder auffindbar und erwirbt vielleicht Prominenz"],
    "fame": ["Die Würfel helfen nur, um jemanden für sich einzunehmen, der den Charakter erkennt", "Wird mit Intuition + Logik erkannt: (2), aber (1) im Heimatsprawl ab Nationaler Berühmtheit und im eigenen Megakonzern; bei weltweiter auch mit einer passenden Wissensfertigkeit", "National: die Muttersprache des Landes mindestens auf Stufe 4", "Verkleidet: Vergleichende Probe, Verkleiden + Intuition [Geistig] gibt den Schwellenwert für Wahrnehmung + Intuition [Geistig] vor", "Mit Festem Job ab Nationaler Berühmtheit 10 % mehr Arbeitszeit, bei weltweiter 25 %"],
    "trust-fund": ["Der Lebensstil kann aus keiner anderen Quelle bezahlt und nicht auf Dauer mit anderen geteilt werden", "Nach Maßgabe des Spielleiters werden die Zahlungen verweigert, wenn der Charakter bei einem Verbrechen erwischt wird"],
    "day-job": ["Wochenstunden: 10 / 20 / 40", "Für einen Run vernachlässigt: erst eine Abmahnung, beim nächsten Mal ist der Job weg, dazu 2 Straßenruf und ein Monatslohn", "Mit gefälschter SIN: fliegt sie auf oder wird mit einem Verbrechen verbunden, schaltet sich die Polizei ein, und der Job ist weg, bis das geklärt ist"],
    "ex-con": ["Polizei und Gefängnisanbieter haben eine vollständige Akte über den Charakter, bis hin zu einer materiellen Verbindung", "Bewährung: meldet sich zweimal pro Woche über die Matrix und einmal persönlich; der Bewährungshelfer kann jederzeit vorbeikommen", "Connections in Konzernen brauchen Loyalität 4 oder mehr, die bei der Polizei 5 oder mehr", "Ist die Bewährung vorbei oder beginnt ein neues Leben: den Nachteil abkaufen oder durch andere im gleichen Wert ersetzen"],
    "records-on-file": ["Pro Stufe hat einer der Großen Zehn aktuelle Akten über den Charakter: seine Leute erhalten +2 Würfel, um ihn damit zu identifizieren, und um ihn in Gegenden mit Sicherheitsstufe C oder besser zu finden"],
    "reduced-sense": ["Gilt für jede Probe mit diesem Sinn; mehrere schwache Sinne addieren sich, wenn eine Probe sie alle braucht", "Wird der Sinn wiederhergestellt, muss der Nachteil gleichzeitig entfernt werden"],
    "sensory-overload-syndrome": ["Bei sehr vielen AROs oder beim Benutzen von Sinnesverstärkung: Probe auf Willenskraft + Edge (4); misslingt sie, 5 - Erfolge Minuten lang ein epileptischer Anfall", "Abgeschaltete Verstärkung, ein ausgeschaltetes Kommlink oder Schleichfahrt können das verhindern"],
    "signature": ["Muss das Erkennungszeichen bei jedem Job hinterlassen: andere erhalten Straßenruf + Prominenz als zusätzliche Würfel, um die Beteiligung des Charakters zu erkennen"],
    "vendetta": ["Bei einer Begegnung mit dem Erzfeind: Selbstbeherrschungsprobe (3); misslingt sie, sucht er sofort die gewalttätige Auseinandersetzung", "Ist der Erzfeind ausgeschaltet: den Nachteil entfernen, oder ein neuer tritt an seine Stelle"],
}
assert set(NOTES) <= {e[0] for e in [*TRAITS, *Q]}

# The same for what holds only with one of the choices.
def by_severity(craving, worse, often, fixes, steps):
    return {level: [craving.format(o, f), worse.format(s)]
            for level, o, f, s in zip(("mild", "moderate", "severe", "burnout"), often, fixes, steps)}
def by_sin(taxes):
    return {sin: [taxes.format(n)] for sin, n in {"national": 15, "criminal": 15, "corporate-limited": 20, "corporate": 10}.items()}
# For the codes of Run Faster (p.30, SL-DE p.30).
BREACH = "1 Karma less for each breach, or more if it happens again and again"
BREACH_DE = "1 Karma weniger für jeden Verstoß, bei ständigen Verstößen auch mehr"
FORGETS = ["After slotting a BTL chip: forgets it and makes another Withdrawal Test at once; on a failure craving and withdrawal are back", "After meeting IC: Memory test; on a failure gaps in memory"]
CHOICE_NOTES = {
    "close-combat-mage": {
        "radius": ["The radius changes by 2 meters instead of 1 for each -1 die"],
        "penalty": ["The total dice pool penalty is 2 lower (at least 0)"],
        "spared-area": ["The area left out of the spell may have a radius of up to 3 meters"],
    },
    "death-dealer": {
        "magician": ["Combat spells +1 damage and +1 Drain per level"],
        "adept": ["Attacks with a skill that Critical Strike applies to get another +1 damage; only one level"],
    },
    "code-of-honor": {
        "protected-group": ["When anyone tries to kill a member of the group: Charisma + Willpower (4) test; on a failure the character has to stop it at once", "Only nonlethal means against the group; the gamemaster rolls 1D6 each time, and a 1 brings a complication", "Each member killed: 1 Karma less for the adventure. Each one left alive who can remember the character: Public Awareness +1"],
        "assassins-creed": ["1 Karma less and Public Awareness +1 for each unpaid or unintended killing"],
        "warriors-code": ["1 Karma less for each unarmed or defenseless person killed or left to be killed"],
        "samurai": ["Kills no one from ambush or by treachery", "Never breaks their word once given", BREACH],
        "omerta": ["Kills no police officers", "Doesn't oppose superiors in the family", "Tells the authorities nothing", BREACH],
        "streets": ["Always wears the gang's colors", "Gives the gang half of all income beyond the lifestyle", BREACH],
        "shaman": ["Binds spirits only once a fair exchange of services is agreed", "Treats spirits with respect and keeps every deal with them", BREACH],
        "hackers": ["Never destroys or deletes information", "Changes it only while a copy is safe and easy to restore", BREACH],
        "wuxia": ["Harms no innocents", "Takes no bribes, abuses no authority and doesn't serve the corrupt", BREACH],
        "paladin": ["Never breaks their word", "Harms no innocents", "Lets no harm come to art or beauty", BREACH],
        "hippocratic": ["Gives medical aid whenever able", "Uses no lethal medicine", "Keeps what patients confide secret", BREACH],
        "soldier": ["Obeys superiors and never lies to them", "Doesn't loot the dead, nor lets others do it", "Acts honorably by the rules of war; never tortures or harms prisoners", BREACH],
        "akichita": ["Never shows fear and seeks worthy opponents", "Lets neither themself nor their loved ones grow decadent or lazy", "Never harms the weak or innocent", BREACH],
        "bushido": ["Always follows the orders of superiors, whatever the personal cost", BREACH],
        "corporate-hackers": ["Takes no advantage of law-abiding Matrix users", "Uses no lethal code against other deckers", BREACH],
        "good-cop": ["Upholds the law without fear, favor or discrimination", "Protects those in need, at the cost of their own life if need be", "Behaves beyond reproach and brings no shame on their organization", BREACH],
        "hermetic": ["Never destroys information, least of all magical knowledge", "Always tells the truth and denounces falsehood", "Secures rare and unknown things instead of destroying them", BREACH],
    },
    "amnesia": {
        "surface-loss": ["Keeps active skills but has no Knowledge skills: the gamemaster notes them with the forgotten past, and may roll them in secret", "In play a rank in one of them costs 2 Karma, any other the usual"],
        "neural-deletion": ["The gamemaster makes the character and reveals attributes, skills, qualities and Edge only in play", "To be rid of it takes the Karma and what the gamemaster sets as a goal"],
    },
    "phobia": {
        "moderate": ["In its presence: Composure (2) test; on a failure has to get away from it"],
        "severe": ["In its presence: Composure (5) test; on a failure flees from it for at least 5 - hits Combat Turns"],
    },
    "home-ground": {
        "astral-acclimation": ["Ignores up to 2 points of background count there"],
        "you-know-a-guy": ["People from there are friendly toward the character, unless given a reason not to be"],
        "digital-turf": ["Lost after more than six months away from the host"],
    },
    "natural-immunity": {
        "natural": ["Immune to one natural disease or toxin, not to magical ones"],
        "synthetic": ["Immune to one synthetic disease or toxin, not to magical ones"],
    },
    "allergy": {
        "severe": ["1 box of Physical damage for every minute of exposure, not resisted"],
        "extreme": ["1 box of Physical damage for every 30 seconds of exposure, not resisted; First Aid, Medicine or magical healing can stop it"],
    },
    "prejudiced": {
        "biased": ["In negotiations with them the other side gets +2 dice"],
        "outspoken": ["In negotiations with them the other side gets +4 dice"],
        "radical": ["In negotiations with them the other side gets +6 dice"],
    },
    "scorched": {
        "short-term-memory": FORGETS,
        "long-term-memory": [*FORGETS, "While it lasts, the character is unaware in one active skill"],
        "blackout": ["Remembers nothing of the time it lasts, and nothing can bring it back"],
        "migraines": ["While it lasts, sensitivity to light and nausea"],
        "paranoia": ["While it lasts, even simple contacts need a Social test (5), without a fitting skill with Charisma - 1; on a failure the character reacts with fear or paranoia"],
    },
    "addiction": by_severity(
        "Craving {}: takes {}, else a Withdrawal Test; if that fails, withdrawal", "A failed Addiction Test {}",
        ("once a month", "every two weeks", "every week", "every day"),
        ("1 dose or hour", "1 dose or hour", "2 doses or hours", "at least 3 doses or hours"),
        ("makes it moderate", "makes it severe", "brings burnout",
         "lowers Body or Willpower, the higher one, and its maximum by 1 for good")),
    "sinner-layered": by_sin("Taxes: {}% of the gross income"),
}
FORGETS_DE = ["Nach einem BTL-Chip: vergisst ihn und legt sofort eine weitere Entzugsprobe ab; misslingt sie, sind Verlangen und Entzug wieder da", "Nach Begegnung mit IC: Erinnerungsprobe; misslingt sie, Gedächtnislücken"]
CHOICE_NOTES_DE = {
    "close-combat-mage": {
        "radius": ["Der Radius ändert sich um 2 Meter statt 1 pro -1 Würfel"],
        "penalty": ["Der gesamte Würfelpoolmalus ist um 2 niedriger (mindestens 0)"],
        "spared-area": ["Der vom Zauber ausgesparte Bereich darf bis zu 3 Meter Radius haben"],
    },
    "death-dealer": {
        "magician": ["Kampfzauber Schaden +1 und Entzug +1 pro Stufe"],
        "adept": ["Angriffe mit einer Fertigkeit, für die Kritischer Schlag gilt, erhalten weitere +1 Schaden; nur eine Stufe"],
    },
    "code-of-honor": {
        "protected-group": ["Will jemand ein Mitglied der Gruppe töten: Probe auf Charisma + Willenskraft (4); misslingt sie, muss der Charakter sofort einschreiten", "Gegen die Gruppe nur nichttödliche Mittel; der Spielleiter würfelt jedes Mal 1W6, bei einer 1 gibt es eine Komplikation", "Jedes getötete Mitglied: 1 Karma weniger für den Run. Jedes überlebende, das sich an den Charakter erinnern kann: Prominenz +1"],
        "assassins-creed": ["1 Karma weniger und Prominenz +1 für jeden unbezahlten oder unabsichtlichen Mord"],
        "warriors-code": ["1 Karma weniger für jede unbewaffnete oder wehrlose Person, die der Charakter tötet oder töten lässt"],
        "samurai": ["Tötet niemanden aus dem Hinterhalt oder durch Verrat", "Bricht nie ein gegebenes Wort", BREACH_DE],
        "omerta": ["Tötet keine Polizisten", "Widersetzt sich niemandem, der in der Familie höher steht", "Sagt den Behörden nichts", BREACH_DE],
        "streets": ["Trägt immer die Farben der Gang", "Gibt der Gang die Hälfte aller Einkünfte, die über den Lebensstil hinausgehen", BREACH_DE],
        "shaman": ["Bindet Geister nur, wenn ein fairer Austausch von Diensten vereinbart ist", "Behandelt Geister mit Respekt und hält jede Abmachung mit ihnen", BREACH_DE],
        "hackers": ["Vernichtet oder löscht nie Informationen", "Verändert sie nur, wenn es eine sichere, leicht wiederherstellbare Kopie gibt", BREACH_DE],
        "wuxia": ["Verletzt keine Unschuldigen", "Nimmt kein Bestechungsgeld, missbraucht keine Macht und dient keinen korrupten Leuten", BREACH_DE],
        "paladin": ["Bricht nie sein Wort", "Verletzt keine Unschuldigen", "Lässt nicht zu, dass Kunst oder Schönheit Schaden nimmt", BREACH_DE],
        "hippocratic": ["Leistet medizinische Hilfe, wann immer es möglich ist", "Verabreicht keine tödliche Medizin", "Behandelt Informationen über Patienten vertraulich", BREACH_DE],
        "soldier": ["Gehorcht Vorgesetzten und belügt sie nie", "Plündert keine Toten und lässt es auch nicht zu", "Verhält sich ehrenhaft nach dem Kriegsrecht; foltert oder verletzt keine Gefangenen", BREACH_DE],
        "akichita": ["Zeigt nie Angst und misst sich mit würdigen Gegnern", "Lässt weder sich noch die Seinen dekadent oder träge werden", "Verletzt nie Schwache oder Unschuldige", BREACH_DE],
        "bushido": ["Befolgt immer die Befehle von Vorgesetzten, was es auch kostet", BREACH_DE],
        "corporate-hackers": ["Nutzt gesetzestreue Matrixnutzer nicht aus", "Setzt keinen tödlichen Code gegen andere Decker ein", BREACH_DE],
        "good-cop": ["Vertritt das Gesetz ohne Angst, Bevorzugung oder Diskriminierung", "Schützt Schutzbedürftige, im Notfall mit dem eigenen Leben", "Verhält sich tadellos und macht seiner Organisation keine Schande", BREACH_DE],
        "hermetic": ["Vernichtet nie Informationen, vor allem kein magisches Wissen", "Sagt immer die Wahrheit und prangert Falschheit an", "Sichert Seltenes und Unbekanntes, statt es zu vernichten", BREACH_DE],
    },
    "amnesia": {
        "surface-loss": ["Behält Aktionsfertigkeiten, hat aber keine Wissensfertigkeiten: der Spielleiter notiert sie mit der vergessenen Vergangenheit und kann verdeckt darauf würfeln", "Im Spiel kostet eine Stufe in einer davon 2 Karma, in jeder anderen das Übliche"],
        "neural-deletion": ["Der Spielleiter erschafft den Charakter und enthüllt Attribute, Fertigkeiten, Vor- und Nachteile und Edge erst im Spiel", "Entfernen kostet das Karma und die Ziele, die der Spielleiter setzt"],
    },
    "phobia": {
        "moderate": ["In seiner Gegenwart: Selbstbeherrschungsprobe (2); misslingt sie, muss er sich davon entfernen"],
        "severe": ["In seiner Gegenwart: Selbstbeherrschungsprobe (5); misslingt sie, flieht er mindestens 5 - Erfolge Kampfrunden davor"],
    },
    "home-ground": {
        "astral-acclimation": ["Ignoriert dort bis zu 2 Punkte Hintergrundstrahlung"],
        "you-know-a-guy": ["Leute von dort sind dem Charakter freundlich gesinnt, solange er es sich nicht verdirbt"],
        "digital-turf": ["Geht verloren, wenn der Charakter mehr als sechs Monate nicht in dem Host war"],
    },
    "natural-immunity": {
        "natural": ["Immun gegen eine natürliche Krankheit oder ein natürliches Toxin, nicht gegen magische"],
        "synthetic": ["Immun gegen eine synthetische Krankheit oder ein synthetisches Toxin, nicht gegen magische"],
    },
    "allergy": {
        "severe": ["1 Kästchen Körperlicher Schaden pro Minute Kontakt, ohne Widerstandsprobe"],
        "extreme": ["1 Kästchen Körperlicher Schaden pro 30 Sekunden Kontakt, ohne Widerstandsprobe; Erste Hilfe, Medizin oder magische Heilung können ihn aufhalten"],
    },
    "prejudiced": {
        "biased": ["Bei Verhandlungen mit ihr erhält die Gegenseite +2 Würfel"],
        "outspoken": ["Bei Verhandlungen mit ihr erhält die Gegenseite +4 Würfel"],
        "radical": ["Bei Verhandlungen mit ihr erhält die Gegenseite +6 Würfel"],
    },
    "scorched": {
        "short-term-memory": FORGETS_DE,
        "long-term-memory": [*FORGETS_DE, "Solange die Auswirkung anhält, gilt der Charakter in einer Aktionsfertigkeit als Ahnungslos"],
        "blackout": ["Erinnert sich an nichts aus der Zeit der Auswirkung, und nichts bringt es zurück"],
        "migraines": ["Solange die Auswirkung anhält, Lichtempfindlichkeit und Übelkeit"],
        "paranoia": ["Solange die Auswirkung anhält, erfordern selbst einfache Kontakte eine Soziale Probe (5), ohne passende Fertigkeit mit Charisma - 1; misslingt sie, reagiert der Charakter ängstlich oder paranoid"],
    },
    "addiction": by_severity(
        "Verlangen {}: braucht {}, sonst eine Entzugsprobe; misslingt sie, Entzug", "Eine misslungene Abhängigkeitsprobe {}",
        ("einmal im Monat", "alle zwei Wochen", "jede Woche", "jeden Tag"),
        ("1 Dosis oder Stunde", "1 Dosis oder Stunde", "2 Dosen oder Stunden", "mindestens 3 Dosen oder Stunden"),
        ("macht sie mittel", "macht sie schwer", "führt zu Ausgebrannt",
         "senkt Konstitution oder Willenskraft, den höheren Wert, und sein Maximum dauerhaft um 1")),
    "sinner-layered": by_sin("Steuern: {} % des Bruttoeinkommens"),
}
assert set(CHOICE_NOTES) <= {e[0] for e in Q}

# Lines that precede an entry (rulings, notes) are kept in source order.
src = pathlib.Path(__file__).read_text(encoding="utf-8").splitlines()
pre = {}
for i, line in enumerate(src):
    if line.startswith("q(\"") and src[i - 1].startswith("# "):
        pre[line.split('"')[1]] = src[i - 1]

rules = ["# Notoriety: Core p.368, GRW p.371; Bad Rep +3: Core p.79, GRW p.89.\n\n" + TRAITS_RULES]
for id, kind, cost, requires, extra, note, en, de in Q:
    lines = ["[[quality]]", f'id = "quality/{id}"', f'kind = "{kind}"']
    if id in pre:
        lines.append(pre[id])
    if cost:
        lines.append(cost)
    if requires:
        lines.append(f"requires = {requires}")
    if id in TAKES_DETAIL:
        lines.append("detail = true")
    extra = with_notoriety(id, extra)
    if extra:
        lines.append(extra)
    if note:
        lines += [f"# {note}", "unmodelled = true"]
    rules.append("\n".join(lines) + "\n")
write("data/qualities.toml", "\n".join(rules))

named = [*TRAITS, *((e[0], e[6], e[7]) for e in Q)]
write("data/lang/en/qualities.toml", texts(named, 1, "sr5", CHOICES, NOTES, kind="quality", choice_notes=CHOICE_NOTES))
write("data/lang/de/qualities.toml", texts(named, 2, "sr5-de", CHOICES, NOTES_DE, kind="quality", choice_notes=CHOICE_NOTES_DE))

# Rule options: readings of Uncouth/Uneducated that leave a cost undoubled (RAW doubles
# every cost, GRW p.94 errata "(Karma-)Kosten").
# option id, quality id, flag, choice id, (en option, en choice, page), (de option, de choice, page)
OPTIONS = [
    ("uncouth-points", "uncouth", "skill-points", "karma-only",
     ("Uncouth: skill points", "Only Karma costs double", 85),
     ("Ungehobelt: Fertigkeitspunkte", "Nur Karmakosten verdoppelt", 95)),
    ("uncouth-specializations", "uncouth", "specializations", "not-doubled",
     ("Uncouth: specializations", "Specializations cost the usual amount", 85),
     ("Ungehobelt: Spezialisierungen", "Spezialisierungen kosten normal", 95)),
    ("uneducated-points", "uneducated", "skill-points", "karma-only",
     ("Uneducated: skill points", "Only Karma costs double", 87),
     ("Ungebildet: Fertigkeitspunkte", "Nur Karmakosten verdoppelt", 94)),
    ("uneducated-specializations", "uneducated", "specializations", "not-doubled",
     ("Uneducated: specializations", "Specializations cost the usual amount", 87),
     ("Ungebildet: Spezialisierungen", "Spezialisierungen kosten normal", 94)),
]

(root / "data/options").mkdir(exist_ok=True)
for id, quality, flag, choice, _, _ in OPTIONS:
    write(f"data/options/{id}.toml",
        f'[[choice]]\nid = "{choice}"\n\n[[choice.patch]]\nfile = "qualities.toml"\n'
        f'id = "quality/{quality}"\nset = {{ "effects.cost.{flag}" = false }}\n')

# These files in data/options are written by hand, only their texts are here.
BY_HAND = [
    ("initiation-at-creation", None, None, "any-level",
     ("Initiation at creation", "Allowed for everyone", 324),
     ("Initiation bei der Erschaffung", "Für alle erlaubt", 100)),
    ("power-points-in-play", None, None, "five-karma",
     ("Mystic adepts: Power Points in play", "5 Karma each, up to Magic", 279),
     ("Magieradepten: Kraftpunkte im Spiel", "Je 5 Karma, bis zur Magie", 276)),
    ("whole-body-limbs", None, None, "arms-and-legs",
     ("Cyberlimbs: tests with the whole body", "Only arms and legs, not torso and skull", 455),
     ("Cybergliedmaßen: Proben mit dem ganzen Körper", "Nur Arme und Beine, nicht Torso und Schädel", 461)),
]

def option_text(lang, book):
    return "\n".join(
        f'["option/{id}"]\nname = "{texts[0]}"\nsource = {{ book = "book/{book}", page = {texts[2]} }}\n'
        f'choices = {{ {choice} = "{texts[1]}" }}\n'
        for id, _, _, choice, *langs in BY_HAND + OPTIONS for texts in [langs[lang]]
    )

write("data/lang/en/options.toml", option_text(0, "sr5"))
write("data/lang/de/options.toml", option_text(1, "sr5-de"))
