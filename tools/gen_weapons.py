# The weapons, their accessories and ammunition of gen_gear.py, which calls `add` and `add_implants`.
# Pages: Core p.421-436, shields p.438, implants p.458 / GRW p.424-439, shields p.441, implants p.463-464.
# EN/DE differences (DE wins): Steyr TMP Accuracy with its laser sight EN 4; Krime Cannon RC EN (1);
# Ruger 101 "100" in the EN table; Ingram Smartgun X RC EN 2 (DE erratum adds the stock); DMSO gel
# packs only in DE; shuriken and throwing knives one entry in EN; the internal smartgun
# system EN "(Weapon Cost) x 2" in all, DE the weapon's price once more.
# DE errata: the periscope takes no vision enhancements.
# Built-in accessories use no mount (Core p.417 / GRW p.419).
# Not here yet: ranges, the chemicals in gas grenades, darts and gel packs, the autosofts of the
# smart firing platform.
from gen_common import fits, fits_item, per, q
from gen_toxins import ANY_DOSE, doses

R, F = "restricted", "forbidden"

FEATURES = [
    ("grenade-launcher", ("Grenade launcher", 428), ("Granatwerfer", 431)),
    ("melee-contacts", ("Melee contacts", 424), ("Nahkampfkontakte", 427)),
    ("heavy-pistol-ammo", ("With heavy pistol ammo", 426), ("Mit Munition für Schwere Pistolen", 428)),
    ("short-barreled", ("Short-barreled version", 429), ("Kurzläufige Version", 432)),
    ("folding-stock", ("Folding stock", 427), ("Ausklappbare Schulterstütze", 430)),
    ("detachable-stock", ("Detachable stock", 425), ("Abnehmbare Schulterstütze", 428)),
    ("retractable-stock", ("Retractable stock", 427), ("Ausziehbare Schulterstütze", 430)),
    ("fixed-stock", ("Rigid stock", 428), ("Feste Schulterstütze", 431)),
    ("flashlight", ("Flashlight: darkness counts one step less", 427),
     ("Lampe: Dunkelheit zählt eine Stufe weniger", 430)),
    ("survival-tools", ("GPS, mini-multitool, micro-lighter, hidden compartment, glowing blade", 422),
     ("GPS, Mini-Multitool, Mikrofeuerzeug, verborgenes Fach, leuchtende Klinge", 424)),
    ("flechettes-only", ("Fires flechettes only, counted in already", 425),
     ("Verschießt nur Flechettemunition, schon eingerechnet", 427)),
    ("hard-to-detect", ("MAD scanners find it at -2 dice", 425), ("MAD-Scanner entdecken sie mit -2 Würfeln", 427)),
    ("both-barrels", ("Both barrels together as a short burst", 425), ("Beide Läufe zugleich als kurze Salve", 428)),
    ("sensitive-rifle", ("Loses Accuracy in a fight on the move; fits a briefcase when taken apart", 428),
     ("Verliert im Gefecht in Bewegung Präzision; passt zerlegt in einen Aktenkoffer", 431)),
    ("troll-modification", ("Made for trolls", 430), ("Trollmodifikation", 433)),
    ("ten-charges", ("Ten charges", 422), ("Zehn Ladungen", 425)),
    ("pain-beam", ("Works like a toxin of Power 8, resisted with Body + Willpower", 429),
     ("Wirkt wie ein Toxin mit Kraft 8, Widerstand mit Konstitution + Willenskraft", 432)),
    ("strobe", ("Attacks towards it at -4 dice, less with flare compensation", 434),
     ("Angriffe in seine Richtung mit -4 Würfeln, weniger mit Blitzkompensation", 437)),
    ("smoke-screen", ("Hinders sight for about 4 Combat Turns", 435), ("Behindert die Sicht für etwa 4 Kampfrunden", 438)),
    ("thermal-smoke-screen", ("Hinders thermographic vision for about 4 Combat Turns", 435),
     ("Behindert Infrarotsicht für etwa 4 Kampfrunden", 437)),
    ("gas-cloud", ("Spreads a chemical for about 4 Combat Turns", 434), ("Verteilt eine Chemikalie für etwa 4 Kampfrunden", 437)),
    ("armor-piercing-vehicles", ("AP -10 against vehicles and barriers", 435), ("DK -10 gegen Fahrzeuge und Barrieren", 438)),
    ("explosive-damage", ("DV Rating x square root of the kilograms, AP -2, -2 per meter", 436),
     ("Schaden Stufe x Wurzel der Kilogramm, DK -2, -2 pro Meter", 438)),
    ("less-scatter", ("Scatter -2 m per hit instead of -1 m with the wireless link", 431),
     ("Abweichung -2 m statt -1 m pro Erfolg mit dem WiFi-Zünder", 434)),
    ("around-corners", ("Shooting around corners at -2 dice instead of -3", 432),
     ("Schießen um Ecken mit -2 statt -3 Würfeln", 434)),
    ("quieter", ("Perception tests to notice the shots at -4 dice", 432),
     ("Wahrnehmungsproben auf die Schüsse mit -4 Würfeln", 435)),
    ("much-quieter", ("Perception tests to notice the shots at -5 dice", 425),
     ("Wahrnehmungsproben auf die Schüsse mit -5 Würfeln", 428)),
    ("fast-reload", ("Reloads the whole cylinder with a Complex Action", 433),
     ("Lädt die ganze Trommel mit einer Komplexen Handlung", 435)),
    ("easier-quick-draw", ("Quick draw threshold -1", 432), ("Schwellenwert für Schnellziehen -1", 435)),
    ("arm-slide", ("Quick draw threshold 2, Concealability -1", 432), ("Schwellenwert für Schnellziehen 2, Tarnmodifikator -1", 436)),
    ("better-concealed", ("Concealability -1", 431), ("Tarnmodifikator -1", 436)),
    ("robotic-tripod", ("Fires a smartgun by itself", 433),
     ("Feuert eine Smartgun selbst ab", 435)),
    ("steadies-movement", ("Offsets movement modifiers too, 6 points in all", 432),
     ("Gleicht auch Bewegungsmodifikatoren aus, insgesamt 6 Punkte", 434)),
    ("rounds-dose", ("Each holds a dose, sold separately", 433), ("Jeweils eine Dosis, separat verkauft", 436)),
    ("misfires", ("Destroys the weapon on a critical glitch", 433), ("Zerstört bei einem Kritischen Patzer die Waffe", 436)),
    ("knocks-down", ("Physical limit -2 against knockdown", 433), ("Körperliches Limit -2 gegen Niederschlag", 436)),
    ("double-recoil", ("Recoil beyond the compensation counts double", 430),
     ("Rückstoß über die Kompensation hinaus zählt doppelt", 433)),
    ("tracer-aim", ("Accuracy +1 with more than one bullet, not with a smartgun; full-auto weapons only", 434),
     ("Präzision +1 ab zwei Kugeln, nicht mit Smartgun; nur für vollautomatische Waffen", 437)),
]
WIFI = [
    ("local-maps", ("Shows local maps and your position, makes calls", 422),
     ("Zeigt Karten und die eigene Position, telefoniert", 424)),
    ("safe-whip", ("Accuracy +2; no entangling on a glitch", 423), ("Präzision +2; verfängt sich nicht bei einem Patzer", 426)),
    ("throwing", ("With a smartlink +1 die per throw before at the same target this turn", 424),
     ("Mit Smartlink +1 Würfel pro vorherigem Wurf auf dasselbe Ziel in der Kampfrunde", 427)),
    ("firearm", ("Shows the ammo; with a DNI, ejecting a clip and changing the mode are Free Actions", 424),
     ("Zeigt die Munition; mit DNI sind Streifen Auswerfen und Moduswechsel Freie Handlungen", 427)),
    ("target-health", ("A hit tells the target's health", 424), ("Ein Treffer verrät den Gesundheitszustand des Ziels", 427)),
    ("color", ("Changes its color with a Simple Action", 425), ("Farbwechsel mit einer Einfachen Handlung", 427)),
    ("dart-report", ("The dart reports whether it injected", 430), ("Der Pfeil meldet, ob er injiziert hat", 433)),
    ("detonation", ("The wireless link detonates it even without a DNI", 434),
     ("WiFi-Zünder auch ohne DNI", 437)),
    ("required", ("Works only with it, on the launcher and what it fires", 431),
     ("Funktioniert nur damit, bei Werfer und Geschoss", 434)),
    ("quick-folding", ("Folding it is a Free Action", 431), ("Auf- oder Zusammenklappen ist eine Freie Handlung", 436)),
    ("tripod", ("Folding and removing it are Free Actions", 433),
     ("Auf- oder Zusammenklappen und Abmontieren sind Freie Handlungen", 434)),
    ("quick-release", ("Leaving the harness is a Free Action", 432), ("Das Geschirr Ablegen ist eine Freie Handlung", 434)),
    ("laser", ("+1 die on attacks, not with a smartlink; switching it is a Free Action", 432),
     ("+1 Würfel auf Angriffe, nicht mit Smartlink; Schalten ist eine Freie Handlung", 434)),
    ("smartgun", ("With a smartlink +1 die on attacks, +2 with an implanted one", 433),
     ("Mit Smartlink +1 Würfel auf Angriffe, +2 mit einem implantierten", 436)),
    ("concealment", ("Another -1 to Concealability", 431), ("Tarnmodifikator noch einmal -1", 436)),
    ("remote-fire", ("Fires by remote control", 433), ("Lässt sich ferngesteuert abfeuern", 435)),
    ("spares-friends", ("Halves its penalty for chosen characters", 434),
     ("Halber Malus für ausgewählte Charaktere", 437)),
    ("detonator", ("Setting the timer is a Simple Action, detonating a Free Action", 436),
     ("Timer Programmieren ist eine Einfache, Zünden eine Freie Handlung", 439)),
]

