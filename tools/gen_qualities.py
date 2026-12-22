# Generates data/qualities.toml and its en/de text files: metatype traits, then the
# core rulebook positive and negative qualities, then Street Grimoire's.
# Usage: python -I tools/gen_qualities.py .
import sys, pathlib

sys.path.insert(0, str(pathlib.Path(__file__).parent))  # -I leaves tools/ off sys.path
from gen_common import root, write, texts

TRAITS_RULES = '''[[quality]]
id = "low-light-vision"
kind = "positive"

[[quality]]
id = "thermographic-vision"
kind = "positive"

[[quality]]
id = "pathogen-toxin-resistance"
kind = "positive"
effects = [
    { dice = { pool = { test = "toxin-resistance" }, by = 2 } },
    { dice = { when = "resisting-pathogens", by = 2 } },
]

[[quality]]
id = "reach"
kind = "positive"
effects = [{ modify = { stat = "reach", by = 1 } }]

[[quality]]
id = "dermal-armor"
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
NOT_WEAK = '{ not = { quality = "weak-immune-system" } }'

# id, kind, cost line, requires, extra (raw TOML lines), unmodelled note (None = modelled),
# (en name, page), (de name, page)
Q = []
def q(id, kind, cost, en, de, requires=None, extra=None, note=None):
    Q.append((id, kind, cost, requires, extra, note, en, de))

P, N = "positive", "negative"
q("ambidextrous", P, "karma = 4", ("Ambidextrous", 71), ("Beidhändigkeit", 83),
  note="No off-hand penalty.")
q("analytical-mind", P, "karma = 5", ("Analytical Mind", 72), ("Analytischer Geist", 83),
  extra='effects = [{ dice = { pool = { attribute = "logic" }, by = 2, when = "analysing-clues" } }]')
q("aptitude", P, "karma = 14", ("Aptitude", 72), ("Talentiert", 86),
  extra='''# One skill may reach 7 at creation (Core p.72 / GRW p.86); 13 later is career play.
# Ruling (user, 2026-12-20): knowledge and language skills too, also 7 at creation
# (Core p.88 / GRW p.72 and the (13) column of Core p.107 / GRW p.107 over the
# plain knowledge cap of Core p.91 / GRW p.75).
effects = [{ modify = { stat = { skill-max = "chosen" }, by = 1 } }]''')
q("astral-chameleon", P, "karma = 10", ("Astral Chameleon", 72), ("Astrales Chamäleon", 83),
  requires=MAGIC)
q("bilingual", P, "karma = 5", ("Bilingual", 72), ("Zweisprachig", 87),
  extra='effects = [{ modify = { stat = "native-languages", by = 1 } }]')
q("blandness", P, "karma = 8", ("Blandness", 72), ("Unauffälligkeit", 86))
q("catlike", P, "karma = 7", ("Catlike", 72), ("Katzenhaft", 84),
  extra='effects = [{ dice = { pool = { skill = "sneaking" }, by = 2 } }]')
q("codeslinger", P, "karma = 10", ("Codeslinger", 72), ("Programmiergenie", 85),
  extra='effects = [{ dice = { pool = { matrix-action = "chosen" }, by = 2 } }]')
q("double-jointed", P, "karma = 6", ("Double-Jointed", 72), ("Gummigelenke", 84),
  extra='effects = [{ dice = { pool = { skill = "escape-artist" }, by = 2 } }]')
q("exceptional-attribute", P, "karma = 14", ("Exceptional Attribute", 72),
  ("Außergewöhnliches Attribut", 83),
  requires='{ not = { quality = "lucky" } }', extra=EXCEPTIONAL_EFFECTS)
q("first-impression", P, "karma = 11", ("First Impression", 74), ("Soziales Chamäleon", 86),
  extra='effects = [{ dice = { pool = { category = "social" }, by = 2, when = "first-meeting" } }]')
# Core p.74 / GRW p.84. Ruling (user): Sorcery available or technomancer; Adept Spell joins later.
q("focused-concentration", P, "ratings = [4, 8, 12, 16, 20, 24]", ("Focused Concentration", 74),
  ("Erhöhte Konzentrationsfähigkeit", 84),
  requires='{ any = [{ skill = "spellcasting" }, { magic-type = "technomancer" }] }',
  extra='effects = [{ modify = { stat = "sustain-free", by = [1, 2, 3, 4, 5, 6] } }]')
q("gearhead", P, "karma = 11", ("Gearhead", 74), ("Rennpilot", 85),
  note="Speed or Handling +1 for 1D6 minutes in vehicle combat or chases (GRW p.85 errata).")
q("guts", P, "karma = 10", ("Guts", 74), ("Mut", 85),
  extra='effects = [{ dice = { when = "resisting-fear", by = 2 } }]')
# Not with Pain Resistance (Core p.74, GRW p.84); pain editor and damage compensators join in stage 9.
q("high-pain-tolerance", P, "ratings = [7, 14, 21]", ("High Pain Tolerance", 74),
  ("Hohe Schmerztoleranz", 84), requires='{ not = { adept-power = "pain-resistance" } }',
  extra='effects = [{ modify = { stat = "wound-boxes-ignored", by = [1, 2, 3] } }]')
HOME_GROUND = ["astral-acclimation", "you-know-a-guy", "digital-turf", "the-transporter",
               "on-the-lam", "street-politics"]
q("home-ground", P, "karma-parts.category = [\n    "
  + ",\n    ".join(f'{{ id = "{c}", karma = 10 }}' for c in HOME_GROUND) + ",\n]",
  ("Home Ground", 74), ("Vertrautes Terrain", 87),
  extra='''# Once per category (Core p.75, GRW p.87); `detail` may name the place or host.
