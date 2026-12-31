# Generates data/adept-powers.toml and its en/de text files.
# Usage: python -I tools/gen_powers.py .
# Pages: heading pages, Core / GRW unless the entry names its books. Costs in Power Points.
# Of the activation the data has whether there is one; what it takes is in the notes. EN/DE differences (DE wins): attribute
# boost / improved physical attribute cap +4 from all sources (DE p.78, EN augmented
# max); improved potential and kinesics +1 per level (DE); voice control Social limit.
import sys, pathlib

sys.path.insert(0, str(pathlib.Path(__file__).parent))  # -I leaves tools/ off sys.path
from gen_common import root, q, write, texts

P = []
def p(id, en, de, cost, choice, unmodelled, activation, note, max_level=None, requires=None):
    P.append((id, en, de, cost, choice, unmodelled, activation, note, max_level, requires))

# cost: ("cost", n) one-off, ("per-level", n), ("levels", [total per level])
p("adrenaline-boost", ("Adrenaline Boost", 308), ("Adrenalinschub", 308), ("per-level", 0.25), None, False, "free", "+2 Initiative score per level this turn, Drain = level")
p("astral-perception", ("Astral Perception", 309), ("Astrale Wahrnehmung", 308), ("cost", 1), None, False, "simple", "astral perception; adepts need it for Assensing (Core p.69 / GRW p.70)")
p("attribute-boost", ("Attribute Boost (Attribute)", 309), ("Attributsschub (Attribut)", 308), ("per-level", 0.25), "attribute", False, "simple", "Magic + level test, +hits (dice only), Drain = level; Body/Agility/Reaction/Strength")
p("combat-sense", ("Combat Sense", 309), ("Kampfsinn", 309), ("per-level", 0.5), None, False, None, "+1 die per level on defense tests; Perception test before surprise")
p("critical-strike", ("Critical Strike (Skill)", 309), ("Kritischer Schlag (Fertigkeit)", 310), ("cost", 0.5), "skill", False, None, "+1 DV; Unarmed, Clubs, Blades, Astral Combat or one Exotic Melee Weapon")
p("danger-sense", ("Danger Sense", 309), ("Gefahrensinn", 309), ("per-level", 0.25), None, False, None, "+1 die per level on Surprise tests")
p("enhanced-perception", ("Enhanced Perception", 309), ("Verbesserte Wahrnehmung", 311), ("per-level", 0.5), None, False, None, "+1 die per level on Perception and Assensing")
p("enhanced-accuracy", ("Enhanced Accuracy (Skill)", 309), ("Erhöhte Präzision (Fertigkeit)", 308), ("cost", 0.25), "skill", False, None, "weapon Accuracy +1; Combat skill except Unarmed")
p("improved-ability", ("Improved Ability (Skill)", 309), ("Verbesserte Fertigkeit (Fertigkeit)", 311), ("per-level", 0.5), "skill", False, None, "+level skill rating; Combat/Physical/Social/Technical/Vehicle skill, no groups; cap ceil(1.5 × natural)")
p("improved-physical-attribute", ("Improved Physical Attribute", 309), ("Gesteigertes Körperliches Attribut", 309), ("per-level", 1), "attribute", False, None, "+level augmented; Body/Agility/Reaction/Strength")
p("improved-potential", ("Improved Potential (Limit)", 309), ("Erhöhtes Potenzial (Limit)", 309), ("per-level", 0.5), "limit", False, None, "+1 limit per level (DE)")
p("improved-reflexes", ("Improved Reflexes", 310), ("Gesteigerte Reflexe", 309), ("levels", [1.5, 2.5, 3.5]), None, False, None, "+level Reaction, +level D6 Initiative (max 5D6); no stacking")
p("improved-sense", ("Improved Sense", 310), ("Geschärfter Sinn", 309), ("cost", 0.25), "detail", False, None, "one sense each; Direction Sense +2 Navigation, Improved Tactile +2 tactile Perception")
p("killing-hands", ("Killing Hands", 310), ("Todeskralle", 310), ("cost", 0.5), None, False, "free", "unarmed attacks magical, Stun or Physical")
p("kinesics", ("Kinesics", 310), ("Körpersprache", 309), ("per-level", 0.25), None, False, None, "+1 die per level resisting Social tests and emotion reading")
p("light-body", ("Light Body", 310), ("Leichter Körper", 310), ("per-level", 0.25), None, False, None, "jump distance Agility + level, +1 die per level Gymnastics jumping, fall -level m")
p("missile-parry", ("Missile Parry", 310), ("Geschossparade", 309), ("per-level", 0.25), None, False, "interrupt -5", "+1 die per level defending against slow projectiles")
p("mystic-armor", ("Mystic Armor", 310), ("Mystischer Panzer", 310), ("per-level", 0.5), None, False, None, "+level Armor, also astral, no encumbrance")
p("natural-immunity", ("Natural Immunity", 311), ("Natürliche Immunität", 310), ("per-level", 0.25), None, False, None, "+1 die per level resisting toxins and disease")
p("pain-resistance", ("Pain Resistance", 311), ("Schmerzresistenz", 310), ("per-level", 0.5), None, False, None, "ignore level boxes for wound modifiers; +2 dice per level withstanding pain")
p("rapid-healing", ("Rapid Healing", 311), ("Beschleunigte Heilung", 308), ("per-level", 0.5), None, False, None, "+1 die per level on healing tests (own and applied)")
p("wall-running", ("Wall Running", 311), ("Wandlaufen", 311), ("cost", 0.5), None, False, "simple", "Running + Strength [Magic], hits = meters")
p("spell-resistance", ("Spell Resistance", 311), ("Magieresistenz", 310), ("per-level", 0.5), None, False, None, "+1 die per level resisting spells, preparations, rituals, Innate Spell")
p("traceless-walk", ("Traceless Walk", 311), ("Spurloser Schritt", 310), ("cost", 1), None, False, None, "narrative: -4 hearing Perception, -2 non-visual tracking against the adept")
p("voice-control", ("Voice Control", 311), ("Stimmkontrolle", 310), ("per-level", 0.5), None, False, None, "+level dice Impersonation + Charisma fooling; +1 Social limit per level while used")

