# Generates data/lifestyles.toml, data/lifestyle-options.toml, data/entertainments.toml and
# their en/de text files. Usage: python -I tools/gen_lifestyles.py .
# Pages: Core p.95, 369-371 / GRW p.79, 372-375; Run Faster p.216-226 / Schattenläufer
# p.220-231; Hard Targets p.139-142 / Harte Ziele p.135-137. Hospitalized is left out: nobody can own it.
import sys, pathlib

sys.path.insert(0, str(pathlib.Path(__file__).parent))  # -I leaves tools/ off sys.path
from gen_common import q, write, texts

def en(name, page):
    return (name, page, "rf")

def de(name, page):
    return (name, page, "sl-de")

def ht(name, page):
    return (name, page, "ht")

def hz(name, page):
    return (name, page, "hz")

def when(kind, by, condition, pool=""):
    return f"effects = [{{ {kind} = {{ {pool}by = {by}, when = {q('condition/' + condition)} }} }}]"

# id, en, de, nuyen a month, starting nuyen (dice, times), the next higher one, tier,
# (level, maximum) of comforts, security and neighborhood, points, extra lines.
L = [
    ("street", ("Street", 369), ("Straße", 372), 0, (1, 20), "squatter", 0, ((0, 1), (0, 1), (0, 1)), 2,
     ["no-options = true", "level-cost = 50"]),
    ("squatter", ("Squatter", 369), ("Squatter", 372), 500, (2, 40), "low", 1, ((1, 2), (1, 2), (1, 2)), 2, []),
    ("low", ("Low", 369), ("Unterschicht", 372), 2000, (3, 60), "middle", 2, ((2, 3), (2, 3), (2, 3)), 3, []),
    ("middle", ("Middle", 369), ("Mittelschicht", 372), 5000, (4, 100), "high", 3, ((3, 4), (3, 4), (4, 5)), 4, []),
    ("high", ("High", 369), ("Oberschicht", 372), 10000, (5, 500), "luxury", 4, ((4, 6), (4, 6), (5, 6)), 6,
     ["covers-upkeep = true"]),
    ("luxury", ("Luxury", 369), ("Luxus", 372), 100000, (6, 1000), None, 5, ((5, 7), (5, 8), (5, 7)), 12,
     ["covers-upkeep = true"]),
    # Starting nuyen by Harte Ziele p.135 (DE wins; Hard Targets p.140 puts it with Street). Its
    # points and maximum count Not a Home already (sample Hard Targets p.142).
    ("bolt-hole", en("Bolt Hole", 216), de("Schlupfwinkel", 221), 1000, (2, 40), "low", 1, ((1, 2), (1, 4), (1, 4)), 4,
     ["special = true", "unused-is-free = true", 'included = ["lifestyle-option/not-a-home"]', 'without = ["service", "outing"]']),
    ("traveler", en("Traveler", 218), de("Reisender", 222), 3000, (3, 60), "middle", 2, ((2, 4), (2, 4), (2, 4)), 2,
     ["special = true", "rolls-points = true", 'provides = ["asset", "service"]', 'without = ["outing"]']),
    ("commercial", en("Commercial", 218), de("Geschäftslokal", 223), 8000, (4, 100), "high", 3, ((3, 4), (3, 7), (4, 6)), 4,
     ["special = true", "hit-saves = 1000"]),
]
LIFESTYLE_NOTES = {
    "street": (["Assets and services have to be open to the public"],
               ["Einrichtung und Dienstleistungen müssen öffentlich zugänglich sein"]),
    "bolt-hole": (["Threshold +4 on tests to track someone who hides here", "Costs nothing in a month it isn't used"],
                  ["Schwellenwert +4 bei Proben, um jemanden zu finden, der sich hier versteckt",
                   "Kostet nichts in Monaten, in denen er nicht benutzt wird"]),
    "traveler": (["A new place every month; the gamemaster decides what it offers"],
                 ["Jeden Monat ein neuer Ort; was er bietet, bestimmt der Spielleiter"]),
    "commercial": (["Charisma + Etiquette (Corporate) [Social] at the start of a month: 1,000¥ less for each hit",
                    "A storefront with permits to sell some legal goods, not a residence"],
                   ["Gebräuche (Konzern) + Charisma [Sozial] zu Beginn eines Monats: 1.000 ¥ weniger pro Erfolg",
                    "Ein Geschäft mit Lizenzen für bestimmte legale Waren, keine richtige Wohnung"]),
}

