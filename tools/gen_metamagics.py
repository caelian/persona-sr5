# Generates data/metamagics.toml, enchantments.toml and enhancements.toml and their en/de text
# files.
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
def m(id, en, de, requires=None, flags=(), ritual=None):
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
    m(id, (en, page, "sg"), (de, page_de, "sg-de"), all_(can("ritual-spellcasting"), *requires), ritual=ritual)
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
# Its first metamagic is Divination (FA p.94, VK p.93).
TAROT = (MAGICIAN, is_("tradition", "tarot"), after("divination"))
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

# What initiates learn for Karma alone (SG p.139, SG-DE p.163). (id, en, de, requires)
def sg_pages(en, page, de, page_de):
    return (en, page, "sg"), (de, page_de, "sg-de")

# Street Grimoire p.212-216 / Strassengrimoire p.246-251, the skills from the texts and the table
# SG p.217, SG-DE p.255.
ENCHANTMENTS = [
    (id, *sg_pages(*names), all_(can(skill), needs)) for id, *names, skill, needs in [
        ("astral-powder", "Astral Powder", 212, "Astralpulver", 246, "alchemy", after("sensing")),
        ("govi", "Govi", 212, "Govi", 247, "alchemy", any_(after("invocation-great-form"), after("invocation-ally"))),
        ("hand-of-glory", "Hand of Glory", 213, "Hand des Ruhms", 248, "alchemy", after("necromancy")),
        ("inanimate-vessel-preparation", "Inanimate Vessel Preparation", 214, "Vorbereitung eines Unbelebten Geistergefäßes", 251, "alchemy", after("channeling")),
        ("mortis-optigram", "Mortis Optigram", 214, "Mortis-Optigramm", 248, "artificing", after("necromancy")),
        ("mystic-restraints", "Mystic Restraints", 214, "Mystische Fesseln", 248, "artificing", after("psychometry")),
        ("paper-lotus", "Paper Lotus", 215, "Papierlotus", 249, "artificing", after("masking")),
        ("shofar", "Shofar", 216, "Shofar", 250, "alchemy", after("exorcism")),
        ("symbolic-link", "Symbolic Link", 216, "Symbolische Verbindung", 250, "artificing", after("psychometry")),
    ]
]

# Street Grimoire p.156-159 / Strassengrimoire p.182-185. For initiates on that very Way: the
# Magician's Way opens the metamagics of the others, not these (SG-DE p.209 with errata).
ENHANCEMENTS = [
    (id, *sg_pages(*names), all_('"initiate"', is_("quality", f"{path}-way"), *(is_("adept-power", p) for p in power)))
    for id, *names, path, power in [
        ("air-walking", "Air Walking", 156, "Luftwandeln", 182, "athletes", ["light-body"]),
        ("hot-qi", "Hot Qi", 157, "Heißes Qi", 182, "burnouts", ["living-focus"]),
        ("barrage", "Barrage", 159, "Geschosshagel", 182, "warriors", ["missile-mastery"]),
        ("master-of-taijiquan", "Master of Taijiquan", 159, "Meister des Taijiquan", 183, "warriors", ["counterstrike"]),
        ("pied-piper", "Pied Piper", 156, "Rattenfänger", 183, "artists", []),
        ("skin-artist", "Skin Artist", 157, "Hautkünstler", 183, "artists", ["melanin-control"]),
        ("silver-tongued-devil", "Silver-Tongued Devil", 159, "Silberzüngiger Teufel", 184, "speakers", ["authoritative-tone"]),
        ("claws", "Claws", 157, "Klauen", 184, "beasts", ["keratin-control"]),
        ("shadow-touch", "Shadow Touch", 158, "Schattenberührung", 185, "invisible", ["traceless-walk"]),
        ("digital-celerity", "Digital Celerity", 158, "Gesteigerte Fingerfertigkeit", 185, "magicians", ["nimble-fingers"]),
        ("master-of-the-nine-chakras", "Master of the Nine Chakras", 158, "Meister der Neun Chakren", 185, "magicians", ["nerve-strike"]),
    ]
]

# What a grade changes in numbers, by id. `GRADE` = as much as the initiate grade.
GRADE = "{ per-level = 1 }"
def dice(pool, by=GRADE, when=None):
    of = [f"pool = {{ {pool} }}"] if pool else []
    on = [f"when = {q('condition/' + when)}"] if when else []
    return f"{{ dice = {{ {', '.join([*of, f'by = {by}', *on])} }} }}"

EFFECTS = {
    "adept-centering": [dice(f'category = "{c}"', when="adept-centering") for c in ("combat", "physical")],
    "centering": [dice(f'test = "{t}"', when="centering") for t in ("drain", "adept-drain")],
    "shielding": [dice(None, when="spell-defense")],
    "psychometry": [dice('skill = "skill/assensing"', when="reading-an-object")],
    # Instead of the adept power of the same name, where the grade is higher (in the code).
    "danger-sense": [dice('test = "surprise"')],
    "cleansing": [dice('skill = "skill/counterspelling"', when="cleansing")],
    "stillness-of-the-void": [dice(None, by, "resisting-detection-spells-in-stillness") for by in (1, GRADE)],
    "noble-sacrifice": [
        dice(f'skill = "skill/{s}"', 4, "using-protection-magic")
        for s in ("spellcasting", "counterspelling", "ritual-spellcasting")
    ],
    **{f"presence-{s}": [dice(f'skill = "skill/{s}"', when="using-a-social-skill-on-others")] for s, _, _ in SOCIAL},
    "silver-tongued-devil": ['{ limit = { pool = { category = "social" }, by = { per-level = 1 }, when = "condition/using-authoritative-tone" } }'],
    "claws": ['{ modify = { stat = "unarmed-damage", by = 1 } }'],
    "digital-celerity": ['{ opposed = { pool = { skill = "skill/palming" }, by = { per-level = -1 } } }'],
}