# Street Grimoire p.169-176 / Strassengrimoire p.195-206.
p("analytics", ("Analytics", 169, "sg"), ("Analytik", 195, "sg-de"), ("per-level", 0.5), None, False, None, "+1 die per level on pattern, evidence, observation and puzzle tests")
p("animal-empathy", ("Animal Empathy", 169, "sg"), ("Tierempathie", 205, "sg-de"), ("per-level", 0.25), None, False, None, "+1 die per level on Animal Handling, also to scare animals")
p("authoritative-tone", ("Authoritative Tone", 169, "sg"), ("Gebieterischer Ton", 199, "sg-de"), ("per-level", 0.25), None, False, None, "+1 die per level on Opposed Social tests the adept initiates", max_level=3)
p("berserk", ("Berserk", 169, "sg"), ("Berserker", 195, "sg-de"), ("cost", 1), None, True, "simple", "+1 Physical, -1 Mental attributes (min 1) for Magic × 2 Combat Turns; Willpower + Charisma (Magic / 2) to end early; Drain Magic / 2 round up")
p("berserkers-rage", ("Berserker's Rage", 169, "sg"), ("Berserkerwut", 195, "sg-de"), ("cost", 1), None, True, "complex", "Berserk at +2 / -2 for Magic × 4 Combat Turns; Willpower + Charisma (9 - Magic, min 3) to end early; Drain Magic / 2 round up", requires="berserk")
p("blind-fighting", ("Blind Fighting", 169, "sg"), ("Blindkampf", 196, "sg-de"), ("cost", 0.5), None, False, None, "penalty for poor visibility 1 lower")
p("cloak", ("Cloak", 169, "sg"), ("Mystischer Mantel", 203, "sg-de"), ("per-level", 0.25), None, False, None, "+1 die per level resisting Detection spells")
p("cool-resolve", ("Cool Resolve", 170, "sg"), ("Kalte Entschlossenheit", 201, "sg-de"), ("per-level", 1), None, False, None, "+1 die per level on Opposed Social tests, active and resisting")
p("counterstrike", ("Counterstrike", 170, "sg"), ("Gegenangriff", 199, "sg-de"), ("per-level", 1), None, False, "interrupt -5", "after a successful Block, +level + net hits dice on the next melee attack")
p("elemental-body", ("Elemental Body", 170, "sg"), ("Elementarer Körper", 197, "sg-de"), ("cost", 1), "element", True, "complex", "elemental field, DV (Magic × 2)P, AP -(Magic / 2), also against melee attackers; lasts Magic Initiative Passes; Drain Magic / 2 + passes active", requires="elemental-strike")
p("elemental-strike", ("Elemental Strike", 170, "sg"), ("Elementarer Schlag", 197, "sg-de"), ("cost", 0.5), "element", True, "simple", "elemental effect on Killing Hands attacks for Magic Combat Turns", requires="killing-hands")
p("elemental-weapon", ("Elemental Weapon", 170, "sg"), ("Elementare Waffe", 197, "sg-de"), ("cost", 0.5), "element", True, "simple", "elemental effect through a weapon focus for Magic Combat Turns", requires='gear = "focus/weapon"')
p("empathic-healing", ("Empathic Healing", 171, "sg"), ("Empathische Heilung", 198, "sg-de"), ("cost", 0.5), None, True, "see text", "Magic + Willpower, each hit moves one box of Physical damage to the adept; - lost Essence of the target; 2 Combat Turns per box")
p("facial-sculpt", ("Facial Sculpt", 171, "sg"), ("Gesichtsformung", 200, "sg-de"), ("per-level", 0.25), None, False, "complex", "+1 die per level on Disguise tests, up to Magic hours")
p("flexibility", ("Flexibility", 171, "sg"), ("Flexibilität", 198, "sg-de"), ("per-level", 0.25), None, False, None, "threshold -level for restraints and tight spaces; +1 die per level against being subdued", max_level=3)
p("freefall", ("Freefall", 171, "sg"), ("Freier Fall", 198, "sg-de"), ("per-level", 0.25), None, True, None, "+3 m per level without fall damage, fall DV -3 per level")
p("hang-time", ("Hang Time", 171, "sg"), ("Fester Halt", 198, "sg-de"), ("per-level", 0.25), None, False, "see text", "+1 die per level on climbing tests; cling to a surface 5 minutes per level")
p("inertia-strike", ("Inertia Strike", 171, "sg"), ("Trägheitsschlag", 206, "sg-de"), ("cost", 0.5), None, True, "free", "+Magic / 2 Strength to determine a knockdown; counts as a Called Shot")
p("kinesics-mastery", ("Kinesics Mastery", 172, "sg"), ("Perfekte Körpersprache", 204, "sg-de"), ("cost", 0.5), None, False, None, "narrative: detailed wordless communication between two adepts with the power", requires="kinesics")
p("linguistics", ("Linguistics", 172, "sg"), ("Sprachtalent", 205, "sg-de"), ("cost", 0.25), None, True, None, "after 12 - Magic hours (min 1) of exposure, Logic + Intuition (1-3) for a new language at rating 1")
p("magic-sense", ("Magic Sense", 172, "sg"), ("Magiegespür", 203, "sg-de"), ("cost", 0.5), None, True, None, "Detect Magic within Magic × 10 m; Perception + Magic [Mental], Assensing instead while astrally perceiving (SG-DE errata)")
p("melanin-control", ("Melanin Control", 172, "sg"), ("Melaninkontrolle", 203, "sg-de"), ("cost", 0.5), None, False, "complex", "narrative: skin and hair colour for Magic hours")
p("metabolic-control", ("Metabolic Control", 172, "sg"), ("Stoffwechselkontrolle", 205, "sg-de"), ("cost", 0.5), None, True, None, "trance: sleep deprivation interval +3 h per hour; overflow damage every Body hours")
p("missile-mastery", ("Missile Mastery", 172, "sg"), ("Geschossmeisterschaft", 200, "sg-de"), ("cost", 1), None, False, None, "thrown everyday items (STR)P or S, Accuracy 3; non-explosive throwing weapons +1 die, +1 DV")
p("motion-sense", ("Motion Sense", 172, "sg"), ("Bewegungsgespür", 196, "sg-de"), ("cost", 0.5), None, True, None, "Perception + Magic [Mental] (1-3 by size) senses movement within Magic meters")
p("nerve-strike", ("Nerve Strike", 173, "sg"), ("Nervenschlag", 203, "sg-de"), ("cost", 1), None, True, None, "unarmed attack lowers Agility or Reaction by 1 per net hit (critters: per 2) instead of damage")
p("nimble-fingers", ("Nimble Fingers", 173, "sg"), ("Geschickte Finger", 200, "sg-de"), ("cost", 0.25), None, False, None, "+1 die on Palming, finger-played instruments and small tools; Change Gun Mode, Insert / Remove Clip, Use Simple Device are Free Actions")
p("pain-relief", ("Pain Relief", 173, "sg"), ("Schmerzerleichterung", 204, "sg-de"), ("cost", 1), None, True, None, "Magic + Agility, each hit removes one box of Stun damage for Magic hours; 5 minutes per box")
p("penetrating-strike", ("Penetrating Strike", 173, "sg"), ("Durchdringender Schlag", 197, "sg-de"), ("per-level", 0.25), None, False, None, "unarmed AP -level; not with Elemental Strike", max_level=4)
p("plague-cloud", ("Plague Cloud", 173, "sg"), ("Seuchenwolke", 204, "sg-de"), ("cost", 0.5), None, True, "free", "ranged attacks through the cloud at least Moderate Fog / Smoke; melee attackers resist pollution")
p("rapid-draw", ("Rapid Draw", 173, "sg"), ("Schnellziehen", 204, "sg-de"), ("cost", 0.5), None, False, None, "quick draw threshold -1, any holstered or slung weapon, Free Action")
p("riposte", ("Riposte", 174, "sg"), ("Riposte", 204, "sg-de"), ("per-level", 0.5), None, False, "interrupt -5", "after a successful Parry, +level + net hits dice on the next melee attack")
p("skate", ("Skate", 174, "sg"), ("Gleiten", 201, "sg-de"), ("cost", 1), None, False, None, "cross water or thin ice for Magic meters; -3 dice on acrobatics and defensive interrupts meanwhile")
p("smashing-blow", ("Smashing Blow", 174, "sg"), ("Trümmerschlag", 206, "sg-de"), ("cost", 1), None, True, None, "unarmed base DV × 2 against barriers")
p("spirit-claw", ("Spirit Claw", 174, "sg"), ("Geisterkralle", 199, "sg-de"), ("cost", 0.25), None, True, "free", "+Magic / 2 unarmed DV against spirits for Magic / 2 Combat Turns or one strike")
p("spirit-ram", ("Spirit Ram", 174, "sg"), ("Geisterramme", 199, "sg-de"), ("cost", 0.5), None, True, "simple", "charge attack against spirits: Reach Magic / 2, DV (Magic)P, AP -(Magic / 2)")
p("stillness", ("Stillness", 174, "sg"), ("Bewegungslosigkeit", 196, "sg-de"), ("per-level", 0.25), None, True, None, "motionless one hour per level; hearing and thermographic Perception against the adept -level", max_level=3)
p("sustenance", ("Sustenance", 174, "sg"), ("Genügsamkeit", 199, "sg-de"), ("cost", 0.25), None, True, None, "one meal per day; hunger interval 7 days, thirst 3 days")
p("temperature-tolerance", ("Temperature Tolerance", 175, "sg"), ("Temperaturresistenz", 205, "sg-de"), ("per-level", 0.25), None, False, None, "+1 die per level resisting extreme temperatures, elemental fire and cold")
p("three-dimensional-memory", ("Three-Dimensional Memory", 175, "sg"), ("Dreidimensionales Gedächtnis", 196, "sg-de"), ("cost", 0.5), None, True, "complex", "record Magic areas of Magic × Magic cubic meters; Perception + Magic [Mental] (1-5 by age) to recall")
p("toxic-strike", ("Toxic Strike", 176, "sg"), ("Toxischer Schlag", 206, "sg-de"), ("cost", 0.5), "element", True, "simple", "Elemental Strike with pollutants or radiation", requires="killing-hands")
# Shadow Spells has the English text (also in the Street Grimoire errata).
p("keratin-control", ("Keratin Control", 24, "ssp"), ("Keratinkontrolle", 201, "sg-de"), ("cost", 0.5), None, False, None, "narrative: hair, nail and horn growth in hours; one unresisted Stun box per hour saved")
p("living-focus", ("Living Focus", 24, "ssp"), ("Lebender Fokus", 202, "sg-de"), ("cost", 1), None, False, None, "sustain a spell taken over from its caster (Force up to Magic), -2 dice on all actions meanwhile")
# Mimic and Light Touch are described in Strassengrimoire only, so both texts cite it and the
# English names are ours. SG p.176 names Heightened Concentration; the
# heading "Heightened Concern" in SSP p.23 is a misprint (user, 2026-12-22).
p("heightened-concentration", ("Heightened Concentration", 23, "ssp"), ("Erhöhte Konzentration", 198, "sg-de"), ("per-level", 0.5), None, True, "complex", "ignore one situational modifier up to the level")
p("mimic", ("Mimic", 201, "sg-de"), ("Imitation", 201, "sg-de"), ("per-level", 0.25), None, False, None, "copy finger, palm and retina prints; 1 die per level to fool a biometric scanner", max_level=6)
p("light-touch", ("Light Touch", 203, "sg-de"), ("Leichte Berührung", 203, "sg-de"), ("per-level", 0.25), None, True, None, "Perception tests to notice the adept's pickpocketing -1 per level")

