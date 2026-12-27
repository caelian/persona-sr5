# Generates data/spells.toml, data/rituals.toml and their en/de text files.
# Usage: python -I tools/gen_spells.py .
# Drain is what is added to the Force (F + n).
# Pages: spells Core p.283-294 / GRW p.281-294, SG p.102-119 / SG-DE p.108-139,
# FA p.49-51, p.125-129 / VK p.49-51, p.122-126, rituals Core p.297-298 / GRW p.296-297,
# SG p.122-137 / SG-DE p.142-160, FA p.52, p.130-131 / VK p.52, p.126-127.
# Shadow Spells p.16-22 / Schattenzauber p.16-22, Hard Targets p.129, p.131, p.191-192 /
# Harte Ziele p.124, p.126, p.184-185, Better Than Bad p.158 / Schattenhelden p.164.
# EN/DE differences (DE wins, used in the fields below): Mass Agony and Swarm DE add Area;
# Mob Mind DE range LOS (A) (EN LOS, though Area). DE Herrschaft = Renascence (by description).
# Increase/Decrease [Attribute]: one version per Physical or Mental attribute (Core p.288 /
# GRW p.281; EN also lists Initiative among the excluded special attributes, DE does not).
# Street Grimoire: our EN PDF already prints the SG errata values (Street Grimoire Errata
# 09/24/2014). The EN/DE differences are noted above each spell (DE wins). Every SG spell
# with a [bracket] is learned per version: the text says so for all but Disrupt [Focus],
# Alleviate [Allergy] and Shape [Material] (ruling, user 2026-12-22: also per version).
import sys, pathlib

sys.path.insert(0, str(pathlib.Path(__file__).parent))  # -I leaves tools/ off sys.path
from gen_common import DURATIONS, q, strings, write, texts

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

# Street Grimoire (SG p.102-119 / SG-DE p.108-139). SG-DE reprints the Core spells: they
# keep their Core entries.
s("corrode-object", ("Corrode [Object]", 102, "sg"), ("[Objekt] verätzen", 120, "sg-de"), "combat", "P", "T", "P", "I", -5, ["indirect", "touch", "elemental"], "detail")
s("melt-object", ("Melt [Object]", 102, "sg"), ("[Objekt] zersetzen", 120, "sg-de"), "combat", "P", "LOS", "P", "I", -3, ["indirect", "elemental"], "detail")
s("sludge-object", ("Sludge [Object]", 102, "sg"), ("[Objekt] auflösen", 120, "sg-de"), "combat", "P", "LOS (A)", "P", "I", -1, ["indirect", "area", "elemental"], "detail")
s("disrupt-focus", ("Disrupt [Focus]", 102, "sg"), ("[Fokus] verdrängen", 119, "sg-de"), "combat", "M", "LOS", "Special", "I", -2, ["direct"], "detail")
s("destroy-free-spirit", ("Destroy [Free Spirit]", 103, "sg"), ("[Freien Geist] vernichten", 119, "sg-de"), "combat", "M", "LOS", "P", "I", -3, ["direct"], "detail")
s("destroy-vehicle", ("Destroy [Vehicle]", 103, "sg"), ("[Fahrzeug] zerstören", 119, "sg-de"), "combat", "P", "LOS", "P", "I", -3, ["direct"], "detail")
s("firewater", ("Firewater", 103, "sg"), ("Griechisches Feuer", 120, "sg-de"), "combat", "P", "LOS", "P", "I", -2, ["indirect", "elemental"], None)
s("napalm", ("Napalm", 103, "sg"), ("Napalm", 120, "sg-de"), "combat", "P", "LOS (A)", "P", "I", 0, ["indirect", "area", "elemental"], None)
s("insecticide-insect-spirit", ("Insecticide [Insect Spirit]", 103, "sg"), ("[Insektengeist]-Insektizid", 120, "sg-de"), "combat", "M", "LOS (A)", "P", "I", 1, ["direct", "area"], "detail")
s("ice-spear", ("Ice Spear", 103, "sg"), ("Eisspeer", 118, "sg-de"), "combat", "P", "LOS", "P", "I", -3, ["indirect", "elemental"], None)
s("ice-storm", ("Ice Storm", 103, "sg"), ("Eissturm", 118, "sg-de"), "combat", "P", "LOS (A)", "P", "I", 1, ["indirect", "elemental", "area"], None)
s("one-less-metatype-species", ("One Less [Metatype/Species]", 104, "sg"), ("Ein [Metatyp/Spezies] weniger", 118, "sg-de"), "combat", "M", "T", "P", "I", -6, ["direct", "touch"], "detail")
s("slay-metatype-species", ("Slay [Metatype/Species]", 104, "sg"), ("[Metatyp/Spezies] erschlagen", 118, "sg-de"), "combat", "M", "LOS", "P", "I", -4, ["direct"], "detail")
s("slaughter-metatype-species", ("Slaughter [Metatype/Species]", 104, "sg"), ("[Metatyp/Spezies] niedermetzeln", 118, "sg-de"), "combat", "M", "LOS (A)", "P", "I", -2, ["direct", "area"], "detail")
s("ram-object", ("Ram [Object]", 104, "sg"), ("[Objekt] rammen", 120, "sg-de"), "combat", "P", "T", "P", "I", -5, ["direct", "touch"], "detail")
s("wreck-object", ("Wreck [Object]", 105, "sg"), ("[Objekt] zertrümmern", 120, "sg-de"), "combat", "P", "LOS", "P", "I", -3, ["direct"], "detail")
s("demolish-object", ("Demolish [Object]", 105, "sg"), ("[Objekt] vernichten", 120, "sg-de"), "combat", "P", "LOS (A)", "P", "I", -1, ["direct", "area"], "detail")
s("radiation-beam", ("Radiation Beam", 105, "sg"), ("Radioaktiver Strahl", 120, "sg-de"), "combat", "P", "LOS", "P", "I", -3, ["indirect", "elemental"], None)
s("radiation-burst", ("Radiation Burst", 105, "sg"), ("Strahlenexplosion", 120, "sg-de"), "combat", "P", "LOS (A)", "P", "I", -1, ["indirect", "area", "elemental"], None)
s("pollutant-stream", ("Pollutant Stream", 106, "sg"), ("Schadstoffstrom", 122, "sg-de"), "combat", "P", "LOS", "P", "I", -3, ["indirect", "elemental"], None)
s("pollutant-wave", ("Pollutant Wave", 106, "sg"), ("Schadstoffwelle", 122, "sg-de"), "combat", "P", "LOS (A)", "P", "I", -1, ["indirect", "area", "elemental"], None)
s("shattershield", ("Shattershield", 106, "sg"), ("Schildbrecher", 122, "sg-de"), "combat", "M", "T", "P", "I", -3, ["direct", "touch"], None)