MODES = {"SS": "single-shot", "SA": "semi-automatic", "BF": "burst-fire", "FA": "full-auto"}
FEEDS = {"b": "break-action", "c": "clip", "d": "drum", "ml": "muzzle-loader", "m": "internal",
         "cy": "cylinder", "belt": "belt"}
SPECIAL = {"(e)": "electricity", "(f)": "flechette", "(fire)": "fire"}

def listing(key, values):
    return f"{key} = [{', '.join(q(v) for v in values)}]"

def damage(code):
    """`STR+3P`, `R+2P`, `9S(e)` as in the tables."""
    special = next((s for s in SPECIAL if code.endswith(s)), "")
    code = code.removesuffix(special)
    base, _, value = code.rpartition("+")
    fields = [f"value = {int(value[:-1])}"]
    if base:
        fields.append(f"plus = {q({'STR': 'strength', 'R': 'rating'}[base])}")
    if value[-1] == "S":
        fields.append("stun = true")
    if special:
        fields.append(f"special = {q(SPECIAL[special])}")
    return f"damage = {{ {', '.join(fields)} }}"

def attack(skill, accuracy=None, dv=None, ap=0, reach=0, modes=None, rc=(0, 0), ammo=None, usage=None, special=(), more=(),
           ranges=None, fires=None):
    fields = []
    if usage:
        fields.append(f"usage = {q('feature/' + usage)}")
    fields.append(f"skill = {q('skill/' + skill)}")
    if special:
        fields.append(listing("specializations", special))
    if accuracy:
        fields.append(f"accuracy = {q(accuracy) if isinstance(accuracy, str) else accuracy}")
    if dv:
        fields.append(damage(dv))
    if ap:
        fields.append(f"ap = {ap}")
    if reach:
        fields.append(f"reach = {reach}")
    if modes:
        fields.append(listing("modes", [MODES[m] for m in modes.split("/")]))
    if any(rc):
        fields.append(f"recoil = [{rc[0]}, {rc[1]}]")
    if ammo:
        kinds = [(a.rstrip("abcdefghijklmnopqrstuvwxyz"), a.lstrip("0123456789")) for a in ammo.split("/")]
        kinds = ", ".join(f"{{ rounds = {n}, feed = {q(FEEDS[f])} }}" for n, f in kinds)
        fields.append(f"ammo = [{kinds}]")
    if ranges:
        fields.append(f"range = {RANGES[ranges]}")
    if ranges == "shotguns":
        fields.append(f"flechette-range = {RANGES['flechettes']}")
    if fires:
        fields.append(f"fires = {fires}")
    return f"{{ {', '.join([*fields, *more])} }}"

# Where short, medium, long and extreme range end (Core p.185 / GRW p.185). The books print 45-60 m for
# the extreme range of flechettes, where long range ends at 45 already.
def up_to(*meters, start=0):
    start = f"from = {start}, " if start else ""
    return f"{{ {start}to = [{', '.join(map(str, meters))}] }}"

def times_strength(*factors):
    return f"{{ to = [{', '.join(map(str, factors))}], times-strength = true }}"

RANGES = {
    "tasers": up_to(5, 10, 15, 20),
    "hold-outs": up_to(5, 15, 30, 50),
    "light-pistols": up_to(5, 15, 30, 50),
    "heavy-pistols": up_to(5, 20, 40, 60),
    "machine-pistols": up_to(5, 15, 30, 50),
    "submachine-guns": up_to(10, 40, 80, 150),
    "assault-rifles": up_to(25, 150, 350, 550),
    "flechettes": up_to(15, 30, 45, 60),
    "shotguns": up_to(10, 40, 80, 150),
    "sniper-rifles": up_to(50, 350, 800, 1500),
    "light-machine-guns": up_to(25, 200, 400, 800),
    "machine-guns": up_to(40, 250, 750, 1200),
    "assault-cannons": up_to(50, 300, 750, 1500),
    "grenade-launchers": up_to(50, 100, 150, 500, start=5),
    "missile-launchers": up_to(70, 150, 450, 1500, start=20),
    "bows": times_strength(1, 10, 30, 60),
    "light-crossbow": up_to(6, 24, 60, 120),
    "medium-crossbow": up_to(9, 36, 90, 150),
    "heavy-crossbow": up_to(15, 45, 120, 180),
    "throwing-knife": times_strength(1, 2, 3, 5),
    "shuriken": times_strength(1, 2, 5, 7),
    "grenades": times_strength(2, 4, 6, 10),
}