# Shadow Spells p.23-24 / Schattenzauber p.23-24. Keratin Control and Living Focus are above.
p("demara", ("Demara", 23, "ssp"), ("Demara", 23, "sz"), ("cost", 0.5), None, True, None, "after watching an untrained skill for an hour, use it at rating 1 for Magic hours")
p("eidetic-sense-memory", ("Eidetic Sense Memory", 23, "ssp"), ("Eidetisches Sinnesgedächtnis", 23, "sz"), ("cost", 0.5), None, False, None, "narrative: perfect recall of all sensory input, photo-reading")
p("enthralling-performance", ("Enthralling Performance (Skill)", 23, "ssp"), ("Fesselnde Vorstellung (Fertigkeit)", 23, "sz"), ("cost", 0.5), "skill", True, None, "skill + Magic, each hit -1 die on the audience's Perception tests (DE)")
p("indomitable-will", ("Indomitable Will", 23, "ssp"), ("Unbeugsamer Wille", 23, "sz"), ("per-level", 0.25), None, False, None, "+1 die per level resisting Intimidation and fear")
p("iron-gut", ("Iron Gut", 23, "ssp"), ("Eiserne Verdauung", 23, "sz"), ("per-level", 0.25), None, False, None, "+1 die per level resisting ingested toxins")
p("iron-lungs", ("Iron Lungs", 23, "ssp"), ("Eiserne Lunge", 23, "sz"), ("per-level", 0.25), None, False, None, "hold breath +20 s per level, +6 s per level and hit on Diving + Willpower (DE); +1 die per level resisting fatigue damage from running")
p("iron-will", ("Iron Will", 23, "ssp"), ("Eiserner Wille", 23, "sz"), ("per-level", 0.5), None, False, None, "+1 die per level resisting mental manipulation and mind control")
p("maintain-warmth", ("Maintain Warmth", 24, "ssp"), ("Wärme speichern", 24, "sz"), ("cost", 0.25), None, True, None, "no weather modifiers on Survival tests")
p("memory-displacement", ("Memory Displacement", 24, "ssp"), ("Verdrängung", 24, "sz"), ("cost", 0.25), None, False, "complex", "narrative: removes chosen memories for a set time")
p("piercing-senses", ("Piercing Senses", 24, "ssp"), ("Wahre Sicht", 24, "sz"), ("per-level", 0.25), None, False, None, "+1 die per level resisting illusions")
p("power-swimming", ("Power Swimming", 24, "ssp"), ("Meisterschwimmer", 23, "sz"), ("cost", 1), None, True, None, "swimming rate × 2, +2 m per hit (elves and trolls +4 m)")
p("rooting", ("Rooting", 24, "ssp"), ("Verwurzeln", 24, "sz"), ("per-level", 0.25), None, False, "simple", "immobile; +1 Physical limit against knockdown and +1 die against being moved per level, -3 dice on Dodge, Block and Parry")
p("supernatural-toughness", ("Supernatural Toughness", 24, "ssp"), ("Übernatürliche Zähigkeit", 23, "sz"), ("per-level", 1), None, False, None, "+1 box on both condition monitors per level")
# Hard Targets p.190-191 / Harte Ziele p.183.
p("adept-spell", ("Adept Spell", 190, "ht"), ("Adeptenzauber", 183, "hz"), ("cost", 1), None, False, None, "one free spell, Force up to Magic, Drain always Physical with Body + Willpower; opens Spellcasting, needs a rank in it")
p("adept-accident", ("Adept Accident", 190, "ht"), ("Adeptenunfall", 183, "hz"), ("cost", 0.5), None, True, "simple", "within Magic minutes of touching the target: Magic + Willpower vs Reaction + Intuition, glitch, critical at 4 net hits; Drain = hits")
p("focused-archery", ("Focused Archery", 190, "ht"), ("Fokussiertes Bogenschießen", 183, "hz"), ("per-level", 0.25), None, False, None, "Strength +level for the bow rating only; Drain level × 2 after more than one shot in a Combat Turn", max_level=3)
p("kiai", ("Kiai", 190, "ht"), ("Kiai", 183, "hz"), ("per-level", 0.25), None, True, None, "all within Magic meters: Magic + level vs Logic + Willpower, -2 dice for net hits Combat Turns, flight above Willpower; Drain = level", max_level=6)
p("master-archer", ("Master Archer", 191, "ht"), ("Meisterbogenschütze", 183, "hz"), ("cost", 1), None, False, None, "+1 die with bows, 2 dice of own movement penalty ignored")
p("precision-throwing", ("Precision Throwing", 191, "ht"), ("Weitwurf", 183, "hz"), ("per-level", 0.25), None, False, None, "Strength +2 per level for the range of thrown weapons", max_level=3)
# Better Than Bad p.159-160 / Schattenhelden p.165-166.
p("mystic-aptitude", ("Mystic Aptitude", 159, "btb"), ("Mystische Fähigkeit", 166, "sh"), ("per-level", 0.75), None, True, "simple", "Magic + level replaces a Physical attribute for Magic Combat Turns; Drain level × 2; once per 30 / 15 / 1 minutes; not with Attribute Boost", max_level=3)
p("state-of-purity", ("State of Purity", 160, "btb"), ("Innere Reinheit", 165, "sh"), ("cost", 1.5), None, True, "complex", "unarmed DV Magic + Strength, P or S, AP -(Magic / 2 round up) for Magic Combat Turns; Drain Magic / 2 round up + turns active", requires="essence = 6")

