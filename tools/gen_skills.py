# Generates data/skills.toml, data/skill-groups.toml and their en/de text files.
# Usage: python -I tools/gen_skills.py .
import re, sys, pathlib

sys.path.insert(0, str(pathlib.Path(__file__).parent))  # -I leaves tools/ off sys.path
from gen_common import root, q, write

GROUPS = [  # id, en, de
    ("acting", "Acting", "Schauspielerei"),
    ("athletics", "Athletics", "Athletik"),
    ("biotech", "Biotech", "Biotech"),
    ("close-combat", "Close Combat", "Nahkampf"),
    ("conjuring", "Conjuring", "Beschwören"),
    ("cracking", "Cracking", "Cracken"),
    ("electronics", "Electronics", "Elektronik"),
    ("enchanting", "Enchanting", "Verzaubern"),
    ("engineering", "Engineering", "Mechanik"),
    ("firearms", "Firearms", "Feuerwaffen"),
    ("influence", "Influence", "Einfluss"),
    ("outdoors", "Outdoors", "Natur"),
    ("sorcery", "Sorcery", "Hexerei"),
    ("stealth", "Stealth", "Heimlichkeit"),
    ("tasking", "Tasking", "Tasken"),
]

# id, category, attribute, group, defaultable, (en name, page), (de name, page), specs
# specs: "English|Deutsch"; "English|" = English edition only, "|Deutsch" needs an English name.
S = []
def sk(id, cat, attr, group, default, en, de, specs):
    S.append((id, cat, attr, group, default, en, de, specs))

C, P, SO, M, R, T, V = "combat", "physical", "social", "magical", "resonance", "technical", "vehicle"
sk("archery", C, "agility", None, True, ("Archery", 130), ("Projektilwaffen", 131),
   ["Bow|Bogen", "Crossbow|Armbrust", "Non-Standard Ammunition|Spezialmunition", "Slingshot|Schleuder"])
sk("automatics", C, "agility", "firearms", True, ("Automatics", 130), ("Schnellfeuerwaffen", 132),
   ["Assault Rifles|Sturmgewehre", "Cyber-Implant|Cyber-Implant", "Machine Pistols|Automatikpistolen", "Submachine Guns|Maschinenpistolen"])
sk("blades", C, "agility", "close-combat", True, ("Blades", 130), ("Klingenwaffen", 131),
   ["Axes|Äxte", "Knives|Messer", "Swords|Schwerter", "Parrying|Parieren"])
sk("clubs", C, "agility", "close-combat", True, ("Clubs", 131), ("Knüppel", 131),
   ["Batons|Schlagstöcke", "Hammers|Hämmer", "Saps|Totschläger", "Staves|Stäbe", "Parrying|Parieren"])
sk("exotic-melee-weapon", C, "agility", None, False, ("Exotic Melee Weapon", 151), ("Exotische Nahkampfwaffe", 130), [])
sk("exotic-ranged-weapon", C, "agility", None, False, ("Exotic Ranged Weapon", 131), ("Exotische Fernkampfwaffe", 130), [])
sk("heavy-weapons", C, "agility", None, True, ("Heavy Weapons", 132), ("Schwere Waffen", 132),
   ["Assault Cannons|Sturmkanonen", "Grenade Launchers|Granatwerfer", "Guided Missiles|Lenkraketenwerfer",
    "Machine Guns|Maschinengewehre", "Rocket Launchers|Raketenwerfer"])
sk("longarms", C, "agility", "firearms", True, ("Longarms", 132), ("Gewehre", 130),
   ["Extended-Range Shots|Schießen auf Maximale Entfernung", "Long-Range Shots|Schießen auf Lange Entfernung",
    "Shotguns|Schrotflinten", "Sniper Rifles|Scharfschützengewehre"])
sk("pistols", C, "agility", "firearms", True, ("Pistols", 132), ("Pistolen", 131),
   ["Holdouts|Holdout-Pistolen", "Revolvers|Revolver", "Semi-Automatics|Halbautomatik", "Tasers|Taser"])
sk("throwing-weapons", C, "agility", None, True, ("Throwing Weapons", 132), ("Wurfwaffen", 132),
   ["Aerodynamic|Aerodynamische Wurfwaffen", "Blades|Wurfklingen", "Non-Aerodynamic|Nichtaerodynamische Wurfwaffen"])