repeatable = true
# The Transporter: chase tests and Sneaking per GRW p.87; Core p.75 says Evasion tests (DE wins).
effects = [
    { dice = { when = "in-home-ground-host", by = { category = { digital-turf = 2 } } } },
    { dice = { when = "chasing-on-home-ground", by = { category = { the-transporter = 2 } } } },
    { dice = { pool = { skill = "sneaking" }, by = { category = { the-transporter = 2 } }, when = "evading-on-home-ground" } },
    { dice = { when = "finding-a-hideout", by = { category = { on-the-lam = 2 } } } },
    { dice = { when = "gang-knowledge", by = { category = { street-politics = 2 } } } },
]''',
  note="Astral Acclimation (background count) and You Know a Guy (Street Cred).")
q("human-looking", P, "karma = 6", ("Human-Looking", 75), ("Menschliches Aussehen", 85),
  requires='{ any = [{ metatype = "elf" }, { metatype = "dwarf" }, { metatype = "ork" }] }')
# The pick's `limits` split the levels over the limits (Core p.75, GRW p.84).
q("indomitable", P, "ratings = [8, 16, 24]", ("Indomitable", 75), ("Durchsetzungskraft", 84),
  extra='effects = [{ modify = { stat = { limit = "chosen" }, by = 1 } }]')
# Technical skills per GRW p.86; Core p.75 says Mechanical tests (DE wins).
q("juryrigger", P, "karma = 10", ("Juryrigger", 75), ("Technisches Improvisationstalent", 86),
  extra='''effects = [
    { dice = { pool = { category = "technical" }, by = 2, when = "juryrigging" } },
    { threshold = { pool = { category = "technical" }, by = -1, when = "juryrigging" } },
]''')
q("lucky", P, "karma = 12", ("Lucky", 76), ("Glück", 84),
  requires='{ not = { quality = "exceptional-attribute" } }',
  extra='effects = [{ modify = { stat = { attribute-max = "edge" }, by = 1 } }]')
q("magic-resistance", P, "ratings = [6, 12, 18, 24]", ("Magic Resistance", 76),
  ("Magieresistenz", 85), requires='{ not = "magic" }',
  extra='effects = [{ dice = { when = "resisting-spells", by = [1, 2, 3, 4] } }]')
# Awakened only per the mentor spirit rules (Core p.320 / GRW p.319), not the quality text.
q("mentor-spirit", P, "karma = 5", ("Mentor Spirit", 76), ("Schutzgeist", 86), requires=MAGIC,
  extra='mentor = "any"')
q("natural-athlete", P, "karma = 7", ("Natural Athlete", 76), ("Bewegungstalent", 84),
  extra='''effects = [
    { dice = { pool = { skill = "running" }, by = 2 } },
    { dice = { pool = { skill = "gymnastics" }, by = 2 } },
]''')
q("natural-hardening", P, "karma = 10", ("Natural Hardening", 76), ("Natürliche Härte", 85),
  extra='effects = [{ modify = { stat = "biofeedback-filtering", by = 1 } }]')
q("natural-immunity", P, 'karma-parts.kind = [{ id = "natural", karma = 4 }, { id = "synthetic", karma = 10 }]', ("Natural Immunity", 76),
  ("Natürliche Immunität", 85), requires=NOT_WEAK)
q("photographic-memory", P, "karma = 6", ("Photographic Memory", 76),
  ("Fotografisches Gedächtnis", 84),
  extra='effects = [{ dice = { pool = { test = "memory" }, by = 2 } }]')
q("quick-healer", P, "karma = 3", ("Quick Healer", 77), ("Schnellheilung", 85),
  extra='effects = [{ dice = { when = "healing", by = 2 } }]')
q("resistance-to-pathogens-toxins", P, 'karma-parts.resists = [{ id = "pathogens", karma = 4 }, { id = "toxins", karma = 4 }, { id = "both", karma = 8 }]', ("Resistance to Pathogens/Toxins", 77),
  ("Pathogen- und Toxinresistenz", 85), requires=NOT_WEAK,
  extra='''effects = [
    { dice = { pool = { test = "toxin-resistance" }, by = { resists = { toxins = 1, both = 1 } } } },
    { dice = { when = "resisting-pathogens", by = { resists = { pathogens = 1, both = 1 } } } },
]''')
# Core p.77 / GRW p.84; `spirit` names the type. Watchers and minions are no spirit type here.
q("spirit-affinity", P, "karma = 7", ("Spirit Affinity", 77), ("Freundliche Geister", 84),
  requires=MAGIC, extra='''effects = [
    { dice = { pool = { spirit = { skill = "binding", type = "chosen" } }, by = 1 } },
    { modify = { stat = { spirit-services = "chosen" }, by = 1 } },
]''')
q("toughness", P, "karma = 9", ("Toughness", 77), ("Zähigkeit", 87),
  extra='effects = [{ dice = { pool = { test = "damage-resistance" }, by = 1 } }]')
q("will-to-live", P, "ratings = [3, 6, 9]", ("Will to Live", 77), ("Überlebenswille", 86),
  extra='effects = [{ modify = { stat = "overflow", by = [1, 2, 3] } }]')

q("addiction", N, 'karma-parts.severity = [{ id = "mild", karma = 4 }, { id = "moderate", karma = 9 }, { id = "severe", karma = 20 }, { id = "burnout", karma = 25 }]', ("Addiction", 77), ("Abhängigkeit", 88),
  extra='''# Core p.77-78 / GRW p.88. Ruling (user, 2026-12-19): "all Social Tests" = Social skills