assert len(P) == 92 and len({x[0] for x in P}) == len(P)

powers = ["# Adept powers (Core p.308-311, GRW p.308-311; Street Grimoire p.169-176,\n"
          "# Strassengrimoire p.195-206; Shadow Spells and Schattenzauber p.23-24; Hard Targets\n"
          "# p.190-191, Harte Ziele p.183; Better Than Bad p.159-160, Schattenhelden p.165-166).\n"
          "# Costs are in Power Points:\n"
          "# `cost` once, `per-level` for each level up to Magic (Core/GRW p.308), `levels` the\n"
          "# total for each level. `choice` is what the power is bought for (`attribute` = a\n"
          "# Physical attribute). `max-level` caps a `per-level` power below Magic, `requires`\n"
          "# names a prerequisite power. An `element` choice is\n"
          "# any of elements.toml, with `toxic-elements` only the toxic ones."]
# Skills a `skill` choice may name (Core p.309 / GRW p.309-311).
SKILLS = {
    "critical-strike": ('[{ skill = "skill/unarmed-combat" }, { skill = "skill/clubs" }, { skill = "skill/blades" }, '
                        '{ skill = "skill/astral-combat" }, { skill = "skill/exotic-melee-weapon" }]', None),
    "enhanced-accuracy": ('[{ category = "combat" }]', '["skill/unarmed-combat"]'),
    "improved-ability": ('[{ category = "combat" }, { category = "physical" }, { category = "social" }, '
                         '{ category = "technical" }, { category = "vehicle" }]', None),
    "enthralling-performance": ('[{ skill = "skill/artisan" }, { skill = "skill/gymnastics" }, { skill = "skill/performance" }, '
                                '{ skill = "skill/unarmed-combat" }, { skill = "skill/impersonation" }]', None),
}
assert set(SKILLS) == {x[0] for x in P if x[4] == "skill"}

RULINGS = {
    "improved-ability": "# Ruling (user, 2026-12-20; book silent): may be bought again for another skill.\n"
                        "# Rating + level <= ceil(1.5 × rating) (GRW p.311); the rating is the natural one,\n"
                        "# bought with points or Karma incl. group and free base, not gear or magic (ruling Q3).",
    "improved-physical-attribute": "# Ruling (user, 2026-12-20; book silent): once per attribute.",
}

def per_level(n=1):
    return f"{{ per-level = {n} }}"

def dice(by=1, pool=None, when=None, flat=False):
    fields = ([f"pool = {pool}"] if pool else []) + [f"by = {by if flat else per_level(by)}"] + ([f"when = {q('condition/' + when)}"] if when else [])
    return "{ dice = { " + ", ".join(fields) + " } }"

def damage(pool, when=None):
    fields = [f"pool = {pool}", "by = 1"] + ([f"when = {q('condition/' + when)}"] if when else [])
    return "{ damage = { " + ", ".join(fields) + " } }"

def sense(id, pool, when=None):
    when = f', when = "condition/{when}"' if when else ""
    return f"{{ dice = {{ pool = {pool}, by = {{ detail = {{ {id} = 2 }} }}{when} }} }}"

def modify(stat, by=1):
    return f"{{ modify = {{ stat = {stat}, by = {per_level(by)} }} }}"

# Core p.309-311 / GRW p.308-311; each is +1 (die) per level unless noted.
# Attacks without an item. The books print no range for everyday items.
WEAPONS = {
    "missile-mastery": '{ skill = "skill/throwing-weapons", accuracy = 3, damage = { value = 0, plus = "strength", either = true } }',
}

EFFECTS = {
    "adrenaline-boost": [modify('"initiative-boost"', 2)],
    "combat-sense": [dice(pool='{ test = "defense" }')],
    "critical-strike": [damage('{ skill = "chosen" }')],
    "danger-sense": [dice(pool='{ test = "surprise" }')],
    "enhanced-perception": [dice(pool='{ skill = "skill/perception" }'), dice(pool='{ skill = "skill/assensing" }')],
    "enhanced-accuracy": ['{ limit = { pool = { skill = "chosen" }, by = 1 } }'],
    "killing-hands": ['{ modify = { stat = "unarmed-either", by = 1 } }'],
    "improved-ability": [dice(pool='{ skill = "chosen" }')],
    "improved-physical-attribute": [modify('{ augmented = "chosen" }')],
    "improved-potential": [modify('{ limit = "chosen" }')],
    "improved-reflexes": [modify('{ augmented = "reaction" }'), modify('"initiative-dice"')],
    "improved-sense": [sense("direction-sense", '{ skill = "skill/navigation" }'),
                       sense("improved-tactile", '{ skill = "skill/perception" }', "noticing-by-touch")],
    "kinesics": [dice(when="resisting-emotion-reading")],
    "light-body": [dice(pool='{ skill = "skill/gymnastics" }', when="jumping")],
    "missile-parry": [dice(pool='{ test = "defense" }', when="parrying-slow-projectiles")],
    "mystic-armor": [modify('"armor"')],
    "natural-immunity": [dice(pool='{ test = "toxin-resistance" }'), dice(when="resisting-pathogens")],
    "pain-resistance": [modify('"wound-boxes-ignored"'), dice(2, when="resisting-pain")],
    "rapid-healing": [dice(when="healing")],
    "spell-resistance": [dice(when="resisting-spells-and-preparations")],
    "voice-control": [dice(pool='{ skill = "skill/impersonation" }', when="imitating-voices")],
    # Street Grimoire p.169-175 / Strassengrimoire p.195-205.
    "analytics": [dice(when="recognising-patterns")],
    "animal-empathy": [dice(pool='{ skill = "skill/animal-handling" }')],
    "authoritative-tone": [dice(pool='{ category = "social" }', when="initiating-opposed-social-test")],
    "blind-fighting": [dice(when="fighting-in-poor-visibility", flat=True)],
    "cloak": [dice(when="resisting-detection-spells")],
    "cool-resolve": [dice(when="opposed-social-test")],
    "counterstrike": [dice(when="attacking-after-a-block")],
    "facial-sculpt": [dice(pool='{ skill = "skill/disguise" }', when="face-sculpted")],
    "flexibility": [f'{{ threshold = {{ pool = {{ skill = "skill/escape-artist" }}, by = {per_level(-1)} }} }}',
                    dice(when="resisting-subdual")],
    "hang-time": [dice(pool='{ skill = "skill/gymnastics" }', when="climbing")],
    "living-focus": [dice(-2, when="living-focus-sustaining", flat=True)],
    "mimic": [dice(when="fooling-biometric-scanners")],
    "missile-mastery": [dice(pool='{ skill = "skill/throwing-weapons" }', when="throwing-non-explosives", flat=True),
                        damage('{ skill = "skill/throwing-weapons" }', when="throwing-non-explosives")],
    "nimble-fingers": [dice(pool='{ skill = "skill/palming" }', flat=True),
                       dice(pool='{ skill = "skill/performance" }', when="playing-by-finger", flat=True),
                       dice(when="using-small-tools", flat=True)],
    "penetrating-strike": [modify('"unarmed-ap"', -1)],
    "focused-archery": [modify('"bow-strength"', 1)],
    "precision-throwing": [modify('"throwing-range"', 2)],
    "rapid-draw": ['{ threshold = { pool = { category = "combat" }, by = -1, when = "condition/quick-drawing" } }'],
    "riposte": [dice(when="attacking-after-a-parry")],
    "skate": [dice(-3, when="skating", flat=True)],
    "temperature-tolerance": [dice(when="resisting-extreme-temperatures")],
    # Shadow Spells p.23-24 / Schattenzauber p.23-24.
    "indomitable-will": [dice(when="resisting-fear")],
    "iron-gut": [dice(pool='{ test = "toxin-resistance" }', when="resisting-ingested-toxins")],
    "iron-lungs": [dice(when="resisting-running-fatigue")],
    "iron-will": [dice(when="resisting-mind-control")],
    "piercing-senses": [dice(when="resisting-illusions")],
    "rooting": [dice(when="resisting-displacement"), dice(-3, pool='{ test = "defense" }', when="rooted", flat=True)],
    "supernatural-toughness": [modify('"condition-monitors"')],
    # Hard Targets p.190-191 / Harte Ziele p.183.
    "adept-spell": ['{ modify = { stat = "free-spells", by = 1 } }'],
    "master-archer": [dice(pool='{ skill = "skill/archery" }', when="shooting-a-bow", flat=True)],
}
assert set(EFFECTS) <= {x[0] for x in P}