# id, en, de, lines, notes in English and German.
O = [
    ("special-work-area", ("Special Work Area", 370), ("Spezieller Arbeitsbereich", 374),
     ["cost = 1000", when("limit", 2, "in-the-special-work-area")], [], []),
    ("extra-secure", ("Extra Secure", 370), ("Besonders sicher", 374), ["percent = 20", "response = 1"],
     ["Security responds as if the area were one level better"],
     ["Sicherheitskräfte reagieren wie in einer um eine Stufe besseren Gegend"]),
    ("obscure", ("Obscure/Difficult to Find", 370), ("Schwer zu finden", 374),
     ["percent = 10", "points = 1", 'excludes = ["entertainment/discreet-deliveryman", "entertainment/candyman"]'],
     ["Others have -2 dice on Sneaking tests near the home"],
     ["Andere haben -2 Würfel auf Schleichen-Proben in der Nähe der Wohnung"]),
    # Ruling (user 2026-12-24): Cramped and Dangerous Area give the 1 point of RF p.224 /
    # SL p.229 for negative options, though their entries don't repeat it.
    ("cramped", ("Cramped", 370), ("Beengt", 374),
     ["percent = -10", "points = 1", when("limit", -2, "in-the-cramped-home", 'pool = { attribute = "logic" }, ')],
     [], []),
    ("dangerous-area", ("Dangerous Area", 370), ("Gefährliche Gegend", 374), ["percent = -20", "points = 1", "response = -1"],
     ["Security responds as if the area were one level worse"],
     ["Sicherheitskräfte reagieren wie in einer um eine Stufe schlechteren Gegend"]),
    ("angry-drunk", en("Angry Drunk Reputation", 224), de("Ruf: Aggressiver Säufer", 231),
     ["points = 1", 'excludes = ["entertainment/local-bar-patron", "entertainment/patron-private-club"]', "excludes-everywhere = true"],
     ["Many bars know your picture or ban you; the reputation stays behind when you move away"],
     ["Viele Bars kennen dein Bild oder haben dich ausgesperrt; bei einem Umzug bleibt der Ruf zurück"]),
    # Ruling (user 2026-12-24): level and maximum of both rise, as in RF p.224-225; SL p.231
    # leaves out the Security maximum.
    ("corporate-owned", en("Corporate Owned", 224), de("Konzerngebiet", 231),
     ["points = -3", "levels = { comforts = 1, security = 1 }", "maximums = { comforts = 1, security = 1 }",
      'requires = { quality-option = { id = "quality/sinner-layered", options = ["corporate", "corporate-limited"] } }'], [], []),
    ("hotel-california", en("Hotel California", 226), de("Hotel California", 230), ["points = 1"],
     ["You can come and go in a limited window only"],
     ["Betreten und Verlassen ist nur in bestimmten Zeitfenstern möglich"]),
    ("maid-is-out", en("Maid Is Out", 226), de("Die Putzfrau hat Urlaub", 229),
     ["points = 1", "maximums = { comforts = -1 }", 'excludes = ["entertainment/cleaning", "entertainment/cleaning-mage", "entertainment/cleaning-pollution"]'],
     ["Fatigue damage +1 for environmental allergies"], ["Erschöpfungsschaden +1 bei Umweltallergien"]),
    ("not-a-home", en("Not a Home", 226), de("Kein schönes Heim", 231), ["points = 1", "maximums = { comforts = -1 }"],
     ["No plumbing and possibly no privacy"], ["Kein Wasseranschluss und vielleicht keine Privatsphäre"]),
    ("safehouse", en("Safehouse", 226), de("Safehouse", 231), ["cost = 500", 'provides = ["asset"]'],
     ["Others have -4 dice on tests to track someone who stays here", "The owner decides which assets there are, and the house rules"],
     ["Andere haben -4 Würfel auf Proben, um jemanden zu finden, der hier wohnt",
      "Der Besitzer bestimmt die Einrichtung und die Hausordnung"]),
    ("thrifty", en("Thrifty", 226), de("Billige Absteige", 229), ["points = -2", "cost = -1000", 'only = "lifestyle/traveler"'],
     ["The shower is lukewarm and the walls are thin"], ["Die Dusche ist lauwarm, und die Wände sind dünn"]),
    ("w-zone", en("W Zone", 226), de("W-Zone", 231), ["points = 1", "levels = { neighborhood = -1 }", "remote = true"],
     ["In the wilderness: a spotty grid, no public power, the next public transportation is two hours away"],
     ["In der Wildnis: das Gitter ist lückenhaft, kein öffentlicher Strom, die nächste Haltestelle ist zwei Stunden entfernt"]),
    ("one-good-thing", en("One Good Thing About This Place", 226), de("Ein Gutes hat es ja", 230),
     ['on = "small-asset"', 'only = "lifestyle/traveler"'],
     ["Wherever you end up, the place has this asset"], ["Diese Einrichtung gibt es überall, wo du unterkommst"]),
    ("cramped-workplace", en("Cramped", 225), de("Beengt", 229),
     ['on = "workplace"', "percent = -10", "points = 1", when("limit", -2, "in-the-cramped-workplace")], [], []),
    ("safety-third", en("Safety Third", 226), de("Kein Arbeitsschutz", 230),
     ['on = "workplace"', "repeatable = true", "points = 1",
      'requires = { any = [{ gear = "tool/shop" }, { gear = "tool/facility" }] }',
      when("glitch", -1, "in-the-hazardous-workplace")], [], []),
    ("work-area-workplace", en("Special Work Area", 226), de("Spezieller Arbeitsbereich", 231),
     ['on = "workplace"', "repeatable = true", "cost = 1000", when("limit", 2, "in-the-equipped-workplace")], [], []),
    ("dug-a-hole", ht("Dug a Hole", 141), hz("Eingegraben", 137), ["cost = 2000", 'only = "lifestyle/bolt-hole"'],
     ["Threshold another +2 on tests to track someone who hides here"],
     ["Schwellenwert nochmals +2 bei Proben, um jemanden zu finden, der sich hier versteckt"]),
    # Neither book prints a point with the gremlins and No Masters: the 1 point of SL p.229 for
    # negative options, like Cramped and Dangerous Area.
    *((f"household-gremlins-{n}", ht(f"Household Gremlins {n}", 141), hz(f"Haushaltsgremlins {n}", 137),
       [f"cost = {-300 * n}", "points = 1", f"breaks = {n}", f"needs-levels = {{ comforts = {n} }}",
        f'excludes-options = ["lifestyle-option/household-gremlins-{3 - n}"]'],
       [f"1D6 every month: on a hit something breaks, Comforts & Necessities -{n} for that month"],
       [f"Jeden Monat 1W6: bei einem Erfolg geht etwas kaputt, Komfort & Grundversorgung -{n} für diesen Monat"])
      for n in (1, 2)),
    # The level by Harte Ziele; Hard Targets only takes 1 off the threshold and the dice.
    ("lax-security", ht("Lax Security", 141), hz("Lasche Sicherheit", 137), ["points = 1", "levels = { security = -1 }"],
     ["The security measures are out of date"], ["Die Sicherheitsmaßnahmen sind veraltet"]),
    ("limited-space", ht("Limited Building Space", 141), hz("Wenig Wohnraum", 137),
     ["points = 1", when("dice", -1, "in-the-crowded-home")],
     ["Room for the people who live there, not for guests"], ["Platz für die Bewohner, aber nicht für Gäste"]),
    ("no-masters", ht("No Masters", 141), hz("Keine Herren", 137),
     ["percent = -10", "points = 1", 'excludes-options = ["lifestyle-option/corporate-owned"]',
      'requires = { not = { quality-option = { id = "quality/sinner-layered", options = ["corporate", "corporate-limited"] } } }'],
     ["You live with a group that rejects all rule and have to help the community"],
     ["Du wohnst bei einer Gruppe, die jede Herrschaft ablehnt, und musst der Gemeinschaft helfen"]),
    ("rough-neighborhood", ht("Rough Neighborhood", 141), hz("Raue Wohngegend", 137),
     ["points = 1", "levels = { neighborhood = -1 }"],
     ["Gangs and crime; nobody goes out unprotected"], ["Gangs und Verbrechen; niemand geht ungeschützt auf die Straße"]),
]