def items(*ids):
    return f"{{ {listing('items', ids)} }}"

def of_class(category):
    return f"{{ class = {q(category)} }}"

# Mini-grenades cost and do the same as the thrown ones.
GRENADES = items("explosive/flash-bang", "explosive/fragmentation-grenade", "explosive/high-explosive-grenade", "explosive/gas-grenade", "explosive/smoke-grenade",
                 "explosive/thermal-smoke-grenade")
# Launchers for either fire both (Core p.431 / GRW p.434).
ROCKETS = items(*[f"explosive/{kind}-{what}" for kind in ("anti-vehicle", "fragmentation", "high-explosive")
                  for what in ("rocket", "missile")])
CANNON = ("assault-cannons", items("ammo/assault-cannon-rounds"))
GRENADE_LAUNCHER, MISSILE_LAUNCHER = ("grenade-launchers", GRENADES), ("missile-launchers", ROCKETS)

def attacks(*ways):
    return f"weapons = [{', '.join(ways)}]"

SHIELDS = {
    "ballistic-shield": attacks(attack("exotic-melee-weapon", 4, "STR+2S")),
    "riot-shield": attacks(attack("exotic-melee-weapon", 4, "9S(e)", -5)),
}

# The books call only the combat axe and the katana two-handed; for the others both hands are a
# default the player can change (ruling, user 2026-12-24).
ALWAYS_BOTH, USUALLY_BOTH = 'two-handed = "always"', 'two-handed = "usually"'
# The specializations that cover them (Core p.130-132 / GRW p.130-132); no listed one names a pole arm,
# a plain club, knucks, shock gloves or snap-blades.
MELEE_SPECIAL = {"combat-axe": ["axes"], "combat-knife": ["knives"], "knife": ["knives"], "survival-knife": ["knives"],
                 "katana": ["swords"], "sword": ["swords"], "extendable-baton": ["batons"], "stun-baton": ["batons"],
                 "sap": ["saps"], "staff": ["staves"], "telescoping-staff": ["staves"]}
# By class; the other pistols are revolvers or semi-automatics. Where the books don't say (ruling,
# user 2026-12-24): hold-outs only holdouts, dart pistol and Super Squirt semi-automatics, throwing
# knives and shuriken both blades and aerodynamic, grenades non-aerodynamic, the dart rifle none.
CLASS_SPECIAL = {"tasers": "tasers", "hold-outs": "holdouts", "machine-pistols": "machine-pistols",
                 "submachine-guns": "submachine-guns", "assault-rifles": "assault-rifles",
                 "sniper-rifles": "sniper-rifles", "shotguns": "shotguns", "machine-guns": "machine-guns"}
SPECIAL_OF = {"ares-antioch-2": "grenade-launchers", "armtech-mgl-12": "grenade-launchers",
              "aztechnology-striker": "rocket-launchers", "onotari-interceptor": "guided-missiles",
              "krime-cannon": "assault-cannons", "panther-xxl": "assault-cannons"}

# By concealability (Core p.420 / GRW p.422): what decides which weapon mounts take it. Sport rifles
# are no larger than assault rifles. The flare launcher and the grapple gun have no printed size.
SIZE_OF = {"remington-950": "rifle", "ruger-101": "rifle", "ares-s-iii-super-squirt": "pistol",
           "parashield-dart-pistol": "pistol"}
PISTOLS = ("tasers", "hold-outs", "light-pistols", "heavy-pistols", "machine-pistols")

def size(id, category):
    kind = "pistol" if category in PISTOLS else "heavy" if category in ("sniper-rifles", *HEAVY) else "rifle"
    return f"size = {q(SIZE_OF.get(id, kind))}"

def firearm_special(id, category, skill, ammo):
    pistol = "revolvers" if "cy" in (ammo or "") else "semi-automatics"
    name = SPECIAL_OF.get(id) or CLASS_SPECIAL.get(category) or (pistol if skill == "pistols" else None)
    return [name] if name else []

# (ranges, what it fires) other than those of the class, Core p.429-431 / GRW p.432-434. The dart rifle has
# those of assault rifles in GRW, of sporting rifles in Core, whose table has none.
FIRES = {
    "ares-s-iii-super-squirt": ("light-pistols", items("ammo/dmso-gel-packs")),
    "fichetti-pain-inducer": ("submachine-guns", None),
    "parashield-dart-pistol": ("heavy-pistols", items("ammo/injection-darts")),
    "parashield-dart-rifle": ("assault-rifles", items("ammo/injection-darts")),
    "ingram-valiant": ("light-machine-guns", of_class("machine-guns")),
    "ares-antioch-2": GRENADE_LAUNCHER, "armtech-mgl-12": GRENADE_LAUNCHER,
    "aztechnology-striker": MISSILE_LAUNCHER, "onotari-interceptor": MISSILE_LAUNCHER,
    "krime-cannon": CANNON, "panther-xxl": CANNON,
}

def shoots(id, category):
    """What `attack` gets for a firearm."""
    usual = (category, items("ammo/taser-darts") if category == "tasers" else of_class(category))
    ranges, fires = FIRES.get(id, usual)
    return {"ranges": ranges, "fires": fires}

MELEE_HANDS = {"combat-axe": [ALWAYS_BOTH], "katana": [ALWAYS_BOTH], "pole-arm": [USUALLY_BOTH],
               "staff": [USUALLY_BOTH], "telescoping-staff": [USUALLY_BOTH]}

TOP_BARREL, ALL_MOUNTS, TOP_UNDER = ("top", "barrel"), ("top", "barrel", "under"), ("top", "under")
HEAVY = ("machine-guns", "cannons-and-launchers")
# category: (skill, mounts, EN page, DE page).
CLASSES = {
    "tasers": ("pistols", ("top",), 425, 427),
    "hold-outs": ("pistols", (), 425, 427),
    "light-pistols": ("pistols", TOP_BARREL, 426, 428),
    "heavy-pistols": ("pistols", TOP_BARREL, 426, 428),
    "machine-pistols": ("automatics", TOP_BARREL, 427, 429),
    "submachine-guns": ("automatics", TOP_BARREL, 427, 429),
    "assault-rifles": ("automatics", ALL_MOUNTS, 428, 430),
    "sniper-rifles": ("longarms", ALL_MOUNTS, 428, 430),
    "shotguns": ("longarms", ALL_MOUNTS, 429, 432),
    "special-weapons": (None, TOP_UNDER, 429, 432),
    "machine-guns": ("heavy-weapons", ALL_MOUNTS, 430, 433),
    "cannons-and-launchers": ("heavy-weapons", TOP_UNDER, 431, 434),
}
SMART, LASER, VENT, PAD, SCOPE, QUIET = (
    "accessory/smartgun-system-internal", "accessory/laser-sight", "accessory/gas-vent-system", "accessory/shock-pad", "vision/imaging-scope", "accessory/silencer")