# DE: Duration Special (EN I)
s("astral-message", ("Astral Message", 106, "sg"), ("Astrale Botschaft", 134, "sg-de"), "detection", "M", "T", None, "Special", -3, ["passive", "directional"], None)
s("astral-clairvoyance", ("Astral Clairvoyance", 106, "sg"), ("Astrale Hellsicht", 134, "sg-de"), "detection", "M", "T", None, "S", -3, ["passive", "directional"], None)
s("borrow-sense", ("Borrow Sense", 106, "sg"), ("Sinn borgen", 137, "sg-de"), "detection", "M", "T", None, "S", -3, ["active", "directional"], None)
s("animal-sense", ("Animal Sense", 106, "sg"), ("Tiersinn borgen", 138, "sg-de"), "detection", "M", "T", None, "S", -5, ["active", "directional"], None)
s("eyes-of-the-pack", ("Eyes of the Pack", 106, "sg"), ("Augen des Rudels", 138, "sg-de"), "detection", "M", "T", None, "S", -1, ["active", "directional"], None)
# DE: Range T (EN T (A), errata)
s("catalog", ("Catalog", 107, "sg"), ("Katalog", 136, "sg-de"), "detection", "P", "T", None, "S", -3, ["active", "area"], None)
s("diagnose", ("Diagnose", 107, "sg"), ("Diagnose", 134, "sg-de"), "detection", "M", "T", None, "I", -3, ["active", "directional"], None)
# DE: Range T (EN LOS (A)); keywords Active, Psychic (EN adds Area)
s("dragon-astral-signature", ("Dragon Astral Signature", 107, "sg"), ("Astrale Drachensuche", 134, "sg-de"), "detection", "M", "T", None, "S", 5, ["active", "psychic"], None)
s("enhance-aim", ("Enhance Aim", 107, "sg"), ("Zielfähigkeit steigern", 139, "sg-de"), "detection", "P", "T", None, "S", -1, ["passive", "directional"], None)
s("hawkeye", ("Hawkeye", 107, "sg"), ("Adlerauge", 134, "sg-de"), "detection", "P", "T", None, "S", -1, ["passive", "directional"], None)
s("mana-window", ("Mana Window", 107, "sg"), ("Manafenster", 137, "sg-de"), "detection", "M", "T", None, "S", -3, ["active", "directional"], None)
s("astral-window", ("Astral Window", 107, "sg"), ("Astrales Fenster", 137, "sg-de"), "detection", "M", "T", None, "S", -3, ["active", "directional"], None)
# DE: Range T (EN T (A)); keywords Active, Psychic (EN adds Area)
s("mindnet", ("Mindnet", 108, "sg"), ("Telepathisches Netz", 138, "sg-de"), "detection", "M", "T", None, "S", 0, ["active", "psychic"], None)
# DE: Range T (EN T (A))
s("mindnet-extended", ("Mindnet Extended", 108, "sg"), ("Erweitertes telepathisches Netz", 138, "sg-de"), "detection", "M", "T", None, "S", 1, ["active", "psychic", "extended area"], None)
s("night-vision", ("Night Vision", 108, "sg"), ("Nachtsicht", 137, "sg-de"), "detection", "P", "T", None, "S", -3, ["passive", "directional"], None)
s("sense-cryptesthesia", ("[Sense] Cryptesthesia", 108, "sg"), ("Übernatürlicher [Sinn]", 138, "sg-de"), "detection", "M", "T", None, "S", -3, ["passive", "directional"], "detail")
# DE: Range T (EN T (A), errata)
s("spatial-sense", ("Spatial Sense", 108, "sg"), ("Umgebungssinn", 138, "sg-de"), "detection", "P", "T", None, "S", -3, ["passive", "area"], None)
# DE: Range T (EN T (A), errata)
s("spatial-sense-extended", ("Spatial Sense, Extended", 108, "sg"), ("Erweiterter Umgebungssinn", 138, "sg-de"), "detection", "P", "T", None, "S", -1, ["passive", "extended area"], None)
s("thought-recognition", ("Thought Recognition", 108, "sg"), ("Gedankenmuster", 135, "sg-de"), "detection", "M", "T", None, "S", 0, ["active", "psychic", "directional"], None)
# DE: Range T (EN LOS (A))
s("area-thought-recognition", ("Area Thought Recognition", 108, "sg"), ("Gedankenscan", 135, "sg-de"), "detection", "M", "T", None, "S", 2, ["active", "psychic", "area"], None)
# DE: keywords Active, Psychic (EN adds Directional)
s("translate", ("Translate", 109, "sg"), ("Dolmetschen", 134, "sg-de"), "detection", "M", "T", None, "S", -4, ["active", "psychic"], None)

s("ambidexterity", ("Ambidexterity", 109, "sg"), ("Beidhändigkeit", 110, "sg-de"), "health", "P", "T", None, "I", -3, ["essence"], None)
s("alleviate-addiction", ("Alleviate Addiction", 109, "sg"), ("Abhängigkeit lindern", 108, "sg-de"), "health", "M", "T", None, "S", -6, ["essence"], None)
s("alleviate-allergy", ("Alleviate [Allergy]", 109, "sg"), ("Allergie lindern", 108, "sg-de"), "health", "M", "T", None, "S", -6, ["essence"], "detail")
s("awaken", ("Awaken", 109, "sg"), ("Aufwecken", 109, "sg-de"), "health", "M", "T", None, "S", -3, ["essence"], None)
s("crank", ("Crank", 109, "sg"), ("Aufputschen", 109, "sg-de"), "health", "P", "T", None, "S", -3, ["essence"], None)
s("decrease-reflexes", ("Decrease Reflexes", 110, "sg"), ("Reflexe senken", 111, "sg-de"), "health", "P", "T", None, "S", -2, ["essence"], None)
s("enabler", ("Enabler", 110, "sg"), ("Giftverstärkung", 110, "sg-de"), "health", "M", "T", None, "S", -3, ["essence"], None)
s("fast", ("Fast", 110, "sg"), ("Fasten", 110, "sg-de"), "health", "M", "T", None, "S", -3, ["essence"], None)
s("forced-defense", ("Forced Defense", 110, "sg"), ("Erzwungene Verteidigung", 110, "sg-de"), "health", "M", "T", None, "I", -1, ["essence"], None)
s("increase-inherent-limits", ("Increase Inherent Limits", 110, "sg"), ("Limit erhöhen", 111, "sg-de"), "health", "P", "T", None, "S", -1, ["essence"], None)
s("decrease-inherent-limits", ("Decrease Inherent Limits", 110, "sg"), ("Limit senken", 111, "sg-de"), "health", "P", "T", None, "S", -1, ["essence"], None)