# What the data can't work out yet: background count, and what each card of the Major Arcana does.
UNMODELLED = {"domain-of-the-spiritual", "domain-of-the-warrior", "tarot-summoning-major-arcana"}

# The further type of spirit one can summon, by id.
SPIRITS = {id: id.rsplit("-", 1)[1] for id, *_ in M if id.startswith("spirit-expansion-")}

# The rules no value shows, by id: (en, de). Where the editions differ, DE wins: Absorption (EN 10
# Initiative), Reckless Necro Conjuring (EN 2 x hits), Penetrating Spell (SG-DE p.178 with errata:
# indirect combat spells only, the damage stays).
MASKED = (
    "An observer needs net hits on Assensing against your Magic + grade to see it and what is behind it",
    "Ein Beobachter braucht Nettoerfolge beim Askennen gegen Magie + Initiatengrad, um sie und das Dahinterliegende zu sehen",
)
SUIT_SPIRITS = {
    "blades": ("air", "Luftgeister"), "coins": ("earth", "Erdgeister"),
    "batons": ("fire", "Feuergeister"), "cups": ("water", "Wassergeister"),
}
def suit(en, de, type_en, type_de):
    return ([f"Tarot Summoning also calls spirits of {type_en}, with a card of {en}: its number is the Force, 1 for an ace",
             "Page Force 9, Knight 10, Queen 11, King 12: the spirit uses Guard, an elemental attack, Magical Guard or Engulf at once",
             "A card of a suit you can't summon calls no spirit; such a suit may be left out of the deck, but only whole"],
            [f"Tarot-Rufen ruft auch {type_de}, mit einer Karte der Farbe {de}: ihre Zahl ist die Kraftstufe, 1 beim Ass",
             "Bube Kraftstufe 9, Ritter 10, Königin 11, König 12: der Geist setzt sofort Schutz, einen Elementaren Angriff, Magischen Schutz oder Verschlingen ein",
             "Eine Karte einer Farbe, die man nicht rufen kann, ruft keinen Geist; solche Farben darf man aus dem Kartensatz entfernen, aber nur ganz"])
DOMAIN = lambda en, de: (
    [f"Penalties from a background count aspected toward {en} are 1 + grade lower"],
    [f"Der Malus durch Hintergrundstrahlung, die auf {de} ausgerichtet ist, sinkt um 1 + Initiatengrad"])
