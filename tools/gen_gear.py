# Generates data/gear.toml, data/gear-features.toml and their en/de text files.
# Usage: python -I tools/gen_gear.py .
# Pages: Core p.243-246, p.267, p.436-461 / GRW p.241-243, p.439-466. The errata to the GRW
# change none of these values. Credstick maximums and sensor ranges wait here for the play sheet.
# EN/DE differences (DE wins): hacking programs EN 4R in the table on p.246, 6R on p.442;
# chameleon suit EN 10R, 1,700, +2 to the Sneaking limit and with WiFi +2 dice; chemical seal EN 6,000; chemical protection EN table on
# p.409 against contact only, but its text and GRW p.410 against inhalation too.
# skilljack EN Essence Rating × 0.1, Rating × 20,000.
# Weapons: gen_weapons.py. Vehicles and drones: gen_vehicles.py. Toxins, drugs and BTLs: gen_toxins.py.
# muscle toner / augmentation: EN with nothing else that raises the attribute, DE not with muscle
# replacement only. skillwires: DE erratum availability Rating × 3, both our books print × 4.
# skillsofts: EN availability 8 / 4 / 2, as DE before its erratum.
import sys, pathlib, tomllib

sys.path.insert(0, str(pathlib.Path(__file__).parent))  # -I leaves tools/ off sys.path
import gen_toxins
import gen_vehicles
import gen_weapons
from gen_common import fits, fits_item, per, q, write, texts

R, F = "restricted", "forbidden"
RATED = "ratings = [1, 6]"
G = []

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
    # DE erratum: instead of +2 to the Sneaking limit, and no WiFi bonus.
    ("hard-to-spot", ("Perception tests to spot the wearer at -2 dice", 437),
     ("Wahrnehmungsproben, um den Träger zu entdecken, mit -2 Würfeln", 440)),
    ("ruthenium-coating", ("Ruthenium polymer coating", 437), ("Rutheniumpolymerbeschichtung", 440)),
    ("biomonitor", ("Biomonitor", 437), ("Vitalmonitor", 441)),
    ("toxin-seal", ("Immunity to contact and inhalation toxins", 409),
     ("Immunität gegen Kontakt- und Inhalations-Toxine", 410)),
    ("cyberweapon-blocker", ("Keeps implant weapons in and allows no more than a shuffle", 447),
     ("Hält Implantatwaffen eingefahren und erlaubt nur zu schlurfen", 451)),
    ("cut-to-open", ("Only comes off by cutting it", 447), ("Muss aufgeschnitten werden", 451)),
    ("fools-print-readers", ("Copies a finger or palm print for some biometric locks", 447),
     ("Kopiert einen Finger- oder Handabdruck für einige biometrische Schlösser", 452)),
    ("double-strength-forcing", ("Strength counts double when forcing a door or container", 447),
     ("Die Stärke zählt doppelt beim Aufbrechen von Türen und Behältern", 452)),
    # EN p.447 doubles both Ratings, but not p.359-360; GRW p.452 (errata) doesn't.
    ("copies-keycards", ("Copies keycards; a new one takes 10 minutes and a Hardware + Logic [Mental] (2) test, "
                         "then rolls the Rating against the maglock's", 447),
     ("Kopiert Magnetkarten; eine neue braucht 10 Minuten und eine Probe auf Hardware + Logik [Geistig] (2), "
      "dann würfelt sie mit der Stufe gegen die des Magschlosses", 452)),
    ("fools-card-readers", ("Opens maglocks with a card reader: rolls its Rating against the maglock's", 448),
     ("Öffnet Magschlösser mit Kartenleser: würfelt mit seiner Stufe gegen die des Magschlosses", 452)),
    ("defeats-keypads", ("Opens maglocks with a keypad: rolls its Rating against the maglock's", 448),
     ("Öffnet Magschlösser mit Tastatur: würfelt mit seiner Stufe gegen die des Magschlosses", 452)),
    ("cuts-barriers", ("Damage Value 25 against barriers, runs for 30 minutes", 448),
     ("Schadenscode 25 gegen Barrieren, läuft 30 Minuten", 452)),
    ("double-damage-barriers", ("Double Damage Value against barriers", 448), ("Doppelter Schadenscode gegen Barrieren", 452)),
    ("square-meter-solvent", ("Dissolves a square meter of glue", 448), ("Löst einen Quadratmeter Kleber", 452)),
    ("square-meter-glue", ("Covers a square meter, hardens in 1 Combat Turn, Body and Strength 5 against forcing it", 448),
     ("Reicht für einen Quadratmeter, härtet in 1 Kampfrunde, Konstitution und Stärke 5 gegen Aufbrechen", 452)),
    ("burns-barriers", ("Fire damage 30P to melt through metal, no weapon", 448),
     ("Feuerschaden 30K zum Durchbrennen von Metall, keine Waffe", 452)),
    ("low-light-flashlight", ("Flashlight for low-light vision", 449), ("Lampe für Restlichtverstärkung", 453)),
    ("infrared-flashlight", ("Flashlight for thermographic vision", 449), ("Lampe für Infrarotsicht", 453)),
    ("light-for-hours", ("Lights up a radius of 10 meters for 3 hours", 449), ("Erhellt 3 Stunden lang einen Radius von 10 Metern", 453)),
    ("light-for-minutes", ("Bright light for 5 minutes", 449), ("Helles Licht für 5 Minuten", 453)),
    ("flare-light", ("Lights up a city block for a few minutes, from up to 200 meters high", 449),
     ("Beleuchtet einen Häuserblock für ein paar Minuten, aus bis zu 200 Metern Höhe", 453)),
    ("rope-grip", ("+2 dice to hold on to a rope; needed for microwire", 449),
     ("+2 Würfel, um sich am Seil festzuhalten; nötig für Microwire", 453)),
    # Programs: what no value shows.
    ("faster-search", ("Halves the time of a Matrix Search", 245), ("Halbiert die Dauer einer Matrixsuche", 242)),
    ("stored-configuration", ("Stores a second configuration to switch to all at once", 245),
     ("Speichert eine zweite Konfiguration, zu der man auf einmal wechseln kann", 242)),
    ("noise-reduction-2", ("Noise reduction 2", 245), ("Rauschunterdrückung 2", 242)),
    ("one-more-matrix-damage", ("Any Matrix damage taken does one more box, without resistance", 245),
     ("Jeder erlittene Matrixschaden verursacht 1 Kästchen mehr, ohne Widerstand", 242)),
    ("known-overwatch-score", ("Always knows the current Overwatch Score", 245), ("Kennt immer den aktuellen Overwatch-Wert", 242)),
    ("biofeedback-attacks", ("Matrix damage to a living target does as much biofeedback damage: Stun in cold-sim, Physical in hot-sim", 245),
     ("Matrixschaden bei lebenden Zielen verursacht ebenso viel Biofeedbackschaden: Geistig bei kaltem Sim, Körperlich bei heißem Sim", 242)),
    ("stun-biofeedback-attacks", ("Matrix damage to a living target does as much Stun biofeedback damage", 245),
     ("Matrixschaden bei lebenden Zielen verursacht ebenso viel Geistigen Biofeedbackschaden", 242)),
    ("stronger-data-bombs", ("Data Bombs set have a Rating higher by 1", 245), ("Gelegte Datenbomben haben eine um 1 höhere Stufe", 243)),
    ("two-targets", ("One Matrix action against two targets with a single test", 245),
     ("Eine Matrixhandlung gegen zwei Ziele mit einer einzigen Probe", 242)),
    ("weaker-marks-against", ("Marks on you add 1 less damage each", 246), ("Marken des Angreifers bringen je 1 Schaden weniger", 242)),
    ("two-more-matrix-damage", ("+2 Matrix damage with actions", 246), ("+2 Matrixschaden mit Handlungen", 242)),
    ("link-locks", ("Link-locks a persona it damages until the program stops or that persona jacks out", 246),
     ("Belegt eine beschädigte Persona mit einer Linksperre, bis das Programm endet oder sie sich ausstöpselt", 242)),
    ("stronger-marks", ("Your marks add 1 more damage each", 246), ("Eigene Marken bringen je 1 Schaden mehr", 243)),
    ("hides-location", ("A converging demiGOD does not learn the physical location", 246),
     ("Ein fokussierender Halbgott erfährt den physischen Standort nicht", 242)),
    ("cancels-sneak", ("Against a target running Sneak it only cancels that program", 246),
     ("Gegen ein Ziel mit Irreführung hebt es nur dieses Programm auf", 242)),
    ("free-icons", ("Change Icon can make icons look like anything", 246), ("Icon Verändern kann Icons beliebig aussehen lassen", 243)),
    ("acts-by-itself", ("Acts by itself: its Rating is its attributes, Computer, Hacking and Cybercombat", 246),
     ("Handelt selbst: Seine Stufe gilt für Attribute, Computer, Hacking und Matrixkampf", 243)),
    ("one-hour-air", ("Clean air for one hour", 449), ("Saubere Luft für eine Stunde", 453)),
    ("two-hours-air", ("Air for two hours", 448), ("Luft für zwei Stunden", 453)),
    ("survival-supplies", ("Knife, lighter, matches, compass, thermal blanket, rations for several days, water purifier", 449),
     ("Messer, Feuerzeug, Streichhölzer, Kompass, Isolationsdecke, Nahrung für mehrere Tage, Wasserreinigung", 453)),
    ("rope-winch", ("Winch for the hook or small loads", 449), ("Winde für den Haken oder kleine Gewichte", 454)),
    ("dissolves-stealth-rope", ("Turns stealth rope to dust, reusable", 449), ("Lässt Camouflageseil zerfallen, wiederverwendbar", 454)),
    ("carries-100-kg", ("Carries up to 100 kg", 449), ("Trägt bis zu 100 kg", 454)),
    ("carries-400-kg", ("Carries up to 400 kg", 449), ("Trägt bis zu 400 kg", 454)),
    ("cuts-hands", ("Damage 8P, AP -8 to bare hands; needs rappelling gloves", 449),
     ("Schaden 8K, DK -8 für bloße Hände; braucht Kletterhandschuhe", 454)),
    ("moves-by-remote", ("Moves by remote control, 2 meters per Combat Turn, up to 30 meters long", 449),
     ("Ferngesteuert beweglich, 2 Meter pro Kampfrunde, bis 30 Meter Länge", 454)),
    ("medkit-supplies", ("Restocks a medkit, due after as many uses as its Rating", 450),
     ("Füllt ein Medkit auf, fällig nach so vielen Anwendungen wie seine Stufe", 454)),
    ("docwagon-team", ("Armed trauma team within 10 minutes; resuscitation and High Threat Response 5,000¥ each", 450),
     ("Bewaffnetes Rettungsteam in 10 Minuten; Reanimation und HTR-Einsatz je 5.000¥", 455)),
    ("docwagon-gold", ("A year: 1 free resuscitation; High Threat Response at half price, extended care 10% off", 450),
     ("Pro Jahr 1 kostenlose Reanimation; HTR-Einsatz zum halben Preis, stationäre Behandlung 10% günstiger", 455)),
    ("docwagon-platinum", ("A year: 4 free resuscitations; High Threat Response free, extended care at half price", 450),
     ("Pro Jahr 4 kostenlose Reanimationen; HTR-Einsatz kostenlos, stationäre Behandlung zum halben Preis", 455)),
    ("docwagon-super-platinum", ("A year: 5 free resuscitations; High Threat Response and death compensation free", 450),
     ("Pro Jahr 5 kostenlose Reanimationen; HTR-Einsatz und Kompensationszahlungen kostenlos", 455)),
    ("holds-a-dose", ("Holds one dose of a chemical or toxin", 451), ("Fasst eine Dosis einer Chemikalie oder eines Toxins", 455)),
    ("stim-patch", ("Removes its Rating in Stun boxes for Rating × 10 minutes, then Rating + 1 unresisted Stun damage", 451),
     ("Entfernt Stufe Kästchen Geistigen Schaden für Stufe × 10 Minuten, danach Stufe + 1 Geistiger Schaden ohne Widerstand", 455)),
    ("tranq-patch", ("Its Rating in Stun damage, resisted with Body only", 451),
     ("Geistiger Schaden in Höhe der Stufe, Widerstand nur mit Konstitution", 455)),
    ("trauma-patch", ("A dying patient makes a stabilization test at once, with Body instead of First Aid or Medicine", 451),
     ("Sterbende legen sofort eine Stabilisierungsprobe ab, mit Konstitution statt Erste Hilfe oder Medizin", 455)),
    ("breathing-air", ("Immunity to inhalation toxins", 409), ("Immunität gegen Inhalations-Toxine", 410)),
    ("optical-rope", ("Fiber-optic cable with myomeric rope", 444),
     ("Glasfaserkabel mit myomerischem Seil", 448)),
    ("sound-recognition", ("Speech, word and sound pattern recognition", 445),
     ("Sprach-, Wort- und Geräuschmustererkennung", 449)),
    # EN always has the limit; an erratum deletes it from GRW p.449, but GRW p.186 keeps it for
    # spotting targets (ruling, user 2026-12-25).
    ("sensor-perception",
     ("Perception with Electronic Warfare instead; limit = Rating to spot a person, critter or vehicle", 445),
     ("Wahrnehmung stattdessen mit Elektronischer Kriegsführung; "
      "Limit = Stufe, um Personen, Critter oder Fahrzeuge zu entdecken", 449)),
    ("data-storage", ("Data storage", 452), ("Datenspeicher", 456)),
    ("built-in-camera", ("Camera", 453), ("Kamera", 458)),
    # Any damage of 2 boxes or more to the Physical monitor.
    ("less-physical-damage", ("Physical damage of 2 boxes or more is 1 lower", 459),
     ("Körperlicher Schaden ab 2 Kästchen ist um 1 geringer", 466)),
    ("longer-jumps", ("Jump distance +20 %, height of a fall -2 m per Rating", 457),
     ("Sprungdistanz +20 %, Fallhöhe -2 m pro Stufe", 462)),
    ("spare-parts", ("Standard spare parts", 443), ("Standard-Ersatzteile", 447)),
]
# What only works with WiFi on, beside what `wifi-effects` count (`Wireless:` / `WiFi-Vorteil:`).
WIFI = [
    ("quick-settings", ("Changing the settings is a Free Action; shows images, text or video", 437),
     ("Einstellungen Ändern ist eine Freie Handlung; zeigt Bilder, Texte oder Videos", 439)),
    ("quick-activation", ("Activating it is a Free Action", 437), ("Aktivieren ist eine Freie Handlung", 441)),
    ("quick-switch", ("Activating or deactivating it is a Free Action", 438),
     ("Aktivieren oder Deaktivieren ist eine Freie Handlung", 441)),
    ("recharging", ("Recharges by induction, one charge per hour", 438),
     ("Lädt sich durch Induktion auf, eine Ladung pro Stunde", 441)),
    ("live-data", ("Its data can be monitored in real time", 440),
     ("Die Daten lassen sich in Echtzeit überwachen", 444)),
    ("scanning", ("Its Rating can replace Electronic Warfare when using it", 440),
     ("Die Stufe kann Elektronische Kriegsführung bei der Benutzung ersetzen", 445)),
    ("self-destruct", ("Self-destructs as a Free Action", 440),
     ("Selbstzerstörung als Freie Handlung", 444)),
    ("selective-jamming", ("Can spare chosen devices and personas", 441),
     ("Kann ausgewählte Geräte und Personas verschonen", 445)),
    ("worldwide", ("Worldwide range", 441), ("Weltweite Reichweite", 445)),
    ("triple-radius", ("Triple radius", 441), ("Dreifacher Radius", 445)),
    ("higher-rating", ("Its Rating counts as 1 higher", 448), ("Die Stufe zählt um 1 höher", 452)),
    ("remote-activation", ("Can be activated remotely", 448), ("Kann ferngesteuert aktiviert werden", 452)),
    ("glove-release", ("The adhesive can be switched off to put the gloves on or take them off", 449),
     ("Die Haftschicht lässt sich zum An- und Ausziehen abschalten", 453)),
    ("medkit", ("Can treat by itself with Rating × 2 dice and its Rating as the limit", 450),
     ("Kann selbst behandeln, mit Stufe × 2 Würfeln und der Stufe als Limit", 454)),
    ("trauma-patch", ("Stabilizes at once, without a test", 451), ("Stabilisiert sofort, ohne Probe", 455)),
    ("air-analysis", ("Analyzes the air around", 449), ("Analysiert die Umgebungsluft", 453)),
    ("surroundings-analysis", ("Analyzes the surroundings", 449), ("Analysiert die Umgebung", 453)),
    ("biomonitor", ("The biomonitor shares its data and can call an ambulance", 450),
     ("Der Vitalmonitor teilt seine Daten und kann einen Notfalldienst rufen", 454)),
    ("shared-view", ("What it sees can be shared with the team", 432),
     ("Das Blickfeld lässt sich mit dem Team teilen", 436)),
    ("around-corners", ("Shooting around corners at -1 die instead of -2", 432),
     ("Schießen um Ecken mit -1 statt -2 Würfeln", 435)),
    # Smartguns come with the weapons.
    ("smartlink", ("+1 die on attacks with a smartgun", 433),
     ("+1 Würfel auf Angriffe mit einer Smartgun", 436)),
    ("implanted-smartlink", ("+2 dice on attacks with a smartgun", 433),
     ("+2 Würfel auf Angriffe mit einer Smartgun", 436)),
    ("noise-reduction", ("Noise reduction 1", 452), ("Rauschunterdrückung 1", 456)),
    ("skilljack", ("Runs skillsofts up to Rating × 3 in all instead of Rating × 2", 452),
     ("Talentsofts bis insgesamt Stufe × 3 statt Stufe × 2", 457)),
    ("skillwires", ("+1 limit on tests with the activesofts", 455),
     ("+1 Limit auf Proben mit den Aktionssofts", 461)),
    ("quick-access", ("Putting something in or taking it out is a Simple Action", 455),
     ("Hineinlegen oder Herausnehmen ist eine Einfache Handlung", 461)),
    ("air-tank", ("Switching it on or off is a Free Action; its level and purity are known", 455),
     ("Aktivieren oder Deaktivieren ist eine Freie Handlung; Luftstand und Reinheit sind bekannt", 460)),
    ("quick-draw", ("Readying the weapon is a Free Action", 457),
     ("Bereitmachen der Waffe ist eine Freie Handlung", 462)),
]
WIFI += gen_weapons.WIFI
FEATURES = [("feature/" + x[0], *x[1:])
            for x in COMMLINK + DECK + OTHER + gen_weapons.FEATURES + gen_vehicles.FEATURES + gen_toxins.FEATURES]