# (class, name, DE name, Accuracy, damage, AP, modes, RC, ammo, avail, legality, cost, includes, features, WiFi).
FIREARMS = [
    ("tasers", "Defiance EX Shocker", "Defiance EX-Shocker", 4, "9S(e)", -5, "SS", (0, 0), "4m", 0, None, 250, [], [], ["target-health"]),
    ("tasers", "Yamaha Pulsar", None, 5, "7S(e)", -5, "SA", (0, 0), "4m", 0, None, 180, [], [], ["target-health"]),
    ("hold-outs", "Fichetti Tiffani Needler", None, 5, "8P(f)", 5, "SA", (0, 0), "4c", 5, R, 1000, [], ["flechettes-only"], ["color"]),
    ("hold-outs", "Streetline Special", None, 4, "6P", 0, "SA", (0, 0), "6c", 4, R, 120, [], ["hard-to-detect"], []),
    ("hold-outs", "Walther Palm Pistol", None, 4, "7P", 0, "SS/BF", (0, 0), "2b", 4, R, 180, [], ["both-barrels"], []),
    ("light-pistols", "Ares Light Fire 70", None, 7, "6P", 0, "SA", (0, 0), "16c", 3, R, 200, [], [], []),
    ("light-pistols", "Ares Light Fire 75", None, 6, "6P", 0, "SA", (0, 0), "16c", 6, F, 1250, [SMART, "accessory/light-fire-silencer"], [], []),
    ("light-pistols", "Beretta 201T", None, 6, "6P", 0, "SA/BF", (0, 1), "21c", 7, R, 210, [], ["detachable-stock"], []),
    ("light-pistols", "Colt America L36", None, 7, "7P", 0, "SA", (0, 0), "11c", 4, R, 320, [], [], []),
    ("light-pistols", "Fichetti Security 600", None, 6, "7P", 0, "SA", (0, 1), "30c", 6, R, 350, [LASER], ["detachable-stock"], []),
    ("light-pistols", "Taurus Omni-6", None, 5, "6P", 0, "SA", (0, 0), "6cy", 3, R, 300, [LASER], [], []),
    ("heavy-pistols", "Ares Predator V", None, 5, "8P", -1, "SA", (0, 0), "15c", 5, R, 725, [SMART], [], []),
    ("heavy-pistols", "Ares Viper Slivergun", None, 4, "9P(f)", 4, "SA/BF", (0, 0), "30c", 8, F, 380, [QUIET], ["flechettes-only"], []),
    ("heavy-pistols", "Browning Ultra-Power", None, 5, "8P", -1, "SA", (0, 0), "10c", 4, R, 640, [LASER], [], []),
    ("heavy-pistols", "Colt Government 2066", None, 6, "7P", -1, "SA", (0, 0), "14c", 7, R, 425, [], [], []),
    ("heavy-pistols", "Remington Roomsweeper", None, 4, "7P", -1, "SA", (0, 0), "8m", 6, R, 250, [], [], []),
    ("heavy-pistols", "Ruger Super Warhawk", None, 5, "9P", -2, "SS", (0, 0), "6cy", 4, R, 400, [], [], []),
    ("machine-pistols", "Ares Crusader II", None, 5, "7P", 0, "SA/BF", (2, 2), "40c", 9, R, 830, [SMART, VENT], [], []),
    ("machine-pistols", "Ceska Black Scorpion", None, 5, "6P", 0, "SA/BF", (0, 1), "35c", 6, R, 270, [], ["folding-stock"], []),
    ("machine-pistols", "Steyr TMP", None, 4, "7P", 0, "SA/BF/FA", (0, 0), "30c", 8, R, 350, [LASER], [], []),
    ("submachine-guns", "Colt Cobra TZ-120", None, 4, "7P", 0, "SA/BF/FA", (2, 3), "32c", 5, R, 660, [LASER, VENT], ["folding-stock"], []),
    ("submachine-guns", "FN P93 Praetor", None, 6, "8P", 0, "SA/BF/FA", (1, 2), "50c", 11, F, 900, [], ["fixed-stock", "flashlight"], []),
    ("submachine-guns", "HK-227", None, 5, "7P", 0, "SA/BF/FA", (0, 1), "28c", 8, R, 730, [SMART, QUIET], ["retractable-stock"], []),
    ("submachine-guns", "Ingram Smartgun X", None, 4, "8P", 0, "BF/FA", (2, 3), "32c", 6, R, 800, [SMART, VENT, QUIET], ["retractable-stock"], []),
    ("submachine-guns", "SCK Model 100", "SCK Modell 100", 5, "8P", 0, "SA/BF", (0, 1), "30c", 6, R, 875, [SMART], ["folding-stock"], []),
    ("submachine-guns", "Uzi IV", None, 4, "7P", 0, "BF", (0, 1), "24c", 4, R, 450, [LASER], ["folding-stock"], []),
    ("assault-rifles", "AK-97", None, 5, "10P", -2, "SA/BF/FA", (0, 0), "38c", 4, R, 950, [], [], []),
    ("assault-rifles", "Ares Alpha", None, 5, "11P", -2, "SA/BF/FA", (2, 2), "42c", 11, F, 2650, [SMART], [], []),
    ("assault-rifles", "Colt M23", None, 4, "9P", -2, "SA/BF/FA", (0, 0), "40c", 4, R, 550, [], [], []),
    ("assault-rifles", "FN HAR", None, 5, "10P", -2, "SA/BF/FA", (2, 2), "35c", 8, R, 1500, [LASER, VENT], [], []),
    ("assault-rifles", "Yamaha Raiden", None, 6, "11P", -2, "BF/FA", (1, 1), "60c", 14, F, 2600, [SMART, QUIET], [], []),
    ("sniper-rifles", "Ares Desert Strike", None, 7, "13P", -4, "SA", (0, 1), "14c", 10, F, 17500, [SCOPE, PAD], ["fixed-stock"], []),
    ("sniper-rifles", "Cavalier Arms Crockett EBR", None, 6, "12P", -3, "SA/BF", (0, 1), "20c", 12, F, 10300, [SCOPE, PAD], ["fixed-stock"], []),
    ("sniper-rifles", "Ranger Arms SM-5", None, 8, "14P", -5, "SA", (0, 1), "15c", 16, F, 28000, [SCOPE, PAD, QUIET],
     ["fixed-stock", "sensitive-rifle"], []),
    ("sniper-rifles", "Remington 950", None, 7, "12P", -4, "SS", (0, 0), "5m", 4, R, 2100, [SCOPE], [], []),
    ("sniper-rifles", "Ruger 101", None, 6, "11P", -3, "SA", (0, 1), "8m", 4, R, 1300, [SCOPE, PAD], ["fixed-stock"], []),
    ("shotguns", "Defiance T-250", None, 4, "10P", -1, "SS/SA", (0, 0), "5m", 4, R, 450, [], [], []),
    ("shotguns", "Enfield AS-7", None, 4, "13P", -1, "SA/BF", (0, 0), "10c/24d", 12, F, 1100, [LASER], [], []),
    ("shotguns", "PJSS Model 55", "PJSS Modell 55", 6, "11P", -1, "SS", (0, 1), "2b", 9, R, 1000, [PAD], ["fixed-stock", "both-barrels"], []),
    ("special-weapons", "Ares S-III Super Squirt", None, 3, None, 0, "SA", (0, 0), "20c", 7, R, 950, [], [], []),
    ("special-weapons", "Fichetti Pain Inducer", None, 3, None, 0, "SS", (0, 0), None, 11, R, 5000, [], ["pain-beam", "ten-charges"], ["recharging"]),
    ("special-weapons", "Parashield Dart Pistol", "Parashield Pfeilpistole", 5, None, 0, "SA", (0, 0), "5c", 4, R, 600, [], [], ["dart-report"]),
    ("special-weapons", "Parashield Dart Rifle", "Parashield Pfeilgewehr", 6, None, 0, "SA", (0, 0), "6m", 6, R, 1200, [SCOPE], [], ["dart-report"]),
    ("machine-guns", "Ingram Valiant", None, 5, "9P", -2, "BF/FA", (2, 3), "50c/100belt", 12, F, 5800, [LASER, VENT, PAD], ["fixed-stock"], []),
    ("machine-guns", "Stoner-Ares M202", None, 5, "10P", -3, "FA", (0, 0), "50c/100belt", 12, F, 7000, [], [], []),
    ("machine-guns", "RPK HMG", "RPK SMG", 5, "12P", -4, "FA", (0, 6), "50c/100belt", 16, F, 16300, ["accessory/tripod"], [], []),
    ("cannons-and-launchers", "Ares Antioch-2", None, 4, None, 0, "SS", (0, 0), "8m", 8, F, 3200, [SMART], [], ["detonation"]),
    ("cannons-and-launchers", "ArmTech MGL-12", None, 4, None, 0, "SA", (0, 0), "12c", 10, F, 5000, [], [], ["detonation"]),
    ("cannons-and-launchers", "Aztechnology Striker", None, 5, None, 0, "SS", (0, 0), "1ml", 10, F, 1200, [], [], ["detonation"]),
    ("cannons-and-launchers", "Krime Cannon", None, 4, "16P", -6, "SA", (0, 0), "6m", 20, F, 21000, [], ["troll-modification"], []),
    ("cannons-and-launchers", "Onotari Interceptor", None, 4, None, 0, "SS", (0, 0), "2ml", 18, F, 14000, [SMART], [], ["detonation"]),
    ("cannons-and-launchers", "Panther XXL", None, 5, "17P", -6, "SS", (0, 0), "15c", 20, F, 43000, [SMART], [], []),
]
# Skills, and mounts other than those of the class.
SKILLS = {"ares-s-iii-super-squirt": "pistols", "fichetti-pain-inducer": "exotic-ranged-weapon",
          "parashield-dart-pistol": "pistols", "parashield-dart-rifle": "longarms"}
