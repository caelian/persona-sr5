# Generates data/gear.toml, data/gear-features.toml and their en/de text files.
# Usage: python -I tools/gen_gear.py .
# Pages: Core p.243-246, p.267, p.436-443, p.448-449 / GRW p.241-243, p.439-447, p.453. The errata to the GRW
# change none of these values. Deck attribute arrays and programs, console Data Processing /
# Firewall and credstick maximums wait here for the play sheet.
# EN/DE differences (DE wins): hacking programs EN 4R in the table on p.246, 6R on p.442;
# chameleon suit EN 10R, 1,700; chemical seal EN 6,000; chemical protection EN table on
# p.409 against contact only, but its text and GRW p.410 against inhalation too.
# Not here yet: autosofts (drones), skillsofts (skilljack).
import sys, pathlib

sys.path.insert(0, str(pathlib.Path(__file__).parent))  # -I leaves tools/ off sys.path
from gen_common import q, write, texts

R, F = "restricted", "forbidden"
RATED = "ratings = [1, 6]"
G = []

def per(n):
    return f"{{ per-rating = {n} }}"

# What the books call built in but don't sell by itself: (id, (en, page), (de, page)).
COMMLINK = [
    ("ar-browsing", ("AR browsing", 438), ("AR-Fähigkeit", 442)),
    ("phone-and-radio", ("Phone and radio", 438), ("Telefon und Funk", 442)),
    ("music-player", ("Music player", 438), ("Musikspieler", 442)),
    ("micro-trid-projector", ("Micro trid projector", 438), ("Mikro-Trideoprojektor", 442)),
    ("touchscreen", ("Touchscreen", 438), ("Touchscreen", 442)),
    ("digital-camera", ("Digital camera", 438), ("Digitalkamera", 442)),
    ("image-text-scanner", ("Image and text scanner", 438), ("Bild- und Textscanner", 442)),
    ("rfid-scanner", ("RFID scanner", 438), ("RFID-Scanner", 442)),
    ("gps", ("GPS", 438), ("GPS", 442)),
    ("chip-player", ("Chip player", 438), ("Chipspieler", 442)),
    ("credstick-reader", ("Credstick reader", 438), ("Credstickleser", 442)),
    ("retractable-earbuds", ("Retractable earbuds", 438), ("Einziehbare Ohrhörer", 442)),
    ("voice-dialing", ("Voice dialing", 438), ("Sprachwahl", 442)),
    ("speech-conversion", ("Text-to-speech and speech-to-text", 438),
     ("Text-to-Speech und Speech-to-Text", 442)),
    ("rugged-case", ("Shock and water resistant case", 438),
     ("Stoß- und wasserresistentes Gehäuse", 442)),
]
DECK = [
    ("universal-data-connector", ("Universal data connector", 227), ("Universal-Datenport", 224)),
    ("retractable-data-cable", ("Retractable data cable (1 m)", 227),
     ("Einziehbares Datenkabel (1 m)", 224)),
]
OTHER = [
    ("paper-supply", ("Paper supply", 439), ("Papierbehälter", 443)),
    ("satellite-dish", ("Portable satellite dish", 439), ("Tragbare Satellitenschüssel", 443)),
    ("ear-bud", ("Ear bud", 441), ("Ohrstöpsel", 445)),
    ("concealable-holster", ("Concealable holster in the jacket", 437), ("Tarnholster im Jackett", 440)),
    ("ruthenium-coating", ("Ruthenium polymer coating", 437), ("Rutheniumpolymerbeschichtung", 440)),
    ("biomonitor", ("Biomonitor", 437), ("Vitalmonitor", 441)),
    ("toxin-seal", ("Immunity to contact and inhalation toxins", 409),
     ("Immunität gegen Kontakt- und Inhalations-Toxine", 410)),
    ("breathing-air", ("Immunity to inhalation toxins", 409), ("Immunität gegen Inhalations-Toxine", 410)),
    ("spare-parts", ("Standard spare parts", 443), ("Standard-Ersatzteile", 447)),
]
FEATURES = COMMLINK + DECK + OTHER

def features(entries):
    return f"features = [{', '.join(q(x[0]) for x in entries)}]"

def feature(*ids):
    return features([x for x in FEATURES if x[0] in ids])