sk("unarmed-combat", C, "agility", "close-combat", True, ("Unarmed Combat", 132), ("Waffenloser Kampf", 132),
   ["Blocking|Blocken", "Cyber Implants|Cyberimplantatwaffen", "Subduing Combat|Festhaltekampf"])

sk("disguise", P, "intuition", "stealth", True, ("Disguise", 133), ("Verkleiden", 133),
   ["Camouflage|Tarnung", "Cosmetic|Kosmetik", "Theatrical|Theater", "Trideo & Video|Trideo & Video"])
sk("diving", P, "body", None, True, ("Diving", 133), ("Tauchen", 133),
   ["Liquid Breathing Apparatus|Flüssigatmung", "Mixed Gas|Gasgemisch", "Oxygen Extraction|Sauerstoff",
    "SCUBA|Pressluft", "Arctic|Arktis", "Cave|Höhlen", "Commercial|Kommerziell", "Military|Militär",
    "Controlled Hyperventilation|Kontrolliertes Hyperventilieren"])
sk("escape-artist", P, "agility", None, True, ("Escape Artist", 133), ("Entfesseln", 133),
   ["Cuffs|Handschellen", "Ropes|Seile", "Zip Ties|Kabelbinder", "Contortionism|Schlangenmensch"])
sk("flight", P, "agility", None, True, ("Flight", 164, "hs"), ("Fliegen", 160, "ck"), [])
sk("free-fall", P, "body", None, True, ("Free-Fall", 133), ("Freifall", 133),
   ["BASE Jumping|Basejumping", "Break-Fall|Abrollen", "Bungee|Bungee", "HALO|HALO", "Low Altitude|Geringe Höhe",
    "Parachute|Fallschirm", "Rappelling|Abseilen", "Static Line|Static Line", "Wingsuit|Wingsuit", "Zipline|Seilrutsche"])
sk("gymnastics", P, "agility", "athletics", True, ("Gymnastics", 133), ("Akrobatik", 132),
   ["Balance|Balancieren", "Climbing|Klettern", "Dance|Tanzen", "Leaping|Springen", "Parkour|Parkour", "Rolling|Abrollen"])
sk("palming", P, "agility", "stealth", False, ("Palming", 133), ("Fingerfertigkeit", 133),
   ["Legerdemain|Taschenspielerei", "Pickpocket|Taschendiebstahl", "Pilfering|Stehlen"])
sk("perception", P, "intuition", None, True, ("Perception", 133), ("Wahrnehmung", 133),
   ["Hearing|Hören", "Scent|Riechen", "Searching|Durchsuchen", "Taste|Schmecken", "Touch|Tasten",
    "Visual|Sehen", "Numinous Perception|Ominöse Wahrnehmung"])
sk("running", P, "strength", "athletics", True, ("Running", 133), ("Laufen", 133),
   ["Distance|Langstrecke", "Sprinting|Sprint", "Desert|Wüste", "Urban|Stadt", "Wilderness|Wildnis"])
sk("sneaking", P, "agility", "stealth", True, ("Sneaking", 133), ("Schleichen", 133),
   ["Jungle|Dschungel", "Urban|Stadt", "Desert|Wüste"])
sk("survival", P, "willpower", "outdoors", True, ("Survival", 133), ("Survival", 133),
   ["Desert|Wüste", "Forest|Wald", "Jungle|Dschungel", "Mountain|Gebirge", "Polar|Polargebiete", "Urban|Stadt"])
sk("swimming", P, "strength", "athletics", True, ("Swimming", 134), ("Schwimmen", 133),
   ["Dash|Kurzstrecke", "Long Distance|Langstrecke"])
sk("tracking", P, "intuition", "outdoors", True, ("Tracking", 134), ("Spurenlesen", 133),
   ["Desert|Wüste", "Forest|Wald", "Jungle|Dschungel", "Mountain|Gebirge", "Polar|Polargebiete", "Urban|Stadt"])

sk("con", SO, "charisma", "acting", True, ("Con", 138), ("Überreden", 138),
   ["Fast Talking|Schnellreden", "Seduction|Verführung"])
sk("etiquette", SO, "charisma", "influence", True, ("Etiquette", 138), ("Gebräuche", 138),
   ["Corporate|Konzerne", "High Society|High Society", "Media|Medienwelt", "Mercenary|Söldner",
    "Street|Straße", "Yakuza|Yakuza"])