FEATURES += [("wifi/" + x[0], *x[1:]) for x in WIFI]
# Those that are the same thing as an item, which then doesn't go in again.
SAME_AS = {"feature/biomonitor": "medical/biomonitor", "feature/flashlight": "tool/flashlight"}

def features(kind, ids, key="features"):
    """In the order of the tables."""
    ids = {f"{kind}/{id}" for id in ids}
    known = [x[0] for x in FEATURES if x[0] in ids]
    assert len(known) == len(ids), f"unknown: {ids - {*known}}"
    return f"{key} = [{', '.join(map(q, known))}]"

def feature(*ids):
    return features("feature", ids)

def needs_wifi(*ids):
    return features("wifi", ids, "wifi-features")

# The id of an item is `<kind>/<name>`; the same kinds are in the code (`GearCategory::kind`).
KINDS = {
    "weapon": ["blades", "clubs", "other-melee", "bows", "crossbows", "throwing-weapons", "tasers", "hold-outs",
               "light-pistols", "heavy-pistols", "machine-pistols", "submachine-guns", "assault-rifles",
               "sniper-rifles", "shotguns", "special-weapons", "machine-guns", "cannons-and-launchers"],
    "accessory": ["weapon-accessories"],
    "ammo": ["ammunition"],
    "explosive": ["grenades", "rockets-and-missiles", "explosives"],
    "clothing": ["clothing"],
    "armor": ["armor", "helmets-and-shields", "protective-gear"],
    "device": ["commlinks", "cyberdecks", "rigger-consoles", "accessories", "rfid-tags", "communications"],
    "vision": ["optics"],
    "audio": ["audio"],
    "sensor": ["sensors"],
    "software": ["programs", "software", "skillsofts", "autosofts"],
    "identity": ["identification"],
    "tool": ["tools", "security-devices", "burglary-tools", "industrial-chemicals", "survival-gear"],
    "medical": ["medical"],
    "toxin": ["toxins"],
    "drug": ["drugs"],
    "btl": ["btls"],
    "vehicle": ["motorcycles", "cars", "trucks-and-vans", "boats", "submarines", "fixed-wing-aircraft",
                "rotorcraft", "vectored-thrust-aircraft"],
    "drone": ["microdrones", "minidrones", "small-drones", "medium-drones", "large-drones"],
    "vehicle-mod": ["vehicle-modifications"],
    "focus": ["foci"],
    "magic": ["magical-goods"],
    "cyber": ["headware", "eyeware", "earware", "bodyware", "cyberlimbs", "implant-weapons"],
    "bio": ["bioware", "cultured-bioware"],
}
KIND = {category: kind for kind, categories in KINDS.items() for category in categories}

# Core p.420 / GRW p.422; a pair is (at its smallest, in use). Only what the tables name: patches (GRW, garbled in
# Core), no cannons, and of the software the chips and softs.
CONCEALABILITY = {
    "rfid-tags": -6, "microdrones": -6, "vision/contacts": -6,
    **{f"medical/{kind}-patch": -6 for kind in ("antidote", "chem", "stim", "tranq", "trauma")},
    "hold-outs": -4, "weapon/monofilament-whip": -4, "accessory/spare-clip": -4, "software": -4, "skillsofts": -4,
    **{f"tool/{kind}": -4 for kind in ("sequencer", "maglock-passkey", "autopicker", "lockpick-set")},
    "vision/glasses": -4,
    **{f"identity/{kind}-credstick": -4 for kind in ("standard", "silver", "gold", "platinum", "ebony")},
    "light-pistols": -2, "weapon/combat-knife": -2, "weapon/knife": -2, "weapon/survival-knife": -2,
    "weapon/throwing-knife": -2, "weapon/sap": -2, "minidrones": -2, "explosive/flash-pak": -2, "device/area-jammer": -2,
    "device/directional-jammer": -2, "cyberdecks": -2, "rigger-consoles": -2,
    "heavy-pistols": 0, "machine-pistols": 0, "weapon/ceska-black-scorpion": (0, 2), "grenades": 0, "vision/goggles": 0,
    "weapon/club": 0, "weapon/extendable-baton": (0, 2),
    "submachine-guns": 2, "medical/medkit": 2, "small-drones": 2, "weapon/stun-baton": 2,
    "weapon/sword": 4,
    # The short-barreled version has +4 (Core p.429 / GRW p.432).
    "weapon/defiance-t-250": (4, 6),
    "weapon/katana": 6, "shotguns": 6, "assault-rifles": 6, "weapon/remington-950": 6, "weapon/ruger-101": 6,
    **{f"weapon/{kind}-crossbow": 6 for kind in ("light", "medium", "heavy")},
    "sniper-rifles": 8, "weapon/bow": 8, "weapon/ares-antioch-2": 8, "weapon/armtech-mgl-12": 8, "medium-drones": 8,
    "machine-guns": 10, "weapon/aztechnology-striker": 10, "weapon/onotari-interceptor": 10, "weapon/staff": 10,
}
UNUSED_CONCEALABILITY = set(CONCEALABILITY)

def concealability(id, category):
    key = next((k for k in (id, category) if k in CONCEALABILITY), None)
    if key is None:
        return []
    UNUSED_CONCEALABILITY.discard(key)
    value = CONCEALABILITY[key]
    if isinstance(value, tuple):
        smallest, used = value
        return [f"concealability = {used}", f"concealability-compact = {smallest}"]
    return [f"concealability = {value}"]