def g(id, en, de, category, cost, avail=0, legality=None, device=None, extra=()):
    """`device`: the Device Rating, or "rated" where it is the item's Rating."""
    lines = ["[[gear]]", f"id = {q(id)}", f"category = {q(category)}", *extra]
    if device == "rated":
        lines.append("rated-device = true")
    elif device:
        lines.append(f"device-rating = {device}")
    lines.append(f"cost = {cost}")
    if avail:
        lines.append(f"avail = {avail}")
    if legality:
        lines.append(f"legality = {q(legality)}")
    G.append((id, en, de, "\n".join(lines)))

# Core p.439 / GRW p.442.
for name, device, avail, cost in [
    ("Meta Link", 1, 2, 100),
    ("Sony Emperor", 2, 4, 700),
    ("Renraku Sensei", 3, 6, 1000),
    ("Erika Elite", 4, 8, 2500),
    ("Hermes Ikon", 5, 10, 3000),
    ("Transys Avalon", 6, 12, 5000),
    ("Fairlight Caliban", 7, 14, 8000),
]:
    g(name.lower().replace(" ", "-"), (name, 439), (name, 442), "commlinks", cost, avail, device=device,
      extra=[features(COMMLINK)])
IN_COMMLINK = ['fits = { category = "commlinks" }']
g("sim-module", ("Sim module", 439), ("Sim-Modul", 442), "commlinks", 100, extra=IN_COMMLINK)
# 250 in total, sim module included (ruling, user 2026-12-23).
g("hot-sim-module", ("Sim module with hot-sim", 439), ("Sim-Modul mit heißem Sim", 442),
  "commlinks", 250, 4, F, extra=IN_COMMLINK + ["adds-avail = true", 'includes = ["sim-module"]'])

HOT_SIM = ['includes = ["hot-sim-module"]']
# (id, name, Device Rating, attribute array, avail, cost); programs = Device Rating.
for id, name, device, array, avail, cost in [
    ("erika-mcd-1", "Erika MCD-1", 1, (4, 3, 2, 1), 3, 49500),
    ("microdeck-summit", "Microdeck Summit", 1, (4, 3, 3, 1), 3, 58000),
    ("microtronica-azteca-200", "Microtrónica Azteca 200", 2, (5, 4, 3, 2), 6, 110250),
    ("hermes-chariot", "Hermes Chariot", 2, (5, 4, 4, 2), 6, 123000),
    ("novatech-navigator", "Novatech Navigator", 3, (6, 5, 4, 3), 9, 205750),
    ("renraku-tsurugi", "Renraku Tsurugi", 3, (6, 5, 5, 3), 9, 214125),
    ("sony-ciy-720", "Sony CIY-720", 4, (7, 6, 5, 4), 12, 345000),
    ("shiawase-cyber-5", "Shiawase Cyber-5", 5, (8, 7, 6, 5), 15, 549375),
    ("fairlight-excalibur", "Fairlight Excalibur", 6, (9, 8, 7, 6), 18, 823250),
]:
    g(id, (name, 439), (name, 442), "cyberdecks", cost, avail, R, device,
      HOT_SIM + [features(DECK)])

# "All the features of a commlink" (Core p.266 / GRW p.264).
# Hot-sim included: ruling, user 2026-12-23, as jumping in needs VR (Core p.265).
# Core p.267 / GRW p.443: (id, en, de, Device Rating, avail, cost, Data Processing, Firewall).
for id, en, de, device, avail, cost, processing, firewall in [
    ("scratch-built-junk", "Scratch-Built Junk", "Aus Schrott gebastelt", 1, 2, 1400, 3, 2),
    ("radio-shack-remote-controller", "Radio Shack Remote Controller", None, 2, 6, 8000, 3, 3),
    ("essy-motors-dronemaster", "Essy Motors DroneMaster", None, 3, 6, 16000, 4, 4),
    ("compuforce-taskmaster", "CompuForce TaskMaster", None, 4, 8, 32000, 5, 4),
    ("maersk-spider", "Maersk Spider", None, 4, 8, 34000, 4, 5),
    ("maser-industrial-electronics", "Maser Industrial Electronics", None, 5, 8, 64000, 5, 5),
    ("vulcan-liegelord", "Vulcan Liegelord", None, 5, 10, 66000, 5, 6),
    ("proteus-poseidon", "Proteus Poseidon", None, 5, 12, 68000, 6, 5),
    ("lone-star-remote-commander", "Lone Star Remote Commander", None, 6, 14, 75000, 6, 5),
    ("mct-drone-web", "MCT Drone Web", None, 6, 16, 95000, 7, 6),
    ("triox-ubermensch", "Triox UberMensch", None, 6, 18, 140000, 8, 7),
]:
    g(id, (en, 267), (de or en, 443), "rigger-consoles", cost, avail, R, device,
      HOT_SIM + [features(COMMLINK)])