MOUNTS = {"parashield-dart-pistol": ("top",), "remington-950": TOP_BARREL}
TAKE_AIRBURST = {"ares-alpha", "ares-antioch-2", "armtech-mgl-12", "aztechnology-striker", "onotari-interceptor"}
OTHER_WAYS = {
    # Clubs, as for the stun baton: ruling, user 2026-12-24; the books name no skill.
    "defiance-ex-shocker": attack("clubs", 3, "8S(e)", -5, usage="melee-contacts", special=["batons"]),
    "taurus-omni-6": attack("pistols", 5, "7P", -1, modes="SS", ammo="6cy", usage="heavy-pistol-ammo",
                            special=["revolvers"],
                            # Still a light pistol; neither book gives it other ranges (ruling, user 2026-12-24).
                            ranges="light-pistols", fires=of_class("heavy-pistols")),
    "ares-alpha": attack("heavy-weapons", 4, modes="SS", ammo="6c", usage="grenade-launcher",
                         special=["grenade-launchers"], ranges="grenade-launchers", fires=GRENADES),
    "defiance-t-250": attack("longarms", 4, "9P", -1, modes="SS/SA", ammo="5m", usage="short-barreled",
                             special=["shotguns"], ranges="heavy-pistols", fires=of_class("shotguns")),
}
# What aims it; built-in ones are the weapon's own.
AIM = {SMART: "aim = { accuracy = 2, smartgun = true }", LASER: "aim = { accuracy = 1, wifi-dice = 1 }"}
AIM_WIFI = {SMART: "smartgun", LASER: "laser"}
# What the built-in camera of a scope or smartgun system takes.
CAMERA = {SCOPE: (3, ["vision", "sensor"]), SMART: (1, ["vision"])}
BULLETS = ["hold-outs", "light-pistols", "heavy-pistols", "machine-pistols", "submachine-guns", "assault-rifles",
           "sniper-rifles", "shotguns", "machine-guns"]
FULL_AUTO = sorted({x[0] for x in FIREARMS if "FA" in x[6]}, key=BULLETS.index)

def slug(name):
    return name.lower().replace(" ", "-")