# Gone once used, at the table: clear consumables that nothing recharges (ruling, user 2026-12-29);
# throwing weapons are picked up again.
USED_UP = {
    "ammunition", "grenades", "rockets-and-missiles", "explosives", "toxins", "drugs", "btls",
    "weapon/arrow", "weapon/injection-arrow", "weapon/bolt", "weapon/injection-bolt",
    *(f"medical/{kind}-patch" for kind in ("antidote", "chem", "stim", "tranq", "trauma")),
    "medical/disposable-syringe", "medical/medkit-supplies", "magic/reagents", "tool/light-stick",
    "tool/magnesium-torch", "tool/miniwelder-fuel", "tool/glue-solvent", "tool/glue-sprayer",
    "tool/thermite-burning-bar", "armor/gas-mask-air-supply",
    "tool/plastic-restraints", "tool/plasteel-restraints",
}
# No grenade as such: its charges come back (Core p.435 / GRW p.438).
RECHARGED = {"explosive/flash-pak"}
UNUSED_USED_UP = USED_UP | RECHARGED

def used_up(id, category):
    UNUSED_USED_UP.difference_update((id, category))
    return ["used-up = true"] if {id, category} & USED_UP and id not in RECHARGED else []

def g(id, en, de, category, cost, avail=0, legality=None, device=None, extra=()):
    """`device`: the Device Rating, or "rated" where it is the item's Rating."""
    kind = KIND[category]
    id = id if "/" in id else f"{kind}/{id}"
    assert id.startswith(kind + "/"), f"{id} is {category}"
    lines = ["[[gear]]", f"id = {q(id)}", f"category = {q(category)}", *concealability(id, category),
             *used_up(id, category), *extra]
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
      extra=[feature(*(x[0] for x in COMMLINK)), 'fits = { kind = "commlink" }', "sold-alone = true", 'takes = ["biomonitor"]'])
IN_COMMLINK = ['fits = { category = "commlinks" }']
g("sim-module", ("Sim module", 439), ("Sim-Modul", 442), "commlinks", 100, extra=IN_COMMLINK)
# 250 in total, sim module included (ruling, user 2026-12-23).
g("hot-sim-module", ("Sim module with hot-sim", 439), ("Sim-Modul mit heißem Sim", 442),
  "commlinks", 250, 4, F, extra=IN_COMMLINK + ["adds-avail = true", 'includes = ["device/sim-module"]'])

# Core p.222, p.439, p.452 / GRW p.219, p.443, p.456-457.
NEURAL_INTERFACE = "neural-interface = true"
HOT_SIM = ['includes = ["device/hot-sim-module"]']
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
      HOT_SIM + [f"attribute-array = {list(array)}", feature(*(x[0] for x in DECK)), 'fits = { kind = "cyberdeck" }', "sold-alone = true",
                 'takes = ["program", "rigger-program"]'])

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
      HOT_SIM + [f"data-processing = {processing}", f"firewall = {firewall}",
                 feature(*(x[0] for x in COMMLINK)), 'takes = ["autosoft", "model-autosoft", "rigger-program"]'])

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
        "trodes": [NEURAL_INTERFACE, 'fits = { kind = "headgear" }', "sold-alone = true", "slots = 2"],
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
    g(id, (en, 440), (de, 444), "rfid-tags", cost, avail, legality, device,
      ["pack = 10"] + ([needs_wifi("live-data")] if id == "sensor-tags" else []))

# Core p.441 / GRW p.445. A jammer's Rating is its Device Rating (GRW p.445).
for id, en, de, cost, avail, legality, wifi in [
    ("bug-scanner", "Bug scanner", "Wanzenscanner", 100, 1, R, "scanning"),
    ("headjammer", "Headjammer", "Headkom-Blocker", 150, 1, R, None),
    ("area-jammer", "Area jammer", "Störsender, Bereich", 200, 3, F, "selective-jamming"),
    ("directional-jammer", "Directional jammer", "Störsender, zielgerichtet", 200, 2, F, "selective-jamming"),
    ("white-noise-generator", "White noise generator", "White-Noise-Generator", 50, 1, None, "triple-radius"),
]:
    g(id, (en, 441), (de, 445), "communications", per(cost), per(avail), legality, "rated",
      [RATED] + ([needs_wifi(wifi)] if wifi else []))
g("data-tap", ("Data tap", 441), ("Datenwanze", 445), "communications", 300, 6, R,
  extra=[needs_wifi("self-destruct")])
g("micro-transceiver", ("Micro-transceiver", 441), ("Mikro-Transceiver", 445), "communications", 100, 2,
  extra=['includes = ["device/subvocal-mic"]', feature("ear-bud"), needs_wifi("worldwide")])
g("tag-eraser", ("Tag eraser", 441), ("RFID-Löscher", 445), "communications", 450, 6, R,
  extra=[needs_wifi("recharging")])

# Core p.245-246 / GRW p.242-243. Agents: Rating × 1,000 up to 3, × 2,000 from 4. Rigger consoles
# and vehicles run only those listed on Core p.269 / GRW p.267.
def program(en, page, de, de_page, *extra, console=False, price=(80,)):
    kind = "rigger-program" if console else "program"
    g(en.lower().replace(" ", "-"), (en, page), (de, de_page), "programs", *price,
      extra=[*extra, fits(kind), "sold-alone = true"])

def matrix(attribute):
    return f'{{ modify = {{ stat = {{ matrix = "{attribute}" }}, by = 1 }} }}'

def matrix_limit(action):
    return f'{{ limit = {{ pool = {{ matrix-action = "matrix-action/{action}" }}, by = 2 }} }}'

def matrix_dice(test, by, when=None):
    when = f", when = {q('condition/' + when)}" if when else ""
    return f'{{ dice = {{ pool = {{ test = "{test}" }}, by = {by}{when} }} }}'

def doing(*entries):
    return f"effects = [{', '.join(entries)}]"

HACKING = (250, 6, R)
program("Agent", 246, "Agent", 243, RATED, feature("acts-by-itself"), price=([1000, 2000, 3000, 8000, 10000, 12000], per(3)))
program("Browse", 245, "Schmöker", 242, feature("faster-search"))
program("Configurator", 245, "Konfigurator", 242, feature("stored-configuration"))
program("Edit", 245, "Editieren", 242, doing(matrix_limit("edit-file")))
program("Encryption", 245, "Verschlüsselung", 242, doing(matrix("firewall")), console=True)
program("Signal Scrub", 245, "Signalreiniger", 242, feature("noise-reduction-2"), console=True)
program("Toolbox", 245, "Toolbox", 242, doing(matrix("data-processing")), console=True)
program("Virtual Machine", 245, "Virtuelle Maschine", 242, doing('{ modify = { stat = "program-slots", by = 2 } }'),
        feature("one-more-matrix-damage"), console=True)
program("Armor", 245, "Panzerung", 242, doing(matrix_dice("matrix-damage", 2)), console=True, price=HACKING)
program("Baby Monitor", 245, "Babymonitor", 242, feature("known-overwatch-score"), price=HACKING)
program("Biofeedback", 245, "Biofeedback", 242, feature("biofeedback-attacks"), price=HACKING)
program("Biofeedback Filter", 245, "Biofeedback-Filter", 242, doing(matrix_dice("biofeedback-damage", 2)),
        console=True, price=HACKING)
program("Blackout", 245, "Blackout", 242, feature("stun-biofeedback-attacks"), price=HACKING)
program("Decryption", 245, "Entschlüsselung", 242, doing(matrix("attack")), price=HACKING)
program("Defuse", 245, "Splitterschutz", 243, doing(matrix_dice("matrix-damage", 4, "hit-by-a-data-bomb")), price=HACKING)
program("Demolition", 245, "Superbombe", 243, feature("stronger-data-bombs"), price=HACKING)
# A bonus to the attribute for one action, which only its limit goes by; so for Track.
program("Exploit", 245, "Ausnutzen", 242, doing(matrix_limit("hack-on-the-fly")), price=HACKING)
program("Fork", 245, "Gabel", 242, feature("two-targets"), price=HACKING)
program("Guard", 246, "Schild", 242, feature("weaker-marks-against"), console=True, price=HACKING)
program("Hammer", 246, "Hammer", 242, feature("two-more-matrix-damage"), price=HACKING)
program("Lockdown", 246, "Fessel", 242, feature("link-locks"), price=HACKING)
program("Mugger", 246, "Überfall", 243, feature("stronger-marks"), price=HACKING)
program("Shell", 246, "Schutzschirm", 242, doing(matrix_dice("matrix-damage", 1), matrix_dice("biofeedback-damage", 1)),
        console=True, price=HACKING)
program("Sneak", 246, "Irreführung", 242, doing(matrix_dice("trace-defense", 2)), feature("hides-location"),
        console=True, price=HACKING)
program("Stealth", 246, "Tarnkappe", 243, doing(matrix("sleaze")), price=HACKING)
program("Track", 246, "Aufspüren", 242, doing(matrix_limit("trace-icon")), feature("cancels-sneak"), price=HACKING)
program("Wrapper", 246, "Verwandlung", 243, feature("free-icons"), console=True, price=HACKING)

# Core p.441-442 / GRW p.445-446; `detail` = the subject, region, goods or skill.
DETAIL = 'choice = "detail"'
g("datasoft", ("Datasoft", 442), ("Datensoft", 446), "software", 120, 4, extra=[DETAIL])
g("mapsoft", ("Mapsoft", 442), ("Kartensoft", 446), "software", 100, 4, extra=[DETAIL])
g("shopsoft", ("Shopsoft", 442), ("Shopsoft", 446), "software", 150, 4, extra=[DETAIL])
g("tutorsoft", ("Tutorsoft", 442), ("Lehrsoft", 446), "software", per(400), per(1), extra=[RATED, DETAIL])
for id, en, de, cost, avail, choice in [
    ("activesoft", "Activesoft", "Aktionssoft", 5000, 2, "mundane-skill"),
    ("knowsoft", "Knowsoft", "Wissenssoft", 2000, 1, "knowledge"),
    ("linguasoft", "Linguasoft", None, 1000, 1, "language"),
]:
    g(id, (en, 442), (de or en, 446), "skillsofts", per(cost), per(avail), extra=[RATED, f"choice = {q(choice)}"])

# Core p.269-270, p.442 / GRW p.267, p.446. `model`: made for one model of vehicle or weapon, by
# the rule text; an example has Targeting for a class of weapons instead (Core p.184 / GRW p.186).
for soft, en, page, de, choice in [
    ("clearsight", "Clearsight", 269, "Clearsight-Autosoft", None),
    ("electronic-warfare", "Electronic Warfare", 269, "Autosoft Elektronische Kriegsführung", None),
    ("evasion", "Evasion", 269, "Ausweichen-Autosoft", "vehicle"),
    ("maneuvering", "Maneuvering", 269, "Manövrieren-Autosoft", "vehicle"),
    ("stealth", "Stealth", 270, "Stealth-Autosoft", "vehicle"),
    ("targeting", "Targeting", 270, "Zielerfassungs-Autosoft", "mounted-weapon"),
]:
    g(soft + "-autosoft", (en + " autosoft", page), (de, 267), "autosofts", per(500), per(2),
      extra=[RATED, fits("model-autosoft" if choice == "vehicle" else "autosoft"), f"autosoft = {q(soft)}"]
      + ([f"choice = {q(choice)}"] if choice else []))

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
                               'fits = { item = "identity/fake-sin" }'])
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
    ("kit", "Tool kit", "Werkzeugkiste", 0, 500),
    ("shop", "Tool shop", "Werkzeugladen", 8, 5000),
    ("facility", "Tool facility", "Werkstatt", 12, 50000),
]:
    g(id, (en, 443), (de, 447), "tools", cost, avail,
      extra=['choice = "skill"'] + ([] if id == "kit" else [feature("spare-parts")]))

# Core p.436-437 / GRW p.439-440.
def resists(when, test="damage-resistance"):
    return f"effects = [{{ dice = {{ pool = {{ test = {q(test)} }}, by = {{ per-level = 1 }}, when = {q('condition/' + when)} }} }}]"

BY_RATING = "{ per-level = 1 }"

def limit_and_wifi_dice(skill, when, by=BY_RATING):
    """Adds to the limit, and with WiFi the same to the dice."""
    bonus = lambda kind: f"{{ {kind} = {{ pool = {{ skill = {q('skill/' + skill)} }}, by = {by}, when = {q('condition/' + when)} }} }}"
    return f"effects = [{bonus('limit')}]\nwifi-effects = [{bonus('dice')}]"