sk("impersonation", SO, "charisma", "acting", True, ("Impersonation", 138), ("Verkörperung", 139),
   ["Dwarf|Zwerg", "Elf|Elf", "Human|Mensch", "Ork|Ork", "Troll|Troll"])
sk("instruction", SO, "charisma", None, True, ("Instruction", 138), ("Unterricht", 138),
   ["Combat|Kampf", "Language|Sprachen", "Magical|Magisch", "Academic Knowledge|Akademisches Wissen",
    "Street Knowledge|Straßenwissen"])
sk("intimidation", SO, "charisma", None, True, ("Intimidation", 139), ("Einschüchtern", 138),
   ["Interrogation|Verhör", "Mental|Geistig", "Physical|Körperlich", "Torture|Folter"])
sk("leadership", SO, "charisma", "influence", True, ("Leadership", 139), ("Führung", 138),
   ["Command|Kommandieren", "Direct|Anleiten", "Inspire|Inspirieren", "Rally|Anspornen"])
sk("negotiation", SO, "charisma", "influence", True, ("Negotiation", 139), ("Verhandlung", 139),
   ["Bargaining|Feilschen", "Contracts|Verträge", "Diplomacy|Diplomatie"])
sk("performance", SO, "charisma", "acting", True, ("Performance", 139), ("Vorführung", 139),
   ["Presentation|Präsentation", "Acting|Schauspiel", "Comedy|Komik", "Musical Instrument|Musikinstrument",
    "Magic|Magie"])

# "By spell type" / "By spirit type": the books name two each ("etc."), all types here. The
# spirit types are Core's.
SPELLS = ["Combat Spells|Kampfzauber", "Detection Spells|Wahrnehmungszauber", "Health Spells|Heilzauber",
          "Illusion Spells|Illusionszauber", "Manipulation Spells|Manipulationszauber"]
SPIRITS = ["Spirits of Air|Luftgeister", "Spirits of Beasts|Geister des Tieres", "Spirits of Earth|Erdgeister",
           "Spirits of Fire|Feuergeister", "Spirits of Man|Geister des Menschen", "Spirits of Water|Wassergeister"]
sk("alchemy", M, "magic", "enchanting", False, ("Alchemy", 142), ("Alchemie", 142),
   ["Command|Befehl", "Contact|Kontakt", "Time|Zeit"] + SPELLS)
sk("arcana", M, "logic", None, False, ("Arcana", 142), ("Arkana", 142),
   ["Spell Design|Zauberdesign", "Focus Design|Fokusdesign", "Spirit Formula|Geisterformeln"])
sk("artificing", M, "magic", "enchanting", False, ("Artificing", 142), ("Fokusherstellung", 143),
   ["Focus Analysis|Fokusanalyse", "Crafting|Herstellung"])
sk("assensing", M, "intuition", None, False, ("Assensing", 142), ("Askennen", 142),
   ["Aura Reading|Aurenlesen", "Astral Signatures|Astrale Signaturen", "Metahumans|Metamenschen",
    "Spirits|Geister", "Foci|Foki", "Wards|Hüter"])
sk("astral-combat", M, "willpower", None, False, ("Astral Combat", 142), ("Astralkampf", 143),
   ["Magicians|Zauberer", "Spirits|Geister", "Mana Barriers|Manabarrieren"])
sk("banishing", M, "magic", "conjuring", False, ("Banishing", 142), ("Verbannen", 143),
   SPIRITS)
sk("binding", M, "magic", "conjuring", False, ("Binding", 142), ("Binden", 143),
   SPIRITS)
sk("counterspelling", M, "magic", "sorcery", False, ("Counterspelling", 142), ("Antimagie", 142), SPELLS)
sk("disenchanting", M, "magic", "enchanting", False, ("Disenchanting", 142), ("Entzaubern", 143),
   ["Alchemical Preparations|Alchemische Erzeugnisse", "Power Foci|Kraftfoki"])
sk("ritual-spellcasting", M, "magic", "sorcery", False, ("Ritual Spellcasting", 142), ("Ritualzauberei", 143),
   ["Anchored|Verankert", "Spell|Zauber"])
sk("spellcasting", M, "magic", "sorcery", False, ("Spellcasting", 143), ("Spruchzauberei", 143), SPELLS)
sk("summoning", M, "magic", "conjuring", False, ("Summoning", 143), ("Herbeirufen", 143),
   SPIRITS)