def add(g, feature, needs_wifi):
    """Adds the entries with `g` of gen_gear.py; `feature` and `needs_wifi` name features."""
    # (id, en, de, category, skill, Accuracy, damage, AP, Reach, avail, legality, cost, features, WiFi).
    for id, en, de, category, skill, accuracy, dv, ap, reach, avail, legality, cost, built_in, wifi in [
        ("combat-axe", "Combat axe", "Kampfaxt", "blades", "blades", 4, "STR+5P", -4, 2, 12, R, 4000, [], []),
        ("combat-knife", "Combat knife", "Kampfmesser", "blades", "blades", 6, "STR+2P", -3, 0, 4, None, 300, [], []),
        ("forearm-snap-blades", "Forearm snap-blades", "Unterarmschnappklingen", "blades", "blades", 4, "STR+2P", -2, 0, 7, R, 200, [], ["quick-draw"]),
        ("katana", "Katana", "Katana", "blades", "blades", 7, "STR+3P", -3, 1, 9, R, 1000, [], []),
        ("knife", "Knife", "Messer", "blades", "blades", 5, "STR+1P", -1, 0, 0, None, 10, [], []),
        ("pole-arm", "Pole arm", "Stangenwaffe", "blades", "blades", 5, "STR+3P", -2, 3, 6, R, 1000, [], []),
        ("survival-knife", "Survival knife", "Überlebensmesser", "blades", "blades", 5, "STR+2P", -1, 0, 0, None, 100, ["survival-tools"], ["local-maps"]),
        ("sword", "Sword", "Schwert", "blades", "blades", 6, "STR+3P", -2, 1, 5, R, 500, [], []),
        ("club", "Club", "Knüppel", "clubs", "clubs", 4, "STR+3P", 0, 1, 0, None, 30, [], []),
        ("extendable-baton", "Extendable baton", "Teleskopschlagstock", "clubs", "clubs", 5, "STR+2P", 0, 1, 4, None, 100, [], ["quick-draw"]),
        ("sap", "Sap", "Totschläger", "clubs", "clubs", 5, "STR+2P", 0, 0, 2, None, 30, [], []),
        ("staff", "Staff", "Stab", "clubs", "clubs", 6, "STR+3P", 0, 2, 3, None, 100, [], []),
        ("stun-baton", "Stun baton", "Betäubungsschlagstock", "clubs", "clubs", 4, "9S(e)", -5, 1, 6, R, 750, ["ten-charges"], ["recharging"]),
        ("telescoping-staff", "Telescoping staff", "Teleskopstab", "clubs", "clubs", 4, "STR+2P", 0, 2, 4, None, 350, [], ["quick-draw"]),
        ("knucks", "Knucks", "Schlagring", "other-melee", "unarmed-combat", "physical", "STR+1P", 0, 0, 2, R, 100, [], []),
        ("monofilament-whip", "Monofilament whip", "Monofilamentpeitsche", "other-melee", "exotic-melee-weapon", 5, "12P", -8, 2, 12, F, 10000, [],
         ["quick-draw", "safe-whip"]),
        ("shock-gloves", "Shock gloves", "Schockhandschuhe", "other-melee", "unarmed-combat", "physical", "8S(e)", -5, 0, 6, R, 550,
         ["ten-charges"], ["recharging"]),
    ]:
        g(id, (en, 423), (de, 425), category, cost, avail, legality,
          extra=['takes = ["weapon-focus"]', attacks(attack(skill, accuracy, dv, ap, reach, special=MELEE_SPECIAL.get(id, ())))] + MELEE_HANDS.get(id, [])
          + (["wifi-accuracy = 2"] if "safe-whip" in wifi else [])
          + ([feature(*built_in)] if built_in else []) + ([needs_wifi(*wifi)] if wifi else []))

    # Up to Rating 10; what an arrow does depends on the bow.
    TO_10 = "ratings = [1, 10]"
    # Injections only in what pierces the skin, anything in DMSO, gas in grenades (ruling, user 2026-12-25).
    DOSE = [feature("rounds-dose"), doses("injection")]
    g("bow", ("Bow", 424), ("Bogen", 426), "bows", per(100), per(1),
      extra=[TO_10, attacks(attack("archery", 6, "R+2P", special=["bow"], more=["ap-per-ratings = 4"],
                                    ranges="bows", fires=items("weapon/arrow", "weapon/injection-arrow"))), USUALLY_BOTH])
    g("arrow", ("Arrow", 424), ("Pfeil", 426), "bows", per(2), per(1), extra=[TO_10])
    g("injection-arrow", ("Injection arrow", 424), ("Injektionspfeil", 426), "bows", per(20),
      "{ base = 2, per-rating = 1 }", R, extra=[TO_10, *DOSE])
    for en, de, accuracy, dv, ap, avail, legality, cost in [
        ("Light", "Leichte", 7, "5P", -1, 2, None, 300),
        ("Medium", "Mittlere", 6, "7P", -2, 4, R, 500),
        ("Heavy", "Schwere", 5, "10P", -3, 8, R, 1000),
    ]:
        g(slug(en) + "-crossbow", (f"{en} crossbow", 424), (f"{de} Armbrust", 426), "crossbows", cost, avail, legality,
          extra=[attacks(attack("archery", accuracy, dv, ap, ammo="4m", special=["crossbow"],
                                ranges=slug(en) + "-crossbow", fires=items("weapon/bolt", "weapon/injection-bolt"))), USUALLY_BOTH])
    g("bolt", ("Bolt", 424), ("Bolzen", 426), "crossbows", 5, 2)
    g("injection-bolt", ("Injection bolt", 424), ("Injektionsbolzen", 426), "crossbows", 50, 8, R, extra=DOSE)
    for id, en, de in [("shuriken", "Shuriken", "Shuriken"), ("throwing-knife", "Throwing knife", "Wurfmesser")]:
        g(id, (en, 424), (de, 426), "throwing-weapons", 25, 4, R,
          extra=[attacks(attack("throwing-weapons", "physical", "STR+1P", -1, special=["blades", "aerodynamic"],
                                ranges=id)), needs_wifi("throwing")])

    for category, en, de, accuracy, dv, ap, modes, rc, ammo, avail, legality, cost, includes, built_in, wifi in FIREARMS:
        id = slug(en)
        skill, mounts, page, de_page = CLASSES[category]
        mounts = MOUNTS.get(id, mounts)
        takes = ["weapon-accessory"] if mounts else []
        silent = {QUIET, "accessory/light-fire-silencer"} & {*includes}
        if "barrel" in mounts and category != "shotguns" and "cy" not in (ammo or "") and not silent:
            takes.append("silencer")
        if category in ("assault-rifles", *HEAVY):
            takes.append("gyro-mount")
        if category in ("assault-rifles", "sniper-rifles", "shotguns", *HEAVY):
            takes.append("shock-pad")
        if SMART not in includes:
            takes.append("smartgun")
        if id in TAKE_AIRBURST:
            takes.append("airburst-link")
        if "cy" in (ammo or ""):
            takes.append("speed-loader")
        elif "c" in (ammo or ""):
            takes.append("clip")
        camera = [CAMERA[i] for i in includes if i in CAMERA]
        skill = SKILLS.get(id, skill)
        extra = [attacks(attack(skill, accuracy, dv, ap, modes=modes, rc=rc, ammo=ammo,
                                special=firearm_special(id, category, skill, ammo), **shoots(id, category)),
                         *([OTHER_WAYS[id]] if id in OTHER_WAYS else [])), size(id, category)]
        if category in ("assault-rifles", "sniper-rifles", "shotguns", *HEAVY) or id == "parashield-dart-rifle":
            extra.append(USUALLY_BOTH)
        if mounts:
            extra.append(listing("mounts", mounts))
        for capacity, kinds in camera:
            takes += kinds
            extra.append(f"capacity = {capacity}")
            if "sensor" in kinds:
                extra.append("sensor-max = 2")
        extra.append(listing("takes", takes))
        if includes:
            # What a scope brings along is not bought for it again.
            extra.append(listing("includes", includes + ["vision/magnification"] * (SCOPE in includes)))
        aimed = [i for i in includes if i in AIM]
        extra += [AIM[i] for i in aimed]
        built_in = built_in + ["double-recoil"] * (category in HEAVY)
        if built_in:
            extra.append(feature(*built_in))
        extra.append(needs_wifi("firearm", *wifi, *[AIM_WIFI[i] for i in aimed]))
        g(id, (en, page), (de or en, de_page), category, cost, avail, legality, extra=extra)

    # (id, en, de, kind, mounts, avail, legality, cost, extra).
    any_weapon = fits("weapon-accessory")
    for id, en, de, goes, mounts, avail, legality, cost, extra in [
        ("airburst-link", "Airburst link", "Airburst-Verbindung", fits("airburst-link"), (), 6, R, 600,
         [feature("less-scatter"), needs_wifi("required")]),
        ("bipod", "Bipod", "Zweibein", any_weapon, ("under",), 2, None, 200, ["recoil = 2", needs_wifi("quick-folding")]),
        ("concealable-holster", "Concealable holster", "Tarnholster", None, (), 2, None, 150,
         [feature("better-concealed"), needs_wifi("concealment")]),
        (VENT, "Gas-vent system", "Gasventilsystem", any_weapon, ("barrel",), per(3), R, per(200),
         ["ratings = [1, 3]", "recoil = { per-rating = 1 }"]),
        ("gyro-mount", "Gyro mount", "Gyrostabilisator", fits("gyro-mount"), ("under",), 7, None, 1400,
         ["recoil = 6", feature("steadies-movement"), needs_wifi("quick-release")]),
        ("hidden-arm-slide", "Hidden arm slide", "Springarm", None, (), 4, R, 350, [feature("arm-slide"), needs_wifi("quick-draw")]),
        (LASER, "Laser sight", "Lasermarkierer", any_weapon, TOP_UNDER, 2, None, 125, [AIM[LASER], needs_wifi("laser")]),
        ("weapon-periscope", "Periscope", "Periskop", any_weapon, ("top",), 3, None, 70,
         [feature("around-corners"), needs_wifi("around-corners")]),
        ("quick-draw-holster", "Quick-draw holster", "Schnellziehholster", None, (), 4, None, 175, [feature("easier-quick-draw")]),
        (PAD, "Shock pad", "Schockpolster", fits("shock-pad"), (), 2, None, 50, ["recoil = 1"]),
        (QUIET, "Silencer/suppressor", "Schalldämpfer", fits("silencer"), ("barrel",), 9, F, 500, [feature("quieter")]),
        ("smart-firing-platform", "Smart firing platform", "Smart-Feuerplattform", any_weapon, ("under",), 12, F, 2500,
         ["recoil = 5", "device-rating = 3", "targeting = 3", 'takes = ["autosoft"]', feature("robotic-tripod"), needs_wifi("remote-fire")]),
        # Also in hold-outs and tasers (ruling, user 2026-12-24).
        (SMART, "Smartgun system, internal", "Smartgunsystem, intern", fits("smartgun"), (), 2, R, 0,
         ["host-priced = true", "adds-avail = true", AIM[SMART], "capacity = 1", 'takes = ["vision"]', needs_wifi("smartgun")]),
        ("smartgun-system-external", "Smartgun system, external", "Smartgunsystem, extern", any_weapon, TOP_UNDER, 4, R, 200,
         [AIM[SMART], "capacity = 1", 'takes = ["vision"]', needs_wifi("smartgun")]),
        ("spare-clip", "Spare clip", "Ersatzladestreifen", fits("clip"), (), 4, None, 5, []),
        ("speed-loader", "Speed loader", "Schnelllader", fits("speed-loader"), (), 2, None, 25, [feature("fast-reload")]),
        ("tripod", "Tripod", "Dreibein", any_weapon, ("under",), 4, None, 500, ["recoil = 6", needs_wifi("tripod")]),
    ]:
        g(id, (en, 432), (de, 435), "weapon-accessories", cost, avail, legality,
          extra=([goes] if goes else []) + ([listing("mounts", mounts)] if mounts else []) + extra)
    # Neither book prints an availability: that of the usual silencer (ruling, user 2026-12-24).
    g("light-fire-silencer", ("Light Fire silencer", 425), ("Light-Fire-Schalldämpfer", 428), "weapon-accessories", 750, 9, F,
      extra=[fits_item("weapon/ares-light-fire-70"), listing("mounts", ["barrel"]), feature("much-quieter")])

    HOLDS = {"dmso-gel-packs": [ANY_DOSE], "injection-darts": [doses("injection")]}
    # Sold by ten. (id, en, de, classes, load, avail, legality, cost, features).
    for id, en, de, classes, load, avail, legality, cost, does in [
        ("apds", "APDS", "APDS-Munition", BULLETS, "ap = -4", 12, F, 120, []),
        ("assault-cannon-rounds", "Assault cannon rounds", "Sturmkanonenmunition", None, None, 12, F, 400, []),
        ("dmso-gel-packs", "DMSO gel packs", "DMSO-Gelpacks", None, None, 2, R, 20, ["rounds-dose"]),
        ("explosive-rounds", "Explosive rounds", "Explosivmunition", BULLETS, "damage = 1, ap = -1", 9, F, 80, ["misfires"]),
        ("flechette-rounds", "Flechette rounds", "Flechettemunition", BULLETS, 'damage = 2, special = "flechette", ap = 5', 6, R, 65, []),
        ("gel-rounds", "Gel rounds", "Gelmunition", BULLETS, "stun = true, ap = 1", 2, R, 25, ["knocks-down"]),
        ("hollow-points", "Hollow points", "Hohlspitzmunition", BULLETS, "damage = 1, ap = 2", 4, F, 70, []),
        ("injection-darts", "Injection darts", "Injektionspfeile", None, None, 4, R, 75, ["rounds-dose"]),
        ("regular-ammo", "Regular ammo", "Standardmunition", BULLETS, "", 2, R, 20, []),
        ("stick-n-shock", "Stick-n-Shock", "Schockermunition", BULLETS,
         'damage = -2, stun = true, special = "electricity", ap = -5, flat-ap = true', 6, R, 80, []),
        ("tracer-rounds", "Tracer rounds", "Leuchtspurmunition", FULL_AUTO, "burst-accuracy = 1, full-auto = true", 6, R, 60, ["tracer-aim"]),
        ("taser-darts", "Taser darts", "Taserpfeile", None, None, 3, None, 50, []),
    ]:
        extra = ["pack = 10"]
        if classes:
            extra += [listing("classes", classes), f"load = {{ {load} }}" if load else "load = {}"]
        # The DMSO gel packs are not in Core: their weapon's page.
        g(id, (en, 429 if id == "dmso-gel-packs" else 433), (de, 437), "ammunition", cost, avail, legality,
          extra=extra + ([feature(*does)] if does else []) + HOLDS.get(id, []))

    per_meter = lambda n: [f"blast = {{ per-meter = {n} }}"]
    RADIUS = ["blast = { radius = 10 }"]
    # Mini-grenades for launchers cost and do the same.
    for id, en, de, dv, ap, blast, avail, legality, cost, does in [
        ("flash-bang", "Flash-bang grenade", "Schockgranate", "10S", -4, RADIUS, 6, R, 100, []),
        ("fragmentation-grenade", "Fragmentation grenade", "Splittergranate", "18P(f)", 5, per_meter(1), 11, F, 100, []),
        ("high-explosive-grenade", "High-explosive grenade", "Sprenggranate", "16P", -2, per_meter(2), 11, F, 100, []),
        # The chemical adds its price and availability.
        ("gas-grenade", "Gas grenade", "Gasgranate", None, 0, RADIUS, 2, None, 40, ["gas-cloud"]),
        ("smoke-grenade", "Smoke grenade", "Rauchgranate", None, 0, RADIUS, 4, R, 40, ["smoke-screen"]),
        ("thermal-smoke-grenade", "Thermal smoke grenade", "IR-Rauchgranate", None, 0, RADIUS, 6, R, 60, ["thermal-smoke-screen"]),
    ]:
        g(id, (en, 435), (de, 438), "grenades", cost, avail, legality,
          extra=[attacks(attack("throwing-weapons", "physical", dv, ap, special=["non-aerodynamic"], more=blast, ranges="grenades"))]
          + ([doses("inhalation"), "dose-avail = true"] if id == "gas-grenade" else [])
          + ([feature(*does)] if does else []) + [needs_wifi("detonation")])
    g("flash-pak", ("Flash-pak", 435), ("Flash-Pack", 438), "grenades", 125, 4,
      extra=[feature("ten-charges", "strobe"), needs_wifi("recharging", "spares-friends")])
    for id, en, de, dv, ap, blast, avail, cost, does in [
        ("anti-vehicle", "Anti-vehicle", "Anti-Fahrzeug", "24P", -4, 4, 18, 2800, ["armor-piercing-vehicles"]),
        ("fragmentation", "Fragmentation", "Splitter", "23P(f)", 5, 1, 12, 2000, []),
        ("high-explosive", "High-explosive", "Spreng", "21P", -2, 2, 18, 2100, []),
    ]:
        extra = [attacks(attack("heavy-weapons", None, dv, ap, more=per_meter(blast)))]
        extra += ([feature(*does)] if does else []) + [needs_wifi("detonation")]
        g(id + "-rocket", (en + " rocket", 435), (de + "rakete", 438), "rockets-and-missiles", cost, avail, F, extra=extra)
        # The Rating is that of its sensor; the usual 1 to 6 (GRW p.418), as neither table gives a range.
        g(id + "-missile", (en + " missile", 435), (de + "-Lenkrakete" if "-" not in de else de + "lenkrakete", 438),
          "rockets-and-missiles", f"{{ base = {cost}, per-rating = 500 }}", avail + 4, F, extra=["ratings = [1, 6]", *extra])

    # Per kilogram.
    for id, en, de, ratings, avail, legality, cost in [
        ("commercial-explosives", "Commercial explosives", "Kommerzieller Sprengstoff", "[5, 5]", 8, R, 100),
        ("foam-explosives", "Foam explosives", "Sprengschaum", "[6, 25]", 12, F, per(100)),
        ("plastic-explosives", "Plastic explosives", "Plastiksprengstoff", "[6, 25]", 16, F, per(100)),
    ]:
        g(id, (en, 436), (de, 439), "explosives", cost, avail, legality,
          extra=[f"ratings = {ratings}", feature("explosive-damage")])
    g("detonator-cap", ("Detonator cap", 436), ("Sprengkapsel", 439), "explosives", 75, 8, R, extra=[needs_wifi("detonator")])

