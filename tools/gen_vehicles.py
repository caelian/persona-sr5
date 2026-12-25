# The vehicles, drones and their modifications of gen_gear.py, which calls `add`.
# Pages: Core p.461-466 / GRW p.467-473, sensor maximums Core p.446 / GRW p.450.
# The tables agree in EN and DE. The specializations are those the entry names or its kind has;
# where neither says which one covers it (Fly-Spy, Flying Eye, Optic-X2, Dalmatian, Crawler), none.
# The Duelist's swords: DV (Body + 3)P, AP -2, Reach +1; "standard swords", so their Accuracy. Fired
# or not, a vehicle's weapons use Gunnery. Not here yet: its autosoft.
from gen_common import fits, q
from gen_weapons import attack, attacks

R, F = "restricted", "forbidden"

FEATURES = [
    ("amphibious", ("Takes off from land and water", 464), ("Startet von Land und Wasser", 471)),
    ("climbs-walls", ("Climbs walls and ceilings", 465), ("Klettert an Wänden und Decken", 472)),
    ("crosses-water", ("Hovers over water too", 465), ("Schwebt auch über Wasser", 472)),
    ("drone-rack", ("Rack for a seaworthy drone, medium or smaller", 464),
     ("Halterung für eine seetaugliche Drohne, höchstens mittelgroß", 470)),
    ("flash-pak-and-grenade", ("Setting off the flash-pak or the grenade destroys it", 465),
     ("Die Detonation von Flash-Pack oder Granate zerstört sie", 472)),
    ("signature-reduction", ("Perception tests and radar to spot it at -3 dice", 466),
     ("Wahrnehmungsproben und Radar mit -3 Würfeln, um sie zu entdecken", 472)),
    ("manual-mounts", ("Weapon mounts operated by hand", 464), ("Manuell bediente Waffenhalterungen", 470)),
    ("more-mounts", ("Body counts as 3 higher for weapon mounts", 466),
     ("Rumpf zählt für Waffenhalterungen als 3 höher", 473)),
    ("open-to-the-water", ("Riders need scuba gear and feel the pressure of the depth", 464),
     ("Passagiere brauchen Tauchausrüstung und spüren den Druck der Tiefe", 470)),
    # Only in DE.
    ("pistol-mount", ("Its weapon mount takes a pistol-sized weapon at most", 466),
     ("Waffenhalterung für höchstens pistolengroße Waffen", 472)),
    ("sword-arms", ("Two fixed swords with Targeting (Swords) 3", 466),
     ("Zwei feste Schwerter mit Zielerfassung (Schwerter) 3", 472)),
]

GROUND, AIR, WATER, WALKER = "pilot-ground-craft", "pilot-aircraft", "pilot-watercraft", "pilot-walker"
# Category: (page EN, page DE, highest Rating of a sensor).
VEHICLES = {
    "motorcycles": (462, 467, 6), "cars": (462, 468, 7), "trucks-and-vans": (463, 469, 7),
    "boats": (464, 470, 7), "submarines": (464, 470, 7), "fixed-wing-aircraft": (464, 470, 7),
    "rotorcraft": (464, 471, 7), "vectored-thrust-aircraft": (465, 471, 7),
}
DRONES = {
    "microdrones": (465, 472, 3), "minidrones": (465, 472, 3), "small-drones": (466, 472, 3),
    "medium-drones": (466, 472, 4), "large-drones": (466, 473, 5),
}
HEAVY = "heavy"
STANDARD = "standard"

def slug(name):
    return name.lower().replace(" ", "-")

def both(value):
    """On and off the road, printed as one number where they are the same."""
    road, off = value if isinstance(value, tuple) else (value, value)
    return f"[{road}, {off}]"