# plus the Charisma-based tests. Withdrawal hits Mental or Physical tests by the kind of
# dependency; the kind is only the condition text until stage 9 drugs give it a target.
effects = [
    { dice = { pool = { category = "social" }, by = { severity = { severe = -2, burnout = -3 } } } },
    { dice = { pool = { test = "composure" }, by = { severity = { severe = -2, burnout = -3 } } } },
    { dice = { pool = { test = "judge-intentions" }, by = { severity = { severe = -2, burnout = -3 } } } },
    { dice = { by = { severity = { mild = -2, moderate = -4, severe = -4, burnout = -6 } }, when = "in-withdrawal" } },
]''')
# Ruling: Physical Tests = tests using a Physical attribute (GRW p.89); while exposed (GRW p.89, DE wins).
q("allergy", N, 'karma-parts.prevalence = [{ id = "uncommon", karma = 2 }, { id = "common", karma = 7 }]\n'
  'karma-parts.severity = [{ id = "mild", karma = 3 }, { id = "moderate", karma = 8 }, { id = "severe", karma = 13 }, { id = "extreme", karma = 18 }]', ("Allergy", 78), ("Allergie", 88),
  extra='''effects = [
    { dice = { pool = { attributes = "physical" }, by = { severity = { mild = -2, moderate = -4 } }, when = "allergen-exposure" } },
    { dice = { by = { severity = { severe = -4, extreme = -6 } }, when = "allergen-exposure" } },
    { dice = { by = { severity = { mild = -1, moderate = -2, severe = -3, extreme = -4 } }, when = "allergen-attack" } },
]''')
q("astral-beacon", N, "karma = 10", ("Astral Beacon", 78), ("Astrales Leuchtfeuer", 89),
  requires=MAGIC)
q("bad-luck", N, "karma = 12", ("Bad Luck", 79), ("Unglück", 95))
q("bad-rep", N, "karma = 7", ("Bad Rep", 79), ("Berüchtigt", 89))
q("code-of-honor", N, "karma = 15", ("Code of Honor", 79), ("Ehrenkodex", 89))
q("codeblock", N, "karma = 10", ("Codeblock", 80), ("Programmierniete", 92),
  extra='''# Not on actions the character is never likely to take (Core p.80 / GRW p.92):