NOTES = {
    "fixation": (
        ["Spend 1 Karma up to the preparation's Force when making it",
         "Its Potency then falls by 1 a day instead of an hour, and it resists disenchanting with as many more dice as the Karma spent"],
        ["Beim Herstellen 1 Karma bis zur Kraftstufe des Erzeugnisses ausgeben",
         "Seine Wirksamkeit sinkt dann um 1 pro Tag statt pro Stunde, und es widersteht dem Trennen mit so vielen Würfeln mehr, wie Karma ausgegeben wurde"]),
    "flexible-signature": (
        ["Your astral signature can be changed or be that of someone you have assensed; seeing through it takes as many more hits as your grade",
         "Or it fades sooner, by your grade in hours"],
        ["Die astrale Signatur lässt sich verändern oder die von jemandem nachahmen, den man askennt hat; das zu durchschauen, erfordert so viele Erfolge mehr wie der Initiatengrad",
         "Oder sie verschwindet um den Initiatengrad in Stunden früher"]),
    "masking": (
        ["Your aura looks mundane, or your Magic up to your grade higher or lower; with astral perception also like a spirit or focus", MASKED[0],
         "Also masks as many bonded foci as your grade"],
        ["Die Aura wirkt mundan oder die Magie um bis zu den Initiatengrad höher oder niedriger; mit astraler Wahrnehmung auch wie ein Geist oder Fokus", MASKED[1],
         "Maskiert auch so viele gebundene Foki wie der Initiatengrad"]),
    "quickening": (
        ["Complex Action: spend 1 Karma up to the Force of a spell you sustain, and it sustains itself",
         "It resists dispelling with as many more dice as the Karma spent"],
        ["Komplexe Handlung: 1 Karma bis zur Kraftstufe eines aufrechterhaltenen Zaubers ausgeben, und er erhält sich selbst aufrecht",
         "Er widersteht dem Bannen mit so vielen Würfeln mehr, wie Karma ausgegeben wurde"]),
    "spell-shaping": (
        ["When casting an area spell: for each -1 die, its radius is 1 meter larger or smaller, or a bubble of 1 meter radius in it is left out",
         "At most as many dice as your Magic"],
        ["Beim Wirken eines Flächenzaubers: je -1 Würfel ist der Radius 1 Meter größer oder kleiner, oder eine Blase von 1 Meter Radius darin bleibt verschont",
         "Höchstens so viele Würfel wie die Magie"]),
    "sympathetic-linking": (
        ["Rituals that need a material link can use a sympathetic or symbolic one",
         "Their Force counts as 2 higher in the opposed test to seal them, 4 with a symbolic link"],
        ["Rituale, die eine materielle Verbindung brauchen, sind auch mit einer sympathetischen oder symbolischen möglich",
         "Ihre Kraftstufe zählt bei der Vergleichenden Probe zum Besiegeln um 2 höher, mit einer symbolischen um 4"]),
    "psychometry": (
        ["Read the emotions left on an object: age, further tries and mixed emotions cost dice, a strong bond or violence gives some",
         "-2 dice on everything else meanwhile; how long it takes isn't up to you, and you can't break it off"],
        ["Liest die Emotionen, die an einem Gegenstand haften: Alter, weitere Versuche und gemischte Emotionen kosten Würfel, ein starker Bezug oder Gewalt gibt welche",
         "Währenddessen -2 Würfel auf alles andere; die Dauer lässt sich nicht bestimmen und das Lesen nicht abbrechen"]),
    "danger-sense": (
        ["Doesn't add to the adept power: the higher of the two counts"],
        ["Nicht mit der Adeptenkraft kombinierbar: die höhere der beiden zählt"]),
    "channeling": (
        ["When summoning, let the spirit possess you; you keep control and your own skills",
         "Each use of one of its powers costs a service, and so does giving it control",
         "Mana spells are resisted with the lower Mental attribute of the two, and their damage hits both",
         "It leaves once its services are used up, its time is over or you let it go"],
        ["Beim Herbeirufen den Geist Besitz von sich ergreifen lassen; Kontrolle und eigene Fertigkeiten bleiben",
         "Jeder Einsatz einer seiner Kräfte kostet einen Dienst, ihm die Kontrolle zu geben ebenso",
         "Manazaubern wird mit dem niedrigeren Geistigen Attribut der beiden widerstanden, ihr Schaden trifft beide",
         "Er geht, wenn die Dienste verbraucht sind, seine Zeit vorbei ist oder man ihn entlässt"]),
    "exorcism": (
        ["Touch the vessel and roll Willpower + Charisma against twice the spirit's Force; net hits add up, and as many as its Force drive it out",
         "With Banishing: add Willpower to the Banishing test instead",
         "Drain each time: twice the spirit's hits; adepts resist with Body + Willpower",
         "Only against channeled spirits and those with Possession, or in true form with Inhabitation"],
        ["Das Gefäß berühren und Willenskraft + Charisma gegen die doppelte Kraftstufe des Geistes würfeln; Nettoerfolge werden addiert, so viele wie seine Kraftstufe treiben ihn aus",
         "Mit Verbannen: stattdessen Willenskraft zur Verbannen-Probe addieren",
         "Entzug jedes Mal: das Doppelte der Erfolge des Geistes; Adepten widerstehen mit Konstitution + Willenskraft",
         "Nur gegen kanalisierte Geister und solche mit Besessenheit oder in Wahrer Gestalt mit Bewohnung"]),
    "extended-masking": (
        ["Masking also hides as many of your anchored, sustained and quickened spells, imbued or attuned items and preparations as your grade, on top of the foci",
         "Each must have less Force than your Magic"],
        ["Maskierung verbirgt zusätzlich zu den Foki auch so viele verankerte, aufrechterhaltene und intensivierte Zauber, erfüllte oder eingestimmte Gegenstände und Alchemische Erzeugnisse wie der Initiatengrad",
         "Jeder muss eine kleinere Kraftstufe als die Magie haben"]),
    "astral-bluff": (
        ["Simple Action while being assensed: Con + Magic [Social] (3) gives your aura a small false impression, such as mood or health",
         "Fails once the aura has been in sight for more than 5 minutes; can also be teamwork for Con or Disguise"],
        ["Einfache Handlung, während man askennt wird: Überreden + Magie [Sozial] (3) gibt der Aura einen kleinen falschen Eindruck, etwa von Stimmung oder Gesundheit",
         "Wirkt nicht mehr, wenn die Aura länger als 5 Minuten in Sicht ist; auch als Teamworkprobe für Überreden oder Verkleiden möglich"]),
    "flux": (
        ["In flux, rituals against you count as 4 + grade higher in Force when sealed, astral tracking needs 4 + grade more hits, and signatures you leave can't be read",
         "Preparations with a contact trigger you touch don't go off if Magic + grade beats their Force",
         "You can try to press through wards, but can't command spirits or watchers, nor activate foci or preparations",
         "Safe for Magic hours in 24; longer breaks attunements and dismisses spirits, from twice as long on links, foci and more are at risk"],
        ["In Strömung zählt die Kraftstufe von Ritualen gegen einen beim Besiegeln um 4 + Initiatengrad höher, astrales Spurenlesen braucht 4 + Initiatengrad mehr Erfolge, und hinterlassene Signaturen sind nicht lesbar",
         "Berührte Alchemische Erzeugnisse mit Kontaktauslöser lösen nicht aus, wenn Magie + Initiatengrad ihre Kraftstufe schlägt",
         "Man kann versuchen, sich durch Hüter zu drücken, aber weder Geister oder Watcher kommandieren noch Foki oder Erzeugnisse aktivieren",
         "[Magie] Stunden in 24 sind gefahrlos; länger löst Einstimmungen und entlässt Geister, ab dem Doppelten sind Verbindungen, Foki und mehr gefährdet"]),
    "absorption": (
        ["Interrupt Action (-5 Initiative Score) against a spell on you: Counterspelling + Magic [the spell's Force]",
         "Each hit lowers its Force by 1 and stores a mana charge, up to your Magic, for 1 + grade Combat Turns",
         "The charges lower the Drain of your next spell by 1 each, to 2 at least; unused ones cause Drain when they expire",
         "More than your Magic: 1 box of Physical damage per charge that can't be resisted, and all are lost",
         "The hits also lower an active Spell Defense"],
        ["Unterbrechungshandlung (-5 Initiativeergebnis) gegen einen Zauber auf einen selbst: Antimagie + Magie [Kraftstufe des Zaubers]",
         "Jeder Erfolg senkt dessen Kraftstufe um 1 und speichert eine Manaladung, höchstens so viele wie die Magie, für 1 + Initiatengrad Kampfrunden",
         "Die Ladungen senken den Entzug des nächsten Zaubers um je 1, auf mindestens 2; ungenutzte verursachen beim Ablaufen Entzug",
         "Mehr als die Magie: 1 Kästchen Körperlicher Schaden pro Ladung, dem man nicht widerstehen kann, und alle sind verloren",
         "Die Erfolge senken auch eine aktive Zauberabwehr"]),
    "reflection": (
        ["While perceiving astrally, instead of Spell Defense dice: an Interrupt Action with Counterspelling + Magic [Astral] against the caster's Spellcasting test; each costs one Spell Defense die",
         "Reflect Spell (-7 Initiative Score): sends the spell back at half its Force; Drain as if cast recklessly",
         "Shift Spell (-5 Initiative Score, 1 Edge): each net hit gives an indirect area spell one more scatter die",
         "Greater Reflection (-10 Initiative Score, 1 Edge): sends it back at full Force or with its area; Drain as if cast yourself, even on a failure"],
        ["Bei astraler Wahrnehmung statt Würfeln der Zauberabwehr: eine Unterbrechungshandlung mit Antimagie + Magie [Astral] gegen die Spruchzaubereiprobe des Gegners; jede kostet einen Würfel der Zauberabwehr",
         "Zauber Spiegeln (-7 Initiativeergebnis): wirft den Zauber mit halber Kraftstufe zurück; Entzug wie bei Schnellzaubern",
         "Zauber Umlenken (-5 Initiativeergebnis, 1 Edge): jeder Nettoerfolg gibt einem indirekten Flächenzauber einen Abweichungswürfel mehr",
         "Verbessertes Spiegeln (-10 Initiativeergebnis, 1 Edge): wirft ihn mit voller Kraftstufe oder mit Flächenwirkung zurück; Entzug wie selbst gewirkt, auch beim Misslingen"]),
    "advanced-alchemy": (
        ["Makes magical compounds that give powers or curse, and opens the advanced triggers for preparations"],
        ["Stellt magische Präparate her, die Kräfte verleihen oder verfluchen, und erlaubt weitere Auslöser für Alchemische Erzeugnisse"]),
    "efficient-ritual": (
        ["Rituals you lead take half the time (rounded down); +2 Drain when sealing them"],
        ["Rituale unter eigener Leitung dauern halb so lange (abgerundet); +2 Entzug beim Besiegeln"]),
    "greater-ritual": (
        ["Take part in a ritual without giving dice: your Magic adds to its Force for limit, size and effect, but not for sealing it",
         "Drain as if you had taken part; +2 when sealing if you lead it too"],
        ["An einem Ritual teilnehmen, ohne Würfel beizutragen: die eigene Magie wird für Limit, Größe und Wirkung zu seiner Kraftstufe addiert, nicht aber beim Besiegeln",
         "Entzug wie bei aktiver Teilnahme; +2 beim Besiegeln, wenn man auch Ritualleiter ist"]),
    "penetrating-spell": (
        ["Indirect combat spells: up to their Force better AP, for as much more Drain"],
        ["Indirekte Kampfzauber: bis zu ihrer Kraftstufe bessere DK, für ebenso viel mehr Entzug"]),
    "anchoring": (
        ["Ties a spell of any duration to a trigger; it is cast with the hits rolled now once the trigger goes off",
         "Costs its Force in Karma, and the Drain is raised by the trigger, or by all of them together",
         "At most as many anchored spells as your grade; Free Action: end one without effect"],
        ["Bindet einen Zauber beliebiger Dauer an einen Auslöser; er wird mit den jetzt erzielten Erfolgen gewirkt, sobald der Auslöser eintritt",
         "Kostet Karma in Höhe der Kraftstufe, und der Entzug steigt durch den Auslöser, bei mehreren durch alle zusammen",
         "Höchstens so viele verankerte Zauber wie der Initiatengrad; Freie Handlung: einen ohne Wirkung beenden"]),
    "cleansing": (
        ["Complex Action against a positive background count: each net hit lowers it by 1 for you, for Magic Combat Turns, or makes that last 1 longer",
         "Drain: the natural background count, Physical if above your Magic; not possible above twice your Magic"],
        ["Komplexe Handlung gegen positive Hintergrundstrahlung: jeder Nettoerfolg senkt sie für einen selbst um 1, für [Magie] Kampfrunden, oder verlängert das um 1",
         "Entzug: die natürliche Hintergrundstrahlung, Körperlich, wenn sie über der Magie liegt; über dem Doppelten der Magie nicht möglich"]),
    "sensing": (
        ["Observe in Detail: feel the background count, its aspect and changes to it without perceiving astrally, but no auras, spells, barriers, spirits or foci",
         "Mana voids and warps are felt too, but such a negative background count counts as 2 higher against you"],
        ["Genau Beobachten: Hintergrundstrahlung, ihre Ausrichtung und Veränderungen ohne astrale Wahrnehmung spüren, aber keine Auren, Zauber, Barrieren, Geister oder Foki",
         "Auch Manablasen und -hohlräume sind spürbar, aber solche negative Hintergrundstrahlung zählt gegen einen um 2 höher"]),
    "infusion": (
        ["Complex Action: 0.5 Power Points per grade more in a power you have, up to a level of your Magic, for Magic Combat Turns",
         "Then Stun damage of 4 times the power's whole cost that can't be resisted, and as many Power Points as you gained are lost for Magic minutes"],
        ["Komplexe Handlung: 0,5 Kraftpunkte pro Initiatengrad mehr in einer vorhandenen Kraft, bis zu einer Stufe in Höhe der Magie, für [Magie] Kampfrunden",
         "Danach Geistiger Schaden in Höhe der vierfachen Gesamtkosten der Kraft, dem man nicht widerstehen kann, und Verlust der gewonnenen Kraftpunkte für [Magie] Minuten"]),
    "qi-sculpt": (
        ["Complex Action: move 0.25 Power Points per grade from one power to another you have, up to a level of your Magic, for Magic minutes",
         "Then Stun damage of 4 times the increase that can't be resisted"],
        ["Komplexe Handlung: 0,25 Kraftpunkte pro Initiatengrad von einer Kraft in eine andere vorhandene verschieben, bis zu einer Stufe in Höhe der Magie, für [Magie] Minuten",
         "Danach Geistiger Schaden in Höhe des Vierfachen der Erhöhung, dem man nicht widerstehen kann"]),
    "supernatural-prowess": (
        ["1 + grade times a day: Magic + grade instead of a Physical attribute for one physical action, in combat for all with that attribute for a Combat Turn",
         "Changes dice pools and Physical limits; not together with Attribute Boost"],
        ["[1 + Initiatengrad]-mal am Tag: Magie + Initiatengrad statt eines Körperlichen Attributs für eine körperliche Handlung, im Kampf für alle mit diesem Attribut eine Kampfrunde lang",
         "Ändert Würfelpools und Körperliche Limits; nicht zusammen mit Attributsschub"]),
    "domain-of-the-spiritual": DOMAIN("a religion or spiritual significance", "Religiöses oder Spirituelles"),
    "domain-of-the-warrior": DOMAIN("violence or war", "Gewalt oder Krieg"),
    "fae-touched": (
        ["1 + grade times a day: Magic + Intuition + grade against Willpower + Intuition; whoever loses sees an idealized you for 24 hours",
         "Magic + grade instead of Charisma on all Charisma tests against them",
         "Drain: the target's hits, at least 2"],
        ["[1 + Initiatengrad]-mal am Tag: Magie + Intuition + Initiatengrad gegen Willenskraft + Intuition; wer unterliegt, sieht einen 24 Stunden lang idealisiert",
         "Magie + Initiatengrad statt Charisma bei allen Charisma-Proben gegen diese Person",
         "Entzug: die Erfolge des Ziels, mindestens 2"]),
    "apex-predator": (
        ["Animals must win Willpower + Intuition against Magic + Intuition + grade to attack you; awakened critters get +2 dice",
         "Ends for an animal you attack; doesn't cover your companions"],
        ["Tiere müssen Willenskraft + Intuition gegen Magie + Intuition + Initiatengrad gewinnen, um einen anzugreifen; Erwachte Critter erhalten +2 Würfel",
         "Endet für ein Tier, das man angreift; schützt Begleiter nicht"]),
    "totem-form": (
        ["After 20 minutes of preparation, Arcana + Magic [Mental] (2): become the animal you are attuned to, with its powers, Physical attributes and limits; Mental attributes and skills stay",
         "Arcana + Magic [Mental] (3) to turn back, +1 per 24 hours as an animal; after a failure wait 2 hours",
         "Once that threshold is above your Mental limit, you stay an animal"],
        ["Nach 20 Minuten Vorbereitung Arkana + Magie [Geistig] (2): man wird zum eingestimmten Tier, mit dessen Fähigkeiten, Körperlichen Attributen und Limits; Geistige Attribute und Fertigkeiten bleiben",
         "Arkana + Magie [Geistig] (3) zum Zurückverwandeln, +1 pro 24 Stunden in Tiergestalt; nach einem Misserfolg 2 Stunden warten",
         "Liegt dieser Schwellenwert über dem Geistigen Limit, bleibt man ein Tier"]),
    "stillness-of-the-void": (
        ["After 5 minutes of meditation without any movement, for up to 8 hours; items you carry resist the same way",
         "Astral tracking of you needs 1 + grade more hits"],
        ["Nach 5 Minuten bewegungsloser Meditation, für bis zu 8 Stunden; Gegenstände im eigenen Besitz widerstehen ebenso",
         "Astrales Spurenlesen gegen einen braucht 1 + Initiatengrad mehr Erfolge"]),
    "improved-astral-form": (
        ["Astral projection lasts up to your grade in hours longer; the body then takes a full minute to wake"],
        ["Astrale Projektion dauert bis zu den Initiatengrad in Stunden länger; der Körper braucht danach eine volle Minute zum Erwachen"]),
    "astralnaut": (
        ["Astral projection is counted in days instead of hours; the body then takes 24 hours to wake"],
        ["Astrale Projektion zählt in Tagen statt Stunden; der Körper braucht danach 24 Stunden zum Erwachen"]),
    "structured-spellcasting": (
        ["Drain of spells cast with Spellcasting is 1 lower, at least 1",
         "No Reckless Spellcasting, and the limit of Spellcasting tests can never be ignored, not with Edge or reagents either"],
        ["Der Entzug von mit Spruchzauberei gewirkten Zaubern sinkt um 1, auf mindestens 1",
         "Kein Schnellzaubern, und das Limit bei Spruchzauberei-Proben darf nie ignoriert werden, auch nicht mit Edge oder Reagenzien"]),
    "noble-sacrifice": (
        ["Free Action: choose metahumans within Magic meters; you take their damage instead and resist it with your own values",
         "Every full 3 boxes taken give a Protection Magic Point, to be used before the end of the next Combat Turn",
         "Each raises the Force of a non-offensive spell or ritual by 1, also beyond twice your Magic, that of a summoned spirit by 1, or lowers the Drain of a Health spell by 1, to 0 at least"],
        ["Freie Handlung: Metamenschen innerhalb von [Magie] Metern auswählen; man erleidet ihren Schaden und widersteht ihm mit den eigenen Werten",
         "Je volle 3 erlittene Kästchen geben einen Schutzmagiepunkt, der bis zum Ende der nächsten Kampfrunde verbraucht werden muss",
         "Jeder steigert die Kraftstufe eines nicht offensiven Zaubers oder Rituals um 1, auch über das Doppelte der Magie, oder die eines herbeigerufenen Geistes um 1, oder senkt den Entzug eines Heilzaubers um 1, auf mindestens 0"]),
    "reckless-necro-conjuring": (
        ["Summon a necro spirit like any other spirit, without the ritual; it still needs a vessel, and only one at a time",
         "Drain: 4 times the spirit's hits, at least 4"],
        ["Einen Dunkelgeist ohne das Ritual wie jeden anderen Geist herbeirufen; das Gefäß bleibt nötig, und nur einer gleichzeitig",
         "Entzug: das Vierfache der Erfolge des Geistes, mindestens 4"]),
    "harmonious-defense": (
        ["Free Action: Willpower + Magic + grade dice to use like Spell Defense; you then perceive astrally, even without the power"],
        ["Freie Handlung: Willenskraft + Magie + Initiatengrad Würfel, die wie Zauberabwehr verwendet werden; man nimmt dann astral wahr, auch ohne die Kraft"]),
    "harmonious-reflection": (
        ["While using Harmonious Defense, Interrupt Action (-5 Initiative Score): Willpower + Magic against the Spellcasting test sends the spell back at half its Force; costs one die of the defense",
         "With -10 Initiative Score and 1 Edge at full Force; Drain as if cast recklessly"],
        ["Beim Einsatz der Harmonischen Abwehr, Unterbrechungshandlung (-5 Initiativeergebnis): Willenskraft + Magie gegen die Spruchzaubereiprobe wirft den Zauber mit halber Kraftstufe zurück; kostet einen Würfel der Abwehr",
         "Mit -10 Initiativeergebnis und 1 Edge mit voller Kraftstufe; Entzug wie bei Schnellzaubern"]),
    **{f"tarot-summoning-{id}": suit(en, de, *SUIT_SPIRITS[id]) for id, en, de in SUITS},
    "tarot-summoning-major-arcana": (
        ["Tarot Summoning also calls the Major Arcana: each card has an effect of its own, until the end of combat or for 5 minutes"],
        ["Tarot-Rufen ruft auch die Großen Arkana: jede Karte hat eine eigene Wirkung, bis zum Ende des Kampfes oder 5 Minuten lang"]),
    "spirit-expansion-shedim": (
        ["You can also summon shedim, and a master shedim with Summon Great Form Spirit", "Learned from a master shedim who knows it"],
        ["Man kann auch Shedim herbeirufen, mit Geist in Großer Gestalt Beschwören auch einen Meistershedim", "Ein Meistershedim, der sie kennt, muss sie lehren"]),
    **{id: (["You can also summon this type of spirit; it doesn't help with spellcasting"],
            ["Man kann auch diese Geisterart herbeirufen; sie hilft nicht bei der Spruchzauberei"])
       for id, *_ in M if id.startswith("spirit-expansion-umt-")},

    "air-walking": (["Your grade adds to Agility for the maximum jumping distance"],
                    ["Der Initiatengrad wird für die maximale Sprungweite zur Geschicklichkeit addiert"]),
    "hot-qi": (
        ["Use a qi focus above your Magic: Stun damage of the difference that can't be resisted, Physical above twice your Magic; Force 12 at most"],
        ["Einen Qi-Fokus über der eigenen Magie benutzen: Geistiger Schaden in Höhe der Differenz, dem man nicht widerstehen kann, über dem Doppelten der Magie Körperlich; höchstens Kraftstufe 12"]),
    "barrage": (
        ["Throw two or more readied throwing weapons, or a handful of improvised ones, by the rules for a narrow or medium shotgun spread"],
        ["Zwei oder mehr bereitgemachte Wurfwaffen oder eine Handvoll improvisierter nach den Regeln für enge oder mittlere Streuung von Schrotflinten werfen"]),
    "master-of-taijiquan": (
        ["After a successful Counterstrike, turn the melee attack on another opponent, who defends against the hits of the Counterstrike; the attack's own Damage Value"],
        ["Nach einem erfolgreichen Gegenangriff den Nahkampfangriff auf einen anderen Gegner umlenken, der sich gegen die Erfolge des Gegenangriffs wehrt; Schadenscode des ursprünglichen Angriffs"]),
    "pied-piper": (
        ["Performance + Charisma [Magic] against Willpower + Charisma of targets in sight, +1 die per further target (at most +5)",
         "They follow you while you perform, for Charisma x 10 minutes; a strong distraction breaks it"],
        ["Vorführung + Charisma [Magie] gegen Willenskraft + Charisma der Ziele in Sicht, +1 Würfel pro zusätzlichem Ziel (höchstens +5)",
         "Sie folgen einem während der Vorführung, [Charisma x 10] Minuten lang; eine starke Ablenkung bricht das"]),
    "skin-artist": (["Shows tattoos anywhere on your skin or colors all of it, in black, red and blue too"],
                    ["Lässt überall auf der Haut Tätowierungen erscheinen oder färbt sie ganz, auch in Schwarz, Rot und Blau"]),
    "shadow-touch": (
        ["You leave no fingerprints", "Preparations with a contact trigger you touch don't go off if your Magic beats their Potency in an opposed test"],
        ["Man hinterlässt keine Fingerabdrücke", "Berührte Alchemische Erzeugnisse mit Kontaktauslöser lösen nicht aus, wenn die Magie in einer Vergleichenden Probe ihre Wirksamkeit schlägt"]),
    "master-of-the-nine-chakras": (
        ["Nerve Strike can lower Magic instead: the target loses as many dice on tests with Magic; at 0 no magical skills or powers until it recovers"],
        ["Nervenschlag kann stattdessen die Magie senken: das Ziel verliert so viele Würfel bei Proben mit Magie; bei 0 keine magischen Fertigkeiten oder Kräfte, bis sie sich erholt"]),

    "astral-powder": (
        ["A thrown paper sphere bursts into a cloud of 3 meters radius that clings to spirits, astrally projecting beings, wards and sustained or quickened spells",
         "Mundanes can then see them with Observe in Detail, without knowing what they are",
         "It stops at physical objects, falls off when the spell ends, and rain washes it off within minutes"],
        ["Eine geworfene Papierkugel zerplatzt zu einer Wolke mit 3 Metern Radius, die an Geistern, astral projizierenden Wesen, Hütern und aufrechterhaltenen oder intensivierten Zaubern haftet",
         "Mundane können sie dann mit Genau Beobachten sehen, ohne zu wissen, was sie sind",
         "Es bleibt an physischen Objekten hängen, fällt ab, wenn der Zauber endet, und Regen wäscht es in wenigen Minuten ab"]),
    "govi": (
        ["A vessel that holds one watcher made for it, whose Force is at most the vessel's",
         "Simple Action: let the watcher out; it returns after each task, so its time can be used in parts",
         "Potency falls by 1 a week; Potency x 25 drams of reagents stop that for half a year",
         "If the vessel is destroyed or attuned to another magician, the watcher is gone"],
        ["Ein Gefäß für einen eigens dafür erschaffenen Watcher, dessen Kraftstufe höchstens die des Gefäßes ist",
         "Einfache Handlung: den Watcher hervorholen; er kehrt nach jedem Einsatz zurück, sodass sich seine Zeit aufteilen lässt",
         "Die Wirksamkeit sinkt um 1 pro Woche; [Wirksamkeit x 25] Dram Reagenzien halten das ein halbes Jahr auf",
         "Wird das Gefäß vernichtet oder auf einen anderen Zauberer eingestimmt, ist der Watcher verloren"]),
    "hand-of-glory": (
        ["A dead person's hand gives you one physical Active skill they had, for Potency minutes; the limit is its Force instead of any other",
         "Needs refined reagents or better; bonded to you until used or destroyed, and its Potency doesn't fall",
         "The skill fades 24 hours after use, unless you take Physical damage of its Force that magic can't heal"],
        ["Die Hand eines Toten verleiht für [Wirksamkeit] Minuten eine körperliche Aktionsfertigkeit, die er beherrschte; statt anderer Limits gilt ihre Kraftstufe",
         "Braucht mindestens geläuterte Reagenzien; bis zur Benutzung oder Vernichtung an einen gebunden, und ihre Wirksamkeit sinkt nicht",
         "Die Fertigkeit schwindet 24 Stunden nach der Verwendung, außer man erleidet Körperlichen Schaden in Höhe der Kraftstufe, den Magie nicht heilen kann"]),
    "inanimate-vessel-preparation": (
        ["Prepares an object for a spirit to possess or inhabit; its Force must be at least the spirit's",
         "Costs 5 x the spirit's Force in radical reagents",
         "Alchemy against the higher of Object Resistance and Force; takes 10 days less the net hits, at least 1",
         "On a failure as many reagents are lost as the opposing side had hits"],
        ["Bereitet einen Gegenstand darauf vor, dass ein Geist ihn besitzt oder bewohnt; die Kraftstufe muss mindestens die des Geistes sein",
         "Kostet Radikale in Höhe der fünffachen Kraftstufe des Geistes",
         "Alchemie gegen den höheren Wert von Objektwiderstand und Kraftstufe; dauert 10 Tage minus Nettoerfolge, mindestens 1",
         "Bei einem Misserfolg gehen so viele Reagenzien verloren, wie die Gegenseite Erfolge hatte"]),
    "mortis-optigram": (
        ["Records the last thing a dead person's eyes saw on a mana-sensitive film plate, in 20 minutes",
         "Shows nothing if the eyes were closed, doesn't work with cybereyes, and shows hallucinations too",
         "If the dead person could perceive astrally, it may show astral space"],
        ["Bannt in 20 Minuten auf eine manasensitive Filmplatte, was die Augen eines Toten zuletzt gesehen haben",
         "Zeigt nichts, wenn die Augen geschlossen waren, geht nicht mit Cyberaugen und zeigt auch Halluzinationen",
         "Konnte der Tote astral wahrnehmen, ist eventuell der Astralraum zu sehen"]),
    "mystic-restraints": (
        ["Cuffs (Force 8 at most), a mask (12) or a jacket (18), made for one person: lowers their Magic by its Force, an adept's Power Points too",
         "Artificing: the net hits are the Force; needs the same Force as a symbolic link to them, and costs 1 Karma",
         "Attuned to someone else with Intuition + Magic (5, 1 hour), after assensing them or with a material link: half as effective",
         "Cuffs don't work on cyberarms; a target in flux lowers the effect by their grade"],
        ["Handschellen (höchstens Kraftstufe 8), Maske (12) oder Jacke (18), für eine bestimmte Person: senkt deren Magie um die Kraftstufe, bei Adepten auch die Kraftpunkte",
         "Fokusherstellung: die Nettoerfolge sind die Kraftstufe; braucht dieselbe Kraftstufe wie eine symbolische Verbindung zu ihr und kostet 1 Karma",
         "Auf jemand anderen eingestimmt mit Intuition + Magie (5, 1 Stunde), nach Askennen oder mit materieller Verbindung: nur halb so effektiv",
         "Handschellen wirken nicht bei Cyberarmen; ein Ziel in Strömung senkt die Wirkung um seinen Initiatengrad"]),
    "paper-lotus": (
        ["Makes a fake magical item with Artificing; the net hits are the threshold to see through it with Perception",
         "It looks magical for its Force in days, and is a sympathetic link to you for as long",
         "Least Force: reagents 2, fetish or refined reagents 4, quicksilver camera or radical reagents 5, preparation 6, focus 8; also needs aqua ficta"],
        ["Stellt mit Fokusherstellung einen falschen magischen Gegenstand her; die Nettoerfolge sind der Schwellenwert, um ihn mit Wahrnehmung zu durchschauen",
         "Er wirkt [Kraftstufe] Tage lang magisch und ist so lange eine sympathetische Verbindung zu einem selbst",
         "Minimale Kraftstufe: Reagenzien 2, Fetisch oder geläuterte Reagenzien 4, Quecksilberkamera oder Radikale 5, Alchemisches Erzeugnis 6, Fokus 8; braucht außerdem Aqua Ficta"]),
    "shofar": (
        ["Force x 2 against each spirit's Force + Willpower: materialized or manifested ones that lose go back to astral space, and the service they were doing is lost",
         "Free spirits flee instead, as from the power Fear, for Potency Combat Turns",
         "Spirits in a vessel only get -2 dice on everything for that Combat Turn",
         "Used up by it; Potency falls by 1 a week"],
        ["Kraftstufe x 2 gegen Kraftstufe + Willenskraft jedes Geistes: materialisierte oder manifestierte, die unterliegen, verschwinden auf die Astralebene, und der gerade ausgeführte Dienst ist verloren",
         "Freie Geister fliehen stattdessen wie vor der Kraft Grauen, für [Wirksamkeit] Kampfrunden",
         "Geister in einem Gefäß erhalten nur -2 Würfel auf alle Handlungen dieser Kampfrunde",
         "Löst sich dabei auf; die Wirksamkeit sinkt um 1 pro Woche"]),
    "symbolic-link": (
        ["A likeness of a target serves rituals as a symbolic link for as many days as the net hits on Artificing",
         "Force needed: 2 if you know the target very well or have a material link, 4 if assensed or with an original astral photograph, 8 with a copy of one, 12 if you have met, 16 if not",
         "It carries your astral signature, so it is a material link to you as long as it works"],
        ["Ein Abbild eines Ziels dient Ritualen als symbolische Verbindung, so viele Tage lang wie die Nettoerfolge bei Fokusherstellung",
         "Benötigte Kraftstufe: 2, wenn man das Ziel sehr genau kennt oder eine materielle Verbindung hat, 4 nach Askennen oder mit astraler Originalfotografie, 8 mit einer Kopie davon, 12, wenn man es mal getroffen hat, sonst 16",
         "Es trägt die eigene astrale Signatur und ist daher eine materielle Verbindung zu einem selbst, solange es wirkt"]),
}
NOTES_EN, NOTES_DE = ({id: n[i] for id, n in NOTES.items()} for i in (0, 1))

