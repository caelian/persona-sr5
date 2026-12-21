# Generates data/conditions.toml and its en/de text files, sorted by id.
# Usage: python -I tools/gen_conditions.py .
# Each name is the situation as the granting quality or power words it (Core / GRW).
import sys, pathlib

root = pathlib.Path(sys.argv[1])

C = [
    ("allergen-attack", ("Resistance tests against an attack with the allergen", 78),
     ("Widerstandsproben gegen einen Angriff mit dem Allergen", 88)),
    ("allergen-exposure", ("While exposed to the allergen", 78),
     ("Solange dem Allergen ausgesetzt", 89)),
    ("analysing-clues", ("Logic tests on patterns, evidence, clues or puzzles", 72),
     ("Proben mit Logik zu Mustern, Hinweisen oder Rätseln", 83)),
    ("chasing-on-home-ground", ("Chase tests to catch up or break away on your Home Ground", 75),
     ("Proben zum Aufholen oder Abhängen auf dem Vertrauten Terrain", 87)),
    ("evading-on-home-ground", ("Avoiding detection or pursuit on your Home Ground", 75),
     ("Einer Entdeckung und Verfolgung auf dem Vertrauten Terrain entgehen", 87)),
    ("finding-a-hideout", ("Intuition + street knowledge to find a place to hole up fast", 75),
     ("Intuition + Straßenwissen, um schnell einen sicheren Ort zu finden", 87)),
    ("first-meeting", ("Social tests at the first meeting in a new environment, group or job", 74),
     ("Soziale Proben beim ersten Zusammentreffen in einer neuen sozialen Umgebung", 86)),
    ("gang-knowledge", ("Knowledge tests about gangs or their operations", 75),
     ("Wissensproben zu Gangs und deren Geschäften", 87)),
    ("healing", ("The character's recovery tests and healing tests made for the character", 77),
     ("Genesungsproben und Proben bei Heilung für den Charakter", 85)),
    ("in-combat", ("Under fire or in a similar combat situation", 80),
     ("In einer Kampfsituation", 92)),
    ("in-home-ground-host", ("Matrix tests in your Home Ground host", 75),
     ("Matrixproben im Host des Vertrauten Terrains", 87)),
    ("in-withdrawal", ("In withdrawal: Mental-attribute tests (psychological) or Physical-attribute tests (physiological)", 77),
     ("Auf Entzug: Proben mit Geistigen (psychische) bzw. Körperlichen Attributen (körperliche Abhängigkeit)", 88)),
    ("juryrigging", ("Juryrigging gear", 75),
     ("Geräte manipulieren", 86)),
    ("resisting-fear", ("Resisting fear and intimidation", 74),
     ("Widerstand gegen Angst und Einschüchterung", 85)),
    ("resisting-impulsive-acts", ("Social tests to resist acting improperly or impulsively", 85),
     ("Soziale Proben, um nicht impulsiv oder unangebracht zu reagieren", 95)),
    ("resisting-pathogens", ("Resisting pathogens", 66),
     ("Widerstand gegen Pathogene", 69)),
    ("resisting-spells", ("Spell Resistance tests", 76),
     ("Zauberwiderstandsproben", 85)),
    ("unsteady-hands-episode", ("During an Unsteady Hands episode", 87),
     ("Während das Händezittern auftritt", 91)),
    ("using-ar-vr-simsense", ("Tests when interacting with AR, VR or simsense", 83),
     ("Proben im Zusammenhang mit AR, VR oder SimSinn", 93)),
    # Adept powers (Core p.310-311, GRW p.308-310).
    ("imitating-voices", ("Impersonation to fool a person or voice recognition with your voice (Voice Control also: +1 Social limit per level while used)", 311),
     ("Verkörperung, um eine Person oder ein Stimmerkennungssystem mit der Stimme zu täuschen (Stimmkontrolle außerdem: +1 Soziales Limit pro Stufe beim Einsatz)", 310)),
    ("jumping", ("Gymnastics tests to jump (Light Body also: Agility + level for jump distance, fall height - level in meters)", 310),
     ("Akrobatikproben beim Springen (Leichter Körper außerdem: Geschicklichkeit + Stufe für die Sprungdistanz, Fallhöhe - Stufe in Metern)", 310)),
    ("parrying-slow-projectiles", ("Defending against slow projectiles like arrows, thrown knives, grenades or shuriken (Interrupt Action, -5 Initiative Score, one empty hand)", 310),
     ("Verteidigung gegen langsame Projektile wie Granaten, Pfeile, Wurfmesser oder Shuriken (Unterbrechungshandlung, Initiativeergebnis -5, eine freie Hand)", 309)),
    ("resisting-emotion-reading", ("Resisting Social tests and tests to read your emotions like Judge Intentions, assensing or truthfulness tests", 310),
     ("Widerstand gegen Soziale Proben und Proben, die Emotionen lesen, wie Menschenkenntnis oder Askennen", 310)),
    ("resisting-pain", ("Tests to withstand pain from torture, magic, illness and the like", 311),
     ("Proben, um Schmerz durch Folter, Magie, Krankheit und so weiter zu widerstehen", 310)),
    ("resisting-spells-and-preparations", ("Resistance tests against spells, spell rituals, alchemical preparations or the Innate Spell critter power", 311),
     ("Widerstandsproben gegen Zauber, Alchemische Erzeugnisse, Zauberrituale oder die Critterkraft Natürlicher Zauberspruch", 310)),
]

assert len({c[0] for c in C}) == len(C)
C.sort()

def q(s):
    return '"' + s.replace('"', '\\"') + '"'

def write(rel, text):
    (root / rel).write_bytes(text.encode("utf-8"))

rules = ("# Situations a conditional effect applies in (`when` on `dice`, `threshold`, `glitch`).\n"
         "# Such effects are listed next to a pool, never added to it.\n\n")
write("data/conditions.toml", rules + "\n".join(f'[[condition]]\nid = {q(c[0])}\n' for c in C))

def texts(col, book):
    return "\n".join(
        f"[{c[0]}]\nname = {q(c[col][0])}\nsource = {{ book = {q(book)}, page = {c[col][1]} }}\n" for c in C
    )

write("data/lang/en/conditions.toml", texts(1, "sr5"))
write("data/lang/de/conditions.toml", texts(2, "grw"))
print(len(C), "conditions")
