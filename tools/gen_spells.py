# Generates data/spells.toml, data/rituals.toml and their en/de text files.
# Usage: python -I tools/gen_spells.py .
# Only category and version reach the data; type, range, damage, duration, drain (F + n)
# and keywords wait here for the play sheet.
# Pages: spells Core p.283-294 / GRW p.281-294, rituals Core p.297-298 / GRW p.296-297.
# EN/DE differences (DE wins, used in the fields below): Mass Agony and Swarm DE add Area;
# Mob Mind DE range LOS (A) (EN LOS, though Area). DE Herrschaft = Renascence (by description).
# Increase/Decrease [Attribute]: one version per Physical or Mental attribute (Core p.288 /
# GRW p.281; EN also lists Initiative among the excluded special attributes, DE does not).
import sys, pathlib

root = pathlib.Path(sys.argv[1])

S = []
def s(id, en, de, category, type, range, damage, duration, drain, keywords, version):
    S.append((id, en, de, category, type, range, damage, duration, drain, keywords, version))

s("acid-stream", ("Acid Stream", 283), ("Säurestrahl", 287), "combat", "P", "LOS", "P", "I", -3, ["indirect", "elemental"], None)
s("toxic-wave", ("Toxic Wave", 283), ("Säurewelle", 287), "combat", "P", "LOS (A)", "P", "I", -1, ["indirect", "elemental"], None)
s("punch", ("Punch", 283), ("Schlag", 287), "combat", "P", "T", "S", "I", -6, ["indirect"], None)
s("clout", ("Clout", 284), ("Stoß", 287), "combat", "P", "LOS", "S", "I", -3, ["indirect"], None)
s("blast", ("Blast", 284), ("Druckwelle", 287), "combat", "P", "LOS (A)", "S", "I", 0, ["indirect"], None)
s("death-touch", ("Death Touch", 284), ("Todeshand", 287), "combat", "M", "T", "P", "I", -6, ["direct"], None)
s("manabolt", ("Manabolt", 284), ("Manablitz", 287), "combat", "M", "LOS", "P", "I", -3, ["direct"], None)
s("manaball", ("Manaball", 284), ("Manaball", 287), "combat", "M", "LOS (A)", "P", "I", 0, ["direct"], None)
s("flamethrower", ("Flamethrower", 284), ("Flammenwerfer", 287), "combat", "P", "LOS", "P", "I", -3, ["indirect", "elemental"], None)
s("fireball", ("Fireball", 284), ("Feuerball", 287), "combat", "P", "LOS (A)", "P", "I", -1, ["indirect", "elemental"], None)
s("lightning-bolt", ("Lightning Bolt", 284), ("Blitzstrahl", 286), "combat", "P", "LOS", "P", "I", -3, ["indirect", "elemental"], None)
s("ball-lightning", ("Ball Lightning", 284), ("Kugelblitz", 286), "combat", "P", "LOS (A)", "P", "I", -1, ["indirect", "elemental"], None)
s("shatter", ("Shatter", 284), ("Energieschlag", 287), "combat", "P", "T", "P", "I", -6, ["direct"], None)
s("powerbolt", ("Powerbolt", 284), ("Energieblitz", 287), "combat", "P", "LOS", "P", "I", -3, ["direct"], None)
s("powerball", ("Powerball", 284), ("Energieball", 287), "combat", "P", "LOS (A)", "P", "I", 0, ["direct"], None)
s("knockout", ("Knockout", 284), ("Schockhand", 286), "combat", "M", "T", "S", "I", -6, ["direct"], None)
s("stunbolt", ("Stunbolt", 284), ("Betäubungsblitz", 286), "combat", "M", "LOS", "S", "I", -3, ["direct"], None)
s("stunball", ("Stunball", 285), ("Betäubungsball", 286), "combat", "M", "LOS (A)", "S", "I", 0, ["direct"], None)