# left to the GM, not checked.
effects = [{ dice = { pool = { matrix-action = "chosen" }, by = -2 } }]''')
q("combat-paralysis", N, "karma = 12", ("Combat Paralysis", 80), ("Kampflähmung", 92),
  extra='''# Initiative halved on the first combat turn, rounded down per GRW p.92 (Core p.80
# rounds up; DE wins). Applied by the play sheet; also in astral and Matrix combat (GRW).
effects = [
    { dice = { pool = { test = "surprise" }, by = -3 } },
    { threshold = { pool = { test = "composure" }, by = 1, when = "in-combat" } },
]''')
q("dependents", N, 'karma-parts.commitment = [{ id = "occasional-nuisance", karma = 3 }, { id = "regular-inconvenience", karma = 6 }, { id = "close-family", karma = 9 }]', ("Dependents", 80), ("Verpflichtungen", 95))
q("distinctive-style", N, "karma = 5", ("Distinctive Style", 80), ("Auffälliger Stil", 89))
q("elf-poser", N, "karma = 6", ("Elf Poser", 81), ("Elfenposer", 90),
  requires='{ metatype = "human" }')
q("gremlins", N, "ratings = [4, 8, 12, 16]", ("Gremlins", 81), ("Gremlins", 91))
# Core p.81 / GRW p.92: one active skill group, never one the character can't use.
q("incompetent", N, "karma = 5", ("Incompetent", 81), ("Inkompetenz", 92),
  extra="""effects = [
    { unaware = { group = "chosen" } },
    { forbid-skills = { group = "chosen" } },
]""")
# Levels: 10 / 15 Karma (Core p.81, GRW p.92).
q("insomnia", N, "ratings = [10, 15]", ("Insomnia", 81), ("Schlaflosigkeit", 92))
q("loss-of-confidence", N, "karma = 10", ("Loss of Confidence", 82), ("Verunsichert", 96),
  extra='''# Core p.82 / GRW p.96. No specialization and no Edge on the skill's tests: the play