def effects(id):
    lines = [f"effects = [{', '.join(EFFECTS[id])}]"] if id in EFFECTS else []
    return lines + ["unmodelled = true"] * (id in UNMODELLED)

entries = ["# Metamagics (Core p.325-326, GRW p.324-325; Street Grimoire p.145-159, SG-DE p.169-185;\n"
           "# Forbidden Arcana p.44-46, VK p.44-46), one per grade of initiation.\n"
           "# `requires` = who may learn it; `repeatable` = at more than one grade; `power-point` = it is a\n"
           "# Power Point instead of a metamagic; `ritual` = it is the first ritual of an art instead;\n"
           "# `spirit` = a further type one can summon; `drain` = added to that of Spellcasting;\n"
           "# `effects` `per-level` = per initiate grade."]
for id, _, _, requires, flags, ritual in M:
    lines = ["[[metamagic]]", f"id = {q('metamagic/' + id)}"]
    if requires:
        lines.append(f"requires = {requires}")
    lines += [f"{flag} = true" for flag in flags]
    if ritual:
        lines.append(f"ritual = {q('ritual/' + ritual)}")
    if id in SPIRITS:
        lines.append(f"spirit = {q('spirit/' + SPIRITS[id])}")
    if id == "structured-spellcasting":
        lines.append("drain = -1")
    lines += effects(id)
    entries.append("\n".join(lines))