ADDS = "adds-avail = true"
SLOTS = "slots = { per-rating = 1 }"
CHROMIC = 'takes = ["electrochromic", "biomonitor"]'
g("clothing", ("Clothing", 436), ("Kleidung", 440), "clothing", 20, extra=["max-cost = 100000", "armor = 0", CHROMIC])
# "Even armor clothing" (GRW p.439).
g("electrochromic-modification", ("Electrochromic modification", 436), ("Elektrochromische Modifikation", 440),
  "clothing", 500, 2, extra=[ADDS, fits("electrochromic"), needs_wifi("quick-settings")])
g("feedback-clothing", ("Feedback clothing", 436), ("Feedback-Kleidung", 440), "clothing", 500, 8,
  extra=[fits_item("clothing/clothing")])
def body_armor(rating):
    return [f"armor = {rating}", f"capacity = {rating}"]

# A biomonitor goes into clothing and commlinks (Core p.450, GRW p.454), and so into body armor
# (ruling, user 2026-12-24).
MODS = 'takes = ["protection", "armor-mod", "biomonitor"]'
g("synthleather", ("(Synth)leather", 436), ("(Kunst-)Lederkleidung", 440), "clothing", 200,
  extra=[*body_armor(4), MODS, fits_item("clothing/clothing")])
# (id, en, de, Armor Rating, avail, legality, cost, features).
for id, en, de, rating, avail, legality, cost, built_in in [
    ("actioneer-business-clothes", "Actioneer Business Clothes", "Actioneer Geschäftskleidung", 8, 8, None, 1500,
     []),
    ("armor-clothing", "Armor clothing", "Panzerkleidung", 6, 2, None, 450, []),
    ("armor-jacket", "Armor jacket", "Panzerjacke", 12, 2, None, 1000, []),
    ("armor-vest", "Armor vest", "Panzerweste", 9, 4, None, 500, []),
    ("chameleon-suit", "Chameleon suit", "Chamäleonanzug", 9, 12, R, 4500,
     ["ruthenium-coating", "hard-to-spot"]),
    ("full-body-armor", "Full body armor", "Ganzkörperpanzerung", 15, 14, R, 2000, []),
    ("lined-coat", "Lined coat", "Gefütterter Mantel", 9, 4, None, 900, []),
    ("urban-explorer-jumpsuit", "Urban Explorer Jumpsuit", "Urban Explorer Overall", 9, 8, None, 650,
     ["music-player", "biomonitor"]),
]:
    takes = MODS.replace("]", ', "electrochromic"]') if id == "armor-clothing" else MODS
    g(id, (en, 436), (de, 440), "armor", cost, avail, legality,
      extra=[*body_armor(rating), takes] + ([feature(*built_in)] if built_in else [])
      + ([needs_wifi("biomonitor")] if "biomonitor" in built_in else [])
      + (['includes = ["accessory/concealable-holster"]'] if id == "actioneer-business-clothes" else []))
HEADGEAR = ["capacity = 6", 'takes = ["headgear", "vision", "audio", "spatial-recognizer"]']
FULL_BODY = fits_item("armor/full-body-armor")
g("full-helmet", ("Full helmet", 436), ("Vollhelm", 440), "armor", 500,
  extra=["armor-bonus = 3", *HEADGEAR, FULL_BODY])
# A factory option without Capacity (ruling, user 2026-12-23), not the 12R modification on
# p.438, which no core armor takes. Needs a helmet (Core p.437, GRW p.441).
g("chemical-seal", ("Chemical seal", 436), ("Chemische Versiegelung", 440), "armor", 3000, 6,
  extra=[ADDS, FULL_BODY, 'needs = "armor/full-helmet"', feature("toxin-seal"), needs_wifi("quick-activation")])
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
  extra=["slots = 2", fits("armor-mod"), needs_wifi("quick-switch", "recharging")])
g("thermal-damping", ("Thermal damping", 438), ("Wärmedämpfung", 441), "armor", per(500), 10, R,
  extra=[RATED, SLOTS, fits("armor-mod"), limit_and_wifi_dice("sneaking", "sneaking-past-heat-detection")])

# Core p.438 / GRW p.441.
g("helmet", ("Helmet", 438), ("Helm", 441), "helmets-and-shields", 100, 2, extra=["armor-bonus = 2", *HEADGEAR])
for id, en, de, avail, cost in [
    ("ballistic-shield", "Ballistic shield", "Ballistischer Schild", 12, 1200),
    ("riot-shield", "Riot shield", "Schutzschild", 10, 1500),
]:
    g(id, (en, 438), (de, 441), "helmets-and-shields", cost, avail, R,
      extra=["armor-bonus = 6", "capacity = 6", 'takes = ["protection"]', gen_weapons.SHIELDS[id]]
      + ([needs_wifi("recharging")] if id == "riot-shield" else []))

# Core p.448-449 / GRW p.453.
g("chemsuit", ("Chemsuit", 448), ("Chemoanzug", 453), "protective-gear", per(150), per(2),
  extra=[RATED, resists("resisting-contact-and-inhalation-toxins", TOXINS)])
g("gas-mask", ("Gas mask", 448), ("Gasmaske", 453), "protective-gear", 200, 
  extra=[feature("breathing-air"), needs_wifi("air-analysis")])
g("hazmat-suit", ("Hazmat suit", 449), ("Hazmat-Anzug", 453), "protective-gear", 3000, 8,
  extra=[feature("toxin-seal"), needs_wifi("surroundings-analysis")])
g("respirator", ("Respirator", 449), ("Atemschutzmaske", 453), "protective-gear", per(50),
  extra=[RATED, resists("resisting-inhalation-toxins", TOXINS)])

g("gas-mask-air-supply", ("Gas mask air supply", 449), ("Luftversorgung für Gasmasken", 453), "protective-gear", 40,
  extra=[feature("one-hour-air")])

# Core p.447 / GRW p.451.
RATED_4 = "ratings = [1, 4]"
g("key-or-combination-lock", ("Key or combination lock", 447), ("Zylinder- oder Kombinationsschloss", 451),
  "security-devices", per(10), per(1), extra=[RATED])
g("maglock", ("Maglock", 447), ("Magschloss", 451), "security-devices", per(100), per(1), extra=[RATED])
for id, en, de, avail, cost, extra in [
    ("maglock-reader", "Keypad or card reader", "Tastatur oder Kartenleser", 0, 50, []),
    ("anti-tamper-circuits", "Anti-tamper circuits", "Anti-Manipulations-System", per(1), per(250), [RATED_4]),
    ("maglock-biometric-reader", "Biometric reader", "Biometrischer Scanner", 4, 200, []),
]:
    g(id, (en, 447), (de, 451), "security-devices", cost, avail, extra=[*extra, fits_item("tool/maglock"), ADDS])
for id, en, de, avail, legality, cost, extra in [
    ("metal-restraints", "Metal restraints", "Metallhandschellen", 0, None, 20, []),
    ("plasteel-restraints", "Plasteel restraints", "Plasstahlhandschellen", 6, R, 50, [feature("cut-to-open")]),
    ("plastic-restraints", "Plastic restraints", "Plastikhandschellen", 0, None, 5, ["pack = 10"]),
    ("containment-manacles", "Containment manacles", "Cyberwareblocker", 6, R, 250, [feature("cyberweapon-blocker")]),
]:
    g(id, (en, 447), (de, 451), "security-devices", cost, avail, legality, extra=extra)

# Core p.447-448 / GRW p.451-452.
for id, en, de, page, de_page, avail, legality, cost, extra in [
    ("autopicker", "Autopicker", "Automatischer Dietrich", 447, 451, 8, R, per(500),
     [RATED, limit_and_wifi_dice("locksmith", "picking-mechanical-locks")]),
    ("cellular-glove-molder", "Cellular glove molder", "Gussform für Abdruckhandschuh", 447, 452, 12, F, per(500),
     [RATED_4, feature("fools-print-readers")]),
    ("crowbar", "Chisel or crowbar", "Brecheisen", 447, 452, 0, None, 20, [feature("double-strength-forcing")]),
    ("keycard-copier", "Keycard copier", "Magnetkarten-Kopierer", 447, 452, 8, F, per(600),
     [RATED, feature("copies-keycards")]),
    ("lockpick-set", "Lockpick set", "Dietrich-Set", 448, 452, 4, R, 250, []),
    ("maglock-passkey", "Maglock passkey", "Magschlossknacker", 448, 452, per(3), F, per(2000),
     [RATED_4, feature("fools-card-readers"), needs_wifi("higher-rating")]),
    ("miniwelder", "Miniwelder", "Mini-Schweißgerät", 448, 452, 2, None, 250, [feature("cuts-barriers")]),
    ("miniwelder-fuel", "Miniwelder fuel canister", "Treibstoffkanister für Mini-Schweißgerät", 448, 452, 2, None, 80, []),
    ("sequencer", "Sequencer", "Sequencer", 448, 452, per(3), F, per(250),
     [RATED, feature("defeats-keypads"), needs_wifi("higher-rating")]),
]:
    g(id, (en, page), (de, de_page), "burglary-tools", cost, avail, legality, extra=extra)
for id, en, de, avail, legality, cost, extra in [
    ("glue-solvent", "Glue solvent", "Kleber-Lösungsmittel", 2, None, 90, [feature("square-meter-solvent")]),
    ("glue-sprayer", "Glue sprayer", "Sprühkleber", 2, None, 150, [feature("square-meter-glue")]),
    ("thermite-burning-bar", "Thermite burning bar", "Thermit-Brennstab", 16, R, 500,
     [feature("burns-barriers"), needs_wifi("remote-activation")]),
]:
    g(id, (en, 448), (de, 452), "industrial-chemicals", cost, avail, legality, extra=extra)

# Core p.448-450 / GRW p.453-454. Climbing with gear: +2 dice (p.134 in both).
CLIMBING = 'effects = [{ dice = { pool = { skill = "skill/gymnastics" }, by = 2, when = "condition/climbing-with-gear" } }]'
FLASHLIGHT = [fits("weapon-accessory"), 'mounts = ["top", "under"]', "sold-alone = true"]
for id, en, de, page, avail, cost, extra in [
    ("climbing-gear", "Climbing gear", "Kletterausrüstung", 448, 0, 200, [CLIMBING]),
    ("diving-gear", "Diving gear", "Taucherausrüstung", 448, 6, 2000,
     [feature("breathing-air", "two-hours-air"),
      'effects = [{ dice = { pool = { test = "damage-resistance" }, by = 1, when = "condition/resisting-cold" } }]']),
    ("flashlight", "Flashlight", "Taschenlampe", 449, 0, 25, [feature("flashlight"), *FLASHLIGHT]),
    ("flashlight-low-light", "Flashlight, low-light", "Taschenlampe, Restlicht", 449, 0, 25,
     [feature("low-light-flashlight"), *FLASHLIGHT]),
    ("flashlight-infrared", "Flashlight, infrared", "Taschenlampe, Infrarot", 449, 0, 25,
     [feature("infrared-flashlight"), *FLASHLIGHT]),
    ("gecko-tape-gloves", "Gecko tape gloves", "Geckotape-Handschuhe", 449, 12, 250,
     [CLIMBING, needs_wifi("glove-release")]),
    ("light-stick", "Light stick", "Leuchtstab", 449, 0, 25, [feature("light-for-hours")]),
    ("magnesium-torch", "Magnesium torch", "Magnesiumfackel", 449, 0, 5, [feature("light-for-minutes")]),
    ("rappelling-gloves", "Rappelling gloves", "Kletterhandschuhe", 449, 0, 50, [feature("rope-grip")]),
    ("survival-kit", "Survival kit", "Survival-Kit", 449, 4, 200, [feature("survival-supplies")]),
]:
    g(id, (en, page), (de, 453), "survival-gear", cost, avail, extra=extra)
for id, en, de, avail, legality, cost, extra in [
    ("catalyst-stick", "Catalyst stick", "Katalysatorstab", 8, F, 120, [feature("dissolves-stealth-rope")]),
    ("microwire", "Microwire (100 m)", "Microwire (100 m)", 4, None, 50, [feature("carries-100-kg", "cuts-hands")]),
    ("myomeric-rope", "Myomeric rope (10 m)", "Myomerisches Seil (10 m)", 10, None, 200, [feature("moves-by-remote")]),
    ("standard-rope", "Standard rope (100 m)", "Standardseil (100 m)", 0, None, 50, [feature("carries-400-kg")]),
    ("stealth-rope", "Stealth rope (100 m)", "Camouflageseil (100 m)", 8, F, 85, [feature("carries-400-kg")]),
]:
    g(id, (en, 449), (de, 454), "survival-gear", cost, avail, legality, extra=extra)