# sheet applies that once specializations are in dice pools.
# Ruling (user, 2026-12-20): any skill rated 4+, knowledge and language skills too.
skill-min = 4
effects = [{ dice = { pool = { skill = "chosen" }, by = -2 } }]''')
q("low-pain-tolerance", N, "karma = 9", ("Low Pain Tolerance", 82),
  ("Niedrige Schmerztoleranz", 92),
  extra='effects = [{ modify = { stat = "wound-interval", by = -1 } }]')
q("ork-poser", N, "karma = 6", ("Ork Poser", 82), ("Orkposer", 92),
  requires='{ any = [{ metatype = "human" }, { metatype = "elf" }] }')
q("prejudiced", N, 'karma-parts.group = [{ id = "common", karma = 5 }, { id = "specific", karma = 3 }]\n'
  'karma-parts.degree = [{ id = "biased", karma = 0 }, { id = "outspoken", karma = 2 }, { id = "radical", karma = 5 }]', ("Prejudiced", 82), ("Vorurteile", 96))
q("scorched", N, "karma = 10", ("Scorched", 83), ("Gezeichnet", 90),
  note="BTL requires a BTL addiction; Black or Psychotropic IC requires a decker or technomancer. IC: Composure (4) test or panic (GRW p.91 errata).")
q("sensitive-system", N, "karma = 12", ("Sensitive System", 83), ("Immunabstoßung", 92),
  note="Cyberware Essence doubled, no bioware; Body + Willpower (4) test before Drain or Fading (GRW p.92 errata).")
q("simsense-vertigo", N, "karma = 5", ("Simsense Vertigo", 83), ("Simsinn-Desorientierung", 93),
  extra='effects = [{ dice = { by = -2, when = "using-ar-vr-simsense" } }]')
q("sinner-layered", N, 'karma-parts.sin = [{ id = "national", karma = 5 }, { id = "criminal", karma = 10 }, { id = "corporate-limited", karma = 15 }, { id = "corporate", karma = 25 }]', ("SINner (Layered)", 84), ("SIN-Mensch", 93),
  note="Grants a SIN.")
q("social-stress", N, "karma = 8", ("Social Stress", 85), ("Sozialstress", 94),
  extra='''effects = [
    { glitch = { pool = { skill = "leadership" }, by = -1 } },
    { glitch = { pool = { skill = "etiquette" }, by = -1 } },
]''')
# Magic users only per GRW p.90; Core p.85 is silent (DE wins). `spirit` names the type.
q("spirit-bane", N, "karma = 7", ("Spirit Bane", 85), ("Feindliche Geister", 90), requires=MAGIC,
  extra='''effects = [
    { dice = { pool = { spirit = { skill = "summoning", type = "chosen" } }, by = -2 } },
    { dice = { pool = { spirit = { skill = "binding", type = "chosen" } }, by = -2 } },
    { opposed = { pool = { spirit = { skill = "banishing", type = "chosen" } }, by = 2 } },
]''')
q("uncouth", N, "karma = 14", ("Uncouth", 85), ("Ungehobelt", 95),
  extra='''# Core p.85 / GRW p.95: every cost of Social skills doubles, points and Karma,
# specializations included.
effects = [
    { cost = { skills = { category = "social" }, factor = 2, skill-points = true, specializations = true } },
    { forbid-groups = { category = "social" } },
    { unaware = { category = "social" } },
    { dice = { by = -2, when = "resisting-impulsive-acts" } },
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
  extra='effects = [{ dice = { pool = { attribute = "agility" }, by = -2, when = "unsteady-hands-episode" } }]')
q("weak-immune-system", N, "karma = 10", ("Weak Immune System", 87),
  ("Schwaches Immunsystem", 93),
  requires='{ not = { any = [{ quality = "natural-immunity" }, { quality = "resistance-to-pathogens-toxins" }] } }',
  note="Disease and toxin resistance penalties.")

# Street Grimoire (SG p.176-178, p.199 / SG-DE p.206-209, p.230-231).
def sg(id, kind, cost, en, de, **more):
    q(id, kind, cost, (*en, "sg"), (*de, "sg-de"), **more)

ADEPTS = '{ any = [{ magic-type = "adept" }, { magic-type = "mystic-adept" }] }'
# Improved Ability's skills per Way: active skills only.
IMPROVED = 'id = "improved-ability", skills = '

