# Generates data/metamagics.toml and its en/de text files.
# Usage: python -I tools/gen_metamagics.py .
# Pages: Core p.325-326 / GRW p.324-325, unless the entry names its books. Not here yet: the
# paradigm shifts (FA p.43-44 / VK p.45) and the metamagics of blood magic (VK p.128).
# What one grade at a time adds to, or what is chosen with the metamagic, is an entry each.
import sys, pathlib

sys.path.insert(0, str(pathlib.Path(__file__).parent))  # -I leaves tools/ off sys.path
from gen_common import q, write, texts

def is_(kind, id):
    return f"{{ {kind} = {q(f'{kind}/{id}')} }}"
def all_(*of):
    return f"{{ all = [{', '.join(of)}] }}"
def any_(*of):
    return f"{{ any = [{', '.join(of)}] }}"
def not_(of):
    return f"{{ not = {of} }}"

# Adepts learn the metamagics of the Undecided Way and of their own (SG p.156, SG-DE p.181), on
# the Magician's Way all (SG-DE p.209 with errata). Mystic adepts are magicians and adepts, but
# need the Way for its metamagics as well (rulings, user 2026-12-27).
ADEPT = any_(is_("magic-type", "adept"), is_("magic-type", "mystic-adept"))
MAGICIANS_WAY = is_("quality", "magicians-way")
MAGICIAN = any_(not_(is_("magic-type", "adept")), MAGICIANS_WAY)
def way(name):
    return any_(is_("quality", name + "-way"), MAGICIANS_WAY)
def after(id):
    return is_("metamagic", id)
def can(id):
    return is_("skill", id)

M = []
# ritual = the one this gives instead of a metamagic.
def m(id, en, de, requires=None, flags=("unmodelled",), ritual=None):
    M.append((id, en, de, requires, flags, ritual))

m("adept-centering", ("Adept Centering", 325), ("Adeptenzentrierung", 324), ADEPT)
m("centering", ("Centering", 325), ("Zentrierung", 325), MAGICIAN)
m("fixation", ("Fixation", 325), ("Fixierung", 324), MAGICIAN)
m("flexible-signature", ("Flexible Signature", 325), ("Flexible Signatur", 324))
m("masking", ("Masking", 326), ("Maskierung", 325))
m("power-point", ("Power Point", 326), ("Kraftpunkt", 325), ADEPT, ("repeatable", "power-point"))
m("quickening", ("Quickening", 326), ("Intensivierung", 325), MAGICIAN)
m("shielding", ("Shielding", 326), ("Abschirmung", 324), MAGICIAN)
m("spell-shaping", ("Spell Shaping", 326), ("Zauberformung", 325), MAGICIAN)

# Street Grimoire p.145-159 / Strassengrimoire p.169-185. What an art teaches first is needed for
# the rest of it, without a printed prerequisite too (ruling, user 2026-12-27).
def sg(id, en, page, de, page_de, requires=None):
    m(id, (en, page, "sg"), (de, page_de, "sg-de"), requires)