REPAIR = ("Repairs {} a week for free with the right Shop, 2 with the right Facility",
          "Repariert {} pro Woche kostenlos mit dem passenden Laden, 2 mit der passenden Werkstatt")
VEHICLE = REPAIR[0].format("1 box of vehicle damage"), REPAIR[1].format("1 Kästchen Fahrzeugschaden")
SERVANTS = ("As many as the level of Comforts & Necessities; 6 dice on their tests, and they help with extended tests at home",
            "So viele wie die Stufe von Komfort & Grundversorgung; 6 Würfel bei Proben, helfen bei Ausgedehnten Proben zu Hause")
FOOD = "Fatigue damage -1 for food allergies", "Erschöpfungsschaden -1 bei Lebensmittelallergien"

# id, en, de, kind, points, nuyen a month, lowest lifestyle that pays for it, extra lines,
# notes in English and German.
E = [
    ("armory", en("Armory", 220), de("Waffenkammer", 229), "asset", 2, 1000, "high", [],
     ["Ammo and a duplicate of one firearm bought at creation",
      "With the right tool kit, repairs 1 point of Accuracy or AP a week for free, 1 of Reach in two weeks"],
     ["Munition und ein Ersatzexemplar einer bei der Erschaffung gekauften Schusswaffe",
      "Repariert mit der passenden Werkzeugkiste 1 Punkt Präzision oder DK pro Woche kostenlos, 1 Punkt Reichweite in zwei Wochen"]),
    ("cleaning", en("Cleaning Service", 220), de("Reinigungsdienst", 228), "service", 1, 100, "high", ["repeatable = true"],
     ["Home and clothes; again for garden, barber or car"], ["Wohnung und Kleidung; nochmals für Garten, Friseur oder Auto"]),
    ("cleaning-mage", en("Cleaning Service, Mage Sensitive", 221), de("Magischer Reinigungsdienst", 228), "service", 1, 200, "high",
     ["repeatable = true"],
     ["Leaves no material link to you for ritual magic"], ["Hinterlässt keine materielle Verbindung für Ritualmagie"]),
    ("cleaning-pollution", en("Cleaning Service, Pollution Sensitive", 221), de("Reinigungsdienst, Allergenreinigung", 228),
     "service", 1, 400, "high", ["repeatable = true"],
     ["Fatigue damage -1 for environmental allergies"], ["Erschöpfungsschaden -1 bei Umweltallergien"]),
    ("discreet-cleaning", en("Discreet Cleaning Service", 221), de("Cleaner", 225), "service", 4, 10000, None, [],
     ["Bullet holes, blood and the astral, gone within 24 hours; one body a month"],
     ["Einschusslöcher, Blut und Astralraum in weniger als 24 Stunden; eine Leiche pro Monat"]),
    ("discreet-deliveryman", en("Discreet Deliveryman", 221), de("Diskreter Lieferant", 225), "service", 3, 100, None, [],
     ["Brings food and legal items up to Availability 8 unnoticed (Sneaking 14 dice, Edge 4)"],
     ["Bringt unbemerkt Essen und legale Gegenstände bis Verfügbarkeit 8 (Schleichen 14 Würfel, Edge 4)"]),
    ("candyman", en("Candyman", 221), de("Geheimkurier", 225), "service", 3, 1000, None, [],
     ["Brings items up to Availability 16 unnoticed, restricted and forbidden ones too (Sneaking 14 dice, Edge 4)"],
     ["Bringt unbemerkt Gegenstände bis Verfügbarkeit 16, auch eingeschränkte und verbotene (Schleichen 14 Würfel, Edge 4)"]),
    # Body by the errata of Schattenläufer p.226; both books print 4 and 5.
    ("garage-car", en("Garage: Car, Body 14 or Less", 221), de("Garage: Auto, Rumpf 14 oder weniger", 226), "asset", 1, 50, "middle",
     ["repeatable = true", "workplace = true"], [VEHICLE[0]], [VEHICLE[1]]),
    ("garage-large-car", en("Garage: Car, Body 15 or More", 221), de("Garage: Auto, Rumpf 15 oder mehr", 226), "asset", 2, 100, "middle",
     ["repeatable = true", "workplace = true"], [VEHICLE[0]], [VEHICLE[1]]),
    ("garage-boat", en("Garage: Boat", 221), de("Garage: Boot", 226), "asset", 3, 5000, "high",
     ["repeatable = true", "workplace = true"], ["With space on a dock", VEHICLE[0]], ["Mit Liegeplatz", VEHICLE[1]]),
    ("garage-helicopter", en("Garage: Helicopter", 221), de("Garage: Hubschrauber", 226), "asset", 4, 10000, "luxury",
     ["repeatable = true", "workplace = true"], ["With access to a helicopter pad", VEHICLE[0]],
     ["Mit Zugang zu einem Hubschrauberlandeplatz", VEHICLE[1]]),
    ("garage-airplane", en("Garage: Airplane", 221), de("Garage: Flugzeug", 226), "asset", 4, 20000, "luxury",
     ["repeatable = true", "workplace = true"], [VEHICLE[0]], [VEHICLE[1]]),
    ("greenhouse", en("Greenhouse", 221), de("Gewächshaus", 227), "asset", 2, 500, "high", [], [FOOD[0]], [FOOD[1]]),
    ("grid-subscription", en("Grid Subscription", 222), de("Gitter-Abo", 227), "asset", 1, 50, "middle", [],
     ["Current music, trideo and your own files from anywhere"], ["Aktuelle Musik, Trideos und eigene Daten von überall"]),
    ("local-grid", ht("Grid Subscription: Local Grid", 140), hz("Gitter-Abo: Lokales Gitter", 136), "asset", 1, 50, "middle",
     ["automatic = true", 'replaces = "entertainment/grid-subscription"'],
     ["Current music, trideo and your own files on the local grid"], ["Aktuelle Musik, Trideos und eigene Daten im Lokalen Gitter"]),
    ("global-grid", ht("Grid Subscription: Global Grid", 140), hz("Gitter-Abo: Globales Gitter", 136), "asset", 1, 250, "high",
     ["automatic = true"],
     ["Current music, trideo and your own files on one global grid"], ["Aktuelle Musik, Trideos und eigene Daten in einem Globalen Gitter"]),
    ("gym", en("Gym", 222), de("Fitnessraum", 225), "asset", 2, 300, "middle", ['effects = [{ training = { of = { attributes = "physical" }, percent = -20 } }]'],
     ["Physical attributes take 20% less training time"], ["Trainingszeit für körperliche Attribute -20 %"]),
    # From the street by Harte Ziele; Hard Targets says Squatter.
    ("hunting-gathering", ht("Subsistence Hunting/Gathering", 140), hz("Jagen und Sammeln", 136), "outing", 1, 15, "street",
     ["max-points = 4", "further-cost = 15", "hunting = true"],
     ["Survival + Willpower [points] every month, no Edge, threshold the level of Comforts & Necessities",
      "Each net hit raises that level by 1 for the month; a glitch lowers it by 1, a critical glitch by 2"],
     ["Jeden Monat Survival + Willenskraft [Punkte], ohne Edge, Schwellenwert die Stufe von Komfort & Grundversorgung",
      "Jeder Nettoerfolg erhöht diese Stufe für den Monat um 1; ein Patzer senkt sie um 1, ein Kritischer Patzer um 2"]),
    ("indoor-arboretum", en("Indoor Arboretum", 222), de("Orangerie", 227), "asset", 2, 500, "high", [],
     ["Fatigue damage -1 for pollution allergies", "A bright spot in the astral"],
     ["Erschöpfungsschaden -1 bei Allergien gegen Schadstoffe", "Ein heller Ort im Astralraum"]),
    ("local-bar-patron", en("Local Bar Patron", 222), de("Stammkneipe", 228), "outing", 1, 25, "low",
     ["repeatable = true", "named = true"], ["Food and drinks there are paid for"], ["Essen und Trinken dort sind bezahlt"]),
    ("merchandise-goods", en("Merchandise: Goods (Specific Item)", 222), de("Einzelhandel: Waren (bestimmte Warenart)", 225),
     "service", 1, 10000, "commercial", ["max-points = 4", "further-cost = 5000", "named = true"],
     ["Sells legal goods up to Availability 3 and low quality, +2 and better quality for each further point",
      "10% off for you, and finding them takes hours instead of days"],
     ["Verkauft legale Waren bis Verfügbarkeit 3 in geringer Qualität, +2 und bessere Qualität für jeden weiteren Punkt",
      "10 % Rabatt für dich, und das Auftreiben dauert Stunden statt Tage"]),
    ("merchandise-pawn-shop", en("Merchandise: Pawn Shop/Thrift Store", 222), de("Einzelhandel: Pfandleihe/Secondhand-Laden", 225),
     "service", 2, 10000, "commercial", [],
     ["Fences any used legal goods within a week at 15% of the price"],
     ["Verkauft alle gebrauchten legalen Waren innerhalb einer Woche zu 15 % des Preises"]),
    ("merchandise-used-goods", en("Merchandise: Used Goods (Specific Item)", 222), de("Einzelhandel: Gebrauchtwaren (bestimmte Warenart)", 225),
     "service", 2, 10000, "commercial", ["named = true"],
     ["Half the threshold to find a buyer for them, or sells them at once at 25% of the price"],
     ["Halber Schwellenwert, um einen Käufer dafür zu finden, oder sofortiger Verkauf zu 25 % des Preises"]),
    ("panic-room", en("Panic Room", 222), de("Panikraum", 227), "asset", 2, 1000, "high", [],
     ["Three by three meters of structural material with a Rating 5 lock"],
     ["Drei mal drei Meter aus tragendem Material mit einem Schloss der Stufe 5"]),
    ("patron-concerts", en("Patron of the Arts: Concerts or Sport Events", 223), de("Förderer der Künste: Rockkonzerte/Sportveranstaltungen", 226),
     "outing", 1, 100, "middle", ["repeatable = true", "named = true"], ["Front row, food and drinks included"],
     ["Beste Plätze, Essen und Trinken inklusive"]),
    ("patron-private-club", en("Patron of the Arts: Private Club", 223), de("Förderer der Künste: Privatclub", 226),
     "outing", 1, 200, "high", ["repeatable = true", "named = true"], ["No waiting in line, food and drinks included"],
     ["Kein Anstehen, Essen und Trinken inklusive"]),
    ("patron-public", en("Patron of the Arts: Public Entertainment", 223), de("Förderer der Künste: Öffentliche Einrichtungen", 226),
     "outing", 1, 75, "low", ["repeatable = true", "named = true"], ["A zoo or a museum, food and drinks included"],
     ["Ein Zoo oder Museum, Essen und Trinken inklusive"]),
    ("patron-theme-park", en("Patron of the Arts: Theme Park", 223), de("Förderer der Künste: Themenpark", 226),
     "outing", 1, 100, "middle", ["repeatable = true", "named = true"], ["Food and drinks included"],
     ["Essen und Trinken inklusive"]),
    ("private-room", en("Private Room", 223), de("Rückzugsraum", 228), "asset", 1, 20, "squatter", [],
     ["Full cover, and -4 dice on Perception tests to notice someone inside"],
     ["Volle Deckung und -4 Würfel auf Wahrnehmungsproben, um jemanden darin zu bemerken"]),
    ("public-transportation", en("Public Transportation", 223), de("Öffentlicher Nahverkehr", 227), "service", 1, 50, "low",
     ["repeatable = true", "named = true"], ["A monthly pass for one city"], ["Eine Monatskarte für eine Stadt"]),
    ("railway-pass", en("Railway Pass", 223), de("Regionalverkehr", 228), "service", 1, 75, "middle",
     ["repeatable = true", "named = true"], ["Trains between two cities, border fees included"],
     ["Züge zwischen zwei Städten, Grenzgebühren inklusive"]),
    ("servants-drones", ht("Servants: Drones", 141), hz("Dienstboten: Drohnen", 136), "service", 1, 7000, "high", [],
     [SERVANTS[0]], [SERVANTS[1]]),
    ("servants-metahumans", ht("Servants: Metahumans", 141), hz("Dienstboten: Metamenschen", 136), "service", 2, 15000, "luxury", [],
     [SERVANTS[0]], [SERVANTS[1]]),
    ("servants-zombies", ht("Servants: Zombies", 141), hz("Dienstboten: Zombies", 136), "service", 2, 20000, "high", [],
     [SERVANTS[0], "Illegal outside the Caribbean League"], [SERVANTS[1], "Außerhalb der Karibischen Liga illegal"]),
    ("shooting-range", en("Shooting Range", 223), de("Schießstand", 228), "asset", 2, 500, "high", ['effects = [{ training = { of = { group = "skill-group/firearms" }, percent = -10 } }]'],
     ["Firearms skills take 10% less training time"], ["Trainingszeit für Feuerwaffen-Fertigkeiten -10 %"]),
    ("soy-processing-unit", en("Soy Processing Unit", 223), de("Sojabereiter", 228), "asset", 1, 20, "middle", [], [FOOD[0]], [FOOD[1]]),
    ("sports-court", en("Sports Court, Small (Sport)", 224), de("Sportplatz, klein (Sportart)", 228), "asset", 2, 300, "high", ["named = true", 'effects = [{ training = { of = { group = "skill-group/athletics" }, percent = -10 } }]'],
     ["Athletics skills take 10% less training time"], ["Trainingszeit für Athletik-Fertigkeiten -10 %"]),
    ("swimming-pool", en("Swimming Pool", 224), de("Swimmingpool", 229), "asset", 1, 100, "middle", [],
     ["Clean and deep enough for exercise"], ["Sauber und tief genug zum Trainieren"]),
    ("walk-in-freezer", en("Walk-in Freezer", 224), de("Kühlkammer", 227), "asset", 1, 1000, "commercial", [],
     ["Stores whatever needs to stay cold"], ["Lagert alles, was kalt bleiben muss"]),
    # "Medium; must include Commercial": the character has to have a Commercial lifestyle, this
    # one or another (ruling, user 2026-12-25).
    ("workshop", en("Workshop/Facility", 224), de("Werkstattgebäude", 229), "asset", 2, 2500, "middle",
     ["workplace = true", 'needs-lifestyle = "lifestyle/commercial"'],
     [REPAIR[0].format("1 box of gear damage")], [REPAIR[1].format("1 Kästchen Schaden an Ausrüstung")]),
    ("yard", en("Yard", 224), de("Hof", 227), "asset", 2, 50, "low", ["repeatable = true"],
     ["50 to 200 square meters outdoors, enough for a car or a ritual circle; again for more"],
     ["50 bis 200 Quadratmeter im Freien, genug für ein Auto oder einen Ritualkreis; nochmals für mehr"]),
    # One entry in the books for either room.
    ("zen-den", en("Zen Den", 224), de("Hobbyraum", 227), "asset", 2, 100, "middle",
     [when("dice", 1, "in-the-zen-den")], [], []),
    ("bat-cave", en("Bat Cave", 224), de("Bat-Höhle", 227), "asset", 2, 100, "middle",
     [when("dice", 1, "in-the-bat-cave")], ["Holds up to three kits"], ["Fasst bis zu drei Werkzeugkisten"]),
]