# Core p.440 / GRW p.443.
for id, en, de, device, avail, cost in [
    ("ar-gloves", "AR gloves", "AR-Handschuhe", 3, 0, 150),
    ("biometric-reader", "Biometric reader", "Biometrischer Scanner", 3, 4, 200),
    ("electronic-paper", "Electronic paper", "Elektronisches Papier", 1, 0, 5),
    ("printer", "Printer", "Drucker", 3, 0, 25),
    ("satellite-link", "Satellite link", "Satellitenverbindung", 4, 6, 500),
    ("simrig", "Simrig", "Simrig", 3, 12, 1000),
    ("subvocal-mic", "Subvocal mic", "Subvokales Mikrofon", 3, 4, 50),
    ("trid-projector", "Trid projector", "Trideoprojektor", 3, 0, 200),
    ("trodes", "Trodes", "Troden", 3, 0, 70),
]:
    extra = {
        "printer": [feature("paper-supply")],
        "satellite-link": [feature("satellite-dish")],
        # Core p.439 / GRW p.443.
        "trodes": ['fits = { kind = "headgear" }', "sold-alone = true", "slots = 2"],
    }.get(id, [])
    g(id, (en, 440), (de, 443), "accessories", cost, avail, device=device, extra=extra)

# Core p.440 / GRW p.444; sold by ten.
for id, en, de, device, avail, legality, cost in [
    ("standard-tags", "Standard tags", "RFID-Chip, Standard", 1, 0, None, 1),
    ("datachips", "Datachips", "Datenchip", 1, 0, None, 5),
    ("security-tags", "Security tags", "Sicherheits-Chip", 3, 3, None, 5),
    ("sensor-tags", "Sensor tags", "Sensor-Chip", 2, 5, None, 40),
    ("stealth-tags", "Stealth tags", "Spionage-Chip", 3, 7, R, 10),
]:
    g(id, (en, 440), (de, 444), "rfid-tags", cost, avail, legality, device, ["pack = 10"])

# Core p.441 / GRW p.445. A jammer's Rating is its Device Rating (GRW p.445).
for id, en, de, cost, avail, legality in [
    ("bug-scanner", "Bug scanner", "Wanzenscanner", 100, 1, R),
    ("headjammer", "Headjammer", "Headkom-Blocker", 150, 1, R),
    ("area-jammer", "Area jammer", "Störsender, Bereich", 200, 3, F),
    ("directional-jammer", "Directional jammer", "Störsender, zielgerichtet", 200, 2, F),
    ("white-noise-generator", "White noise generator", "White-Noise-Generator", 50, 1, None),
]:
    g(id, (en, 441), (de, 445), "communications", per(cost), per(avail), legality, "rated", [RATED])
g("data-tap", ("Data tap", 441), ("Datenwanze", 445), "communications", 300, 6, R)
g("micro-transceiver", ("Micro-transceiver", 441), ("Mikro-Transceiver", 445), "communications", 100, 2,
  extra=['includes = ["subvocal-mic"]', feature("ear-bud")])
g("tag-eraser", ("Tag eraser", 441), ("RFID-Löscher", 445), "communications", 450, 6, R)

# Core p.245-246 / GRW p.242-243. Agents: Rating x 1,000 up to 3, x 2,000 from 4.
g("agent", ("Agent", 246), ("Agent", 243), "programs",
  [1000, 2000, 3000, 8000, 10000, 12000], per(3), extra=[RATED])
for en, de in [
    ("Browse", "Schmöker"),
    ("Configurator", "Konfigurator"),
    ("Edit", "Editieren"),
    ("Encryption", "Verschlüsselung"),
    ("Signal Scrub", "Signalreiniger"),
    ("Toolbox", "Toolbox"),
    ("Virtual Machine", "Virtuelle Maschine"),
]:
    g("program-" + en.lower().replace(" ", "-"), (en, 245), (de, 242), "programs", 80)