sg("sympathetic-linking", "Sympathetic Linking", 145, "Sympathetische Verbindung", 169, MAGICIAN)
sg("psychometry", "Psychometry", 145, "Psychometrie", 170, any_(MAGICIAN, is_("quality", "spiritual-way")))
sg("danger-sense", "Danger Sense", 147, "Gefahrensinn", 171, all_(MAGICIAN, after("divination")))
sg("channeling", "Channeling", 148, "Kanalisierung", 172, MAGICIAN)
sg("exorcism", "Exorcism", 148, "Exorzismus", 173, any_(MAGICIAN, is_("quality", "spiritual-way")))
sg("extended-masking", "Extended Masking", 149, "Erweiterte Maskierung", 174, after("masking"))
sg("astral-bluff", "Astral Bluff", 150, "Astraler Bluff", 174, all_(MAGICIAN, after("flexible-signature")))
sg("flux", "Flux", 150, "Strömung", 175, after("flexible-signature"))
sg("absorption", "Absorption", 151, "Absorption", 176, all_(MAGICIAN, after("shielding")))
sg("reflection", "Reflection", 151, "Spiegelung", 176, all_(MAGICIAN, after("shielding")))
sg("advanced-alchemy", "Advanced Alchemy", 153, "Fortgeschrittene Alchemie", 177, all_(MAGICIAN, after("fixation")))
sg("efficient-ritual", "Efficient Ritual", 153, "Effizientes Ritual", 177)
sg("greater-ritual", "Greater Ritual", 153, "Großes Ritual", 177, MAGICIAN)
sg("penetrating-spell", "Penetrating Spell", 153, "Durchdringender Zauber", 178, MAGICIAN)
sg("anchoring", "Anchoring", 152, "Verankerung", 179, all_(MAGICIAN, after("quickening")))
sg("cleansing", "Cleansing", 155, "Reinigung", 180, MAGICIAN)
sg("sensing", "Sensing", 155, "Sensibilisierung", 180, MAGICIAN)
sg("infusion", "Infusion", 156, "Infusion", 181, all_(ADEPT, after("adept-centering")))
sg("qi-sculpt", "Qi Sculpt", 156, "Qi-Formung", 181, all_(ADEPT, after("adept-centering")))
sg("supernatural-prowess", "Supernatural Prowess", 156, "Übernatürliches Können", 182, way("athletes"))
sg("domain-of-the-spiritual", "Domain of the Spiritual", 158, "Spirituelle Domäne", 182, way("spiritual"))
sg("domain-of-the-warrior", "Domain of the Warrior", 159, "Domäne des Kriegers", 182, way("warriors"))
sg("fae-touched", "Fae-Touched", 158, "Feenberührt", 184, way("speakers"))
SOCIAL = [
    ("con", "Con", "Überreden"), ("etiquette", "Etiquette", "Gebräuche"),
    ("impersonation", "Impersonation", "Verkörperung"), ("instruction", "Instruction", "Unterricht"),
    ("intimidation", "Intimidation", "Einschüchtern"), ("leadership", "Leadership", "Führung"),
    ("negotiation", "Negotiation", "Verhandlung"), ("performance", "Performance", "Vorführung"),
]
# For one skill only.
NO_PRESENCE = not_(any_(*(after(f"presence-{s}") for s, _, _ in SOCIAL)))
for skill, en, de in SOCIAL:
    sg(f"presence-{skill}", f"Presence ({en})", 159, f"Präsenz ({de})", 184, all_(way("speakers"), NO_PRESENCE))
sg("apex-predator", "Apex Predator", 157, "Perfektes Raubtier", 184, way("beasts"))
sg("totem-form", "Totem Form (Animal)", 157, "Totemform (Tier)", 184, all_(way("beasts"), is_("ritual", "attune-animal")))
sg("stillness-of-the-void", "Stillness of the Void", 158, "Stille der Leere", 185, way("invisible"))

# Arts without a metamagic to begin with: their first grade gives a ritual, which the rest of the
# art needs (SG p.143-147, SG-DE p.163, p.167-172).
def art(id, en, page, de, page_de, ritual, *requires):
    m(id, (en, page, "sg"), (de, page_de, "sg-de"), all_(can("ritual-spellcasting"), *requires), (), ritual)
art("geomancy", "Geomancy", 143, "Geomantie", 167, "aspect-mana-line")
# Only for who can summon spirits.
art("necromancy", "Necromancy", 143, "Nekromantie", 168, "grave-binding", can("summoning"))
art("divination", "Divination", 147, "Weissagung", 171, "augury-and-sortilege")
# With the familiar ordeal it is Ally Conjuration. Which ordeal it was isn't asked.
art("invocation-great-form", "Invocation (Great Form)", 147, "Anrufung (Große Gestalt)", 172,
    "summon-great-form-spirit", not_(after("invocation-ally")))
art("invocation-ally", "Invocation (Ally)", 147, "Anrufung (Verbündeter)", 172,
    "ally-conjuration", not_(after("invocation-great-form")))