# GRW p.143 writes these as one word, but the sprites themselves with a hyphen (GRW p.255), as here.
sk("compiling", R, "resonance", "tasking", False, ("Compiling", 143), ("Kompilieren", 143),
   ["Data Sprites|Daten-Sprites", "Machine Sprites|Maschinen-Sprites"])
sk("decompiling", R, "resonance", "tasking", False, ("Decompiling", 143), ("Dekompilieren", 143),
   ["Courier Sprites|Kurier-Sprites", "Fault Sprites|Stör-Sprites"])
sk("registering", R, "resonance", "tasking", False, ("Registering", 143), ("Registrieren", 143),
   ["Crack Sprites|Infiltrator-Sprites", "Data Sprites|Daten-Sprites"])

sk("aeronautics-mechanic", T, "logic", "engineering", False, ("Aeronautics Mechanic", 143), ("Luftfahrtmechanik", 145),
   ["Aerospace|Raumfahrzeuge", "Fixed Wing|Starrflügler", "LTA (blimp)|Luftschiffe", "Rotary Wing|Rotormaschinen",
    "Tilt Wing|Kippflügler", "Vector Thrust|Vektorschubmaschinen"])
sk("animal-handling", T, "charisma", None, True, ("Animal Handling", 143), ("Tierführung", 146),
   ["Cat|Katzen", "Bird|Vögel", "Hell Hound|Höllenhunde", "Horse|Pferde", "Dolphin|Delfine",
    "Herding|Hüten", "Riding|Reiten", "Training|Abrichten"])
sk("armorer", T, "logic", None, True, ("Armorer", 143), ("Waffenbau", 146),
   ["Armor|Panzerung", "Artillery|Artillerie", "Explosives|Sprengstoffe", "Firearms|Feuerwaffen",
    "Melee Weapons|Nahkampfwaffen", "Heavy Weapons|Schwere Waffen", "Weapon Accessories|Waffenzubehör"])
sk("artisan", T, "intuition", None, False, ("Artisan", 143), ("Handwerk", 144),
   ["Cooking|Kochen", "Sculpting|Bildhauerei", "Drawing|Malerei", "Carpentry|Tischlerei"])
sk("automotive-mechanic", T, "logic", "engineering", False, ("Automotive Mechanic", 143), ("Fahrzeugmechanik", 144),
   ["Walker|Läufer", "Hover|Hovercrafts", "Tracked|Kettenfahrzeuge", "Wheeled|Radfahrzeuge"])
sk("biotechnology", T, "logic", "biotech", False, ("Biotechnology", 144), ("Biotechnologie", 144),
   ["Bioinformatics|Bioinformatik", "Bioware|Bioware", "Cloning|Klonen", "Gene Therapy|Gentherapie",
    "Vat Maintenance|Wartung von Zuchttanks"])
sk("chemistry", T, "logic", None, False, ("Chemistry", 144), ("Chemie", 144),
   ["Analytical|Analytische Chemie", "Biochemistry|Biochemie", "Inorganic|Anorganische Chemie",
    "Organic|Organische Chemie", "Physical|Physikalische Chemie"])
sk("computer", T, "logic", "electronics", True, ("Computer", 144), ("Computer", 144),
   ["Edit File|Datei Editieren", "Matrix Perception|Matrixwahrnehmung", "Matrix Search|Matrixsuche"])
sk("cybercombat", T, "logic", "cracking", True, ("Cybercombat", 144), ("Matrixkampf", 145),
   ["Devices|Geräte", "Grids|Gitter", "IC|IC", "Personas|Personas", "Sprites|Sprites"])
sk("cybertechnology", T, "logic", "biotech", False, ("Cybertechnology", 144), ("Kybernetik", 145),
   ["Bodyware|Bodyware", "Cyberlimbs|Cybergliedmaßen", "Headware|Headware", "Repair|Reparieren"])
sk("demolitions", T, "logic", None, True, ("Demolitions", 144), ("Sprengstoffe", 145),
   ["Commercial Explosives|Kommerzielle Sprengstoffe", "Defusing|Entschärfen",
    "Improvised Explosives|Improvisierte Sprengstoffe", "Plastic Explosives|Plastiksprengstoffe"])