s("camouflage-check", ("Camouflage Check", 111, "sg"), ("Tarnung", 116, "sg-de"), "illusion", "M", "LOS", None, "S", -2, ["realistic", "single-sense"], None)
s("physical-camouflage", ("Physical Camouflage", 111, "sg"), ("Physische Tarnung", 116, "sg-de"), "illusion", "P", "LOS", None, "S", 0, ["realistic", "single-sense"], None)
s("decoy", ("Decoy", 111, "sg"), ("Lockvogel", 115, "sg-de"), "illusion", "P", "LOS", None, "S", -3, ["realistic", "multi-sense"], None)
s("chaff", ("Chaff", 111, "sg"), ("Düppel", 115, "sg-de"), "illusion", "P", "LOS (A)", None, "S", -1, ["realistic", "multi-sense", "area"], None)
s("double-image", ("Double Image", 111, "sg"), ("Double", 113, "sg-de"), "illusion", "P", "T", None, "S", -1, ["realistic", "multi-sense"], None)
s("dream", ("Dream", 111, "sg"), ("Traum", 116, "sg-de"), "illusion", "M", "LOS", None, "S", -3, ["realistic", "multi-sense"], None)
s("euphoria", ("Euphoria", 111, "sg"), ("Euphorie", 113, "sg-de"), "illusion", "M", "LOS", None, "S", -3, ["realistic", "single-sense"], None)
s("opium-den", ("Opium Den", 111, "sg"), ("Opiumhöhle", 113, "sg-de"), "illusion", "M", "LOS (A)", None, "S", -1, ["realistic", "single-sense", "area"], None)
# DE: keywords add Area (EN Realistic, Multi-Sense)
s("foreboding", ("Foreboding", 112, "sg"), ("Böse Ahnung", 112, "sg-de"), "illusion", "M", "LOS (A)", None, "S", -3, ["realistic", "multi-sense", "area"], None)
# DE: keywords add Area (EN Realistic, Single-Sense)
s("hot-potato", ("Hot Potato", 112, "sg"), ("Heißes Eisen", 115, "sg-de"), "illusion", "M", "LOS (A)", None, "S", -3, ["realistic", "single-sense", "area"], None)
s("sense-removal", ("[Sense] Removal", 112, "sg"), ("Gestohlener [Sinn]", 114, "sg-de"), "illusion", "P", "LOS", None, "S", -3, ["realistic", "single-sense"], "detail")
s("mass-sense-removal", ("Mass [Sense] Removal", 112, "sg"), ("Rundum gestohlener [Sinn]", 114, "sg-de"), "illusion", "P", "LOS (A)", None, "S", -1, ["realistic", "single-sense", "area"], "detail")
s("stink", ("Stink", 113, "sg"), ("Gestank", 114, "sg-de"), "illusion", "M", "LOS", None, "S", -3, ["realistic", "single-sense"], None)
s("stench", ("Stench", 113, "sg"), ("Stinkbombe", 114, "sg-de"), "illusion", "M", "LOS (A)", None, "S", -1, ["realistic", "single-sense", "area"], None)
s("sound-barrier", ("Sound Barrier", 113, "sg"), ("Schallbarriere", 115, "sg-de"), "illusion", "P", "LOS (A)", None, "S", -3, ["realistic", "single-sense", "area"], None)
s("switch-vehicle-signature", ("Switch Vehicle Signature", 113, "sg"), ("Fahrzeugsignatur austauschen", 114, "sg-de"), "illusion", "P", "T", None, "Special", 1, ["realistic", "multi-sense"], None)
s("vehicle-mask", ("Vehicle Mask", 113, "sg"), ("Fahrzeugmaske", 114, "sg-de"), "illusion", "P", "T", None, "S", -3, ["realistic", "multi-sense"], None)

s("bind", ("Bind", 113, "sg"), ("Klammer", 127, "sg-de"), "manipulation", "P", "LOS", None, "S", -2, ["physical"], None)
s("net", ("Net", 113, "sg"), ("Netz", 127, "sg-de"), "manipulation", "P", "LOS (A)", None, "S", -1, ["physical", "area"], None)
# DE: keywords Physical (EN Mana)
s("mana-bind", ("Mana Bind", 114, "sg"), ("Manaklammer", 127, "sg-de"), "manipulation", "M", "LOS", None, "S", -2, ["physical"], None)
# DE: keywords Physical, Area (EN Mana, Area)
s("mana-net", ("Mana Net", 114, "sg"), ("Mananetz", 127, "sg-de"), "manipulation", "M", "LOS (A)", None, "S", -1, ["physical", "area"], None)
# DE: Type P (EN M)
s("bug-zapper", ("Bug Zapper", 114, "sg"), ("Insektenvernichter", 126, "sg-de"), "manipulation", "P", "LOS (A)", None, "S", 1, ["environmental", "area"], None)
s("calm-animal", ("Calm Animal", 114, "sg"), ("Tier beruhigen", 132, "sg-de"), "manipulation", "M", "LOS", None, "S", -3, ["mental"], None)
s("calm-pack", ("Calm Pack", 114, "sg"), ("Meute beruhigen", 132, "sg-de"), "manipulation", "M", "LOS (A)", None, "S", -1, ["mental", "area"], None)
s("catfall", ("Catfall", 114, "sg"), ("Sanfter Fall", 131, "sg-de"), "manipulation", "P", "LOS", None, "S", -3, ["physical"], None)
s("clean-element", ("Clean [Element]", 114, "sg"), ("[Element] reinigen", 124, "sg-de"), "manipulation", "P", "LOS (A)", None, "P", -3, ["environmental", "area"], "detail")
s("compel-truth", ("Compel Truth", 114, "sg"), ("Wahrheit erzwingen", 133, "sg-de"), "manipulation", "M", "LOS", None, "Special", -1, ["mental"], None)
s("control-animal", ("Control Animal", 115, "sg"), ("Tier beherrschen", 132, "sg-de"), "manipulation", "M", "LOS", None, "S", -3, ["mental"], None)
# DE: Range LOS (A) (EN LOS)
s("control-pack", ("Control Pack", 115, "sg"), ("Meute beherrschen", 132, "sg-de"), "manipulation", "M", "LOS (A)", None, "S", -1, ["mental", "area"], None)
s("deflection", ("Deflection", 115, "sg"), ("Projektilabwehr", 130, "sg-de"), "manipulation", "P", "LOS", None, "S", -1, ["physical"], None)
s("element-aura", ("[Element] Aura", 115, "sg"), ("[Element]-Aura", 124, "sg-de"), "manipulation", "P", "LOS", None, "S", 1, ["environmental"], "detail")
s("element-wall", ("[Element] Wall", 115, "sg"), ("[Element]-Wand", 124, "sg-de"), "manipulation", "P", "LOS (A)", None, "S", 2, ["environmental", "area"], "detail")
# DE: Range T (EN T (A), errata); keywords Physical (EN Environmental, Area)
s("fashion", ("Fashion", 115, "sg"), ("Mode", 129, "sg-de"), "manipulation", "P", "T", None, "P", -1, ["physical"], None)
s("fix", ("Fix", 116, "sg"), ("Reparieren", 131, "sg-de"), "manipulation", "P", "T", None, "P", 0, ["physical"], None)
s("gecko-crawl", ("Gecko Crawl", 116, "sg"), ("Geckogang", 125, "sg-de"), "manipulation", "P", "T", None, "S", -3, ["physical"], None)
s("glue", ("Glue", 116, "sg"), ("Klebstoff", 127, "sg-de"), "manipulation", "P", "LOS", None, "P", -3, ["physical"], None)
s("glue-strip", ("Glue Strip", 116, "sg"), ("Klebestreifen", 127, "sg-de"), "manipulation", "P", "LOS (A)", None, "P", -1, ["physical", "area"], None)
# DE: keywords add Area (EN Environmental, errata)
s("increase-noise", ("Increase Noise", 116, "sg"), ("Rauschen erhöhen", 130, "sg-de"), "manipulation", "P", "LOS (A)", None, "S", -3, ["environmental", "area"], None)
# DE: keywords add Area (EN Environmental, errata)
s("decrease-noise", ("Decrease Noise", 116, "sg"), ("Rauschen senken", 131, "sg-de"), "manipulation", "P", "LOS (A)", None, "S", -1, ["environmental", "area"], None)
s("increase-gear-limits", ("Increase Gear Limits", 116, "sg"), ("Ausrüstungslimit erhöhen", 123, "sg-de"), "manipulation", "P", "T", None, "S", -1, ["physical"], None)
s("decrease-gear-limits", ("Decrease Gear Limits", 116, "sg"), ("Ausrüstungslimit senken", 123, "sg-de"), "manipulation", "P", "T", None, "S", -1, ["physical"], None)
# DE: keywords Environmental, Area (EN Physical, Area, errata)
s("interference", ("Interference", 117, "sg"), ("Interferenz", 127, "sg-de"), "manipulation", "P", "LOS (A)", None, "S", -1, ["environmental", "area"], None)
s("lock", ("Lock", 117, "sg"), ("Schloss", 132, "sg-de"), "manipulation", "P", "LOS", None, "S", -1, ["physical"], None)
s("mana-static", ("Mana Static", 117, "sg"), ("Manastörung", 128, "sg-de"), "manipulation", "M", "LOS (A)", None, "P", -1, ["environmental", "area"], None)
s("makeover", ("Makeover", 117, "sg"), ("Typveränderung", 132, "sg-de"), "manipulation", "P", "T", None, "P", -3, ["physical"], None)
s("mist", ("Mist", 117, "sg"), ("Nebel", 129, "sg-de"), "manipulation", "P", "LOS (A)", None, "I", -3, ["environmental", "area"], None)
s("offensive-mana-barrier", ("Offensive Mana Barrier", 117, "sg"), ("Offensive Manabarriere", 129, "sg-de"), "manipulation", "M", "LOS (A)", None, "S", 3, ["environmental", "area"], None)
s("preserve", ("Preserve", 117, "sg"), ("Konservieren", 127, "sg-de"), "manipulation", "P", "T", None, "I", -3, ["physical"], None)
s("protect-vehicle", ("Protect Vehicle", 117, "sg"), ("Fahrzeug schützen", 125, "sg-de"), "manipulation", "P", "T", None, "S", -1, ["physical"], None)
s("pulse", ("Pulse", 118, "sg"), ("Impuls", 126, "sg-de"), "manipulation", "P", "LOS (A)", None, "I", 3, ["environmental", "area"], None)
s("reinforce", ("Reinforce", 118, "sg"), ("Verstärken", 133, "sg-de"), "manipulation", "P", "LOS", None, "S", -1, ["physical"], None)
s("slow-vehicle", ("Slow Vehicle", 118, "sg"), ("Fahrzeug verlangsamen", 125, "sg-de"), "manipulation", "P", "LOS", None, "S", 1, ["physical"], None)
s("shape-material", ("Shape [Material]", 118, "sg"), ("[Material] formen", 128, "sg-de"), "manipulation", "P", "LOS (A)", None, "S", -2, ["physical", "area"], "detail")
s("shapechange", ("Shapechange", 118, "sg"), ("Gestaltwandlung", 126, "sg-de"), "manipulation", "P", "LOS", None, "S", -3, ["physical"], None)
s("critter-form", ("[Critter] Form", 118, "sg"), ("Verwandlung in [Critter]", 126, "sg-de"), "manipulation", "P", "LOS", None, "S", -4, ["physical"], "detail")
s("spirit-barrier", ("Spirit Barrier", 119, "sg"), ("Geisterbarriere", 126, "sg-de"), "manipulation", "M", "LOS (A)", None, "S", -1, ["environmental", "area"], None)
s("spirit-zapper", ("Spirit Zapper", 119, "sg"), ("Geisterlöscher", 126, "sg-de"), "manipulation", "M", "LOS (A)", None, "S", 1, ["environmental", "area"], None)
s("sterilize", ("Sterilize", 119, "sg"), ("Sterilisieren", 132, "sg-de"), "manipulation", "P", "LOS (A)", None, "I", -3, ["environmental", "area"], None)
s("turn-to-goo", ("Turn to Goo", 119, "sg"), ("Schleimverwandlung", 131, "sg-de"), "manipulation", "P", "LOS", None, "S", 3, ["physical"], None)