# What of it is a weapon; the flare launcher has no printed ranges.
g("monofilament-chainsaw", ("Monofilament chainsaw", 448), ("Monofilamentkettensäge", 452), "other-melee", 500, 8,
  extra=[gen_weapons.attacks(gen_weapons.attack("exotic-melee-weapon", 3, "8P", -6, 1)),
         feature("double-damage-barriers")])
g("micro-flare-launcher", ("Micro flare launcher", 449), ("Mini-Signalraketenkanone", 453), "special-weapons", 175,
  extra=[gen_weapons.attacks(gen_weapons.attack("exotic-ranged-weapon", 3, "5P(fire)", -5, modes="SS", ammo="1ml",
                                                fires=gen_weapons.items("ammo/micro-flare")))])
g("micro-flare", ("Micro flare", 449), ("Mini-Signalrakete", 453), "ammunition", 25, extra=[feature("flare-light")])
g("grapple-gun", ("Grapple gun", 449), ("Enterhakenkanone", 454), "special-weapons", 500, 8, R,
  extra=[gen_weapons.attacks(gen_weapons.attack("exotic-ranged-weapon", 3, "7S", -2, modes="SS", ammo="1ml",
                                                ranges="light-crossbow")), feature("rope-winch")])

# Core p.450-451 / GRW p.454-455.
for id, en, de, avail, cost, extra in [
    ("biomonitor", "Biomonitor", "Vitalmonitor", 3, 300,
     [needs_wifi("biomonitor"), fits("biomonitor"), "sold-alone = true"]),
    ("disposable-syringe", "Disposable syringe", "Einweg-Spritze", 3, 10, [feature("holds-a-dose"), gen_toxins.doses("injection")]),
    ("medkit", "Medkit", "Medkit", per(1), per(250),
     [RATED, limit_and_wifi_dice("first-aid", "using-a-medkit"), needs_wifi("medkit")]),
    ("medkit-supplies", "Medkit supplies", "Medkit-Nachfüllpack", 0, 100, [feature("medkit-supplies")]),
]:
    g(id, (en, 450), (de, 454), "medical", cost, avail, extra=extra)
for id, en, de, avail, cost, extra in [
    ("antidote-patch", "Antidote patch", "Antidot-Patch", per(1), per(50),
     [RATED, resists("wearing-an-antidote-patch", TOXINS)]),
    ("chem-patch", "Chem patch", "Chem-Patch", 6, 200, [feature("holds-a-dose"), gen_toxins.ANY_DOSE]),
    ("stim-patch", "Stim patch", "Stim-Patch", per(2), per(25), [RATED, feature("stim-patch")]),
    ("tranq-patch", "Tranq patch", "Tranq-Patch", per(2), per(20), ["ratings = [1, 10]", feature("tranq-patch")]),
    ("trauma-patch", "Trauma patch", "Trauma-Patch", 6, 500, [feature("trauma-patch"), needs_wifi("trauma-patch")]),
]:
    g(id, (en, 451), (de, 455), "medical", cost, avail, extra=extra)
# Paid per year; the biomonitor comes with it.
for en, de, cost, more in [
    ("basic", "Standard", 5000, []),
    ("gold", "Gold", 25000, ["docwagon-gold"]),
    ("platinum", "Platin", 50000, ["docwagon-platinum"]),
    ("super-platinum", "Superplatin", 100000, ["docwagon-super-platinum"]),
]:
    g(f"docwagon-{en}", (f"DocWagon contract, {en} (1 year)", 450), (f"DocWagon-Vertrag, {de} (1 Jahr)", 455),
      "medical", cost, extra=[feature("biomonitor", "docwagon-team", *more)])

# Core p.443-446 / GRW p.447-450. The Rating of these devices is their Capacity.
def device(top, *kinds):
    """A device of Capacity 1 to `top`, which takes sensors like all audio and visual ones."""
    return [f"ratings = [1, {top}]", "capacity = { per-rating = 1 }", *holds(2, *kinds)]

def holds(sensor_max, *kinds):
    return [f"takes = [{', '.join(q(k) for k in (*kinds, 'sensor'))}]", f"sensor-max = {sensor_max}"]

def perceives(when, by):
    return limit_and_wifi_dice("perception", when, by)

WORN = "worn = true"
VISION, AUDIO = ["vision"], ["audio", "spatial-recognizer"]
MAGNIFICATION = 'includes = ["vision/magnification"]'
ROPE = feature("optical-rope")
for id, en, de, avail, legality, cost, extra in [
    ("binoculars", "Binoculars", "Fernglas", 0, None, per(50), [*device(3, *VISION), MAGNIFICATION]),
    ("optical-binoculars", "Binoculars, optical", "Fernglas, optisch", 0, None, 50, [MAGNIFICATION]),
    ("camera", "Camera", "Kamera", 0, None, per(100), device(6, *VISION, *AUDIO)),
    ("micro-camera", "Micro-camera", "Mikrokamera", 0, None, 100, ["capacity = 1", *holds(2, *VISION, *AUDIO)]),
    ("contacts", "Contacts", "Kontaktlinsen", 6, None, per(200), [WORN, *device(3, *VISION)]),
    ("glasses", "Glasses", "Brille", 0, None, per(100), [WORN, *device(4, *VISION)]),
    ("goggles", "Goggles", "Sichtgerät", 0, None, per(50), [WORN, *device(6, *VISION)]),
    ("monocle", "Monocle", "Monokel", 0, None, per(120), [WORN, *device(4, *VISION)]),
    # Core p.432 / GRW p.434 for what is built in.
    ("imaging-scope", "Imaging scope", "Zielfernrohr", 2, None, 300,
     ["capacity = 3", *holds(2, *VISION), 'includes = ["vision/micro-camera", "vision/magnification"]',
      fits("weapon-accessory"), 'mounts = ["top"]', "sold-alone = true", needs_wifi("shared-view")]),
    # Optical devices take no enhancements.
    ("endoscope", "Endoscope", "Endoskop", 8, None, 250, [ROPE]),
    ("mage-sight-goggles", "Mage sight goggles", "Mage-Sight-Brille", 12, R, 3000, [ROPE]),
    ("periscope", "Periscope", "Periskop", 3, None, 50, []),
]:
    g(id, (en, 444), (de, 448), "optics", cost, avail, legality, extra=extra)
RATED_3 = "ratings = [1, 3]"
for id, en, de, avail, legality, cost, extra in [
    ("low-light", "Low-light vision", "Restlichtverstärkung", 4, None, 500, ["slots = 1"]),
    ("flare-compensation", "Flare compensation", "Blitzkompensation", 1, None, 250, ["slots = 1"]),
    ("image-link", "Image link", "Bildverbindung", 0, None, 25, ["slots = 1"]),
    ("smartlink", "Smartlink", "Smartlink", 4, R, 2000, ["slots = 1", "smartlink = 1", needs_wifi("smartlink")]),
    ("thermographic", "Thermographic vision", "Infrarotsicht", 6, None, 500, ["slots = 1"]),
    ("enhancement", "Vision enhancement", "Sichtverbesserung", per(2), None, per(500),
     [RATED_3, SLOTS, perceives("noticing-by-sight", BY_RATING)]),
    ("magnification", "Vision magnification", "Sichtvergrößerung", 2, None, 250, ["slots = 1"]),
]:
    g(id, (en, 444), (de, 448), "optics", cost, avail, legality, extra=[*extra, fits("vision"), ADDS])

for id, en, de, avail, legality, cost, extra in [
    ("directional-mic", "Directional mic", "Richtmikrofon", 4, None, per(50), device(6, *AUDIO)),
    ("ear-buds", "Ear buds", "Ohrstöpsel", 0, None, per(50), [WORN, *device(3, *AUDIO)]),
    ("headphones", "Headphones", "Kopfhörer", 0, None, per(50), [WORN, *device(6, *AUDIO)]),
    # No spatial recognizer.
    ("laser-mic", "Laser mic", "Lasermikrofon", 6, R, per(100), device(6, "audio")),
    ("omnidirectional-mic", "Omni-directional mic", "Mikrofon", 0, None, per(50), device(6, *AUDIO)),
    ("enhancement", "Audio enhancement", "Audioverbesserung", per(2), None, per(500),
     [RATED_3, SLOTS, fits("audio"), ADDS, perceives("noticing-by-hearing", BY_RATING)]),
    ("select-sound-filter", "Select sound filter", "Selektiver Geräuschfilter", per(3), None, per(250),
     [RATED_3, SLOTS, fits("audio"), ADDS, feature("sound-recognition")]),
    ("spatial-recognizer", "Spatial recognizer", "Richtungsdetektor", 4, None, 1000,
     ["slots = 2", fits("spatial-recognizer"), ADDS, perceives("locating-a-sound", 2)]),
]:
    g(id, (en, 445), (de, 449), "audio", cost, avail, legality, extra=extra)

for id, en, de, top, sensor_max, cost in [
    ("handheld-housing", "Handheld housing", "Tragbares Gehäuse", 3, 3, 100),
    ("wall-mounted-housing", "Wall-mounted housing", "Wandmontiertes Gehäuse", 6, 4, 250),
]:
    g(id, (en, 446), (de, 450), "sensors", per(cost),
      extra=[f"ratings = [1, {top}]", "capacity = { per-rating = 1 }", *holds(sensor_max)])
SENSOR_RATED = "ratings = [2, 8]"
for id, en, de, functions, slots, avail, cost in [
    ("array", "Sensor array", "Sensorarray", 8, 6, 7, 1000),
    ("single", "Single sensor", "Einzelsensor", 1, 1, 5, 100),
]:
    g(id, (en, 446), (de, 450), "sensors", per(cost), avail,
      extra=[SENSOR_RATED, f"capacity = {functions}", 'takes = ["sensor-function"]', f"slots = {slots}",
             fits("sensor")] + ([feature("sensor-perception")] if id == "array" else []))
# (id, en, de, maximum range in meters, enhancements). A function that is a device
# too has the sensor's Rating as its Capacity (Core p.446, GRW p.450).
for id, en, de, reach, kinds in [
    ("atmosphere-sensor", "Atmosphere sensor", "Atmosphärensensor", None, []),
    ("camera", "Camera", "Kamera", None, [*VISION, *AUDIO]),
    ("cyberware-scanner", "Cyberware scanner", "Cyberwarescanner", 15, []),
    ("directional-mic", "Directional microphone", "Richtmikrofon", None, AUDIO),
    ("geiger-counter", "Geiger counter", "Geigerzähler", None, []),
    ("laser-mic", "Laser microphone", "Lasermikrofon", 100, ["audio"]),
    ("laser-range-finder", "Laser range finder", "Laser-Entfernungsmesser", 1000, []),
    ("mad-scanner", "MAD scanner", "MAD-Scanner", 5, []),
    ("motion-sensor", "Motion sensor", "Bewegungsmelder", 25, []),
    ("olfactory-scanner", "Olfactory scanner", "Geruchsscanner", None, []),
    ("omnidirectional-mic", "Omni-directional microphone", "Mikrofon", None, AUDIO),
    ("radio-signal-scanner", "Radio signal scanner", "Radiosignalscanner", 20, []),
    ("ultrasound", "Ultrasound", "Ultraschall", 50, []),
]:
    rated = [SENSOR_RATED, "host-rated = true", "capacity = { per-rating = 1 }",
             f"takes = [{', '.join(q(k) for k in kinds)}]"]
    g(id, (en, 446), (de, 450), "sensors", 0,
      extra=[*(rated if kinds else []), "slots = 1", fits("sensor-function")])

# Core p.451-454 / GRW p.455-459. `essence` in hundredths of a point.
def implant(id, en, de, page, category, essence, cost, avail=0, legality=None, extra=(), device=None):
    g(id, (en, page[0]), (de, page[1]), category, cost, avail, legality, device, [f"essence = {essence}", *extra])