sk("electronic-warfare", T, "logic", "cracking", False, ("Electronic Warfare", 144), ("Elektronische Kriegsführung", 144),
   ["Communications|Kommunikation", "Encryption|Verschlüsseln", "Jamming|Stören", "Sensor Operations|Sensoroperationen"])
sk("first-aid", T, "logic", "biotech", True, ("First Aid", 144), ("Erste Hilfe", 144),
   ["Gunshot Wounds|Schussverletzungen", "Resuscitation|Wiederbelebung", "Broken Bones|Knochenbrüche",
    "Burns|Verbrennungen"])
sk("forgery", T, "logic", None, True, ("Forgery", 144), ("Fälschen", 144),
   ["Counterfeiting|Produktfälschung", "Credstick Forgery|Credstickfälschung", "False ID|Falsche IDs",
    "Image Doctoring|Bildmanipulation", "Paper Forgery|Dokumentenfälschung"])
sk("hacking", T, "logic", "cracking", True, ("Hacking", 145), ("Hacking", 144),
   ["Devices|Geräte", "Files|Dateien", "Hosts|Hosts", "Personas|Personas"])
sk("hardware", T, "logic", "electronics", False, ("Hardware", 145), ("Hardware", 144),
   ["Commlinks|Kommlinks", "Cyberdecks|Cyberdecks", "Smartguns|Smartguns"])
sk("industrial-mechanic", T, "logic", "engineering", False, ("Industrial Mechanic", 145), ("Industriemechanik", 145),
   ["Electrical Power Systems|Elektrik", "Hydraulics|Hydraulik", "HVAC|Heizung & Lüftung",
    "Industrial Robotics|Industrieroboter", "Structural|Bautechnik", "Welding|Schweißen"])
sk("locksmith", T, "agility", None, False, ("Locksmith", 145), ("Schlosser", 145),
   ["Combination|Kombinationsschloss", "Keypad|Tastenfeld", "Maglock|Magschloss", "Tumbler|Schließzylinder",
    "Voice Recognition|Stimmerkennung"])
sk("medicine", T, "logic", "biotech", False, ("Medicine", 145), ("Medizin", 145),
   ["Cosmetic Surgery|Plastische Chirurgie", "Extended Care|Pflege", "Implant Surgery|Implantationschirurgie",
    "Magical Health|Magische Heilung", "Organ Culture|Organzüchtung", "Trauma Surgery|Unfallchirurgie"])
sk("nautical-mechanic", T, "logic", "engineering", False, ("Nautical Mechanic", 145), ("Seefahrtmechanik", 145),
   ["Motorboat|Motorboote", "Sailboat|Segelboote", "Ship|Schiffe", "Submarine|U-Boote"])
sk("navigation", T, "intuition", "outdoors", True, ("Navigation", 145), ("Navigation", 145),
   ["Augmented Reality Markers|AR-Wegweiser", "Celestial|Astronomische Navigation", "Compass|Kompass",
    "Maps|Karten", "GPS|GPS"])
sk("software", T, "logic", "electronics", False, ("Software", 145), ("Software", 145),
   ["Data Bombs|Datenbomben", "Editor|Editor", "Resonance Spike|Resonanzspike", "Tattletale|Petze"])

sk("gunnery", V, "agility", None, True, ("Gunnery", 146), ("Geschütze", 147),
   ["Artillery|Artillerie", "Ballistic|Feuerwaffen", "Energy|Energiewaffen", "Guided Missile|Lenkraketen",
    "Rocket|Raketen"])
sk("pilot-aerospace", V, "reaction", None, False, ("Pilot Aerospace", 146), ("Raumfahrzeuge", 147),
   ["Deep Space|Raumfahrt", "Launch Craft|Trägersysteme", "Remote Operation|Fernsteuerung",
    "Semiballistic|Semiballistisch", "Suborbital|Suborbital"])
sk("pilot-aircraft", V, "reaction", None, False, ("Pilot Aircraft", 147), ("Flugzeuge", 147),
   ["Fixed-Wing|Starrflügler", "Lighter-Than-Air|Luftschiffe", "Remote Operation|Fernsteuerung",
    "Rotary Wing|Rotormaschinen", "Tilt Wing|Kippflügler", "Vectored Thrust|Vektorschubmaschinen"])