# Forbidden Arcana p.44-46 / Verbotene Kuenste p.44-46.
def fa(id, en, page, de, page_de, requires=MAGICIAN):
    m(id, (en, page, "fa"), (de, page_de, "vk"), requires)
fa("improved-astral-form", "Improved Astral Form", 44, "Verbesserte Astrale Gestalt", 46)
fa("astralnaut", "Astralnaut", 44, "Astralnaut", 44, all_(MAGICIAN, after("improved-astral-form")))
fa("structured-spellcasting", "Structured Spellcasting", 44, "Strukturierte Spruchzauberei", 45)
fa("noble-sacrifice", "Noble Sacrifice", 46, "Edles Opfer", 44)
fa("reckless-necro-conjuring", "Reckless Necro Conjuring", 45, "Schnelle Dunkelbeschwörung", 45, all_(MAGICIAN, is_("tradition", "necro")))
# The martial art Way of Unified Mana (Hapsum-Do) is not in the data yet.
fa("harmonious-defense", "Harmonious Defense", 46, "Harmonische Abwehr", 44, all_(ADEPT, '"unavailable"'))
fa("harmonious-reflection", "Harmonious Reflection", 46, "Harmonische Spiegelung", 44, after("harmonious-defense"))
# Up to five times: a suit each, then the Major Arcana.
SUITS = [("blades", "Blades", "Schwerter"), ("coins", "Coins", "Münzen"), ("batons", "Batons", "Stäbe"), ("cups", "Cups", "Kelche")]
TAROT = (MAGICIAN, is_("tradition", "tarot"))
def tarot(id, en, de, *requires):
    fa(f"tarot-summoning-{id}", f"Tarot Summoning ({en})", 45, f"Tarot-Rufen ({de})", 46, all_(*requires))
for id, en, de in SUITS:
    tarot(id, en, de, *TAROT)
tarot("major-arcana", "Major Arcana", "Große Arkana", *TAROT, *(after(f"tarot-summoning-{s}") for s, _, _ in SUITS))
# For who can summon one type, or five for UMT; every tradition whose followers summon has five.
SUMMONER = (can("summoning"), not_(is_("tradition", "pariah")))
fa("spirit-expansion-shedim", "Spirit Expansion: Shedim", 44, "Zusätzliche Geister: Shedim", 46, all_(*SUMMONER))
for spirit, en, de in [
    ("air", "Air", "Luft"), ("earth", "Earth", "Erde"), ("fire", "Fire", "Feuer"), ("water", "Water", "Wasser"),
    ("beasts", "Beasts", "Tier"), ("man", "Man", "Mensch"), ("guardian", "Guardian", "Beschützer"),
    ("guidance", "Guidance", "Ratgeber"), ("plant", "Plant", "Pflanze"), ("task", "Task", "Helfer"),
]:
    fa(f"spirit-expansion-umt-{spirit}", f"Spirit Expansion: UMT ({en})", 44, f"Zusätzliche Geister: VMT ({de})", 46,
       all_(*SUMMONER, not_(is_("spirit", spirit))))

entries = ["# Metamagics (Core p.325-326, GRW p.324-325; Street Grimoire p.145-159, SG-DE p.169-185;\n"
           "# Forbidden Arcana p.44-46, VK p.44-46), one per grade of initiation.\n"
           "# `requires` = who may learn it; `repeatable` = at more than one grade; `power-point` = it is a\n"
           "# Power Point instead of a metamagic; `ritual` = it is the first ritual of an art instead."]
for id, _, _, requires, flags, ritual in M:
    lines = ["[[metamagic]]", f"id = {q('metamagic/' + id)}"]
    if requires:
        lines.append(f"requires = {requires}")
    lines += [f"{flag} = true" for flag in flags]
    if ritual:
        lines.append(f"ritual = {q('ritual/' + ritual)}")
    entries.append("\n".join(lines))

write("data/metamagics.toml", "\n\n".join(entries) + "\n")
write("data/lang/en/metamagics.toml", texts(M, 1, "sr5", kind="metamagic"))
write("data/lang/de/metamagics.toml", texts(M, 2, "sr5-de", kind="metamagic"))
print(len(M), "metamagics")