def dice(pool, by, when=None, kind="dice"):
    pool = f"pool = {{ {pool} }}, " if pool else ""
    return f"{{ {kind} = {{ {pool}by = {by}" + (f", when = {q('condition/' + when)}" if when else "") + " } }"

def effects(*entries):
    return f"effects = [{', '.join(entries)}]"

def built_around(kind):
    return f"around = {q(kind)}"

def modification(kind, slots):
    """Of an implant that is also sold as a part."""
    return [f"slots = {slots}", fits(kind), "sold-alone = true"]

PERCEPTION, VEHICLE = 'skill = "skill/perception"', 'category = "vehicle"'
SIM = 'includes = ["device/sim-module"]'
for id, en, de, essence, avail, legality, cost, extra in [
    ("kink-bomb", "Cortex bomb, kink", "Cortexbombe, Spleenbombe", 0, 12, F, 10000, modification("cyberlimb", 1)),
    ("microbomb", "Cortex bomb, microbomb", "Cortexbombe, Mikrobombe", 0, 16, F, 25000, modification("cyberlimb", 2)),
    ("area-bomb", "Cortex bomb, area bomb", "Cortexbombe, Flächenbombe", 0, 20, F, 40000, modification("cyberlimb", 3)),
    # The deck and the commlink are bought as their parts, at their own price and availability.
    ("cyberdeck", "Cyberdeck", "Cyberdeck", 40, 5, R, 5000,
     [NEURAL_INTERFACE, built_around("cyberdeck"), *modification("cyberlimb", 4)]),
    ("commlink", "Commlink", "Kommlink", 20, 0, None, 2000,
     [NEURAL_INTERFACE, built_around("commlink"), SIM, *modification("cyberlimb", 2)]),
    ("datajack", "Datajack", "Datenbuchse", 10, 2, None, 1000,
     [NEURAL_INTERFACE, feature("retractable-data-cable", "data-storage"), needs_wifi("noise-reduction")]),
    ("olfactory-booster", "Olfactory booster", "Geruchsbooster", 20, per(3), None, per(4000),
     [RATED, effects(dice(PERCEPTION, BY_RATING, "noticing-by-smell"))]),
    # The erratum gives it Ratings.
    ("taste-booster", "Taste booster", "Geschmacksbooster", 20, per(3), None, per(3000),
     [RATED, effects(dice(PERCEPTION, BY_RATING, "noticing-by-taste"))]),
    # EN raises Handling and Speed only, DE every limit of the vehicle. The threshold stays at least 1.
    ("control-rig", "Control rig", "Riggerkontrolle", per(100), [5, 10, 15], R, [43000, 97000, 208000],
     ["ratings = [1, 3]", NEURAL_INTERFACE, SIM, feature("universal-data-connector", "retractable-data-cable"),
      effects(dice(VEHICLE, BY_RATING, "jumped-in"), dice(VEHICLE, BY_RATING, "jumped-in", "limit"),
              dice(VEHICLE, "{ per-level = -1 }", "jumped-in", "threshold"))]),
    ("simrig", "Simrig", "Simrig", 20, 12, R, 4000, []),
    ("skilljack", "Skilljack", "Talentbuchse", 10, per(2), None, per(1000),
     [RATED, 'skillsofts = "jack"', needs_wifi("skilljack")]),
    ("tooth-compartment", "Tooth compartment", "Zahnbehälter", 0, 8, None, 800, []),
    ("ultrasound-sensor", "Ultrasound sensor", "Ultraschallsensor", 25, 10, None, per(12000),
     [RATED, *modification("cyberlimb", 2)]),
    ("voice-modulator", "Voice modulator", "Stimmenmodulator", 20, per(3), F, per(5000),
     [RATED, effects(dice('skill = "skill/impersonation"', BY_RATING))]),
]:
    implant(id, en, de, (452, 457), "headware", essence, cost, avail, legality, extra)
implant("data-lock", "Data lock", "Datenschloss", (452, 457), "headware", 10, per(1000), per(2),
        extra=["ratings = [1, 12]"], device="rated")

def organ(id, en, de, page, category, costs, *extra):
    """Replaces the natural eyes or ears; its parts use Capacity instead of Essence."""
    implant(id, en, de, page, category, [20, 30, 40, 50], costs, [3, 6, 9, 12],
            extra=["ratings = [1, 4]", "capacity = { per-rating = 4 }", f"takes = [{q(category)}]", *extra])

EYES = (453, 458)
organ("cybereyes", "Cybereyes", "Cyberaugen", EYES, "eyeware", [4000, 6000, 10000, 14000],
      'includes = ["cyber/image-link"]', feature("built-in-camera"),
      # GRW p.458: all natural vision enhancements are lost.
      'replaces = ["quality/low-light-vision", "quality/thermographic-vision"]')
implant("image-link", "Image link", "Bildverbindung", EYES, "eyeware", 10, 1000, 4)
BY_SLOTS = "{ per-rating = 1 }"
for id, en, de, slots, avail, legality, cost, extra in [
    ("flare-compensation", "Flare compensation", "Blitzkompensation", 1, 4, None, 1000, []),
    ("low-light-vision", "Low-light vision", "Restlichtverstärkung", 2, 4, None, 1500, []),
    ("retinal-duplication", "Retinal duplication", "Retinaduplikat", 1, 16, F, per(20000), [RATED]),
    ("smartlink", "Smartlink", "Smartlink", 3, 8, R, 4000, ["smartlink = 2", needs_wifi("implanted-smartlink")]),
    ("thermographic-vision", "Thermographic vision", "Infrarotsicht", 2, 4, None, 1500, []),
    ("vision-enhancement", "Vision enhancement", "Sichtverbesserung", BY_SLOTS, per(3), None, per(4000),
     [RATED_3, perceives("noticing-by-sight", BY_RATING)]),
    ("vision-magnification", "Vision magnification", "Sichtvergrößerung", 2, 4, None, 2000, []),
]:
    implant(id, en, de, EYES, "eyeware", 20 if id == "smartlink" else 10, cost, avail, legality,
            [*extra, *modification("eyeware", slots)])
g("ocular-drone", ("Ocular drone", 453), ("Okulardrohne", 458), "eyeware", 6000, 6,
  extra=["slots = 6", fits("eyeware")])

EARS = (454, 459)
organ("cyberears", "Cyberears", "Cyberohren", EARS, "earware", [3000, 4500, 7500, 11000],
      'includes = ["cyber/sound-link"]')
implant("sound-link", "Sound link", "Audioverbindung", EARS, "earware", 10, 1000, 4)
for id, en, de, slots, avail, cost, extra in [
    ("audio-enhancement", "Audio enhancement", "Audioverbesserung", BY_SLOTS, per(3), per(4000),
     [RATED_3, perceives("noticing-by-hearing", BY_RATING)]),
    ("balance-augmenter", "Balance augmenter", "Balanceverstärker", 4, 8, 8000,
     [effects(dice(None, 1, "keeping-balance"))]),
    ("damper", "Damper", "Dämpfer", 1, 6, 2250, [effects(dice(None, 2, "resisting-sonic-attacks"))]),
    ("select-sound-filter", "Select sound filter", "Selektiver Geräuschfilter", BY_SLOTS, per(3), per(3500),
     [RATED, feature("sound-recognition")]),
    ("spatial-recognizer", "Spatial recognizer", "Richtungsdetektor", 2, 8, 4000,
     [perceives("locating-a-sound", 2)]),
]:
    implant(id, en, de, EARS, "earware", 10, cost, avail, extra=[*extra, *modification("earware", slots)])

# Core p.454-456 / GRW p.459-461. What goes into a body once names what can't be beside it
# (`excludes`); of what is incompatible both may be in, but only one works (`conflicts`).
def augments(by, *attributes):
    return [modify(f'{{ augmented = "{a}" }}', by) for a in attributes]

def modify(stat, by=BY_RATING):
    return f"{{ modify = {{ stat = {stat}, by = {by} }} }}"

def rated(top):
    return f"ratings = [1, {top}]"

FASTER = [*augments(BY_RATING, "reaction"), modify('"initiative-dice"')]
SOLE = "sole-boost = true"
ON_DEMAND = "on-demand = true"
NO_WOUNDS = modify('"no-wound-modifiers"', 1)
DAMAGE = 'test = "damage-resistance"'
ARMOR = modify('"armor"')
SKIN = 'replaces = ["quality/dermal-armor"]'  # GRW p.459, p.465: a troll's bone deposits.
BODY = (455, 460)
LACINGS = [("plastic", "plastic", "Kunststoff", 50, 8, 8000), ("aluminum", "aluminum", "Aluminium", 100, 12, 18000),
           ("titanium", "titanium", "Titan", 150, 16, 30000)]
PHYSICAL = modify('"unarmed-physical"', 1)
for by, (id, en, de, essence, avail, cost) in enumerate(LACINGS, 1):
    others = ", ".join(q("cyber/bone-lacing-" + x[0]) for x in LACINGS if x[0] != id)
    implant("bone-lacing-" + id, "Bone lacing, " + en, "Kompositknochen, " + de, BODY, "bodyware", essence, cost,
            avail, R, [f"excludes = [{others}]",
                       effects(dice(DAMAGE, by, "resisting-physical-damage"), modify('"armor"', by),
                               modify('"unarmed-damage"', by), PHYSICAL)])
for id, en, de, essence, avail, legality, cost, extra in [
    ("dermal-plating", "Dermal plating", "Dermalpanzerung", per(50), per(4), R, per(3000),
     [RATED, SKIN, effects(ARMOR)]),
    ("fingertip-compartment", "Fingertip compartment", "Fingerkuppenbehälter", 10, 4, None, 3000,
     [needs_wifi("quick-access"), *modification("cyberlimb", 1)]),
    ("grapple-gun", "Grapple gun", "Enterhakenkanone", 50, 8, None, 5000,
     modification("cyberlimb", 4)),
    ("internal-air-tank", "Internal air tank", "Interner Lufttank", 25, per(1), None, per(4500),
     [rated(3), feature("breathing-air"), needs_wifi("air-tank"), *modification("cyberlimb", 3)]),
    ("muscle-replacement", "Muscle replacement", "Kunstmuskeln", per(100), per(5), R, per(25000),
     [rated(4), effects(*augments(BY_RATING, "strength", "agility"))]),
    ("reaction-enhancers", "Reaction enhancers", "Reaktionsverbesserung", per(30), per(5), R, per(13000),
     [rated(3), 'wifi-with = "cyber/wired-reflexes"', effects(*augments(BY_RATING, "reaction"))]),
    ("skillwires", "Skillwires", "Talentleitungen", per(10), per(3), None, per(20000),
     [RATED, 'skillsofts = "wires"', needs_wifi("skillwires"), gen_toxins.addiction(None, 5, 2)]),
    ("smuggling-compartment", "Smuggling compartment", "Schmuggelbehälter", 20, 6, None, 7500,
     [needs_wifi("quick-access"), *modification("cyberlimb", 2)]),
    ("wired-reflexes", "Wired reflexes", "Reflexbooster", [200, 300, 500], [8, 12, 20], R, [39000, 149000, 217000],
     [rated(3), SOLE, 'wifi-with = "cyber/reaction-enhancers"', effects(*FASTER)]),
]:
    implant(id, en, de, BODY, "bodyware", essence, cost, avail, legality, extra)