def way(id, cost, en, de, powers=(), before="", after="", mentor=None, effects=None, note=None):
    """A Way: `powers` are ids or raw `{ ... }` bodies; `before` a comment for the list,
    `after` other raw `way` keys."""
    keys = ["powers = [\n" + "".join(
        "    { " + (p if "=" in p else f'id = "{p}"') + " },\n" for p in powers) + "]"] if powers else []
    lines = ([f'mentor = "{mentor}"'] if mentor else []) + ([effects] if effects else [])
    lines += [before] if before else []
    lines += [f"way.{k}" for k in keys + ([after] if after else [])] or ["way = {}"]
    sg(id, P, f"karma = {cost}", en, de, requires=ADEPTS, extra="\n".join(lines), note=note)

FOCUS = "Bonding a {} costs 2 Karma less (stage 9)."
QI_FOCUS = FOCUS.format("qi focus for a listed Improved Ability")
way("artisans-way", 20, ("The Artisan's Way", 176), ("Der Weg des Handwerkers", 208),
    ["analytics", "enhanced-perception", "heightened-concentration",
     IMPROVED + '[{ category = "technical" }, { category = "vehicle" }]',
     'id = "improved-potential", limits = ["mental"]', "metabolic-control", "three-dimensional-memory"],
    note="Adept Centering for Vehicle and Technical skills (stage 10). " + QI_FOCUS)