s("analyze-device", ("Analyze Device", 285), ("Gerät analysieren", 292), "detection", "P", "T", None, "S", -3, ["active", "directional"], None)
s("analyze-magic", ("Analyze Magic", 285), ("Magie analysieren", 293), "detection", "P", "T", None, "S", -3, ["active", "directional"], None)
s("analyze-truth", ("Analyze Truth", 286), ("Wahrheit prüfen", 294), "detection", "M", "T", None, "S", -2, ["active", "directional"], None)
s("clairaudience", ("Clairaudience", 286), ("Hellhören", 292), "detection", "M", "T", None, "S", -3, ["passive", "directional"], None)
s("clairvoyance", ("Clairvoyance", 286), ("Hellsicht", 292), "detection", "M", "T", None, "S", -3, ["passive", "directional"], None)
s("combat-sense", ("Combat Sense", 286), ("Kampfsinn", 293), "detection", "M", "T", None, "S", 0, ["passive", "psychic"], None)
s("detect-enemies", ("Detect Enemies", 286), ("Feinde entdecken", 291), "detection", "M", "T", None, "S", -2, ["active", "area"], None)
s("detect-enemies-extended", ("Detect Enemies, Extended", 286), ("Erweitertes Feinde entdecken", 291), "detection", "M", "T", None, "S", 0, ["active", "extended area"], None)
s("detect-individual", ("Detect Individual", 286), ("Individuum entdecken", 292), "detection", "M", "T", None, "S", -3, ["active", "area"], None)
s("detect-life", ("Detect Life", 286), ("Leben entdecken", 293), "detection", "M", "T", None, "S", -3, ["active", "area"], None)
s("detect-life-extended", ("Detect Life, Extended", 286), ("Erweitertes Leben entdecken", 293), "detection", "M", "T", None, "S", -1, ["active", "extended area"], None)
s("detect-life-form", ("Detect [Life Form]", 287), ("[Lebensform] entdecken", 293), "detection", "M", "T", None, "S", -2, ["active", "area"], "detail")
s("detect-life-form-extended", ("Detect [Life Form], Extended", 287), ("Erweitertes [Lebensform] entdecken", 293), "detection", "M", "T", None, "S", 0, ["active", "extended area"], "detail")
s("detect-magic", ("Detect Magic", 287), ("Magie entdecken", 293), "detection", "M", "T", None, "S", -2, ["active", "area"], None)
s("detect-magic-extended", ("Detect Magic, Extended", 287), ("Erweitertes Magie entdecken", 293), "detection", "M", "T", None, "S", 0, ["active", "extended area"], None)
s("detect-object", ("Detect [Object]", 287), ("[Objekt] entdecken", 293), "detection", "P", "T", None, "S", -2, ["active", "area"], "detail")
s("mindlink", ("Mindlink", 287), ("Telepathie", 293), "detection", "M", "T", None, "S", -1, ["active", "psychic"], None)
s("mind-probe", ("Mind Probe", 287), ("Geistessonde", 292), "detection", "M", "T", None, "S", 0, ["active", "directional"], None)

s("antidote", ("Antidote", 288), ("Gegenmittel", 282), "health", "M", "T", None, "P", -3, [], None)
s("cure-disease", ("Cure Disease", 288), ("Krankheit heilen", 282), "health", "M", "T", None, "P", -4, ["essence"], None)
s("decrease-attribute", ("Decrease [Attribute]", 288), ("[Attribut] senken", 281), "health", "P", "T", None, "S", -2, ["essence"], "attribute")
s("detox", ("Detox", 288), ("Entgiftung", 281), "health", "M", "T", None, "P", -6, [], None)
s("heal", ("Heal", 288), ("Heilen", 282), "health", "M", "T", None, "P", -4, ["essence"], None)
s("increase-attribute", ("Increase [Attribute]", 288), ("[Attribut] steigern", 281), "health", "P", "T", None, "S", -3, ["essence"], "attribute")
s("increase-reflexes", ("Increase Reflexes", 288), ("Reflexe steigern", 282), "health", "P", "T", None, "S", 0, ["essence"], None)
s("oxygenate", ("Oxygenate", 288), ("Sauerstoffmaske", 282), "health", "P", "T", None, "S", -5, [], None)
s("prophylaxis", ("Prophylaxis", 289), ("Prophylaxe", 282), "health", "M", "T", None, "S", -4, [], None)
s("resist-pain", ("Resist Pain", 289), ("Schmerzresistenz", 282), "health", "M", "T", None, "P", -4, [], None)
s("stabilize", ("Stabilize", 289), ("Stabilisieren", 282), "health", "M", "T", None, "P", -4, [], None)