for en, page, de, de_page in [
    ("Armor", 245, "Panzerung", 242),
    ("Baby Monitor", 245, "Babymonitor", 242),
    ("Biofeedback", 245, "Biofeedback", 242),
    ("Biofeedback Filter", 245, "Biofeedback-Filter", 242),
    ("Blackout", 245, "Blackout", 242),
    ("Decryption", 245, "Entschlüsselung", 242),
    ("Defuse", 245, "Splitterschutz", 243),
    ("Demolition", 245, "Superbombe", 243),
    ("Exploit", 245, "Ausnutzen", 242),
    ("Fork", 245, "Gabel", 242),
    ("Guard", 246, "Schild", 242),
    ("Hammer", 246, "Hammer", 242),
    ("Lockdown", 246, "Fessel", 242),
    ("Mugger", 246, "Überfall", 243),
    ("Shell", 246, "Schutzschirm", 242),
    ("Sneak", 246, "Irreführung", 242),
    ("Stealth", 246, "Tarnkappe", 243),
    ("Track", 246, "Aufspüren", 242),
    ("Wrapper", 246, "Verwandlung", 243),
]:
    g("program-" + en.lower().replace(" ", "-"), (en, page), (de, de_page), "programs", 250, 6, R)

# Core p.441-442 / GRW p.445-446; `detail` = the subject, region, goods or skill.
DETAIL = 'choice = "detail"'
g("datasoft", ("Datasoft", 442), ("Datensoft", 446), "software", 120, 4, extra=[DETAIL])
g("mapsoft", ("Mapsoft", 442), ("Kartensoft", 446), "software", 100, 4, extra=[DETAIL])
g("shopsoft", ("Shopsoft", 442), ("Shopsoft", 446), "software", 150, 4, extra=[DETAIL])
g("tutorsoft", ("Tutorsoft", 442), ("Lehrsoft", 446), "software", per(400), per(1), extra=[RATED, DETAIL])

# Core p.443 / GRW p.446-447. Each licence belongs to one fake SIN and one kind of item or
# activity; `detail` = the SIN's name, or what the licence permits.
g("fake-sin", ("Fake SIN", 443), ("Gefälschte SIN", 447), "identification",
  per(2500), per(3), F, extra=[RATED, DETAIL])
# The usual licences: Core p.363, p.443 / GRW p.366, p.447, and what the sample characters
# carry (p.112-125 in both). Magical goods: p.308 in both.
# Foci, decks, hacking programs and consoles are Restricted; bounty hunter
# and bodyguard are the user's additions (2026-12-23) to the "etc." of the registered professions.
LICENSES = [
    ("firearms", "Possession of firearms", "Besitz von Feuerwaffen"),
    ("concealed-carry", "Concealed carry", "Verborgenes Tragen"),
    ("hunting", "Hunting (bow and rifle)", "Jagd (Bogen und Gewehr)"),
    ("magic", "Practice of magic", "Ausübung von Magie"),
    ("combat-spell", "Combat spell", "Kampfzauber"),
    ("magical-goods", "Foci and magical goods", "Foki und magische Güter"),
    ("technomancy", "Technomancy", "Technomantie"),
    ("augmentations", "Possession of augmentations", "Besitz von Bodytech"),
    ("cyberdeck", "Cyberdeck and programs", "Cyberdeck und Programme"),
    ("rigger-console", "Rigger console", "Riggerkonsole"),
    ("driver", "Driver's license", "Führerschein"),
    ("pilot", "Pilot's license", "Pilotenschein"),
    ("drone", "Drones", "Drohnen"),
    ("medicine", "Practice of medicine", "Praktizieren von Medizin"),
    ("private-detective", "Private detective", "Privatdetektiv"),
    ("bounty-hunter", "Bounty hunter", "Kopfgeldjäger"),
    ("bodyguard", "Bodyguard", "Leibwächter"),
]
g("fake-license", ("Fake license", 443), ("Gefälschte Lizenz", 447), "identification",
  per(200), per(3), F, extra=[RATED, DETAIL, f"suggestions = [{', '.join(q(x[0]) for x in LICENSES)}]",
                               'fits = { item = "fake-sin" }'])
for id, en, de, holds, avail, cost in [
    ("standard-credstick", "Standard", "Standard", 5000, 0, 5),
    ("silver-credstick", "Silver", "Silber", 20000, 0, 20),
    ("gold-credstick", "Gold", "Gold", 100000, 5, 100),
    ("platinum-credstick", "Platinum", "Platin", 500000, 10, 500),
    ("ebony-credstick", "Ebony", "Ebenholz", 1000000, 20, 1000),
]:
    g(id, (f"Certified credstick, {en.lower()}", 443), (f"Beglaubigter Credstick, {de}", 447),
      "identification", cost, avail)