sk("pilot-exotic-vehicle", V, "reaction", None, False, ("Pilot Exotic Vehicle", 147), ("Exotisches Fahrzeug", 147), [])
sk("pilot-ground-craft", V, "reaction", None, True, ("Pilot Ground Craft", 147), ("Bodenfahrzeuge", 147),
   ["Bike|Motorräder", "Hovercraft|Hovercrafts", "Remote Operation|Fernsteuerung", "Tracked|Kettenfahrzeuge",
    "Wheeled|Autos"])
sk("pilot-walker", V, "reaction", None, False, ("Pilot Walker", 147), ("Läufer", 147),
   ["Biped|Zweibeiner", "Multiped|Vielbeiner", "Quadruped|Vierbeiner", "Remote|Fernsteuerung"])
sk("pilot-watercraft", V, "reaction", None, True, ("Pilot Watercraft", 147), ("Schiffe", 147),
   ["Hydrofoil|Tragflächenboote", "Motorboat|Motorboote", "Remote Operation|Fernsteuerung", "Sail|Segelboote",
    "Ship|Großschiffe", "Submarine|U-Boote"])

NOTES = {
    "performance": "# Magic: FA p.34 / VK p.41 (Charlatan).",
    "biotechnology": "# EN p.144 lists no group, the EN skill group table (p.153) and GRW p.144 say Biotech.",
    "free-fall": "# Union of both editions: Low Altitude and Static Line are EN only, Rappelling is DE only.",
    "perception": "# Numinous Perception is DE only (GRW p.133); English name from Chummer.",
    "exotic-melee-weapon": "# Taken once per weapon (Core p.90, GRW p.74 + p.130).",
    "exotic-ranged-weapon": "# Taken once per weapon (Core p.90 + p.131, GRW p.74 + p.130).",
    "pilot-exotic-vehicle": "# Taken once per vehicle (Core p.90 + p.147, GRW p.74 + p.147).",
}
NOTES["flight"] = ("# Used like Running and Swimming (Core p.394 / GRW p.394). A drake may add it to the Athletics\n"
                   "# group in play (stage 10); before that it is bought on its own.")
SPECIFIC = {"exotic-melee-weapon", "exotic-ranged-weapon", "pilot-exotic-vehicle"}

# id -> (comment, requires). Rulings A8-A12 (user, 2026-12-19).
def mt(*types):
    return ", ".join(f'{{ magic-type = "magic-type/{t}" }}' for t in types)
GROUP_NOTE = ("# Magicians and mystic adepts; aspected magicians only their aspect's group, adepts none\n"
              "# (Core p.69 + p.89 / GRW p.70 + p.75).")
ASTRAL_NOTE = ("# Awakened only (Core p.142); GRW p.142 adds adepts, DE wins (ruling A8). Aspected\n"
               "# magicians keep it (ruling A10).")
REQUIRES = {}
for group, skills in [("sorcery", ["counterspelling", "ritual-spellcasting", "spellcasting"]),
                      ("conjuring", ["banishing", "binding", "summoning"]),
                      ("enchanting", ["alchemy", "artificing", "disenchanting"])]:
    for id in skills:
        REQUIRES[id] = (GROUP_NOTE, f'{{ any = [{mt("magician", "mystic-adept")}, {{ aspect = "skill-group/{group}" }}] }}')
REQUIRES["spellcasting"] = (GROUP_NOTE + "\n# Adepts with Adept Spell too (HT p.190 / HZ p.183).",
                            f'{{ any = [{mt("magician", "mystic-adept")}, {{ aspect = "skill-group/sorcery" }}, {{ adept-power = "adept-power/adept-spell" }}] }}')
REQUIRES["astral-combat"] = (ASTRAL_NOTE, f'{{ any = [{mt("magician", "mystic-adept", "adept", "aspected-magician")}] }}')
REQUIRES["assensing"] = (ASTRAL_NOTE + "\n# Adepts and mystic adepts only with Astral Perception (Core p.69 / GRW p.70, rulings A11\n"
                         "# and Q7a).",
                         f'{{ any = [{mt("magician", "aspected-magician")}, {{ adept-power = "adept-power/astral-perception" }}] }}')
for id in ["compiling", "decompiling", "registering"]:
    REQUIRES[id] = ("# Technomancers only (Core p.143 / GRW p.143).", '{ magic-type = "magic-type/technomancer" }')

REQUIRES["flight"] = ("# Drakes that can fly (HS p.164-165 / CK p.160-161).",
                      '{ any = [{ drake-power = "drake-power/flight" }, { drake-power = "drake-power/magical-flight" }] }')