way("artists-way", 20, ("The Artist's Way", 176), ("Der Weg des Künstlers", 209),
    ["astral-perception", "cool-resolve", "enhanced-perception", IMPROVED + '[{ skill = "artisan" }]',
     "kinesics-mastery", "metabolic-control", "voice-control"],
    before="# EN also lists Three-Dimensional Memory; DE wins.",
    note="Adept Centering for artistic Performance and Artisan tests (stage 10). " + QI_FOCUS)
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
    { dice = { pool = { skill = "animal-handling" }, by = 1, when = "handling-animals-not-prey" } },
    { dice = { pool = { skill = "animal-handling" }, by = 4, when = "handling-mentors-animal" } },
]''')
way("burnouts-way", 15, ("The Burnout's Way", 177), ("Der Weg des Ausgebrannten", 207),
    note="Standard augmentations count as alphaware for Essence (stage 9); lost after +2 Magic (stage 10).")
way("invisible-way", 20, ("The Invisible Way", 177), ("Der Unsichtbare Weg", 209),
    ["blind-fighting", "combat-sense", "critical-strike", "enhanced-perception", "killing-hands",
     "motion-sense", "nerve-strike", "skate", "three-dimensional-memory", "traceless-walk", "wall-running"],
    before="# EN also lists Light Body (errata: was Great Leap); DE wins.", note=FOCUS.format("qi focus for Improved Ability with a non-combat physical skill"))
way("magicians-way", 20, ("The Magician's Way", 178), ("Der Weg des Zauberers", 209),
    after='except = ["improved-reflexes"]', note="Every metamagic is open (SG-DE errata; stage 10).")
way("speakers-way", 20, ("The Speaker's Way", 178), ("Der Weg des Sprechers", 209),
    ["analytics", "cool-resolve", "enhanced-perception", IMPROVED + '[{ category = "social" }]',
     'id = "improved-potential", limits = ["mental", "social"]', "kinesics-mastery",
     "three-dimensional-memory", "voice-control"],
    note="+1 die with Flexible Signature and Masking (stage 10). " + QI_FOCUS)
way("spiritual-way", 20, ("The Spiritual Way", 178), ("Der Geisterweg", 208),
    ["astral-perception", "elemental-strike", "elemental-weapon", "enhanced-perception",
     "killing-hands", "magic-sense", "mystic-armor"], after="other-way = true", mentor="any",
    effects='''effects = [
    { dice = { pool = { skill = "summoning" }, by = 1 } },
    { dice = { pool = { skill = "binding" }, by = 1 } },
    { dice = { pool = { skill = "banishing" }, by = 1 } },
    { dice = { pool = { category = "social" }, by = 2, when = "same-mentor-spirit" } },
]''')
way("warriors-way", 20, ("The Warrior's Way", 178), ("Der Weg des Kriegers", 208),
    ["blind-fighting", "combat-sense", "counterstrike", "critical-strike",
     IMPROVED + '[{ category = "combat" }]', 'id = "improved-potential", limits = ["physical"]',
     "killing-hands", "missile-mastery", "motion-sense", "rapid-draw"],
    before="# Improved Ability: EN any skill, DE combat skills; DE wins.", note=FOCUS.format("weapon focus"))
sg("spirit-champion", P, "karma = 14", ("Spirit Champion", 199), ("Held der Geisterwelt", 231), requires=MAGIC,
  extra='''effects = [
    { dice = { pool = { skill = "summoning" }, by = 1, when = "summoning-with-extra-reagents" } },
    { dice = { pool = { skill = "binding" }, by = 1 } },
]''', note="Binding takes only Force x 20 drams of reagents.")
sg("spirit-pariah", N, "karma = 14", ("Spirit Pariah", 199), ("Ausgestoßener der Geisterwelt", 230), requires=MAGIC,
  extra='effects = [{ dice = { pool = { skill = "binding" }, by = -1 } }]',
  note="Summoning takes Force x 5 drams of reagents, Binding Force x 30.")

# Notoriety per quality (see the header comment it writes).
NOTORIETY = {id: -1 for id in ["blandness", "first-impression", "lucky"]}
NOTORIETY |= {id: 1 for id in [
    "addiction", "bad-luck", "combat-paralysis", "elf-poser", "gremlins", "incompetent",
    "ork-poser", "scorched", "spirit-bane", "uncouth", "uneducated", "weak-immune-system",
]}
NOTORIETY |= {"bad-rep": 3, "sinner-layered": "{ sin = { criminal = 1 } }"}

def with_notoriety(id, extra):
    if id not in NOTORIETY:
        return extra
    effect = f'{{ modify = {{ stat = "notoriety", by = {NOTORIETY[id]} }} }}'
    if not extra:
        return f"effects = [{effect}]"
    head, sep, body = extra.partition("effects = [")
    body = body.removesuffix("]").strip().rstrip(",")
    return head + "effects = [\n    " + body + ",\n    " + effect + ",\n]"

# Lines that precede an entry (rulings, notes) are kept in source order.
src = pathlib.Path(__file__).read_text(encoding="utf-8").splitlines()
pre = {}
for i, line in enumerate(src):
    if line.startswith("q(\"") and src[i - 1].startswith("# "):
        pre[line.split('"')[1]] = src[i - 1]

rules = ["# Notoriety: Core p.368, GRW p.371; Bad Rep +3: Core p.79, GRW p.89.\n\n" + TRAITS_RULES]
for id, kind, cost, requires, extra, note, en, de in Q:
    lines = ["[[quality]]", f'id = "{id}"', f'kind = "{kind}"']
    if id in pre:
        lines.append(pre[id])
    lines.append(cost)
    if requires:
        lines.append(f"requires = {requires}")
    extra = with_notoriety(id, extra)
    if extra:
        lines.append(extra)
    if note:
        lines += [f"# {note}", "unmodelled = true"]
    rules.append("\n".join(lines) + "\n")
write("data/qualities.toml", "\n".join(rules))

en = [(t[0], t[1]) for t in TRAITS] + [(e[0], e[6]) for e in Q]
de = [(t[0], t[2]) for t in TRAITS] + [(e[0], e[7]) for e in Q]
write("data/lang/en/qualities.toml", texts(en, 1, "sr5"))
write("data/lang/de/qualities.toml", texts(de, 1, "sr5-de"))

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
        f'id = "{quality}"\nset = {{ "effects.cost.{flag}" = false }}\n')

def option_text(lang, book):
    return "\n".join(
        f'[{id}]\nname = "{texts[0]}"\nsource = {{ book = "{book}", page = {texts[2]} }}\n'
        f'choices = {{ {choice} = "{texts[1]}" }}\n'
        for id, _, _, choice, *langs in OPTIONS for texts in [langs[lang]]
    )

write("data/lang/en/options.toml", option_text(0, "sr5"))
write("data/lang/de/options.toml", option_text(1, "sr5-de"))