# What a `detail` choice offers by name; anything else can be typed.
DETAILS = {
    "improved-sense": [
        ("low-light-vision", "Low-Light Vision", "Restlichtverstärkung"),
        ("thermographic-vision", "Thermographic Vision", "Infrarotsicht"),
        ("flare-compensation", "Flare Compensation", "Blendkompensation"),
        ("vision-magnification", "Vision Magnification", "Sichtvergrößerung"),
        ("high-frequency-hearing", "High-Frequency Hearing", "Ultraschallgehör"),
        ("low-frequency-hearing", "Low-Frequency Hearing", "Infraschallgehör"),
        ("direction-sense", "Direction Sense", "Richtungssinn"),
        ("improved-tactile", "Improved Tactile", "Geschärfter Tastsinn"),
        ("perfect-pitch", "Perfect Pitch", "Absolutes Gehör"),
        ("human-scale", "Human Scale", "Menschliche Waage"),
    ],
}

COMMENTS = {
    "combat-sense": "# A Perception test before a possible surprise, alerted on success (Core p.309, GRW p.309):\n"
                    "# narrative, not on the sheet.",
    "improved-potential": "# EN +1 to the limit, DE +1 per level (GRW p.309); DE wins.",
    "kinesics": "# EN +1, DE +1 per level (GRW p.310); DE wins. EN also lists truthfulness tests.",
    "spell-resistance": "# Broader than the Magic Resistance quality: rituals, preparations, Innate Spell too.",
    "voice-control": "# EN tests Impersonation + Charisma [Mental], DE [Social] (GRW p.310); DE wins. The\n"
                     "# Social limit bonus while used is in the `imitating-voices` text.",
    "improved-reflexes": "# No combining with technological Initiative increases (EN; DE: Initiative and Reaction).\n"
                         "# EN caps at 5D6, DE is silent; level 3 gives 4D6.",
    "improved-sense": "# Any sense of an implant without Perception dice or WiFi counts (Core p.310, GRW p.309),\n"
                      "# so other names can be typed. EN Direction Sense only when traveling; DE wins.",
    "authoritative-tone": "# EN 0.5 per level (SG p.169), DE 0.25 (SG-DE p.199); DE wins.",
    "berserkers-rage": "# EN lasts Magic × 4 minutes and takes (Magic / 2) + 2 to end early, DE Magic × 4 Combat\n"
                       "# Turns and 9 - Magic (min 3 in both, SG-DE p.196); DE wins.",
    "elemental-body": "# One element per purchase. EN lasts Combat Turns, DE Initiative Passes (SG-DE p.197);\n"
                      "# DE wins.",
    "elemental-strike": "# One element per purchase (SG p.170, SG-DE p.198).",
    "elemental-weapon": "# One element per purchase (SG p.170, SG-DE p.197).",
    "inertia-strike": "# EN adds to the Damage Value, DE to Strength (SG-DE p.206); DE wins.",
    "nerve-strike": "# EN any melee attack, DE unarmed only (SG-DE p.203); DE wins.",
    "plague-cloud": "# Toxic adepts only (SG-DE p.205, EN silent; DE wins): not checked, no toxic adepts yet.",
    "toxic-strike": "# One element per purchase. Toxic adepts only (SG p.176, SG-DE p.206): not checked, no\n"
                    "# toxic adepts yet.",
    "heightened-concentration": "# EN costs 0.5 once and ignores a modifier up to Magic / 2 (SSP p.23), DE 0.5 per level,\n"
                                "# up to the level (SG-DE p.198); DE wins.",
    "enthralling-performance": "# Once per skill, which the adept must have: not checked. Unarmed Combat and Impersonation\n"
                               "# only if the gamemaster allows. EN raises the audience's Perception threshold, DE takes\n"
                               "# dice (SZ p.23); DE wins.",
    "iron-lungs": "# EN tests Swimming, DE Diving (SZ p.23); DE wins.",
    "adept-spell": "# Opens Spellcasting (its `requires`) for this one spell. Drain is always Physical.",
}
COMMENTS |= dict.fromkeys(["light-touch", "mimic"], "# No English text in Street Grimoire or its errata.")
assert set(COMMENTS) <= {x[0] for x in P}

