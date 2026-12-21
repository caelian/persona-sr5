# Generates data/conditions.toml and its en/de text files, sorted by id.
# Usage: python -I tools/gen_conditions.py .
# Each name is the situation as the granting quality, power or tradition words it
# (Core / GRW unless the entry names its books).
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
    # Mentor spirits (Core p.321-324, GRW p.320-323).
    ("abandoning-a-plan", ("Abandoning a planned course of action for a new one", 322),
     ("Ein geplantes Vorgehen aufgeben und einem neuen Plan folgen", 320)),
    ("acting-without-a-plan", ("Doing anything without a plan", 323),
     ("Bei irgendetwas ganz ohne Plan vorgehen", 320)),
    ("anchored-ritual", ("Anchored rituals", 322),
     ("Verankerte Rituale", 320)),
    ("broken-promise", ("All actions until you make good on a broken promise", 322),
     ("Alle Handlungen, bis ein gebrochenes Versprechen wiedergutgemacht ist", 321)),
    ("dishonourable-act", ("All actions until you atone for acting dishonorably or without courtesy", 324),
     ("Alle Handlungen, bis für ehrloses oder unhöfliches Verhalten gebüßt ist", 323)),
    ("forgoing-a-prank", ("Not exploiting someone's misfortune or pulling a clever trick or prank", 323),
     ("Das Unglück anderer nicht ausnutzen oder sich einen Trick oder Scherz verkneifen", 322)),
    ("giving-away", ("Giving away something you own or being charitable", 323),
     ("Etwas Eigenes hergeben oder wohltätig sein", 322)),
    ("harvesting-reagents", ("Alchemy tests when harvesting reagents", 323),
     ("Alchemieproben beim Sammeln von Reagenzien", 322)),
    ("ignoring-an-insult", ("Not responding to an insult in kind", 324),
     ("Auf eine Beleidigung nicht scharf reagieren", 321)),
    ("ignoring-hinted-secrets", ("Not pursuing secrets or rare knowledge you get hints of", 324),
     ("Hinweisen auf Geheimnisse oder seltenes Wissen nicht folgen", 323)),
    ("leaving-comrades", ("Leaving someone behind, betraying comrades or letting another sacrifice themselves for you", 321),
     ("Jemanden im Stich lassen, Freunde verraten oder zulassen, dass sich jemand opfert", 321)),
    ("physical-damage-in-combat", ("Taking Physical damage in combat: berserk for 3 turns - 1 per hit (wound modifiers apply)", 321),
     ("Körperlicher Schaden im Kampf: Berserker für 3 Runden - 1 pro Erfolg (mit Verletzungsmodifikatoren)", 320)),
    ("refusing-help", ("Refusing someone who sincerely asks for help", 322),
     ("Eine eindringliche Bitte um Hilfe verweigern", 321)),
    ("resisting-a-vice", ("Not pursuing a vice or indulgence when it is available", 323),
     ("Einem Laster oder einer Neigung nicht bei erster Gelegenheit nachgeben", 323)),
    ("retreating-from-a-fight", ("Retreating from a fight", 324),
     ("Sich aus einem Kampf zurückziehen", 323)),
    ("standing-in-combat", ("Not fleeing or seeking cover at once in a combat situation", 323),
     ("Im Kampf nicht sofort fliehen", 322)),
    ("start-of-combat", ("Start of combat; on a failure no attack that would incapacitate the target, until you take Physical damage", 321),
     ("Kampfbeginn; sonst kein Angriff, der das Ziel handlungsunfähig macht, bis Körperlicher Schaden erlitten wird", 322)),
    ("ward-badly-injured", ("Someone under your care is badly injured: berserk for 3 turns - 1 per hit (wound modifiers apply)", 321),
     ("Ein Schutzbefohlener wird schwer verletzt: Berserker für 3 Runden - 1 pro Erfolg (mit Verletzungsmodifikatoren)", 320)),
    # Traditions (Forbidden Arcana / Verbotene Kuenste).
    ("casting-on-self", ("Spellcasting or Ritual Spellcasting of spells cast on yourself", 61, "fa"),
     ("Spruchzauberei- und Ritualzauberei-Proben, die einen selbst zum Ziel haben", 74, "vk")),
    ("mentor-or-local-spell", ("Casting spells related to your mentor spirit or the local environment", 74, "fa"),
     ("Zauber wirken, die mit dem Schutzgeist übereinstimmen oder zur Umgebung passen", 72, "vk")),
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

def source_book(text, book):
    return text[2] if len(text) > 2 else book

def texts(col, book):
    return "\n".join(
        f"[{c[0]}]\nname = {q(c[col][0])}\nsource = {{ book = {q(source_book(c[col], book))}, page = {c[col][1]} }}\n"
        for c in C
    )

write("data/lang/en/conditions.toml", texts(1, "sr5"))
write("data/lang/de/conditions.toml", texts(2, "grw"))
print(len(C), "conditions")