# Core p.455-457 / GRW p.461-463. Strength and Agility 3, raised when it is made (`strength`,
# `agility` of the pick) and by the enhancements. "Hand/foot" is one row of the table, but a hand
# is on an arm and a foot on a leg. "Cyberarm" and "cyberleg" mean any part of one; torso and
# skull give a box each (rulings, user 2026-12-23). Sensors: Core p.446 / GRW p.450.
for id, (en, de), place, extent, essence, capacity, avail, cost in [
    ("full-arm", ("Full arm", "Ganzer Arm"), "arm", "full", 100, (15, 8), 4, (15000, 20000)),
    ("lower-arm", ("Lower arm", "Unterarm"), "arm", "partial", 45, (10, 5), 4, (10000, 12000)),
    ("hand", ("Hand", "Hand"), "arm", "end", 25, (4, 2), 2, (5000, 6000)),
    ("full-leg", ("Full leg", "Ganzes Bein"), "leg", "full", 100, (20, 10), 4, (15000, 20000)),
    ("lower-leg", ("Lower leg", "Unterschenkel"), "leg", "partial", 45, (12, 6), 4, (10000, 12000)),
    ("foot", ("Foot", "Fuß"), "leg", "end", 25, (4, 2), 2, (5000, 6000)),
    ("torso", ("Torso", "Torso"), "torso", "full", 150, (10, 5), 12, (20000, 25000)),
    ("skull", ("Skull", "Schädel"), "skull", "full", 75, (4, 2), 16, (10000, 15000)),
]:
    kinds = ["cyberlimb", *(["cyber" + place] if place in ("arm", "leg") else []), *(["cybergun"] if place != "skull" else [])]
    for look, en_look, de_look, room, price in zip(
            ("obvious", "synthetic"), ("obvious", "synthetic"), ("offensichtlich", "synthetisch"), capacity, cost):
        implant(f"{look}-{id}", f"{en}, {en_look}", f"{de}, {de_look}", (457, 462), "cyberlimbs", essence, price, avail,
                extra=[f"limb = {{ place = {q(place)}, extent = {q(extent)} }}", f"capacity = {room}", *holds(5, *kinds)])
for id, en, de, avail, legality, cost, extra in [
    ("agility", "agility", "Geschicklichkeit", per(3), R, per(6500), 'enhances = "agility"'),
    ("armor", "armor", "Panzerung", per(5), None, per(3000), effects(ARMOR)),
    ("strength", "strength", "Stärke", per(3), R, per(6500), 'enhances = "strength"'),
]:
    g("limb-" + id, ("Cyberlimb enhancement, " + en, 457), ("Cybergliedverstärkung, " + de, 463), "cyberlimbs",
      cost, avail, legality, extra=[rated(3), extra, f"slots = {BY_SLOTS}", fits("cyberlimb")])
for id, en, de, kind, slots, avail, legality, cost, extra in [
    ("cyberarm-gyromount", "Cyberarm gyromount", "Cyberarm-Gyrostabilisator", "cyberarm", 8, 12, F, 6000,
     [needs_wifi("quick-switch")]),
    ("holster", "Cyber holster", "Cyberholster", "cyberlimb", 5, 8, R, 2000,
     [needs_wifi("quick-draw")]),
    ("cyberarm-slide", "Cyberarm slide", "Cyber-Springarm", "cyberarm", 3, 12, R, 3000, []),
    ("large-smuggling-compartment", "Large smuggling compartment", "Großer Schmuggelbehälter", "cyberlimb",
     5, 6, None, 8000, [needs_wifi("quick-access")]),
    ("hydraulic-jacks", "Hydraulic jacks", "Sprunghydraulik", "cyberleg", BY_SLOTS, 9, None, per(2500),
     [RATED, "both-legs = true", feature("longer-jumps"),
      effects(dice('skill = "skill/gymnastics"', BY_RATING, "jumping-or-sprinting", "limit"),
              dice('skill = "skill/running"', BY_RATING, "jumping-or-sprinting", "limit")),
      "wifi-" + effects(dice(None, 1, "jumping-sprinting-or-lifting"))]),
]:
    g(id, (en, 457), (de, 463), "cyberlimbs", cost, avail, legality,
      extra=[*extra, f"slots = {slots}", fits(kind)])

# Core p.459-461 / GRW p.464-466.
def helps(when, *skills):
    """With skills, or with whatever test the situation is."""
    return effects(*(dice(f"skill = {q('skill/' + s)}", BY_RATING, when) for s in skills))

for id, en, de, essence, avail, legality, cost, extra in [
    ("adrenaline-pump", "Adrenaline pump", "Adrenalinpumpe", per(75), per(6), F, per(55000),
     [rated(3), ON_DEMAND, effects(*augments(BY_RATING, "strength", "agility", "reaction", "willpower"), NO_WOUNDS)]),
    ("bone-density-augmentation", "Bone density augmentation", "Knochenverstärkung", per(30), per(4), None, per(5000),
     [rated(4), effects(dice(DAMAGE, BY_RATING), modify('"unarmed-damage"', [0, 1, 2, 3]), PHYSICAL)]),
    # Beside no cyberware for the eyes: natural eyes are gone (GRW p.464).
    ("cats-eyes", "Cat's eyes", "Katzenaugen", 10, 4, None, 4000,
     ["excludes = [" + ", ".join(q(x[0]) for x in G if 'category = "eyeware"' in x[3] and "essence =" in x[3]) + "]",
      'effects = [{ grant = { quality = "quality/low-light-vision" } }]']),
    ("enhanced-articulation", "Enhanced articulation", "Hochleistungsgelenke", 30, 12, None, 24000,
     [effects(dice('skill = "skill/escape-artist"', 1), modify('{ limit = "physical" }', 1))]),
    ("muscle-augmentation", "Muscle augmentation", "Muskelverstärkung", per(20), per(5), R, per(31000),
     [rated(4), effects(*augments(BY_RATING, "strength"))]),
    ("muscle-toner", "Muscle toner", "Muskelstraffung", per(20), per(5), R, per(32000),
     [rated(4), effects(*augments(BY_RATING, "agility"))]),
    ("orthoskin", "Orthoskin", "Orthoskin", per(25), per(4), R, per(6000), [rated(4), SKIN, effects(ARMOR)]),
    ("pathogenic-defense", "Pathogenic defense", "Pathogenabwehr", per(10), per(2), None, per(4500),
     [RATED, effects(dice(None, BY_RATING, "resisting-pathogens"))]),
    ("platelet-factories", "Platelet factories", "Thrombozytenfabrik", 20, 12, None, 17000,
     [feature("less-physical-damage")]),
    ("skin-pocket", "Skin pocket", "Hauttasche", 10, 4, None, 12000, []),
    ("suprathyroid-gland", "Suprathyroid gland", "Hyperschilddrüse", 70, 20, R, 140000,
     [effects(*augments(1, "body", "agility", "reaction", "strength"), modify('"lifestyle-cost"', 25))]),
    ("symbiotes", "Symbiotes", "Symbionten", per(20), per(5), None, per(3500),
     [rated(4), effects(dice(None, BY_RATING, "recovering"), modify('"upkeep"', "{ per-level = 200 }"))]),
    ("synthacardium", "Synthacardium", "Synthacardium", per(10), per(4), None, per(30000),
     [rated(3), helps(None, "gymnastics", "running", "swimming")]),
    ("tailored-pheromones", "Tailored pheromones", "Maßgeschneiderte Pheromone", per(20), per(4), R, per(31000),
     [rated(3), helps("in-scent-range", "con", "impersonation", "performance", "etiquette", "leadership", "negotiation")
      .replace("effects = [", "effects = [" + modify('{ limit = "social" }') + ", ")]),
    ("toxin-extractor", "Toxin extractor", "Toxinextraktor", per(20), per(3), None, per(4800),
     [RATED, effects(dice(f"test = {q(TOXINS)}", BY_RATING))]),
    ("tracheal-filter", "Tracheal filter", "Luftröhrenfilter", per(10), per(3), None, per(4500),
     [RATED, effects(dice(f"test = {q(TOXINS)}", BY_RATING, "resisting-inhalation-toxins"))]),
]:
    implant(id, en, de, (459, 465), "bioware", essence, cost, avail, legality, extra)
for id, en, de, essence, avail, legality, cost, extra in [
    ("cerebral-booster", "Cerebral booster", "Zerebralbooster", per(20), per(6), None, per(31500),
     [rated(3), effects(*augments(BY_RATING, "logic"))]),
    ("damage-compensators", "Damage compensators", "Schadenskompensator", per(10), per(3), F, per(2000),
     [rated(12), effects(modify('"wound-boxes-shared"'))]),
    ("mnemonic-enhancer", "Mnemonic enhancer", "Mnemoverstärker", per(10), per(5), None, per(9000),
     [rated(3), effects(modify('{ limit = "mental" }'), dice('test = "memory"', BY_RATING),
                        *(f'{{ dice = {{ pool = {q(pool)}, by = {BY_RATING} }} }}' for pool in ("knowledge", "language")))]),
    ("pain-editor", "Pain editor", "Schmerzeditor", 30, 18, F, 48000,
     [ON_DEMAND, effects(*augments(1, "willpower"), *augments(-1, "intuition"), NO_WOUNDS,
                         dice(PERCEPTION, -4, "noticing-by-touch"))]),
    # +1 to the skill's Rating, counted as a die.
    ("reflex-recorder", "Reflex recorder", "Reflexrekorder", 10, 10, None, 14000,
     ['choice = "physical-skill"', effects(dice('skill = "chosen"', 1))]),
    ("sleep-regulator", "Sleep regulator", "Schlafregulator", 10, 6, None, 12000, []),
    ("synaptic-booster", "Synaptic booster", "Synapsenbeschleuniger", per(50), per(6), R, per(95000),
     [rated(3), SOLE, effects(*FASTER)]),
]:
    implant(id, en, de, (460, 466), "cultured-bioware", essence, cost, avail, legality, extra)

# Core p.318-320, p.461 / GRW p.317-319, p.467 with its errata. The Rating is the Force.
# The books name no highest Force, so it is the most a Rating can hold; creation has its own limits.
FORCE = "ratings = [1, 255]"
# Kind: ((en, de), avail, cost, Karma to bond), all times Force.
FOCI = {
    "enchanting": (("Enchanting", "Verzauberungsfokus"), 3, 5000, 3),
    "metamagic": (("Metamagic", "Metamagiefokus"), 3, 9000, 3),
    "power": (("Power", "Kraftfokus"), 4, 18000, 6),
    "qi": (("Qi", "Qi-Fokus"), 3, 3000, 2),
    "spell": (("Spell", "Zauberfokus"), 3, 4000, 2),
    "spirit": (("Spirit", "Geisterfokus"), 3, 4000, 2),
    "weapon": (("Weapon", "Waffenfokus"), 4, 7000, 3),
}
SPELLS, SPIRIT = 'choice = "spell-category"', 'choice = "spirit"'
def about_spells(skill):
    return f"{{ dice = {{ pool = {{ chosen-spells = {q('skill/' + skill)} }}, by = {BY_RATING} }} }}"
def spirits(skill):
    return [SPIRIT, effects(f'{{ dice = {{ pool = {{ spirit = {{ skill = {q('skill/' + skill)}, type = "chosen" }} }}, by = {BY_RATING} }} }}')]
for id, en, de, kind, extra in [
    ("alchemical", "Alchemical focus", "Alchemiefokus", "enchanting", [effects(dice('skill = "skill/alchemy"', BY_RATING))]),
    ("disenchanting", "Disenchanting focus", "Entzauberungsfokus", "enchanting",
     [effects(dice('skill = "skill/disenchanting"', BY_RATING, "touching-the-artifact"))]),
    ("centering", "Centering focus", "Zentrierungsfokus", "metamagic", [effects(*(dice(f'test = "{t}"', BY_RATING, "centering") for t in ("drain", "adept-drain")))]),
    ("flexible-signature", "Flexible signature focus", "Signaturschleier", "metamagic", []),
    ("masking", "Masking focus", "Maskierungsfokus", "metamagic", []),
    ("spell-shaping", "Spell shaping focus", "Formungsfokus", "metamagic", []),
    # EN raises Magic, DE adds dice to Sorcery, Conjuring, Enchanting and all tests with Magic; DE wins.
    ("power", "Power focus", "Kraftfokus", "power", [effects(dice('attribute = "magic"', BY_RATING))]),
    # The power in it sets its Force: 4 times the Power Points it costs, without a Way's discount
    # (ruling, user 2026-12-24). EN asks for less Force for a power the adept has, DE doesn't; DE wins.
    ("qi", "Qi focus", "Qi-Fokus", "qi", ['choice = "power"']),
    ("counterspelling", "Counterspelling focus", "Antimagiefokus", "spell",
     [SPELLS, effects(about_spells("counterspelling"), dice(None, BY_RATING, "resisting-spells-of-the-focus"))]),
    ("ritual-spellcasting", "Ritual spellcasting focus", "Ritualfokus", "spell",
     [SPELLS, effects(about_spells("ritual-spellcasting"), dice('skill = "skill/ritual-spellcasting"', BY_RATING, "rituals-without-a-spell"))]),
    ("spellcasting", "Spellcasting focus", "Zauberspruchfokus", "spell", [SPELLS, effects(about_spells("spellcasting"))]),
    ("sustaining", "Sustaining focus", "Zauberspeicher", "spell", [SPELLS]),
    # EN raises the limit of banishing, DE adds dice; DE wins.
    ("banishing", "Banishing focus", "Verbannungsfokus", "spirit", spirits("banishing")),
    ("binding", "Binding focus", "Bindungsfokus", "spirit", spirits("binding")),
    ("summoning", "Summoning focus", "Herbeirufungsfokus", "spirit", spirits("summoning")),
    # On top of the price of the weapon (ruling, user 2026-12-24). The weapon's own dice are in the code.
    ("weapon", "Weapon focus", "Waffenfokus", "weapon",
     [fits("weapon-focus"),
      effects(dice('skill = "skill/astral-combat"', BY_RATING, "with-the-weapon-focus"))]),
]:
    _, avail, cost, karma = FOCI[kind]
    g(id, (en, 461), (de, 467), "foci", per(cost), per(avail), R, extra=[FORCE, f"bonding = {karma}", *extra])