# Core p.443 / GRW p.447; bought for one skill each.
for id, en, de, avail, cost in [
    ("tool-kit", "Tool kit", "Werkzeugkiste", 0, 500),
    ("tool-shop", "Tool shop", "Werkzeugladen", 8, 5000),
    ("tool-facility", "Tool facility", "Werkstatt", 12, 50000),
]:
    g(id, (en, 443), (de, 447), "tools", cost, avail,
      extra=['choice = "skill"'] + ([] if id == "tool-kit" else [feature("spare-parts")]))

# Core p.436-437 / GRW p.439-440.
def fits(kind):
    return f"fits = {{ kind = {q(kind)} }}"

def fits_item(id):
    return f"fits = {{ item = {q(id)} }}"

def resists(when, test="damage-resistance"):
    return f"effects = [{{ dice = {{ pool = {{ test = {q(test)} }}, by = {{ per-level = 1 }}, when = {q(when)} }} }}]"

ADDS = "adds-avail = true"
SLOTS = "slots = { per-rating = 1 }"
CHROMIC = 'takes = ["electrochromic"]'
g("clothing", ("Clothing", 436), ("Kleidung", 440), "clothing", 20, extra=["max-cost = 100000", "armor = 0", CHROMIC])
# "Even armor clothing" (GRW p.439).
g("electrochromic-modification", ("Electrochromic modification", 436), ("Elektrochromische Modifikation", 440),
  "clothing", 500, 2, extra=[ADDS, fits("electrochromic")])
g("feedback-clothing", ("Feedback clothing", 436), ("Feedback-Kleidung", 440), "clothing", 500, 8,
  extra=[fits_item("clothing")])
def body_armor(rating):
    return [f"armor = {rating}", f"capacity = {rating}"]

MODS = 'takes = ["protection", "armor-mod"]'
g("synthleather", ("(Synth)leather", 436), ("(Kunst-)Lederkleidung", 440), "clothing", 200,
  extra=[*body_armor(4), MODS, fits_item("clothing")])
# (id, en, de, Armor Rating, avail, legality, cost, features).
for id, en, de, rating, avail, legality, cost, built_in in [
    ("actioneer-business-clothes", "Actioneer Business Clothes", "Actioneer Geschäftskleidung", 8, 8, None, 1500,
     ["concealable-holster"]),
    ("armor-clothing", "Armor clothing", "Panzerkleidung", 6, 2, None, 450, []),
    ("armor-jacket", "Armor jacket", "Panzerjacke", 12, 2, None, 1000, []),
    ("armor-vest", "Armor vest", "Panzerweste", 9, 4, None, 500, []),
    ("chameleon-suit", "Chameleon suit", "Chamäleonanzug", 9, 12, R, 4500, ["ruthenium-coating"]),
    ("full-body-armor", "Full body armor", "Ganzkörperpanzerung", 15, 14, R, 2000, []),
    ("lined-coat", "Lined coat", "Gefütterter Mantel", 9, 4, None, 900, []),
    ("urban-explorer-jumpsuit", "Urban Explorer Jumpsuit", "Urban Explorer Overall", 9, 8, None, 650,
     ["music-player", "biomonitor"]),
]:
    takes = MODS.replace("]", ', "electrochromic"]') if id == "armor-clothing" else MODS
    g(id, (en, 436), (de, 440), "armor", cost, avail, legality,
      extra=[*body_armor(rating), takes] + ([feature(*built_in)] if built_in else []))
HEADGEAR = ["capacity = 6", 'takes = ["headgear"]']
FULL_BODY = fits_item("full-body-armor")
g("full-helmet", ("Full helmet", 436), ("Vollhelm", 440), "armor", 500,
  extra=["armor-bonus = 3", *HEADGEAR, FULL_BODY])
# A factory option without Capacity (ruling, user 2026-12-23), not the 12R modification on
# p.438, which no core armor takes. Needs a helmet (Core p.437, GRW p.441).
g("chemical-seal", ("Chemical seal", 436), ("Chemische Versiegelung", 440), "armor", 3000, 6,
  extra=[ADDS, FULL_BODY, 'needs = "full-helmet"', feature("toxin-seal")])