# What limits the test on a skill: of the character, or of what the test is made with. From the
# tests of Core; Animal Handling SG, Survival GRW. Flight has none in print and is taken like the
# rest of Athletics, and technical skills without a test like the others.
LIMITS = {
    "physical": ["unarmed-combat", "diving", "escape-artist", "flight", "free-fall", "gymnastics", "palming", "running",
                 "sneaking", "swimming", "locksmith"],
    "social": [s[0] for s in S if s[1] == SO] + ["animal-handling"],
    "astral": ["assensing", "astral-combat", "banishing", "counterspelling", "disenchanting"],
    "force": ["alchemy", "artificing", "binding", "ritual-spellcasting", "spellcasting", "summoning"],
    "level": ["compiling", "decompiling", "registering"],
    "matrix": ["computer", "cybercombat", "electronic-warfare", "hacking"],
    "accuracy": [s[0] for s in S if s[1] == C and s[0] != "unarmed-combat"] + ["gunnery"],
    "handling": [s[0] for s in S if s[0].startswith("pilot-")],
}
LIMIT = {id: limit for limit, ids in LIMITS.items() for id in ids}
assert set(LIMIT) <= {s[0] for s in S}

def slug(s):
    return re.sub(r"[^a-z0-9]+", "-", s.lower().replace("&", "")).strip("-")

rules = []
for id, cat, attr, group, default, en, de, specs in S:
    ids = ["lta" if e.startswith("LTA") else slug(e) for e in (x.split("|")[0] for x in specs)]
    assert len(set(ids)) == len(ids), id
    lines = []
    if id in NOTES:
        lines.append(NOTES[id])
    lines += ["[[skill]]", f"id = {q('skill/' + id)}", f"category = {q(cat)}", f"attribute = {q(attr)}",
              f"limit = {q(LIMIT.get(id, 'mental'))}"]
    if group:
        lines.append(f"group = {q('skill-group/' + group)}")
    lines.append(f"defaultable = {'true' if default else 'false'}")
    if id in SPECIFIC:
        lines.append("specific = true")
    if ids:
        lines.append("specializations = [" + ", ".join(q(i) for i in ids) + "]")
    if id == "artisan":
        lines += ["# Taken with a specialization naming the craft: GRW p.144 errata, EN is silent; paid at",
                  "# the usual cost (ruling, user 2026-12-21).",
                  "specialization-required = true"]
    if id in REQUIRES:
        note, req = REQUIRES[id]
        lines += [note, f"requires = {req}"]
    elif id == "arcana":
        lines.append("# Open to everyone: GRW p.142 allows non-magic users, EN is silent (ruling A9).")
    rules.append("\n".join(lines))

def texts(lang, book):
    out = []
    for id, cat, attr, group, default, en, de, specs in S:
        name, page, *other = en if lang == "en" else de
        block = [f'["skill/{id}"]', f"name = {q(name)}", f"source = {{ book = {q('book/' + (other[0] if other else book))}, page = {page} }}"]
        pairs = []
        for spec in specs:
            e, d = spec.split("|")
            n = e if lang == "en" else d
            if n:
                pairs.append(f"{'lta' if e.startswith('LTA') else slug(e)} = {q(n)}")
        if pairs:
            block += ["", f'["skill/{id}".specializations]'] + pairs
        out.append("\n".join(block))
    return "\n\n".join(out) + "\n"

def groups(lang, book, page):
    col = 1 if lang == "en" else 2
    return "\n\n".join(f"[{q('skill-group/' + g[0])}]\nname = {q(g[col])}\nsource = {{ book = {q('book/' + book)}, page = {page} }}" for g in GROUPS) + "\n"

write("data/skills.toml", "\n\n".join(rules) + "\n")
write("data/skill-groups.toml", "\n\n".join(f"[[skill-group]]\nid = {q('skill-group/' + g[0])}" for g in GROUPS) + "\n")
write("data/lang/en/skills.toml", texts("en", "sr5"))
write("data/lang/de/skills.toml", texts("de", "sr5-de"))
write("data/lang/en/skill-groups.toml", groups("en", "sr5", 153))
write("data/lang/de/skill-groups.toml", groups("de", "sr5-de", 152))
print(len(S), "skills,", len(GROUPS), "groups")