write("data/metamagics.toml", "\n\n".join(entries) + "\n")
write("data/lang/en/metamagics.toml", texts(M, 1, "sr5", notes=NOTES_EN, kind="metamagic"))
write("data/lang/de/metamagics.toml", texts(M, 2, "sr5-de", notes=NOTES_DE, kind="metamagic"))
print(len(M), "metamagics")

for name, about, techniques in [
    ("enchantment", "# Enchantments of the initiates' arts (Street Grimoire p.212-216, SG-DE p.246-251), 5 Karma each.", ENCHANTMENTS),
    ("enhancement", "# Enhancements of adept powers (Street Grimoire p.156-159, SG-DE p.182-185), 2 Karma each.", ENHANCEMENTS),
]:
    entries = [about] + [
        "\n".join([f"[[{name}]]", f"id = {q(f'{name}/{id}')}", f"requires = {requires}", *effects(id)])
        for id, _, _, requires in techniques
    ]
    write(f"data/{name}s.toml", "\n\n".join(entries) + "\n")
    write(f"data/lang/en/{name}s.toml", texts(techniques, 1, "sr5", notes=NOTES_EN, kind=name))
    write(f"data/lang/de/{name}s.toml", texts(techniques, 2, "sr5-de", notes=NOTES_DE, kind=name))
    print(len(techniques), f"{name}s")