# What no effect says, in our own words, for the details in the app: each power with
# `unmodelled` and those that are not a number at all; line by line the same in German.
NOTES = {
    "missile-parry": ["Interrupt Action, -5 Initiative"],
    "adrenaline-boost": ["Free Action", "Drain at the beginning of the next Combat Turn: the level"],
    "astral-perception": ["Simple Action: perceive the astral plane", "Needed to use Assensing"],
    "attribute-boost": ["Simple Action: roll Magic + level, each hit adds 1 to the attribute's dice pools", "Lasts 2 Combat Turns per hit; no change to limits, Initiative or condition monitor; +4 at most from all sources", "Drain: the level"],
    "combat-sense": ["A Perception test before a possible surprise"],
    "elemental-body": ["Complex Action: an elemental field around the body, Damage Value (Magic × 2)P, AP -(Magic / 2)", "Also hurts whoever hits the adept in melee", "Lasts up to Magic Initiative Passes", "Drain: Magic / 2 + the passes it was active"],
    "elemental-strike": ["Simple Action: unarmed attacks with Killing Hands get the element's effect for Magic Combat Turns", "Not together with Penetrating Strike"],
    "elemental-weapon": ["Simple Action: attacks with it get the element's effect for Magic Combat Turns"],
    "empathic-healing": ["Magic + Willpower test, less the Essence the patient has lost: each hit moves one box of Physical damage from the patient to the adept", "Takes 2 Combat Turns per box"],
    "berserk": ["Simple Action: +1 to all Physical and -1 to all Mental attributes (at least 1) for Magic × 2 Combat Turns", "Willpower + Charisma (Magic / 2) test to end it early", "Drain: Magic / 2, rounded up"],
    "berserkers-rage": ["Complex Action: Berserk with +2 and -2 for Magic × 4 Combat Turns", "Willpower + Charisma (9 - Magic, at least 3) test to end it early", "Drain: Magic / 2, rounded up"],
    "counterstrike": ["Interrupt Action, -5 Initiative: after a successful Block the net hits are added to the next melee attack too"],
    "riposte": ["Interrupt Action, -5 Initiative: after a successful Parry the net hits are added to the next melee attack too"],
    "enhanced-accuracy": ["The limit is the Accuracy of the weapon used with the skill"],
    "facial-sculpt": ["Complex Action: lasts up to Magic hours"],
    "freefall": ["Falls 3 meters further per level without damage", "Damage Value of a fall -3 per level"],
    "hang-time": ["Clings to a surface for 5 minutes per level, not in armor 13+"],
    "inertia-strike": ["Free Action: +Magic / 2 to Strength to find out if a melee hit knocks the target down", "Counts as a Called Shot"],
    "improved-reflexes": ["Does not add up with implants that raise Initiative or Reaction"],
    "improved-sense": ["Any sense that cyberware or bioware can give, unless it adds dice or needs WiFi", "Direction Sense, Perfect Pitch and Human Scale: a Perception + Intuition [Mental] (2) test tells the direction and height above sea level, a tone, or the weight of what the adept lifts"],
    "killing-hands": ["Free Action: unarmed attacks are magical: they get past Immunity to Normal Weapons, and with Astral Perception work in astral combat"],
    "kinesics-mastery": ["Two adepts with the power talk in detail without a word"],
    "light-body": ["Jumping distance goes by Agility + level", "Falls count as one meter less per level"],
    "linguistics": ["After 12 - Magic hours (at least 1) of hearing a language, a Logic + Intuition (1-3) test teaches it at rating 1"],
    "magic-sense": ["Senses magic within Magic × 10 meters, like the spell Detect Magic", "Perception + Magic [Mental] test, on the astral plane with Assensing"],
    "melanin-control": ["Complex Action: changes the color of skin and hair for Magic hours"],
    "metabolic-control": ["In a trance each hour puts off the effects of missing sleep by 3 hours", "Starts by itself in Damage Overflow, which then takes only one more box every Body hours", "Ending it while severely injured brings on all wounds and toxins not treated or healed"],
    "missile-mastery": ["Everyday items like bottles, tools and credsticks are throwing weapons"],
    "motion-sense": ["Perception + Magic [Mental] (1-3 by size) test to sense what moves within Magic meters"],
    "mystic-armor": ["Also protects on the astral plane, and never encumbers"],
    "nerve-strike": ["An unarmed attack can lower Agility or Reaction by 1 per net hit instead of doing damage; 1 per 2 net hits on critters"],
    "nimble-fingers": ["Free Actions: Change Gun Mode, Insert or Remove Clip, Use Simple Device"],
    "pain-relief": ["Magic + Agility test: each hit takes away one box of Stun damage for Magic hours", "Takes 5 minutes per box"],
    "penetrating-strike": ["Not together with Elemental Strike"],
    "plague-cloud": ["Toxic adepts only", "Free Action: ranged attacks through the cloud, at the adept or by them, count as at least Moderate Fog or Smoke", "Whoever hits the adept in melee has to resist pollution"],
    "rapid-draw": ["Free Action, with any weapon that is holstered or slung"],
    "rooting": ["Simple Action: stays in place, +1 per level to the Physical limit against being knocked down"],
    "skate": ["Crosses up to Magic meters of water or thin ice"],
    "smashing-blow": ["Base Damage Value of unarmed attacks × 2 against barriers"],
    "spirit-claw": ["Free Action: +Magic / 2 to the Damage Value of unarmed attacks against spirits", "For one strike or Magic / 2 Combat Turns"],
    "spirit-ram": ["Simple Action: charge attack on a spirit with Reach Magic / 2, Damage Value (Magic)P, AP -(Magic / 2)", "Lasts for one attack, at most Magic / 2 Combat Turns"],
    "stillness": ["Stays motionless for one hour per level", "Meanwhile others get -1 die per level to notice the adept by hearing or thermographic vision"],
    "sustenance": ["One meal a day is enough", "Hunger is checked every 7 days, thirst every 3"],
    "three-dimensional-memory": ["Complex Action: remembers a place of up to Magic × Magic cubic meters, Magic places in all", "Perception + Magic [Mental] (1-5 by age) test to recall a detail"],
    "toxic-strike": ["Toxic adepts only", "Simple Action: unarmed attacks with Killing Hands get the element's effect for Magic Combat Turns"],
    "traceless-walk": ["Leaves no visible tracks and sets off no pressure sensors in the ground", "Others get -4 dice to hear the adept move and -2 dice to track them other than by sight"],
    "voice-control": ["+1 per level to the Social limit while imitating a voice"],
    "wall-running": ["Simple Action: Running + Strength [Magic] test, runs up or along a wall one meter per hit"],
    "keratin-control": ["Hair, nails and horns grow or shrink within hours", "Each hour saved costs one box of Stun damage that can't be resisted"],
    "living-focus": ["Takes over a spell from its caster and sustains it, Force up to Magic"],
    "heightened-concentration": ["Complex Action: ignores one situational modifier of up to the level"],
    "mimic": ["Copies prints of fingers and palms and retina patterns"],
    "light-touch": ["Others get -1 die per level on Perception to notice the adept's pickpocketing"],
    "demara": ["After watching a skill for an hour, uses it at rating 1 for Magic hours without having learned it"],
    "eidetic-sense-memory": ["Remembers all that the senses took in, and whole pages at a glance"],
    "enthralling-performance": ["Skill + Magic test: each hit takes 1 die from the audience's Perception tests"],
    "iron-lungs": ["Holds the breath 20 seconds longer per level, and 6 more seconds per level for each hit on Diving + Willpower"],
    "maintain-warmth": ["No weather modifiers on Survival tests"],
    "memory-displacement": ["Complex Action: puts away chosen memories for a set time"],
    "power-swimming": ["Swimming rate × 2, and 2 meters more per hit on Swimming tests; 4 for elves and trolls"],
    "adept-spell": ["Force up to Magic, needs Spellcasting", "Drain is always Physical, resisted with Body + Willpower"],
    "adept-accident": ["Simple Action within Magic minutes of touching the target: Magic + Willpower against Reaction + Intuition makes it glitch, 4 net hits critically", "Drain: the hits"],
    "focused-archery": ["Drain: level × 2 after more than one shot in a Combat Turn with a bow too strong without this power"],
    "kiai": ["Magic + level against Logic + Willpower of all within Magic meters: -2 dice for as many Combat Turns as net hits", "Whoever loses by more than their Willpower flees", "Drain: the level"],
    "master-archer": ["Ignores 2 dice of the penalty for the archer's own movement"],
    "mystic-aptitude": ["Simple Action: Magic + level takes the place of a Physical attribute for Magic Combat Turns, also for limits, Initiative and damage based on it", "Drain: level × 2", "Once per 30, 15 or 1 minutes at level 1, 2 or 3", "Not together with Attribute Boost"],
    "state-of-purity": ["Complex Action: unarmed attacks do Magic + Strength, Physical or Stun, AP -(Magic / 2, rounded up) for Magic Combat Turns", "Drain: Magic / 2, rounded up, + the turns it was active"],
}
assert {x[0] for x in P if x[5]} <= set(NOTES) <= {x[0] for x in P}