def entry(table, id, *lines):
    return "\n".join([f"[[{table}]]", f"id = {q(table + '/' + id)}", *(l for l in lines if l)])

lifestyles = ["# Core p.95, p.369 / GRW p.79, p.372; Run Faster p.216-218 / Schattenläufer p.221-223.\n"
              "# `cost` in nuyen a month, `next`: the next higher one, `tier`: their order (Hard Targets\n"
              "# p.139), `levels`: level and maximum, `level-cost`: of a raised level instead of 10%,\n"
              "# `covers-upkeep`: pays for what symbiotes need (Core p.460 / GRW p.466), `special`: what\n"
              "# it pays for is free with no other lifestyle, `without`: what it can't have, `provides`:\n"
              "# what comes with it for no nuyen and points, `hit-saves`: nuyen less rent for each hit\n"
              "# of the monthly test."]
for id, _, _, cost, (dice, times), above, tier, levels, points, extra in L:
    names = ("comforts", "security", "neighborhood")
    levels = ", ".join(f"{n} = [{level}, {top}]" for n, (level, top) in zip(names, levels))
    lifestyles.append(entry("lifestyle", id, f"cost = {cost}",
                            f"starting-nuyen = {{ dice = {dice}, times = {times} }}",
                            above and f"next = {q('lifestyle/' + above)}", f"tier = {tier}",
                            f"levels = {{ {levels} }}", f"points = {points}", *extra))