# SG-DE adds Convince (English name ours, the English text cites sg-de) and Petrify, which
# Shadow Spells p.22 has in English.
s("convince", ("Convince", 132, "sg-de"), ("Überzeugen", 132, "sg-de"), "manipulation", "P", "LOS", None, "S", -2, ["mental"], None)
# DE: Type M (EN P)
s("petrify", ("Petrify", 22, "ssp"), ("Versteinern", 133, "sg-de"), "manipulation", "M", "LOS", None, "S", -2, ["physical"], None)

# Forbidden Arcana new spells (FA p.49-51 / VK p.49-51; FA p.186 / VK p.180 reprint Alter
# Ballistics).
s("branch", ("Branch", 49, "fa"), ("Zweig", 51, "vk"), "manipulation", "P", "LOS", None, "S", -2, ["physical"], None)
s("vines", ("Vines", 49, "fa"), ("Ranken", 51, "vk"), "manipulation", "P", "LOS (A)", None, "S", -1, ["physical", "area"], None)
s("thorn", ("Thorn", 49, "fa"), ("Dornenzweig", 51, "vk"), "manipulation", "P", "LOS", None, "S", 0, ["physical"], None)
# FA heads it Rosebush, its text says Thornbush (DE Dornenhecke).
s("rosebush", ("Rosebush", 49, "fa"), ("Dornenhecke", 51, "vk"), "manipulation", "P", "LOS (A)", None, "S", 2, ["physical", "area"], None)
# DE: Health spell, no keywords, range T (EN Manipulation, Physical, LOS)
s("growth", ("Growth", 49, "fa"), ("Wachstum", 50, "vk"), "health", "P", "T", None, "S", 3, [], None)
s("lash", ("Lash", 49, "fa"), ("Auspeitschen", 50, "vk"), "combat", "P", "LOS", "P", "I", 0, ["indirect"], None)
s("slash", ("Slash", 49, "fa"), ("Geißelung", 50, "vk"), "combat", "P", "LOS (A)", "P", "I", 3, ["indirect", "area"], None)
s("claw", ("Claw", 50, "fa"), ("Kralle", 50, "vk"), "combat", "P", "LOS", "P", "I", 0, ["indirect"], None)
s("barrage", ("Barrage", 50, "fa"), ("Zerfetzen", 50, "vk"), "combat", "P", "LOS (A)", "P", "I", 3, ["indirect", "area"], None)
s("comet", ("Comet", 50, "fa"), ("Komet", 50, "vk"), "combat", "P", "LOS (A)", "P", "I", 0, ["indirect", "area", "elemental"], None)
s("evil-eye", ("Evil Eye", 50, "fa"), ("Böser Blick", 50, "vk"), "combat", "M", "LOS", None, "I", -3, ["direct"], None)
# DE: no keywords (EN Essence)
s("multiply-food", ("Multiply Food", 50, "fa"), ("Nahrung vermehren", 49, "vk"), "health", "P", "T", None, "P", -2, [], None)
s("gravity", ("Gravity", 50, "fa"), ("Schwerkraft", 51, "vk"), "manipulation", "P", "LOS", None, "S", 1, ["physical"], None)
s("gravity-well", ("Gravity Well", 50, "fa"), ("Schwerkrafttrichter", 51, "vk"), "manipulation", "P", "LOS (A)", None, "S", 3, ["physical", "area"], None)
# Only learnable with the Alchemical Armorer quality (VK p.50), see REQUIRES.
s("alter-ballistics", ("Alter Ballistics", 51, "fa"), ("Ballistik verändern", 50, "vk"), "manipulation", "P", "T", None, "I", -2, ["physical"], None)