g("environment-adaptation", ("Environment adaptation", 436), ("Umweltanpassung", 440), "armor", 1000, 3,
  extra=[ADDS, FULL_BODY])

# Core p.437-438 / GRW p.441. Shields take only the first three.
TOXINS = "toxin-resistance"
for id, en, de, kind, effect in [
    ("chemical-protection", "Chemical protection", "Chemische Isolierung", "protection",
     resists("resisting-contact-and-inhalation-toxins", TOXINS)),
    ("fire-resistance", "Fire resistance", "Feuerresistenz", "protection", resists("resisting-fire")),
    ("nonconductivity", "Nonconductivity", "Elektrische Isolierung", "protection", resists("resisting-electricity")),
    ("insulation", "Insulation", "Thermische Isolierung", "armor-mod", resists("resisting-cold")),
]:
    g(id, (en, 438), (de, 441), "armor", per(250), 6, extra=[RATED, SLOTS, fits(kind), effect])
g("shock-frills", ("Shock frills", 438), ("Schockstreifen", 441), "armor", 250, 6, R,
  extra=["slots = 2", fits("armor-mod")])
g("thermal-damping", ("Thermal damping", 438), ("Wärmedämpfung", 441), "armor", per(500), 10, R,
  extra=[RATED, SLOTS, fits("armor-mod")])

# Core p.438 / GRW p.441.
g("helmet", ("Helmet", 438), ("Helm", 441), "helmets-and-shields", 100, 2, extra=["armor-bonus = 2", *HEADGEAR])
for id, en, de, avail, cost in [
    ("ballistic-shield", "Ballistic shield", "Ballistischer Schild", 12, 1200),
    ("riot-shield", "Riot shield", "Schutzschild", 10, 1500),
]:
    g(id, (en, 438), (de, 441), "helmets-and-shields", cost, avail, R,
      extra=["armor-bonus = 6", "capacity = 6", 'takes = ["protection"]'])

# Core p.448-449 / GRW p.453.
g("chemsuit", ("Chemsuit", 448), ("Chemoanzug", 453), "protective-gear", per(150), per(2),
  extra=[RATED, resists("resisting-contact-and-inhalation-toxins", TOXINS)])
g("gas-mask", ("Gas mask", 448), ("Gasmaske", 453), "protective-gear", 200, extra=[feature("breathing-air")])
g("hazmat-suit", ("Hazmat suit", 449), ("Hazmat-Anzug", 453), "protective-gear", 3000, 8,
  extra=[feature("toxin-seal")])
g("respirator", ("Respirator", 449), ("Atemschutzmaske", 453), "protective-gear", per(50),
  extra=[RATED, resists("resisting-inhalation-toxins", TOXINS)])

assert len({x[0] for x in G}) == len(G) == 120, len(G)

HEAD = """# Gear (Core p.243-246, p.267, p.436-443, p.448-449 / GRW p.241-243, p.439-447, p.453).
# `cost` (nuyen) and `avail`: a number, `{ base, per-rating }`, or one value per rating.
# `rated-device`: the item's Rating is its Device Rating. `adds-avail`: the availability
# adds to that of the item it goes into. `pack`: how many the price buys. `includes`: what
# is built in, at no extra price or availability; `features`: built in and not sold by itself.
# `suggestions`: usual details, any other is allowed too. `takes`: the kinds of parts that
# go in, up to `capacity`; a part uses `slots` of it. `armor`: only the highest worn counts,
# `armor-bonus` adds to it. `effects`: while worn, `per-level` goes by the Rating."""
write("data/gear.toml", "\n\n".join([HEAD] + [x[3] for x in G]) + "\n")
write("data/lang/en/gear.toml", texts(G, 1, "sr5", {"fake-license": LICENSES}))
write("data/lang/de/gear.toml", texts(G, 2, "sr5-de", {"fake-license": LICENSES}))
HEAD = "# What gear has built in without an item of its own; the wording is in the texts."
entries = [f"[[gear-feature]]\nid = {q(x[0])}" for x in FEATURES]
write("data/gear-features.toml", "\n\n".join([HEAD] + entries) + "\n")
write("data/lang/en/gear-features.toml", texts(FEATURES, 1, "sr5"))
write("data/lang/de/gear-features.toml", texts(FEATURES, 2, "sr5-de"))
print(len(G), "items,", len(FEATURES), "features")