s("agony", ("Agony", 290), ("Schmerz", 283), "illusion", "M", "LOS", None, "S", -4, ["realistic", "single-sense"], None)
# DE: keywords add Area (EN Realistic, Single-Sense)
s("mass-agony", ("Mass Agony", 290), ("Massenschmerz", 283), "illusion", "M", "LOS (A)", None, "S", -2, ["realistic", "single-sense", "area"], None)
s("bugs", ("Bugs", 290), ("Viecher", 285), "illusion", "M", "LOS", None, "S", -3, ["realistic", "multi-sense"], None)
# DE: keywords add Area (EN Realistic, Multi-Sense)
s("swarm", ("Swarm", 290), ("Schwarm", 285), "illusion", "M", "LOS (A)", None, "S", -1, ["realistic", "multi-sense", "area"], None)
s("confusion", ("Confusion", 290), ("Verwirrung", 285), "illusion", "M", "LOS", None, "S", -3, ["realistic", "multi-sense"], None)
s("mass-confusion", ("Mass Confusion", 290), ("Massenverwirrung", 285), "illusion", "M", "LOS (A)", None, "S", -1, ["realistic", "multi-sense", "area"], None)
s("chaos", ("Chaos", 290), ("Chaos", 285), "illusion", "P", "LOS", None, "S", -2, ["realistic", "multi-sense"], None)
s("chaotic-world", ("Chaotic World", 290), ("Chaotische Welt", 285), "illusion", "P", "LOS (A)", None, "S", 0, ["realistic", "multi-sense", "area"], None)
s("entertainment", ("Entertainment", 290), ("Unterhaltung", 285), "illusion", "M", "LOS (A)", None, "S", -3, ["obvious", "multi-sense", "area"], None)
s("trid-entertainment", ("Trid Entertainment", 290), ("Trideo-Unterhaltung", 285), "illusion", "P", "LOS (A)", None, "S", -2, ["obvious", "multi-sense", "area"], None)
s("invisibility", ("Invisibility", 291), ("Unsichtbarkeit", 284), "illusion", "M", "LOS", None, "S", -2, ["realistic", "single-sense"], None)
s("improved-invisibility", ("Improved Invisibility", 291), ("Verbesserte Unsichtbarkeit", 285), "illusion", "P", "LOS", None, "S", -1, ["realistic", "single-sense"], None)
s("mask", ("Mask", 291), ("Maske", 283), "illusion", "M", "T", None, "S", -2, ["realistic", "multi-sense"], None)
s("physical-mask", ("Physical Mask", 291), ("Physische Maske", 283), "illusion", "P", "T", None, "S", -1, ["realistic", "multi-sense"], None)
s("phantasm", ("Phantasm", 291), ("Trugbild", 284), "illusion", "M", "LOS (A)", None, "S", -1, ["realistic", "multi-sense", "area"], None)
s("trid-phantasm", ("Trid Phantasm", 291), ("Trideo-Trugbild", 284), "illusion", "P", "LOS (A)", None, "S", 0, ["realistic", "multi-sense", "area"], None)
s("hush", ("Hush", 291), ("Schweigen", 284), "illusion", "M", "LOS (A)", None, "S", -2, ["realistic", "single-sense", "area"], None)
s("silence", ("Silence", 291), ("Stille", 284), "illusion", "P", "LOS (A)", None, "S", -1, ["realistic", "single-sense", "area"], None)
s("stealth", ("Stealth", 292), ("Leiser Schritt", 283), "illusion", "P", "LOS", None, "S", -2, ["realistic", "single-sense"], None)