# Forbidden Arcana blood spells (FA p.125-129 / VK p.122-126). Casting one needs a Blood Magic
# Point (FA p.124 / VK p.122), learning does not: play sheet.
s("boil-blood", ("Boil Blood", 125, "fa"), ("Kochendes Blut", 124, "vk"), "combat", "P", "LOS", "P", "I", -2, ["blood", "direct", "elemental"], None)
# DE: Indirect, adds Area, range LOS (A) (EN Direct, Elemental, LOS)
s("corpse-explosion", ("Corpse Explosion", 126, "fa"), ("Leichenexplosion", 124, "vk"), "combat", "P", "LOS (A)", "P", "I", 0, ["blood", "indirect", "elemental", "area"], None)
s("embolism", ("Embolism", 126, "fa"), ("Embolie", 123, "vk"), "combat", "P", "LOS", "P", "I", -2, ["blood", "direct"], None)
# DE: Indirect, range Special (EN Direct, T; the text gives (Magic) meters)
s("giger-spit", ("Giger Spit", 126, "fa"), ("Säureblutgeschoss", 124, "vk"), "combat", "P", "Special", "P", "I", -4, ["blood", "indirect", "elemental"], None)
s("ice-veins", ("Ice Veins", 127, "fa"), ("Eisadern", 123, "vk"), "combat", "P", "LOS", "Special", "I", -3, ["blood", "direct"], None)
# DE: range Special (EN LOS; the text gives (Magic) meters)
s("pyrohemetics", ("Pyrohemetics", 127, "fa"), ("Feuerblutgeschoss", 123, "vk"), "combat", "P", "Special", "P", "I", -4, ["blood", "indirect", "elemental"], None)
s("rupture", ("Rupture", 127, "fa"), ("Bluteruption", 123, "vk"), "combat", "P", "T", "P", "I", -6, ["blood", "direct"], None)
s("clot", ("Clot", 127, "fa"), ("Gerinnung", 122, "vk"), "health", "M", "T", None, "S", -2, ["blood", "essence"], None)
s("share-damage", ("Share Damage", 127, "fa"), ("Geteiltes Leid", 122, "vk"), "health", "M", "T", None, "S", -4, ["blood"], None)
s("somatic-healing", ("Somatic Healing", 127, "fa"), ("Somatische Heilung", 123, "vk"), "health", "M", "T", None, "P", -4, ["blood", "essence"], None)
s("sympathetic-reprisal", ("Sympathetic Reprisal", 128, "fa"), ("Mitfühlende Vergeltung", 123, "vk"), "health", "M", "T", None, "S", -2, ["blood"], None)
s("blood-puppet", ("Blood Puppet", 128, "fa"), ("Blutmarionette", 125, "vk"), "manipulation", "P", "LOS", None, "S", -1, ["blood", "mental"], None)
s("corpse-spikes", ("Corpse Spikes", 129, "fa"), ("Leichenstacheln", 125, "vk"), "manipulation", "P", "LOS (A)", None, "I", 0, ["blood", "environmental", "area"], None)
s("corpse-lash", ("Corpse Lash", 129, "fa"), ("Leichententakel", 126, "vk"), "manipulation", "P", "LOS (A)", None, "I", -1, ["blood", "environmental", "area"], None)
s("blood-whip", ("Blood Whip", 129, "fa"), ("Blutpeitsche", 125, "vk"), "manipulation", "P", "T", None, "I", -2, ["blood", "physical"], None)
s("blood-blade", ("Blood Blade", 129, "fa"), ("Blutklinge", 124, "vk"), "manipulation", "P", "T", None, "S", -1, ["blood", "physical"], None)
# DE: no Damaging keyword (EN Blood, Physical, Damaging)
s("viscera-web", ("Viscera Web", 129, "fa"), ("Eingeweidenetz", 125, "vk"), "manipulation", "P", "LOS", None, "S", 4, ["blood", "physical"], None)

# Shadow Spells p.16-22 / Schattenzauber p.16-22. Range S = the caster only. SSP reprints Pulse
# with drain F - 4; SZ leaves it out, so SG-DE's F + 3 above stays. EN prints no Area keyword
# on area Combat spells and no keywords on Illusion spells (DE does).
s("chill", ("Chill", 16, "ssp"), ("Kühlen", 19, "sz"), "combat", "P", "LOS", "S", "I", -1, ["direct"], None)
s("frigid", ("Frigid", 16, "ssp"), ("Vereisen", 19, "sz"), "combat", "P", "LOS (A)", "S", "I", 1, ["direct", "area"], None)
s("flame-burst", ("Flame Burst", 16, "ssp"), ("Flammenstoß", 19, "sz"), "combat", "P", "S (A)", "P", "S", 1, ["direct", "elemental", "area"], None)
# DE: Type M (EN P)
s("magebolt", ("Magebolt", 17, "ssp"), ("Magierblitz", 19, "sz"), "combat", "M", "LOS", "P", "I", -4, ["direct"], None)
# DE: range LOS (A), duration Special (EN T, I). Elements: acid, cold, electricity, fire,
# pollution, radiation, water.
s("element-grenade", ("[Element] Grenade", 17, "ssp"), ("[Element]-Granate", 18, "sz"), "combat", "P", "LOS (A)", "P", "Special", -1, ["indirect", "elemental", "area"], "detail")
s("sunbeam", ("Sunbeam", 17, "ssp"), ("Sonnenstrahl", 19, "sz"), "combat", "P", "LOS", "P", "I", -1, ["indirect"], None)

# DE: range T, Active, Directional (EN LOS, Passive, Psychic)
s("passenger", ("Passenger", 18, "ssp"), ("Huckepack", 22, "sz"), "detection", "M", "T", None, "I", -1, ["active", "directional"], None)
# DE: range T, Active (EN LOS (A), Passive)
s("recorded-room", ("Recorded Room", 18, "ssp"), ("Raum-Hologramm", 22, "sz"), "detection", "P", "T", None, "S", 0, ["active", "area"], None)
s("secret-handshake", ("Secret Handshake", 18, "ssp"), ("Geheimer Handschlag", 21, "sz"), "detection", "M", "T", None, "S", -4, ["active", "area"], None)
# DE: Psychic (EN Area)
s("broadcast", ("Broadcast", 18, "ssp"), ("Ausstrahlung", 21, "sz"), "detection", "M", "T", None, "S", 1, ["active", "psychic"], None)
s("sending", ("Sending", 18, "ssp"), ("Senden", 21, "sz"), "detection", "M", "T", None, "S", 2, ["active", "psychic", "extended area"], None)
s("sense-link", ("[Sense] Link", 18, "ssp"), ("[Sinnes]-Verbindung", 22, "sz"), "detection", "M", "T", None, "S", -2, ["passive", "psychic"], "detail")

# DE: duration Special (EN I)
s("convert-blood-to-ichor", ("Convert Blood to Ichor", 18, "ssp"), ("Blut der Götter", 16, "sz"), "health", "P", "T", None, "Special", 0, ["essence", "negative"], None)
s("decontamination", ("Decontamination", 18, "ssp"), ("Dekontamination", 17, "sz"), "health", "M", "T", None, "P", -4, [], None)
s("dehydrate", ("Dehydrate", 18, "ssp"), ("Dehydrieren", 17, "sz"), "health", "P", "T", None, "S", -4, ["negative"], None)
s("ghoulish-strength", ("Ghoulish Strength", 19, "ssp"), ("Ghulische Stärke", 17, "sz"), "health", "P", "T", None, "S", -4, ["essence"], None)
s("healthy-glow", ("Healthy Glow", 19, "ssp"), ("Frischzellenkur", 17, "sz"), "health", "P", "T", None, "P", -2, [], None)
# SZ prints it under Combat spells, after the heading; a Health spell by its text and in EN.
s("hydrate", ("Hydrate", 19, "ssp"), ("Wasserzufuhr", 18, "sz"), "health", "P", "T", None, "P", -4, [], None)
s("inflict-disease", ("Inflict Disease", 19, "ssp"), ("Krankheit hervorrufen", 17, "sz"), "health", "M", "T", None, "P", -3, ["negative", "essence"], None)
s("nauseate", ("Nauseate", 19, "ssp"), ("Übelkeit hervorrufen", 17, "sz"), "health", "M", "T", None, "I", -2, ["negative"], None)
s("alleviate-nausea", ("Alleviate Nausea", 19, "ssp"), ("Übelkeit lindern", 17, "sz"), "health", "M", "T", None, "S", -4, [], None)
s("personal-warmth", ("Personal Warmth", 19, "ssp"), ("Aufwärmen", 16, "sz"), "health", "M", "LOS", None, "S", -4, [], None)
s("rot", ("Rot", 20, "ssp"), ("Verfaulen", 18, "sz"), "health", "P", "T", None, "I", 0, ["essence", "negative"], None)
s("vampiric-speed", ("Vampiric Speed", 20, "ssp"), ("Vampirische Geschwindigkeit", 18, "sz"), "health", "P", "S (A)", None, "S", -2, ["essence"], None)