NOTES_DE = {
    "missile-parry": ["Unterbrechungshandlung, -5 Initiative"],
    "adrenaline-boost": ["Freie Handlung", "Entzug zu Beginn der nächsten Kampfrunde: die Stufe"],
    "astral-perception": ["Einfache Handlung: Wahrnehmung der Astralebene", "Nötig, um Askennen einzusetzen"],
    "attribute-boost": ["Einfache Handlung: Probe auf Magie + Stufe, jeder Erfolg gibt +1 auf die Würfelpools des Attributs", "Hält 2 Kampfrunden pro Erfolg; ohne Wirkung auf Limits, Initiative und Zustandsmonitor; höchstens +4 aus allen Quellen", "Entzug: die Stufe"],
    "combat-sense": ["Eine Wahrnehmungsprobe vor einer möglichen Überraschung"],
    "elemental-body": ["Komplexe Handlung: ein Elementarfeld um den Körper, Schaden (Magie × 2)K, DK -(Magie / 2)", "Verletzt auch jeden, der den Adepten im Nahkampf trifft", "Hält bis zu Magie Initiativedurchgänge", "Entzug: Magie / 2 + die Durchgänge, die es aktiv war"],
    "elemental-strike": ["Einfache Handlung: waffenlose Angriffe mit Todeskralle erhalten für Magie Kampfrunden die Wirkung des Elements", "Nicht zusammen mit Durchdringender Schlag"],
    "elemental-weapon": ["Einfache Handlung: Angriffe damit erhalten für Magie Kampfrunden die Wirkung des Elements"],
    "empathic-healing": ["Probe auf Magie + Willenskraft, abzüglich der verlorenen Essenz des Patienten: jeder Erfolg überträgt ein Kästchen Körperlichen Schaden vom Patienten auf den Adepten", "Dauert 2 Kampfrunden pro Kästchen"],
    "berserk": ["Einfache Handlung: +1 auf alle Körperlichen und -1 auf alle Geistigen Attribute (mindestens 1) für Magie × 2 Kampfrunden", "Probe auf Willenskraft + Charisma (Magie / 2), um es vorzeitig zu beenden", "Entzug: Magie / 2, aufgerundet"],
    "berserkers-rage": ["Komplexe Handlung: Berserker mit +2 und -2 für Magie × 4 Kampfrunden", "Probe auf Willenskraft + Charisma (9 - Magie, mindestens 3), um es vorzeitig zu beenden", "Entzug: Magie / 2, aufgerundet"],
    "counterstrike": ["Unterbrechungshandlung, -5 Initiative: nach erfolgreichem Blocken zählen auch die Nettoerfolge zum nächsten Nahkampfangriff"],
    "riposte": ["Unterbrechungshandlung, -5 Initiative: nach erfolgreichem Parieren zählen auch die Nettoerfolge zum nächsten Nahkampfangriff"],
    "enhanced-accuracy": ["Das Limit ist die Präzision der Waffe, die mit der Fertigkeit benutzt wird"],
    "facial-sculpt": ["Komplexe Handlung: hält bis zu Magie Stunden"],
    "freefall": ["Fällt pro Stufe 3 Meter tiefer ohne Schaden", "Sturzschaden -3 pro Stufe"],
    "hang-time": ["Hält sich 5 Minuten pro Stufe an einer Oberfläche fest, nicht mit Panzerung ab 13"],
    "inertia-strike": ["Freie Handlung: +Magie / 2 auf die Stärke, nur um zu ermitteln, ob ein Nahkampftreffer das Ziel niederschlägt", "Gilt als Angesagtes Ziel"],
    "improved-reflexes": ["Nicht zusammen mit Implantaten, die Initiative oder Reaktion erhöhen"],
    "improved-sense": ["Jeder Sinn, den Cyberware oder Bioware geben kann, außer er bringt Würfel oder braucht WiFi", "Richtungssinn, Absolutes Gehör und Menschliche Waage: eine Probe auf Wahrnehmung + Intuition [Geistig] (2) verrät Himmelsrichtung und Höhe zum Meeresspiegel, einen Ton oder das Gewicht dessen, was der Adept hebt"],
    "killing-hands": ["Freie Handlung: waffenlose Angriffe sind magisch: sie umgehen Immunität gegen Normale Waffen und wirken mit Astraler Wahrnehmung im Astralkampf"],
    "kinesics-mastery": ["Zwei Adepten mit der Kraft verständigen sich ohne ein Wort in allen Einzelheiten"],
    "light-body": ["Die Sprungweite richtet sich nach Geschicklichkeit + Stufe", "Stürze zählen pro Stufe als einen Meter weniger tief"],
    "linguistics": ["Nach 12 - Magie Stunden (mindestens 1), in denen der Adept eine Sprache hört, lernt er sie mit einer Probe auf Logik + Intuition (1-3) auf Stufe 1"],
    "magic-sense": ["Spürt Magie im Umkreis von Magie × 10 Metern, wie der Zauber Magie entdecken", "Probe auf Wahrnehmung + Magie [Geistig], auf der Astralebene mit Askennen"],
    "melanin-control": ["Komplexe Handlung: ändert die Farbe von Haut und Haaren für Magie Stunden"],
    "metabolic-control": ["Jede Stunde in Trance schiebt die Folgen von Schlafentzug um 3 Stunden auf", "Setzt bei überzähligem Schaden von selbst ein, dann kommt nur alle Konstitution Stunden ein weiteres Kästchen hinzu", "Wer sie schwer verletzt beendet, erleidet sofort alle Verletzungen und Toxine, die nicht behandelt oder geheilt sind"],
    "missile-mastery": ["Alltagsgegenstände wie Flaschen, Werkzeuge und Credsticks sind Wurfwaffen"],
    "motion-sense": ["Probe auf Wahrnehmung + Magie [Geistig] (1-3 nach Größe), um Bewegungen im Umkreis von Magie Metern zu spüren"],
    "mystic-armor": ["Schützt auch auf der Astralebene und behindert nie"],
    "nerve-strike": ["Ein waffenloser Angriff kann statt Schaden Geschicklichkeit oder Reaktion um 1 pro Nettoerfolg senken; bei Crittern um 1 pro 2 Nettoerfolge"],
    "nimble-fingers": ["Freie Handlungen: Feuermodus Ändern, Gegenstand Benutzen, Ladestreifen Herausnehmen oder Einschieben"],
    "pain-relief": ["Probe auf Magie + Geschicklichkeit: jeder Erfolg nimmt für Magie Stunden ein Kästchen Geistigen Schaden", "Dauert 5 Minuten pro Kästchen"],
    "penetrating-strike": ["Nicht zusammen mit Elementarer Schlag"],
    "plague-cloud": ["Nur für Toxische Adepten", "Freie Handlung: für Fernkampfangriffe durch die Wolke, auf den Adepten oder von ihm, gilt mindestens Mittlerer Nebel/Rauch", "Wer den Adepten im Nahkampf trifft, muss Verschmutzung widerstehen"],
    "rapid-draw": ["Freie Handlung, mit jeder Waffe im Holster oder am Riemen"],
    "rooting": ["Einfache Handlung: bleibt an Ort und Stelle, +1 pro Stufe auf das Körperliche Limit gegen Niederschlag"],
    "skate": ["Überquert bis zu Magie Meter Wasser oder dünnes Eis"],
    "smashing-blow": ["Grundschaden waffenloser Angriffe × 2 gegen Barrieren"],
    "spirit-claw": ["Freie Handlung: +Magie / 2 auf den Schaden waffenloser Angriffe gegen Geister", "Für einen Schlag oder Magie / 2 Kampfrunden"],
    "spirit-ram": ["Einfache Handlung: Sturmangriff auf einen Geist mit Reichweite Magie / 2, Schaden (Magie)K, DK -(Magie / 2)", "Hält für einen Angriff, höchstens Magie / 2 Kampfrunden"],
    "stillness": ["Bleibt eine Stunde pro Stufe regungslos", "So lange erhalten andere -1 Würfel pro Stufe, um den Adepten durch Gehör oder Infrarotsicht zu bemerken"],
    "sustenance": ["Eine Mahlzeit am Tag genügt", "Intervall für Hunger 7 Tage, für Durst 3 Tage"],
    "three-dimensional-memory": ["Komplexe Handlung: prägt sich ein Gebiet von bis zu Magie × Magie Kubikmetern ein, höchstens Magie Gebiete", "Probe auf Wahrnehmung + Magie [Geistig] (1-5 nach Alter), um sich an ein Detail zu erinnern"],
    "toxic-strike": ["Nur für Toxische Adepten", "Einfache Handlung: waffenlose Angriffe mit Todeskralle erhalten für Magie Kampfrunden die Wirkung des Elements"],
    "traceless-walk": ["Hinterlässt keine sichtbaren Spuren und löst keine Drucksensoren im Boden aus", "Andere erhalten -4 Würfel, um den Adepten zu hören, und -2 Würfel, um ihn anders als mit den Augen zu verfolgen"],
    "voice-control": ["+1 pro Stufe auf das Soziale Limit, solange eine Stimme nachgeahmt wird"],
    "wall-running": ["Einfache Handlung: Probe auf Laufen + Stärke [Magie], läuft einen Meter pro Erfolg eine Wand hinauf oder entlang"],
    "keratin-control": ["Haare, Nägel und Hörner wachsen oder schrumpfen in Stunden", "Jede gesparte Stunde kostet ein Kästchen Geistigen Schaden ohne Widerstand"],
    "living-focus": ["Übernimmt einen Zauber vom Zauberer und hält ihn aufrecht, Kraftstufe höchstens Magie"],
    "heightened-concentration": ["Komplexe Handlung: ignoriert einen situationsbedingten Modifikator bis zur Höhe der Stufe"],
    "mimic": ["Ahmt Finger- und Handabdrücke und Netzhautmuster nach"],
    "light-touch": ["Andere erhalten -1 Würfel pro Stufe auf Wahrnehmung, um einen Taschendiebstahl des Adepten zu bemerken"],
    "demara": ["Beherrscht eine Fertigkeit, die er eine Stunde beobachtet, aber nie gelernt hat, für Magie Stunden auf Stufe 1"],
    "eidetic-sense-memory": ["Erinnert sich an alles, was die Sinne aufgenommen haben, und an ganze Seiten nach einem Blick"],
    "enthralling-performance": ["Probe auf Fertigkeit + Magie: jeder Erfolg nimmt dem Publikum 1 Würfel bei Wahrnehmungsproben"],
    "iron-lungs": ["Hält den Atem 20 Sekunden pro Stufe länger an, und weitere 6 Sekunden pro Stufe für jeden Erfolg bei Tauchen + Willenskraft"],
    "maintain-warmth": ["Keine Wettermodifikatoren auf Survivalproben"],
    "memory-displacement": ["Komplexe Handlung: verdrängt gewählte Erinnerungen für eine festgelegte Zeit"],
    "power-swimming": ["Schwimmrate × 2 und 2 Meter mehr pro Erfolg bei Schwimmen-Proben; 4 bei Elfen und Trollen"],
    "adept-spell": ["Kraftstufe höchstens Magie, braucht Spruchzauberei", "Der Entzug ist immer Körperlich, Widerstand mit Konstitution + Willenskraft"],
    "adept-accident": ["Einfache Handlung innerhalb von Magie Minuten nach Berühren des Ziels: Magie + Willenskraft gegen Reaktion + Intuition bewirkt einen Patzer, 4 Nettoerfolge einen Kritischen Patzer", "Entzug: die Erfolge"],
    "focused-archery": ["Entzug: Stufe × 2 nach mehr als einem Schuss in einer Kampfrunde mit einem Bogen, der ohne diese Kraft zu stark wäre"],
    "kiai": ["Magie + Stufe gegen Logik + Willenskraft aller im Umkreis von Magie Metern: -2 Würfel für so viele Kampfrunden wie Nettoerfolge", "Wer um mehr als seine Willenskraft verliert, flieht", "Entzug: die Stufe"],
    "master-archer": ["Ignoriert 2 Würfel des Abzugs für eigene Bewegung"],
    "mystic-aptitude": ["Einfache Handlung: Magie + Stufe ersetzt für Magie Kampfrunden ein Körperliches Attribut, auch für Limits, Initiative und davon abhängigen Schaden", "Entzug: Stufe × 2", "Einmal in 30, 15 oder 1 Minuten auf Stufe 1, 2 oder 3", "Nicht zusammen mit Attributsschub"],
    "state-of-purity": ["Komplexe Handlung: waffenlose Angriffe richten für Magie Kampfrunden Magie + Stärke Schaden an, Körperlich oder Geistig, DK -(Magie / 2, aufgerundet)", "Entzug: Magie / 2, aufgerundet, + die Runden, die es aktiv war"],
}
assert {id: len(n) for id, n in NOTES.items()} == {id: len(n) for id, n in NOTES_DE.items()}