# What each one does, by its Force and what it is made for (Core p.319-320 / GRW p.318-319):
# (id, en, de). `{of}` is the name of the spells, spirits or power; German names one spirit, not several.
FOCUS_DOES = {f"focus/{x[0]}": x for x in [
    ("alchemical", "{dice} on Alchemy tests", "{dice} auf Alchemieproben"),
    ("disenchanting", "{dice} to disenchant an artifact the focus touches",
     "{dice}, um einen Gegenstand zu entzaubern, den der Fokus berührt"),
    ("centering", "Your initiate grade counts as {force} higher when you resist Drain with Centering",
     "Dein Initiatengrad zählt um {force} höher, wenn du Zentrierung beim Entzugswiderstand einsetzt"),
    ("flexible-signature", "Your initiate grade counts as {force} higher when you change your astral signature with Flexible Signature",
     "Dein Initiatengrad zählt um {force} höher, wenn du deine astrale Signatur mit Flexible Signatur veränderst"),
    ("masking", "{dice} against Assensing when you use Masking", "{dice} gegen Askennen, wenn du Maskierung einsetzt"),
    ("spell-shaping", "Your Magic counts as {force} higher for how far you can shape a spell",
     "Deine Magie zählt um {force} höher dafür, wie stark du einen Zauber formen kannst"),
    ("power", "{dice} on every test with Magic", "{dice} auf alle Proben mit Magie"),
    ("qi", "Gives you {of} while it is active", "Gibt dir {of}, solange er aktiv ist"),
    ("counterspelling", "{dice} to counter {of} and to resist them", "{dice}, um {of} zu bannen und ihnen zu widerstehen"),
    ("ritual-spellcasting", "{dice} on rituals with {of} and on rituals without a spell",
     "{dice} auf Rituale mit {of}n und auf Rituale ohne Zauberanteil"),
    ("spellcasting", "{dice} to cast {of}", "{dice}, um {of} zu wirken"),
    ("sustaining", "Keeps up one of your {of} cast through it, up to Force {force}, without the penalty; no ritual spells",
     "Erhält einen deiner {of}, den du durch ihn wirkst, bis Kraftstufe {force} ohne Malus aufrecht; keine Ritualzauber"),
    ("banishing", "{dice} to banish {of}", "{dice}, um einen {of} zu verbannen"),
    ("binding", "{dice} to bind {of}", "{dice}, um einen {of} zu binden"),
    ("summoning", "{dice} to summon {of}", "{dice}, um einen {of} herbeizurufen"),
    ("weapon", "{dice} on attacks with this weapon, in Astral Combat too", "{dice} auf Angriffe mit dieser Waffe, auch im Astralkampf"),
]}
for kind, ((en, de), avail, cost, _) in FOCI.items():
    g(f"{kind}-focus-formula", (f"{en} focus formula", 461), (f"Fokusformel, {de}", 467), "magical-goods",
      per(cost // 4), per(avail), R, extra=[FORCE])
for en, de, avail, cost in [
    ("Combat", "Kampfzauber", 8, 2000),
    ("Detection", "Wahrnehmungszauber", 4, 500),
    ("Health", "Heilzauber", 4, 500),
    ("Illusion", "Illusionszauber", 8, 1000),
    ("Manipulation", "Manipulationszauber", 8, 1500),
]:
    g(f"{en.lower()}-spell-formula", (f"{en} spell formula", 461), (f"Zauberformel, {de}", 467), "magical-goods",
      cost, avail, R, extra=[f'choice = {{ spell = "{en.lower()}" }}'])
g("magical-lodge-materials", ("Magical lodge materials", 461), ("Materialien für Magische Refugien", 467),
  "magical-goods", per(500), per(2), extra=[FORCE])
g("reagents", ("Reagents, per dram", 461), ("Reagenzien, pro Dram", 467), "magical-goods", 20)

gen_weapons.add(g, feature, needs_wifi)
gen_weapons.add_implants(g, implant, modification, feature, needs_wifi)
gen_vehicles.add(g, feature)
gen_toxins.add(g, feature)

# GRW p.459-466; each side lists the other. Wired reflexes and reaction enhancers do go
# together with the wireless of both on (`wifi-with`).
CONFLICTS = [
    ("cyber/dermal-plating", "bio/orthoskin"),
    ("cyber/muscle-replacement", "bio/muscle-augmentation"),
    ("cyber/muscle-replacement", "bio/muscle-toner"),
    ("cyber/skillwires", "bio/reflex-recorder"),
    # Of several only one works at a time (Core p.452 / GRW p.457).
    ("cyber/skilljack", "cyber/skilljack"),
    *(("bio/bone-density-augmentation", "cyber/bone-lacing-" + x[0]) for x in LACINGS),
    ("bio/synaptic-booster", "cyber/wired-reflexes"),
    ("bio/synaptic-booster", "cyber/reaction-enhancers"),
    *((a, b) for a in ("bio/synaptic-booster", "cyber/wired-reflexes", "cyber/reaction-enhancers")
      for b in ("bio/adrenaline-pump", "bio/suprathyroid-gland")),
]
for i, (id, en, de, toml) in enumerate(G):
    others = sorted({a if b == id else b for a, b in CONFLICTS if id in (a, b)})
    if others:
        G[i] = (id, en, de, toml.replace("\ncost = ", f"\nconflicts = [{', '.join(map(q, others))}]\ncost = ", 1))

ids, built_in = {x[0] for x in G}, {x[0] for x in FEATURES}
assert len(ids) == len(G) == 556, len(G)
assert len(built_in) == len(FEATURES), "a feature is there twice"
assert {*SAME_AS} <= built_in, SAME_AS
named = {*SAME_AS.values()} | {x for pair in CONFLICTS for x in pair}
for item in tomllib.loads("\n\n".join(x[3] for x in G))["gear"]:
    named |= {*item.get("includes", []), *item.get("excludes", [])}
    named |= {x for x in (item.get("needs"), item.get("wifi-with"), item.get("fits", {}).get("item")) if x}
    for way in item.get("weapons", []):
        named |= {*way.get("fires", {}).get("items", [])}
        assert way.get("usage", FEATURES[0][0]) in built_in, way["usage"]
assert named <= ids, f"unknown: {named - ids}"

HEAD = """# Gear (Core p.243-246, p.267, p.318-320, p.421-466 / GRW p.241-243, p.317-319, p.424-473).
# `cost` (nuyen) and `avail`: a number, `{ base, per-rating }`, or one value per rating.
# `rated-device`: the item's Rating is its Device Rating. `adds-avail`: the availability
# adds to that of the item it goes into. `pack`: how many the price buys. `includes`: what
# is built in, at no extra price or availability; `features`: built in and not sold by itself.
# `suggestions`: usual details, any other is allowed too. `takes`: the kinds of parts that
# go in, up to `capacity`; a part uses `slots` of it. `armor`: only the highest worn counts,
# `armor-bonus` adds to it. `effects`: while worn, `per-level` goes by the Rating.
# `worn`: put on and taken off for what its parts do.
# `sensor-max`: the highest Rating of a sensor in it. `host-rated`: always at the Rating of
# what it goes into. `essence`: what an implant costs as Standard, in hundredths of a point; as a
# part of cybereyes, cyberears or a cyberlimb it uses `slots` instead. `around`: the one part it
# has to have.
# The commlink or deck in an implant keeps its price at any grade (ruling, user 2026-12-23).
# `replaces`: the natural abilities (granted qualities) lost to it. `excludes`: never in the same
# body. `conflicts`: both may be in, but only one works (ruling, user 2026-12-23), so they can
# be switched off. `on-demand`: switched on for a while only. `sole-boost`: raises Reaction or
# Initiative only without an adept power doing so. `wifi-effects`: as `effects`, only with its
# WiFi on; `wifi-features`: what else that does. `wifi-with`: the two only work together with the
# WiFi of both on, and may then add more than +4 to an attribute. `limb`: where a cyberlimb
# goes and how much of it there is; `enhances`: the attribute of its limb the Rating adds to. `both-legs`: works only with one of
# the same Rating in the other leg. `skillsofts`: what the implant does for skillsofts.
# `weapons`: the ways to attack with it; `recoil` in them without and with the stock or tripod it
# comes with. `mounts`: those of a weapon, or those an accessory can go on, using up one; what is built
# in needs none. `two-handed`: a weapon held in both hands; absent = in one. `aim`: added to the Accuracy, only the highest counts; `recoil`: the Recoil
# Compensation an accessory gives. `host-priced`: costs as much as what it goes into. `load`: what
# ammunition does to the damage; `classes`: it is for weapons of one of them, named when bought.
# `bonding`: Karma to bond a focus, times its Force, which is its Rating; it works only then.
# `fires`: the ammunition of a weapon; `range`: where its ranges end, in meters or times Strength.
# `vehicle`: its values, `handling` and `speed` on and off the road; without `seats` it is a drone.
# `mounts` in it: the weapon mounts it is sold with, `mount-body`: more Body when counting how many
# fit; `mount-size`: the largest weapon they take, `manual-mounts`: those it is sold with work by hand
# too. `autosoft`: what test of a vehicle it is for; `targeting`: the Rating of the Targeting
# autosoft it is sold with. `toxin`: `penetration` is like AP, `speed` in Combat Turns unless it says `minutes`, `damage`: does its
# Power as damage; `vectors`: how it gets into a body; `doses`: holds one of a substance with any of these
# vectors, `dose-avail`: whose availability adds to its own. `weapon-mount`: the kind of mount a modification is; `size`: how large a weapon for one is.
# `neural-interface`: connects the brain to devices, for VR. `used-up`: gone once used.
# `drug`: `duration`: `hours` less Body, `tens-of-minutes` = 10 × 1D6 minutes; `effects` last that long, `afterwards`
# as long again; `crash`: unresisted Stun damage in between. `addiction`: how hard it is to give up,
# without `kind` where the books print none."""
assert not UNUSED_CONCEALABILITY, UNUSED_CONCEALABILITY
assert not UNUSED_USED_UP, UNUSED_USED_UP
write("data/gear.toml", "\n\n".join([HEAD] + [x[3] for x in G]) + "\n")
write("data/lang/en/gear.toml", texts(G, 1, "sr5", {"identity/fake-license": LICENSES}, does=FOCUS_DOES))
write("data/lang/de/gear.toml", texts(G, 2, "sr5-de", {"identity/fake-license": LICENSES}, does=FOCUS_DOES))
HEAD = """# What gear has built in; the wording is in the texts.
# `same-as`: the item that is the same thing, so it doesn't go in again."""
entries = [f"[[gear-feature]]\nid = {q(x[0])}" + (f"\nsame-as = {q(SAME_AS[x[0]])}" if x[0] in SAME_AS else "")
           for x in FEATURES]
write("data/gear-features.toml", "\n\n".join([HEAD] + entries) + "\n")
write("data/lang/en/gear-features.toml", texts(FEATURES, 1, "sr5"))
write("data/lang/de/gear-features.toml", texts(FEATURES, 2, "sr5-de"))
print(len(G), "items,", len(FEATURES), "features")