s("false-impression", ("False Impression", 20, "ssp"), ("Falscher Eindruck", 18, "sz"), "illusion", "M", "LOS", None, "S", -4, ["realistic", "single-sense"], None)
s("manascape", ("Manascape", 20, "ssp"), ("Manalandschaft", 18, "sz"), "illusion", "M", "LOS (A)", None, "S", -2, ["realistic", "single-sense", "area"], None)
# Only works for a caster with HMHVV; the text does not forbid learning it.
s("vampiric-stealth", ("Vampiric Stealth", 20, "ssp"), ("Vampirische Heimlichkeit", 18, "sz"), "illusion", "M", "S", None, "S", -3, ["realistic", "single-sense"], None)

s("air-filter", ("Air Filter", 20, "ssp"), ("Luftfilter", 21, "sz"), "manipulation", "M", "LOS", None, "S", -6, ["physical"], None)
s("alter-memory", ("Alter Memory", 20, "ssp"), ("Falsche Erinnerung", 20, "sz"), "manipulation", "M", "LOS", None, "P", 1, ["mental"], None)
# DE: Environmental, Area (EN Physical)
s("alter-temperature", ("Alter Temperature", 20, "ssp"), ("Temperatur ändern", 21, "sz"), "manipulation", "P", "LOS (A)", None, "S", -3, ["environmental", "area"], None)
# DE: Physical (EN Mental)
s("astral-armor", ("Astral Armor", 21, "ssp"), ("Astralpanzerung", 20, "sz"), "manipulation", "M", "LOS", None, "S", -2, ["physical"], None)
s("control-emotions", ("Control Emotions", 21, "ssp"), ("Gefühle beherrschen", 20, "sz"), "manipulation", "M", "LOS", None, "S", -1, ["mental"], None)
s("mob-mood", ("Mob Mood", 21, "ssp"), ("Mob-Laune", 20, "sz"), "manipulation", "M", "LOS (A)", None, "S", 1, ["mental", "area"], None)
s("evaporate", ("Evaporate", 21, "ssp"), ("Verdampfen", 21, "sz"), "manipulation", "M", "LOS", None, "S", -4, ["physical"], None)
s("looking-glass", ("Looking Glass", 21, "ssp"), ("Einwegspiegel", 20, "sz"), "manipulation", "P", "T", None, "S", -3, ["physical"], None)
# DE: Environmental, Area (EN Physical, Environmental), also Napalm Wall
s("insulate", ("Insulate", 21, "ssp"), ("Isolierung", 21, "sz"), "manipulation", "P", "LOS (A)", None, "S", -2, ["environmental", "area"], None)
s("napalm-wall", ("Napalm Wall", 21, "ssp"), ("Napalmwand", 21, "sz"), "manipulation", "P", "LOS (A)", None, "S", 0, ["environmental", "area"], None)
# DE: Environmental (EN Physical), also Radiation Barrier
s("radiation-shield", ("Radiation Shield", 22, "ssp"), ("Strahlenschild", 21, "sz"), "manipulation", "P", "LOS", None, "S", -4, ["environmental"], None)
s("radiation-barrier", ("Radiation Barrier", 22, "ssp"), ("Strahlenbarriere", 21, "sz"), "manipulation", "P", "LOS (A)", None, "S", -2, ["environmental", "area"], None)

# Hard Targets p.191-192 / Harte Ziele p.184-185. EN names no keywords.
s("catch", ("Catch", 191, "ht"), ("Greifer", 184, "hz"), "manipulation", "P", "LOS", None, "I", -2, ["physical"], None)
s("conceal-scent", ("Conceal Scent", 191, "ht"), ("Geruch verbergen", 184, "hz"), "manipulation", "P", "T", None, "S", -3, ["physical"], None)
s("snakeblood", ("Snakeblood", 192, "ht"), ("Schlangenblut", 184, "hz"), "manipulation", "P", "T", None, "S", -2, ["physical"], None)
s("recharge-potency", ("Recharge Potency", 192, "ht"), ("Wirksamkeit aufladen", 185, "hz"), "manipulation", "M", "T", None, "P", 1, ["physical"], None)
# Category and keyword from HZ (EN gives none).
s("manablade", ("Manablade", 192, "ht"), ("Manaklinge", 185, "hz"), "combat", "M", "Special", "P", "S", -2, ["indirect"], None)
s("powerblade", ("Powerblade", 192, "ht"), ("Energieklinge", 185, "hz"), "combat", "P", "Special", "P", "S", -2, ["indirect"], None)

# Better Than Bad p.158 / Schattenhelden p.164.
s("astral-disruption", ("Astral Disruption", 158, "btb"), ("Astrale Störung", 164, "sh"), "manipulation", "M", "LOS", None, "S", -2, ["mana"], None)
s("mass-astral-disruption", ("Mass Astral Disruption", 158, "btb"), ("Astrales Störfeld", 164, "sh"), "manipulation", "M", "LOS (A)", None, "S", 0, ["mana", "area"], None)

R = []
# needs = what SG-DE / VK name as prerequisite ("Voraussetzung"; SG names none, FA p.130 puts all
# blood rituals under Sacrifice): a key of NEEDS or a metamagic.
def r(id, en, de, keywords, needs=None):
    R.append((id, en, de, keywords, needs))

r("curse", ("Curse", 297), ("Fluch", 296), ["material link", "spell"])
r("prodigal-spell", ("Prodigal Spell", 297), ("Fernzauber", 296), ["spell", "spotter"])
r("remote-sensing", ("Remote Sensing", 297), ("Fernwahrnehmung", 296), ["spell", "spotter"])
r("ward", ("Ward", 297), ("Hüter", 297), ["anchored"])
r("circle-of-protection", ("Circle of Protection", 298), ("Schutzkreis", 297), ["anchored"])
r("circle-of-healing", ("Circle of Healing", 298), ("Kreis der Heilung", 297), ["anchored", "spell"])
r("renascence", ("Renascence", 298), ("Herrschaft", 296), ["anchored", "spell"])
r("watcher", ("Watcher", 298), ("Watcher", 297), ["minion"])
r("homunculus", ("Homunculus", 298), ("Homunkulus", 297), ["minion"])