for x in P:
    lines = ["[[adept-power]]", f"id = {q('adept-power/' + x[0])}"]
    if x[0] in RULINGS:
        lines.append(RULINGS[x[0]])
    if x[0] in COMMENTS:
        lines.append(COMMENTS[x[0]])
    kind, value = x[3]
    lines.append(f"{kind} = {value}")
    if x[8]:
        lines.append(f"max-level = {x[8]}")
    if x[9]:
        requires = x[9] if "=" in x[9] else f"adept-power = {q('adept-power/' + x[9])}"
        lines.append(f"requires = {{ {requires} }}")
    if x[4]:
        lines.append(f"choice = {q(x[4])}")
    if x[0] in DETAILS:
        lines.append("details = [" + ", ".join(q(d[0]) for d in DETAILS[x[0]]) + "]")
    if x[0] in SKILLS:
        skills, except_ = SKILLS[x[0]]
        lines.append(f"skills = {skills}")
        if except_:
            lines.append(f"except = {except_}")
    if x[0] == "improved-reflexes":
        lines.append("sole-boost = true")
    if x[0] == "toxic-strike":
        lines.append("toxic-elements = true")
    effects = EFFECTS.get(x[0], [])
    if len(effects) == 1:
        lines.append(f"effects = [{effects[0]}]")
    elif effects:
        lines.append("effects = [\n" + "".join(f"    {e},\n" for e in effects) + "]")
    if x[0] in WEAPONS:
        lines.append(f"weapon = {WEAPONS[x[0]]}")
    if x[6]:
        lines.append("activated = true")
    if x[5]:
        lines.append("unmodelled = true")
    powers.append("\n".join(lines))

write("data/adept-powers.toml", "\n\n".join(powers) + "\n")
write("data/lang/en/adept-powers.toml", texts(P, 1, "sr5", DETAILS, NOTES, kind="adept-power"))
write("data/lang/de/adept-powers.toml", texts(P, 2, "sr5-de", DETAILS, NOTES_DE, kind="adept-power"))
print(len(P), "adept powers")