s("animate", ("Animate", 292), ("Belebung", 288), "manipulation", "P", "LOS", None, "S", -1, ["physical"], None)
s("mass-animate", ("Mass Animate", 292), ("Massenbelebung", 288), "manipulation", "P", "LOS (A)", None, "S", 1, ["physical", "area"], None)
s("armor", ("Armor", 292), ("Panzerung", 290), "manipulation", "P", "LOS", None, "S", -2, ["physical"], None)
s("control-actions", ("Control Actions", 292), ("Handlungen beherrschen", 289), "manipulation", "M", "LOS", None, "S", -1, ["mental"], None)
s("mob-control", ("Mob Control", 292), ("Mob-Kontrolle", 289), "manipulation", "M", "LOS (A)", None, "S", 1, ["mental", "area"], None)
s("control-thoughts", ("Control Thoughts", 293), ("Gedanken beherrschen", 289), "manipulation", "M", "LOS", None, "S", -1, ["mental"], None)
# DE: Range LOS (A) (EN LOS)
s("mob-mind", ("Mob Mind", 293), ("Mob-Bewusstsein", 289), "manipulation", "M", "LOS (A)", None, "S", 1, ["mental", "area"], None)
s("fling", ("Fling", 293), ("Schleuder", 290), "manipulation", "P", "LOS", None, "I", -2, ["physical", "damaging"], None)
s("ice-sheet", ("Ice Sheet", 293), ("Eisdecke", 288), "manipulation", "P", "LOS (A)", None, "I", 0, ["environmental", "area"], None)
s("ignite", ("Ignite", 293), ("Entzünden", 289), "manipulation", "P", "LOS", None, "P", -1, ["physical"], None)
s("influence", ("Influence", 293), ("Beeinflussen", 288), "manipulation", "M", "LOS", None, "P", -1, ["mental"], None)
s("levitate", ("Levitate", 293), ("Levitieren", 289), "manipulation", "P", "LOS", None, "S", -2, ["physical"], None)
s("light", ("Light", 293), ("Licht", 289), "manipulation", "P", "LOS (A)", None, "S", -4, ["environmental", "area"], None)
s("magic-fingers", ("Magic Fingers", 294), ("Zauberfinger", 290), "manipulation", "P", "LOS", None, "S", -2, ["physical"], None)
s("mana-barrier", ("Mana Barrier", 294), ("Manabarriere", 289), "manipulation", "M", "LOS (A)", None, "S", -2, ["environmental", "area"], None)
s("physical-barrier", ("Physical Barrier", 294), ("Physische Barriere", 290), "manipulation", "P", "LOS (A)", None, "S", -1, ["environmental", "area"], None)
s("poltergeist", ("Poltergeist", 294), ("Poltergeist", 290), "manipulation", "P", "LOS (A)", None, "S", -2, ["environmental", "area"], None)
s("shadow", ("Shadow", 294), ("Schatten", 290), "manipulation", "P", "LOS (A)", None, "S", -3, ["environmental", "area"], None)

R = []
def r(id, en, de, keywords):
    R.append((id, en, de, keywords))

r("curse", ("Curse", 297), ("Fluch", 296), ["material link", "spell"])
r("prodigal-spell", ("Prodigal Spell", 297), ("Fernzauber", 296), ["spell", "spotter"])
r("remote-sensing", ("Remote Sensing", 297), ("Fernwahrnehmung", 296), ["spell", "spotter"])
r("ward", ("Ward", 297), ("Hüter", 297), ["anchored"])
r("circle-of-protection", ("Circle of Protection", 298), ("Schutzkreis", 297), ["anchored"])
r("circle-of-healing", ("Circle of Healing", 298), ("Kreis der Heilung", 297), ["anchored", "spell"])
r("renascence", ("Renascence", 298), ("Herrschaft", 296), ["anchored", "spell"])
r("watcher", ("Watcher", 298), ("Watcher", 297), ["minion"])
r("homunculus", ("Homunculus", 298), ("Homunkulus", 297), ["minion"])

def q(s):
    return '"' + s.replace('"', '\\"') + '"'

assert len(S) == 84 and len({x[0] for x in S}) == 84
assert len(R) == 9 and len({x[0] for x in R}) == 9

spells = ["# Spells (Core p.283-294, GRW p.281-294). A spell with a `version` is learned once\n"
          "# per version (Core p.287-288 / GRW p.281, p.293): `attribute` = one per Physical or\n"
          "# Mental attribute, `detail` = one per named target (life form, object)."]
for x in S:
    lines = ["[[spell]]", f"id = {q(x[0])}", f"category = {q(x[3])}"]
    if x[10]:
        lines.append(f"version = {q(x[10])}")
    spells.append("\n".join(lines))
rituals = ["# Rituals (Core p.297-298, GRW p.296-297)."]
rituals += [f"[[ritual]]\nid = {q(x[0])}" for x in R]

def texts(entries, col, book):
    return "\n\n".join(
        f"[{x[0]}]\nname = {q(x[col][0])}\nsource = {{ book = {q(book)}, page = {x[col][1]} }}" for x in entries
    ) + "\n"

def write(rel, text):
    (root / rel).write_bytes(text.encode("utf-8"))

write("data/spells.toml", "\n\n".join(spells) + "\n")
write("data/rituals.toml", "\n\n".join(rituals) + "\n")
write("data/lang/en/spells.toml", texts(S, 1, "sr5"))
write("data/lang/de/spells.toml", texts(S, 2, "grw"))
write("data/lang/en/rituals.toml", texts(R, 1, "sr5"))
write("data/lang/de/rituals.toml", texts(R, 2, "grw"))
print(len(S), "spells,", len(R), "rituals")