# Street Grimoire p.122-137 / SG-DE p.142-160. The Core rituals SG reprints keep their Core
# entry above; Ally Conjuration and Create Ally Spirit (SG p.122, p.127) are one ritual (both
# point to p.200; SG-DE lists only Verbündetenbeschwörung).
r("aspect-mana-line", ("Aspect Mana Line", 122, "sg"), ("Manalinie ausrichten", 154, "sg-de"), ["mana"], "geomancy")
r("alarm-ward", ("Alarm Ward", 122, "sg"), ("Alarmhüter", 142, "sg-de"), ["anchored"])
r("ally-conjuration", ("Ally Conjuration", 122, "sg"), ("Verbündetenbeschwörung", 159, "sg-de"), ["minion"], "invocation")
r("astral-doppelganger", ("Astral Doppelganger", 122, "sg"), ("Astraler Doppelgänger", 143, "sg-de"), ["material link", "spotter"], "flexible-signature")
r("atonement", ("Atonement", 123, "sg"), ("Sühne", 158, "sg-de"), ["contractual"])
r("attune-animal", ("Attune [Animal]", 123, "sg"), ("[Tier] einstimmen", 158, "sg-de"), ["adept"])
r("attune-item", ("Attune [Item]", 124, "sg"), ("[Gegenstand] einstimmen", 146, "sg-de"), ["adept"])
r("augury-and-sortilege", ("Augury and Sortilege", 124, "sg"), ("Prophezeiung und Wahrzauber", 156, "sg-de"), ["material link"], "divination")
# DE adds Blood (EN Material Link)
r("blood-bond", ("Blood Bond", 125, "sg"), ("Blutsbande", 144, "sg-de"), ["blood", "material link"], "sacrifice")
r("blood-rite", ("Blood Rite", 125, "sg"), ("Blutritus", 144, "sg-de"), ["organic link", "blood"], "sacrifice")
r("blood-sight", ("Blood Sight", 125, "sg"), ("Blutsicht", 144, "sg-de"), ["organic link"], "necromancy")
# SG p.126: each Calling is unique to a spirit type, learned per type (ruling, user 2026-12-22).
r("calling-spirit-type", ("Calling [Spirit Type]", 126, "sg"), ("[Geisterart] rufen", 148, "sg-de"), ["contractual"])
r("charged-ward", ("Charged Ward", 127, "sg"), ("Angriffshüter", 143, "sg-de"), ["anchored"], "reflection")
r("circle-of-cleansing", ("Circle of Cleansing", 127, "sg"), ("Kreis der Reinigung", 154, "sg-de"), ["mana", "anchored"], "cleansing")
r("death-mark", ("Death Mark", 127, "sg"), ("Todesspur", 158, "sg-de"), ["organic link", "spotter"], "necromancy")
r("dispersion-circle", ("Dispersion Circle", 127, "sg"), ("Verdünnungskreis", 159, "sg-de"), ["anchored"], "advanced-alchemy")
r("door-wards", ("Door Wards", 127, "sg"), ("Türhüter", 159, "sg-de"), ["anchored"], "absorption")
r("empower", ("Empower", 128, "sg"), ("Stärken", 157, "sg-de"), ["adept"], "attune-animal")
r("grave-binding", ("Grave Binding", 129, "sg"), ("Ewige Ruhe", 145, "sg-de"), ["organic link", "anchored"], "necromancy")
r("group-bond", ("Group Bond", 129, "sg"), ("Gruppenbindung", 149, "sg-de"), ["contractual"])
r("imbue-item", ("Imbue Item", 133, "sg"), ("Gegenstand erfüllen", 147, "sg-de"), [], "advanced-ritual-casting")
r("kything", ("Kything", 133, "sg"), ("Kything", 154, "sg-de"), ["anchored"], "sensing")
r("far-sensing", ("Far Sensing", 133, "sg"), ("Ferngespür", 145, "sg-de"), ["spotter"], "sensing")
r("leeching", ("Leeching", 133, "sg"), ("Aussaugen", 144, "sg-de"), ["mana"], "geomancy")
r("ley-sight", ("Ley Sight", 134, "sg"), ("Leysicht", 154, "sg-de"), ["mana"], "geomancy")
r("light-of-dharma", ("Light of Dharma", 134, "sg"), ("Licht des Dharma", 154, "sg-de"), ["anchored"], "centering")
r("living-vessel-preparation", ("Living Vessel Preparation", 135, "sg"), ("Vorbereitung eines lebenden Geistergefäßes", 159, "sg-de"), ["organic link"], "channeling")
r("manifest-sha", ("Manifest Sha", 135, "sg"), ("Sha manifestieren", 157, "sg-de"), ["mana", "anchored"], "geomancy")
r("masking-ward", ("Masking Ward", 135, "sg"), ("Maskierungshüter", 155, "sg-de"), ["anchored"], "masking")
r("obfuscating-ward", ("Obfuscating Ward", 135, "sg"), ("Täuschungshüter", 158, "sg-de"), ["anchored"], "masking")
r("polarized-ward", ("Polarized Ward", 136, "sg"), ("Polarisierter Hüter", 156, "sg-de"), ["anchored"])
# DE Mana (EN keyword Geomancy)
r("recharge-reagents", ("Recharge Reagents", 136, "sg"), ("Reagenzien aufladen", 156, "sg-de"), ["mana"], "geomancy")
r("ritual-of-change", ("Ritual of Change", 136, "sg"), ("Ritual der Veränderung", 157, "sg-de"), ["minion"], "invocation")
r("smudging", ("Smudging", 136, "sg"), ("Verwischen", 159, "sg-de"), ["mana", "material link"], "cleansing")
r("spirit-pact", ("Spirit Pact", 136, "sg"), ("Geisterpakt", 149, "sg-de"), ["contractual"])
r("summon-great-form-spirit", ("Summon Great Form Spirit", 136, "sg"), ("Geist in Großer Gestalt beschwören", 148, "sg-de"), ["minion"], "invocation")
r("trap-ward", ("Trap Ward", 137, "sg"), ("Fallenhüter", 145, "sg-de"), ["anchored"], "anchoring")
r("whisper-of-bones", ("Whisper of Bones", 137, "sg"), ("Knochenorakel", 153, "sg-de"), ["organic link"], "necromancy")
# Forbidden Arcana p.52, p.130-131 / VK p.52, p.126-127.
r("forest-transformation", ("Forest Transformation", 52, "fa"), ("Waldverwandlung", 52, "vk"), ["anchored"])
r("necro-summoning", ("Necro Summoning", 52, "fa"), ("Dunkelbeschwörung", 52, "vk"), ["minion"])
# DE: no Blood keyword (EN Adept, Blood)
r("blood-bath", ("Blood Bath", 130, "fa"), ("Blutbad", 126, "vk"), ["adept"], "sacrifice")
r("blood-oath", ("Blood Oath", 130, "fa"), ("Bluteid", 127, "vk"), ["material link"], "sacrifice")
r("death-curse", ("Death Curse", 130, "fa"), ("Todesfluch", 127, "vk"), ["material link"], "sacrifice")
r("guardian-bond", ("Guardian Bond", 131, "fa"), ("Schutzbande", 127, "vk"), ["material link"], "sacrifice")

# Shadow Spells p.22 / Schattenzauber p.22.
r("decrystalize", ("Decrystalize", 22, "ssp"), ("Dekristallisieren", 22, "sz"), ["material link", "spotter"])
r("mana-flow", ("Mana Flow", 22, "ssp"), ("Manafluss", 22, "sz"), ["anchored"])
r("mana-ebb", ("Mana Ebb", 22, "ssp"), ("Manablase", 22, "sz"), ["anchored"])
# Hard Targets p.129, p.131 / Harte Ziele p.124, p.126.
r("corps-cadavre", ("Corps Cadavre", 129, "ht"), ("Wiedergänger", 124, "hz"), ["minion"])
r("zombie", ("Zombie", 131, "ht"), ("Zombie", 126, "hz"), ["minion"])

assert len(S) == 278 and len({x[0] for x in S}) == 278
assert len(R) == 58 and len({x[0] for x in R}) == 58