options = ["# Core p.370 / GRW p.374; Run Faster p.224-226 / Schattenläufer p.229-231. `percent` of the\n"
           "# lifestyle's own cost, or of what it is `on`, `cost` in nuyen a month, `points`: lifestyle\n"
           "# points it gives or takes, `response`: levels better the area counts as for security,\n"
           "# `needs-levels`: the least levels the home has to have, `breaks`: levels of comforts lost\n"
           "# for a month at a hit with 1D6."]
options += [entry("lifestyle-option", id, *lines) for id, _, _, lines, _, _ in O]

entertainments = ["# Run Faster p.219-224 / Schattenläufer p.224-229. `cost` in nuyen a month, nothing from the\n"
                  "# lifestyle `free-from` upwards; without one it always costs. `automatic`: takes no points\n"
                  "# from there on either, `further-cost`: of each point after the first when it is bought\n"
                  "# without points (Hard Targets p.140), `replaces`: an entry of another book, `hunting`: has\n"
                  "# the monthly test on Survival."]
for id, _, _, kind, points, cost, free, extra, _, _ in E:
    entertainments.append(entry("entertainment", id, f"kind = {q(kind)}", f"points = {points}", f"cost = {cost}",
                                free and f"free-from = {q('lifestyle/' + free)}", *extra))

write("data/lifestyles.toml", "\n\n".join(lifestyles) + "\n")
write("data/lifestyle-options.toml", "\n\n".join(options) + "\n")
write("data/entertainments.toml", "\n\n".join(entertainments) + "\n")
for lang, col, book in (("en", 1, "sr5"), ("de", 2, "sr5-de")):
    def noted(entries):
        """The last two columns are the notes."""
        return {x[0]: x[col - 3] for x in entries if x[col - 3]}
    write(f"data/lang/{lang}/lifestyles.toml",
          texts(L, col, book, notes={id: n[col - 1] for id, n in LIFESTYLE_NOTES.items()}, kind="lifestyle"))
    write(f"data/lang/{lang}/lifestyle-options.toml", texts(O, col, book, notes=noted(O), kind="lifestyle-option"))
    write(f"data/lang/{lang}/entertainments.toml", texts(E, col, book, notes=noted(E), kind="entertainment"))
print(len(L), "lifestyles,", len(O), "options,", len(E), "entertainments")