def add_implants(g, implant, modification, feature, needs_wifi):
    """Cyberguns, what goes into them, and cyber melee weapons, for the body or a cyberlimb;
    `implant` and `modification` of gen_gear.py."""
    PAGE, IN = (458, 463), "implant-weapons"
    CYBER_SPECIAL = {"hold-out": "holdouts", "light-pistol": "semi-automatics", "heavy-pistol": "semi-automatics"}
    ACCESSORY, SILENCER = "cybergun-accessory", "cyber-silencer"
    # All have a smartgun system, so the table's second Accuracy is computed. Its camera takes
    # nothing, as no other accessories go in (ruling, user 2026-12-24). The skill is that of the usual weapon.
    # (id, en, de, skill, Accuracy, damage, AP, modes, RC, ammo, Essence, Capacity, avail, legality, cost).
    for id, en, de, skill, accuracy, dv, ap, modes, rc, ammo, essence, slots, avail, legality, cost in [
        ("hold-out", "Cyber hold-out", "Holdout-Pistole", "pistols", 4, "6P", 0, "SA", 0, "2m/6c", 10, 2, 8, R, 2000),
        ("light-pistol", "Light cyber pistol", "Leichte Pistole", "pistols", 6, "7P", 0, "SA", 0, "10m/15c", 25, 4, 10, R, 3900),
        ("machine-pistol", "Cyber machine pistol", "Automatikpistole", "automatics", 4, "6P", 0, "SA/BF", 1, "18m/32c", 50, 6, 12, R, 3500),
        ("heavy-pistol", "Heavy cyber pistol", "Schwere Pistole", "pistols", 4, "7P", -1, "SA", 0, "8m/12c", 50, 6, 12, R, 4300),
        ("submachine-gun", "Cyber submachine gun", "Maschinenpistole", "automatics", 4, "7P", 0, "SA/BF", 2, "18m/32c", 100, 8, 12, R, 4800),
        ("shotgun", "Cyber shotgun", "Schrotflinte", "longarms", 4, "10P", -1, "SS", 0, "4m/10c", 125, 10, 12, R, 8500),
        ("grenade-launcher", "Cyber microgrenade launcher", "Granatwerfer", "heavy-weapons", 4, None, 0, "SS", 0, "2m/6c", 150, 15, 20, F, 30000),
    ]:
        # No usual shotgun or launcher takes a silencer either (Core p.432 / GRW p.435, mounts;
        # ruling, user 2026-12-24).
        special = CYBER_SPECIAL.get(id, id + "s")
        special = [special] + ["cyber-implant"] * (skill == "automatics")
        does = ["double-recoil"] * (skill == "heavy-weapons")
        # Those of the usual weapon.
        ranges, fires = GRENADE_LAUNCHER if skill == "heavy-weapons" else (id + "s", of_class(id + "s"))
        takes = [ACCESSORY] + ([SILENCER] if id not in ("shotgun", "grenade-launcher") else [])
        implant(id, en, "Cybergun, " + de, PAGE, IN, essence, cost, avail, legality,
                [attacks(attack(skill, accuracy, dv, ap, modes=modes, rc=(rc, rc), ammo=ammo, special=special,
                                 ranges=ranges, fires=fires)),
                 listing("includes", [SMART]), AIM[SMART], listing("takes", takes), *([feature(*does)] if does else []),
                 needs_wifi("firearm", "smartgun"), *modification("cybergun", slots)])
    # In a cyberlimb they use its Capacity, otherwise the port costs Essence.
    implant("external-clip-port", "External clip port", "Externer Munitionsport", (458, 464), IN, 10, 1000,
            extra=["slots = 1", fits(ACCESSORY), 'takes = ["clip"]'])
    g("laser-sight", ("Laser sight", 458), ("Lasermarkierer", 464), IN, 1000,
      extra=[AIM[LASER], "slots = 1", fits(ACCESSORY), needs_wifi("laser")])
    g("silencer", ("Silencer/suppressor", 458), ("Schalldämpfer", 464), IN, 1000,
      extra=["slots = 2", fits(SILENCER), feature("quieter")])

    for id, en, de, dv, ap, essence, slots, avail, legality, cost, extra in [
        ("hand-blade", "Hand blade", "Handklinge", "STR+2P", -2, 25, 2, 10, F, 2500, []),
        ("hand-razors", "Hand razors", "Nagelmesser", "STR+1P", -3, 20, 2, 8, F, 1250, []),
        ("spurs", "Spurs", "Sporn", "STR+3P", -2, 30, 3, 12, F, 5000, []),
        ("shock-hand", "Shock hand", "Schockhand", "9S(e)", -5, 25, 4, 8, R, 5000, [feature("ten-charges")]),
    ]:
        implant(id, en, de, (458, 464), IN, essence, cost, avail, legality,
                [attacks(attack("unarmed-combat", "physical", dv, ap, special=["cyber-implants"])), *extra, *modification("cyberarm", slots)])