spells = ["# Spells (Core p.283-294, GRW p.281-294; Street Grimoire p.102-119, SG-DE p.108-139;\n"
          "# Forbidden Arcana p.49-51, p.125-129, VK p.49-51, p.122-126; Shadow Spells and\n"
          "# Schattenzauber p.16-22; Hard Targets p.191-192, HZ p.184-185; Better Than Bad p.158,\n"
          "# SH p.164).\n"
          "# A spell with a `version` is learned once per version (Core p.287-288 / GRW p.281,\n"
          "# p.293; SG per spell): `attribute` = one per Physical or Mental attribute, `detail` =\n"
          "# one per named target (life form, object, element, ...).\n"
          "# `drain` is added to the Force, 2 at least (Core p.282 / GRW p.280).\n"
          "# An `indirect` spell does Force + net hits with AP -Force, a `direct` one its net hits\n"
          "# (Core p.283 / GRW p.286); `dv-modifier`, `ap-modifier` are added to that."]
TYPES = {"P": "physical", "M": "mana"}
RANGES = {"T": "touch", "LOS": "line-of-sight", "LOS (A)": "line-of-sight-area", "S": "self",
          "S (A)": "self-area", "Special": "special"}
DAMAGE = {"P": "physical", "S": "stun", "Special": "special"}
# What differs from the rule for indirect spells. The blades HT p.192 / HZ p.185, where only DE
# gives the Powerblade its AP; Claw and Barrage FA p.50 / VK p.50; radiation and pollutants
# SG p.105 / SG-DE p.121.
INDIRECT = {"claw": ["dv-modifier = -2", "ap-modifier = -4"],
            "barrage": ["dv-modifier = -2", "ap-modifier = -4"],
            "manablade": ["ignores-armor = true"],
            "radiation-beam": ["ignores-armor = true"],
            "radiation-burst": ["ignores-armor = true"],
            "pollutant-stream": ["ignores-armor = true"],
            "pollutant-wave": ["ignores-armor = true"]}
REQUIRES = {"alter-ballistics": '{ quality = "quality/alchemical-armorer" }'}
for x in S:
    lines = ["[[spell]]", f"id = {q('spell/' + x[0])}", f"category = {q(x[3])}",
             f"type = {q(TYPES[x[4]])}", f"range = {q(RANGES[x[5]])}"]
    if x[6]:
        lines.append(f"damage = {q(DAMAGE[x[6]])}")
    lines += INDIRECT.get(x[0], [])
    lines += [f"duration = {q(DURATIONS[x[7]])}", f"drain = {x[8]}"]
    if x[9]:
        lines.append(f"keywords = {strings(x[9])}")
    if x[10]:
        lines.append(f"version = {q(x[10])}")
    if x[0] in REQUIRES:
        lines.append(f"requires = {REQUIRES[x[0]]}")
    spells.append("\n".join(lines))
rituals = ["# Rituals (Core p.297-298, GRW p.296-297; Street Grimoire p.122-137, SG-DE p.142-160;\n"
           "# Forbidden Arcana p.52, p.130-131, VK p.52, p.126-127; Shadow Spells and Schattenzauber\n"
           "# p.22; Hard Targets p.129, p.131, HZ p.124, p.126).\n"
           "# A ritual with a `version` is learned once per version: `spirit` = one per spirit type,\n"
           "# whose id the pick's `detail` holds; `detail` = one per kind of animal or item."]
# Adept keyword (SG-DE p.142): only adepts and mystic adepts learn it (ruling, user 2026-12-22).
ADEPTS = '{ any = [{ magic-type = "magic-type/adept" }, { magic-type = "magic-type/mystic-adept" }] }'
def learned(*ids):
    return "{ any = [" + ", ".join(f"{{ metamagic = {q('metamagic/' + id)} }}" for id in ids) + "] }"
NEEDS = {
    "invocation": learned("invocation-great-form", "invocation-ally"),
    # The art has two metamagics.
    "advanced-ritual-casting": learned("efficient-ritual", "greater-ritual"),
    "attune-animal": '{ ritual = "ritual/attune-animal" }',
    # Not here yet, with the rest of blood magic.
    "sacrifice": '"unavailable"',
}
# SG p.123-124: one per kind of animal or item.
VERSIONS = {"calling-spirit-type": "spirit", "attune-animal": "detail", "attune-item": "detail"}
for x in R:
    lines = ["[[ritual]]", f"id = {q('ritual/' + x[0])}", f"keywords = {strings(x[3])}"]
    if x[0] in VERSIONS:
        lines.append(f"version = {q(VERSIONS[x[0]])}")
    requires = [ADEPTS] if "adept" in x[3] else []
    if x[4]:
        requires.append(NEEDS.get(x[4], f"{{ metamagic = {q('metamagic/' + x[4])} }}"))
    if requires:
        lines.append(f"requires = {requires[0] if len(requires) == 1 else '{ all = [' + ', '.join(requires) + '] }'}")
    rituals.append("\n".join(lines))

LASH = ("1 box of Stun for every 2 boxes of Physical damage not resisted",
        "1 Kästchen Geistiger Schaden pro 2 Kästchen Körperlichem Schaden nach der Widerstandsprobe")
# The Power is from the errata to SG-DE p.121.
RADIATION = ("Also a toxin causing nausea; Power: the net hits, before the damage is resisted",
             "Auch ein Toxin, das Übelkeit verursacht; Kraft: die Nettoerfolge vor der Schadenswiderstandsprobe")
POLLUTANT = ("An inhalation toxin, Speed Immediate, Penetration 0; Power: the damage",
             "Ein Inhalationstoxin, Geschwindigkeit Sofort, Durchdringung 0; Kraft: der Schaden")
SHOCK = ("Unless resisted completely: 1 box of Physical damage each Combat Turn until stabilized",
         "Wenn nicht vollständig widerstanden: jede Kampfrunde 1 Kästchen Körperlicher Schaden bis zur Stabilisierung")
NOTES = {
    "radiation-beam": [RADIATION],
    "radiation-burst": [RADIATION],
    "pollutant-stream": [POLLUTANT, SHOCK],
    "pollutant-wave": [POLLUTANT, SHOCK],
    "lash": [LASH],
    "slash": [LASH],
    "sunbeam": [
        ("Half of it, rounded up, as Stun without an Allergy to sunlight, twice of it with one",
         "Ohne Sonnenlichtallergie die Hälfte, aufgerundet, als Geistiger Schaden, mit einer das Doppelte"),
        ("-1 die on the target's next attack without flare compensation",
         "-1 Würfel auf den nächsten Angriff des Ziels ohne Blitzkompensation")],
    "ice-veins": [
        ("Net hits as Stun, for a Blood Magic Point as Physical damage",
         "Nettoerfolge als Geistiger Schaden, für einen Blutmagiepunkt als Körperlicher")],
}
def notes(col):
    return {id: [n[col] for n in lines] for id, lines in NOTES.items()}

write("data/spells.toml", "\n\n".join(spells) + "\n")
write("data/rituals.toml", "\n\n".join(rituals) + "\n")
write("data/lang/en/spells.toml", texts(S, 1, "sr5", notes=notes(0), kind="spell"))
write("data/lang/de/spells.toml", texts(S, 2, "sr5-de", notes=notes(1), kind="spell"))
write("data/lang/en/rituals.toml", texts(R, 1, "sr5", kind="ritual"))
write("data/lang/de/rituals.toml", texts(R, 2, "sr5-de", kind="ritual"))
print(len(S), "spells,", len(R), "rituals")