def add(g, feature):
    def vehicle(id, en, de, category, skill, special, stats, seats, avail, legality, cost, mounts=(),
                features=(), includes=(), more=(), extra=()):
        """`stats`: Handling, Speed, Acceleration, Body, Armor, Pilot, Sensor as in the table."""
        drone = category in DRONES
        page, de_page, sensor_max = (DRONES if drone else VEHICLES)[category]
        handling, speed, acceleration, body, armor, pilot, sensor = stats
        values = [f"skill = {q('skill/' + skill)}"] + ([f"specializations = [{q(special)}]"] if special else [])
        values += [f"handling = {both(handling)}", f"speed = {both(speed)}", f"acceleration = {acceleration}",
                   f"body = {body}", f"armor = {armor}", f"pilot = {pilot}", f"sensor = {sensor}"]
        values += [f"seats = {seats}"] if seats else []
        values += [f"mounts = [{', '.join(map(q, mounts))}]"] if mounts else []
        values += more
        # Drones have the interface (Core p.265 / GRW p.263).
        includes = (["vehicle-mod/rigger-interface"] if drone else []) + [*includes]
        takes = ["weapon-mount", "sensor"] + ([] if drone else ["rigger-interface"])
        g(id, (en, page), (de, de_page), category, cost, avail, legality,
          extra=[f"vehicle = {{ {', '.join(values)} }}", f"takes = [{', '.join(map(q, takes))}]", f"sensor-max = {sensor_max}"]
          + ([f"includes = [{', '.join(map(q, includes))}]"] if includes else [])
          + ([feature(*features)] if features else []) + [*extra])

    # Name (EN, DE where it differs), category, stats, seats, avail, legality, cost.
    for en, de, category, stats, seats, avail, cost in [
        ("Dodge Scoot", None, "motorcycles", ((4, 3), 3, 1, 4, 4, 1, 1), 1, 0, 3000),
        ("Harley-Davidson Scorpion", None, "motorcycles", ((4, 3), 4, 2, 8, 9, 1, 2), 1, 0, 12000),
        ("Suzuki Mirage", None, "motorcycles", ((5, 3), 6, 3, 5, 6, 1, 2), 1, 0, 8500),
        ("Yamaha Growler", None, "motorcycles", ((4, 5), (3, 4), 1, 5, 5, 1, 1), 1, 0, 5000),
        ("Chrysler-Nissan Jackrabbit", None, "cars", ((4, 3), 3, 2, 8, 4, 1, 2), 2, 0, 10000),
        ("Eurocar Westwind 3000", None, "cars", ((6, 4), 7, 3, 10, 8, 3, 5), 2, 13, 110000),
        ("Ford Americar", None, "cars", ((4, 3), 3, 2, 11, 6, 1, 2), 4, 0, 16000),
        ("Honda Spirit", None, "cars", ((3, 2), 4, 2, 8, 6, 1, 2), 2, 0, 12000),
        ("Hyundai Shin-Hyung", None, "cars", ((5, 4), 6, 3, 10, 6, 1, 2), 4, 0, 28500),
        ("Mitsubishi Nightsky", None, "cars", ((4, 3), 4, 2, 15, 15, 3, 5), 8, 16, 320000),
        ("Saeder-Krupp-Bentley Concordat", None, "cars", ((5, 4), 5, 2, 12, 12, 2, 4), 4, 10, 65000),
        ("Ares Roadmaster", None, "trucks-and-vans", (3, 3, 1, 18, 18, 3, 3), 8, 8, 52000),
        ("GMC Bulldog Step-Van", None, "trucks-and-vans", (3, 3, 1, 16, 12, 1, 2), 6, 0, 35000),
        ("Rover Model 2072", "Rover Modell 2072", "trucks-and-vans", (5, 4, 2, 15, 12, 2, 4), 6, 10, 68000),
        ("Toyota Gopher", None, "trucks-and-vans", (5, 4, 2, 14, 10, 1, 2), 3, 0, 25000),
    ]:
        vehicle(slug(en), en, de or en, category, GROUND, "bike" if category == "motorcycles" else "wheeled",
                stats, seats, avail, None, cost)
    for en, category, skill, special, stats, seats, avail, legality, cost, extra in [
        ("Morgan Cutlass", "boats", WATER, "motorboat", (5, 4, 2, 16, 10, 3, 5), 6, 14, R, 96000,
         dict(mounts=[HEAVY, HEAVY], features=["manual-mounts"], more=["manual-mounts = true"])),
        ("Samuvani-Criscraft Otter", "boats", WATER, "motorboat", (4, 3, 2, 12, 6, 2, 2), 8, 0, None, 21000, {}),
        ("Yongkang Gala Trinity", "boats", WATER, "motorboat", (5, 6, 3, 10, 6, 1, 1), 3, 8, None, 37000, {}),
        ("Proteus Lamprey", "submarines", WATER, "submarine", (3, 2, 1, 6, 6, 1, 3), 4, 0, None, 14000,
         dict(features=["drone-rack", "open-to-the-water"])),
        ("Vulkan Electronaut", "submarines", WATER, "submarine", (3, 3, 1, 12, 10, 4, 4), 2, 10, None, 108000, {}),
        ("Artemis Industries Nightwing", "fixed-wing-aircraft", AIR, "fixed-wing", (6, 3, 1, 4, 0, 1, 1), 1, 8, None, 20000, {}),
        ("Cessna C750", "fixed-wing-aircraft", AIR, "fixed-wing", (3, 5, 3, 18, 4, 2, 2), 4, 8, None, 146000, {}),
        ("Renault-Fiat Fokker Tundra-9", "fixed-wing-aircraft", AIR, "fixed-wing", (3, 4, 3, 20, 10, 3, 3), 24, 12, None, 300000,
         dict(features=["amphibious"])),
        ("Ares Dragon", "rotorcraft", AIR, "rotary-wing", (4, 4, 3, 22, 8, 3, 3), 18, 12, None, 355000, {}),
        # Two standard mounts (ruling, user 2026-12-25, after Rigger 5.0 p.155).
        ("Nissan Hound", "rotorcraft", AIR, "rotary-wing", (5, 4, 3, 16, 16, 2, 4), 12, 13, R, 425000,
         dict(mounts=[STANDARD, STANDARD])),
        ("Northrup Wasp", "rotorcraft", AIR, "rotary-wing", (5, 5, 3, 10, 8, 3, 3), 1, 12, R, 86000, dict(mounts=[HEAVY])),
        ("Ares Venture", "vectored-thrust-aircraft", AIR, "vectored-thrust", (5, 7, 4, 16, 14, 4, 4), 6, 12, F, 400000, {}),
        ("Federated-Boeing Commuter", "vectored-thrust-aircraft", AIR, "tilt-wing", (3, 3, 3, 16, 8, 3, 3), 30, 10, None, 350000, {}),
        ("GMC Banshee", "vectored-thrust-aircraft", AIR, "vectored-thrust", (6, 8, 4, 20, 18, 4, 6), 12, 24, F, 2500000, {}),
    ]:
        vehicle(slug(en), en, en, category, skill, special, stats, seats, avail, legality, cost, **extra)
    EYE = (4, 3, 2, 1, 0, 3, 3)
    for id, en, de, category, skill, special, stats, avail, legality, cost, extra in [
        ("shiawase-kanmushi", "Shiawase Kanmushi", None, "microdrones", WALKER, "quadruped", (4, 2, 1, 0, 0, 3, 3), 8, None, 1000,
         dict(features=["climbs-walls"])),
        ("sikorsky-bell-microskimmer", "Sikorsky-Bell Microskimmer", "Sikorsky-Bell Mikroskimmer", "microdrones", GROUND,
         "hovercraft", (3, 3, 1, 0, 0, 3, 3), 6, None, 1000, dict(features=["crosses-water"])),
        ("horizon-flying-eye", "Horizon Flying Eye", None, "minidrones", AIR, None, EYE, 8, None, 2000, {}),
        ("horizon-flying-eye-armed", "Horizon Flying Eye with flash-pak and smoke grenade",
         "Horizon Flying Eye mit Flash-Pack und Rauchgranate", "minidrones", AIR, None, EYE, 8, None, 2500,
         dict(includes=["explosive/flash-pak", "explosive/smoke-grenade"], features=["flash-pak-and-grenade"])),
        ("mct-fly-spy", "MCT Fly-Spy", None, "minidrones", AIR, None, EYE, 8, None, 2000, {}),
        ("aztechnology-crawler", "Aztechnology Crawler", None, "small-drones", WALKER, None, (4, 3, 1, 3, 3, 4, 3), 4, None, 4000,
         dict(features=["pistol-mount"], more=['mount-size = "pistol"'])),
        ("lockheed-optic-x2", "Lockheed Optic-X2", None, "small-drones", AIR, None, (4, 4, 3, 2, 2, 3, 3), 10, None, 21000,
         dict(features=["signature-reduction"])),
        # Its swords' mounts leave room for the usual ones (ruling, user 2026-12-25).
        ("ares-duelist", "Ares Duelist", None, "medium-drones", WALKER, "biped", (3, 3, 1, 4, 4, 3, 3), 5, R, 4500,
         dict(features=["sword-arms"], extra=[attacks(attack("gunnery", 6, "7P", -2, 1))])),
        ("gm-nissan-doberman", "GM-Nissan Doberman", "GM-Nissan Dobermann", "medium-drones", GROUND, "tracked",
         (5, 3, 1, 4, 4, 3, 3), 4, R, 5000, dict(mounts=[STANDARD])),
        ("mct-nissan-roto-drone", "MCT-Nissan Roto-Drone", "MCT-Nissan Roto-Drohne", "medium-drones", AIR, "rotary-wing",
         (4, 4, 2, 4, 4, 3, 3), 6, None, 5000, dict(features=["more-mounts"], more=["mount-body = 3"])),
        ("cyberspace-designs-dalmatian", "Cyberspace Designs Dalmatian", None, "large-drones", AIR, None,
         (5, 5, 3, 5, 5, 3, 3), 6, R, 10000, {}),
        ("steel-lynx", "Steel Lynx", None, "large-drones", GROUND, "wheeled", (5, 4, 2, 6, 12, 3, 3), 10, R, 25000,
         dict(mounts=[HEAVY])),
    ]:
        vehicle(id, en, de or en, category, skill, special, stats, None, avail, legality, cost, **extra)

    MOUNT = [fits("weapon-mount"), 'takes = ["manual-operation"]']
    for id, en, de, cost, avail, legality, extra in [
        ("rigger-interface", "Rigger interface", "Riggerinterface", 1000, 4, None, [fits("rigger-interface")]),
        ("standard-weapon-mount", "Standard weapon mount", "Standardwaffenhalterung", 2500, 8, F, [*MOUNT, 'weapon-mount = "standard"']),
        ("heavy-weapon-mount", "Heavy weapon mount", "Schwere Waffenhalterung", 5000, 14, F, [*MOUNT, 'weapon-mount = "heavy"']),
        # Not for drones.
        ("manual-operation", "Manual operation", "Manuelle Bedienung", 500, 1, None, [fits("manual-operation"), "adds-avail = true"]),
    ]:
        g(id, (en, 461), (de, 467), "vehicle-modifications", cost, avail, legality, extra=extra)
