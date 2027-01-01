# Generates data/rule-cards.toml and its en/de text files.
# Usage: python -I tools/gen_rule_cards.py .
# Rules of the play sheet, worded for someone new to the game. A row is "title: text"; what stands
# in braces is a value of the character, or "page:" with the section that a pointer leads to, see
# play_sheet/rule_cards.rs. Core p.44-57, 134, 141, 158-200, 205-209, 228-236, 247-248, 250-256, 281-282, 300-304, 312-316, 318-319, 443 / GRW p.46-59, 134, 141, 163-198, 204-207, 225-234, 244-245, 248-253, 445, 279-280, 299-302, 312-315, 317-319;
# RG p.111-126 / KF p.110-126 with its errata. In a table " | " parts the columns; a row without
# it is a note below the table.
# EN/DE differences (DE wins): Dead Man's Trigger allows any action but no movement, only one use
# of Edge for the Initiative in a Combat Turn, no wound modifiers for recovery. Who runs is no
# harder to shoot at, but has +4 dice on defense in a sprint. Run for Your Life and Dive on the
# Grenade are Core rules. Several targets take 6 rounds, not a long burst; missiles scatter less by
# their Sensor; drones escape sensors with Stealth, not Evasion. Good cover only in a closed vehicle. Called shots of
# RG: other dice or most DV of forearm, shin, knee and neck; Ricochet Shot with gel rounds too;
# Playing Possum is a Complex Action.
# Rappelling is a Complex Action, 1 m more per hit as in the table with its errata, not per net hit
# as in the text (ruling); metal-laced walls are 1 noise per 0.5 m, not 5 m; the social
# tests are resisted as in the table of the GRW.
import sys, pathlib

sys.path.insert(0, str(pathlib.Path(__file__).parent))  # -I leaves tools/ off sys.path
from gen_common import q, write, texts

CARDS, ROWS, NOTES, FURTHER = [], {}, {"en": {}, "de": {}}, {"en": {}, "de": {}}
def card(section, id, en, de, rows, notes=(), further=None):
    """`rows`: (id, en, de) or (id, en, de, TOML of what it depends on). `notes`: (en, de) each.
    `further`: the pages (en, de) of Run & Gun with more of it."""
    CARDS.append((id, en, de, section))
    ROWS[id] = rows
    for col, lang, book in ((0, "en", "rg"), (1, "de", "kf")):
        if notes:
            NOTES[lang][id] = [note[col] for note in notes]
        if further:
            FURTHER[lang][id] = (further[col], book)

def when(*facts):
    return f"if = [{', '.join(facts)}]"
def any_of(*facts):
    return f"{{ any = [{', '.join(facts)}] }}"
def fact(kind, id):
    return f"{{ {kind} = {q(id)} }}"
def trained(skill):
    return fact("trained", f"skill/{skill}")
def wields(skill):
    return fact("wields", f"skill/{skill}")
def aid(id):
    return fact("aid", id)
def ammo(id):
    return when(fact("gear", f"ammo/{id}"))
def power(id):
    return when(fact("adept-power", f"adept-power/{id}"))
def metamagic(id):
    return when(fact("metamagic", f"metamagic/{id}"))
SS, SA, BF, FA = (fact("fires", mode) for mode in ("single-shot", "semi-automatic", "burst-fire", "full-auto"))
GUNS, BURSTS = any_of(SS, SA, BF, FA), any_of(SA, BF, FA)
RG = fact("book", "book/rg")
MAGICIAN = fact("magic-type", "magic-type/magician")
PERCEIVES = any_of(MAGICIAN, fact("magic-type", "magic-type/aspected-magician"),
                   fact("adept-power", "adept-power/astral-perception"))

ROLL, HEALING = "how-to-roll", "edge-and-healing"

card(ROLL, "kinds-of-tests", ("Kinds of tests", 47), ("Arten von Proben", 49), [
    ("success", "Success Test: Reach the number of hits the gamemaster asks for: the threshold",
     "Erfolgsprobe: Erreiche den Schwellenwert des Spielleiters"),
    ("opposed", "Opposed Test: Someone rolls against you, such as a guard you sneak past. Whoever has more hits wins",
     "Vergleichende Probe: Jemand würfelt gegen dich, etwa eine Wache. Wer mehr Erfolge hat, gewinnt"),
    ("extended", "Extended Test: Long work. Roll again and again, each time with one die less, and add up the hits",
     "Ausgedehnte Probe: Würfle immer wieder, jedes Mal ein Würfel weniger, und zähle die Erfolge zusammen"),
    ("teamwork", "Teamwork Test: One of you leads, the others roll first. Each hit of theirs is a die for the leader, up to the leader's rating",
     "Teamworkprobe: Jeder Erfolg der Helfer ist ein Würfel für den Anführer, höchstens dessen Stufe"),
    ("no-skill", "No skill: Tests of attributes alone have no limit",
     "Ohne Fertigkeit: Proben nur auf Attribute haben kein Limit"),
])
card(ROLL, "glitches", ("Glitches", 45), ("Patzer", 47), [
    ("critical", "Critical glitch: A glitch without a single hit: now it gets really bad",
     "Kritischer Patzer: Ein Patzer ohne Erfolg: Jetzt wird es schlimm"),
    ("way-out", "Way out: Spend Edge: see Edge and healing, page {page:edge-and-healing}",
     "Ausweg: Gib Edge aus: siehe Edge und Heilung, Seite {page:edge-and-healing}"),
])
card(ROLL, "around-a-roll", ("Instead of a roll, and after it", 45), ("Statt eines Wurfs und danach", 47), [
    ("buy", "Buy hits: 1 hit for every 4 dice, without a roll, if the gamemaster agrees",
     "Erfolge kaufen: 1 je 4 Würfel, wenn der Spielleiter zustimmt"),
    ("again", "Try again: After a failed test: -2 dice on the second try, -4 on the third, and so on, until you take a break. A new attack is no further try",
     "Noch einmal: Nach einer misslungenen Probe: -2 Würfel beim zweiten Versuch, -4 beim dritten und so weiter, bis du eine Pause machst. Ein neuer Angriff ist kein weiterer Versuch"),
])
card(ROLL, "thresholds", ("How hard is it?", 45), ("Wie schwer ist es?", 47), [
    ("easy", "Easy: 1 hit, or 6 in an Extended Test", "Leicht: 1 Erfolg, oder 6 bei einer Ausgedehnten Probe"),
    ("average", "Average: 2, or 12", "Durchschnittlich: 2, oder 12"),
    ("hard", "Hard: 4, or 18", "Schwierig: 4, oder 18"),
    ("very-hard", "Very hard: 6, or 24", "Sehr schwierig: 6, oder 24"),
    ("extreme", "Extreme: 8 to 10, or 30 and more", "Extrem schwierig: 8 bis 10, oder 30 und mehr"),
], [("How many hits the gamemaster asks for", "Wie viele Erfolge der Spielleiter verlangt")])
card(ROLL, "reading", ("Reading this sheet", 47), ("So liest du diesen Bogen", 49), [
    ("dice", "Dice: Numbers in the column Dice, or on a plate, are already added up. Just roll that many",
     "Würfel: Zahlen in der Spalte Würfel oder auf einer Plakette sind schon zusammengezählt. Würfle einfach mit so vielen"),
    ("limit", "[5]: In square brackets: the limit. A name there, like Acc, tells where to find it: the accuracy of the weapon",
     "[5]: In eckigen Klammern: das Limit. Steht dort ein Name wie Präz, sagt er, wo es zu finden ist: die Präzision der Waffe"),
    ("threshold", "(2): After a test: the threshold. After a value: the same with your gear and augmentations. That one counts",
     "(2): Nach einer Probe: der Schwellenwert. Nach einem Wert: derselbe mit deiner Ausrüstung und deinen Verbesserungen. Dieser zählt"),
    ("sum", "2D6: Roll 2 dice and add up what they show", "2W6: Wirf 2 Würfel und zähle zusammen, was sie zeigen"),
    ("sometimes", "-2 dice: A line below an entry counts only when what it says is the case",
     "-2 Würfel: Eine Zeile unter einem Eintrag zählt nur, wenn zutrifft, was sie sagt"),
    ("damage", "10P, 6S: Damage in boxes, Physical or Stun. DV means Damage Value",
     "10K, 6G: Schaden in Kästchen, Körperlich oder Geistig"),
    ("page", "SR5 p. 47: Where the rule is: Shadowrun, Fifth Edition, page 47",
     "SR5 S. 49: Wo die Regel steht: Shadowrun-Grundregelwerk, Seite 49"),
])
card(ROLL, "attributes", ("Attributes", 51), ("Attribute", 51), [
    ("body", "BOD: Body: Withstand damage, poison and illness", "KON: Konstitution: Schaden, Gift und Krankheit aushalten"),
    ("agility", "AGI: Agility: Shoot, fight, sneak, pick locks and pockets", "GES: Geschicklichkeit: Schießen, kämpfen, schleichen, Schlösser und Taschen öffnen"),
    ("reaction", "REA: Reaction: Dodge, drive, act early in a fight", "REA: Reaktion: Ausweichen, fahren, im Kampf früh handeln"),
    ("strength", "STR: Strength: Lift, climb, run, swim, hit hard", "STR: Stärke: Heben, klettern, laufen, schwimmen, hart zuschlagen"),
    ("willpower", "WIL: Willpower: Withstand spells, stress and exhaustion", "WIL: Willenskraft: Zaubern, Stress und Erschöpfung widerstehen"),
    ("logic", "LOG: Logic: Computers, repairs, first aid", "LOG: Logik: Computer, Reparaturen, Erste Hilfe"),
    ("intuition", "INT: Intuition: Notice things, follow tracks, act early in a fight", "INT: Intuition: Dinge bemerken, Spuren folgen, im Kampf früh handeln"),
    ("charisma", "CHA: Charisma: Convince, deceive, lead", "CHA: Charisma: Überzeugen, täuschen, führen"),
    ("magic", "MAG: Magic: How strong your magic is", "MAG: Magie: Wie stark deine Magie ist", when(q("magic"))),
    ("resonance", "RES: Resonance: How strong your Resonance is", "RES: Resonanz: Wie stark deine Resonanz ist", when(q("resonance"))),
    ("essence", "ESS: Essence: How much of you is still natural. Implants lower it; 0 is death",
     "ESS: Essenz: Wie viel an dir noch natürlich ist. Implantate senken sie; 0 ist der Tod"),
])

card(HEALING, "edge", ("Edge", 56), ("Edge", 58), [
    ("push-the-limit", "Push the Limit: +{edge} dice, counted from 0 if penalties take you below, and no limit on your hits. Each 6 is a hit and is rolled again. If you decide after the roll, only the added dice do that",
     "Die Grenzen sprengen: +{edge} Würfel, von 0 an gezählt, falls Abzüge dich darunter bringen, und kein Limit für deine Erfolge. Jede 6 ist ein Erfolg und wird noch einmal gewürfelt. Entscheidest du dich erst nach dem Wurf, gilt das nur für die zusätzlichen Würfel"),
    ("second-chance", "Second Chance: Roll every die again that was not a hit. Does not undo a glitch",
     "Zweite Chance: Würfle jeden Würfel neu, der kein Erfolg war. Hebt keinen Patzer auf"),
    ("close-call", "Close Call: Ignore a glitch, or turn a critical glitch into a plain one",
     "Das war knapp: Ignoriere einen Patzer, oder mache aus einem Kritischen Patzer einen einfachen"),
    ("seize-the-initiative", "Seize the Initiative: Act before everyone else, in every pass of this Combat Turn",
     "Die Initiative ergreifen: Handle vor allen anderen, in jedem Durchgang dieser Kampfrunde"),
    ("blitz", "Blitz: Roll 5D6 for your Initiative in this Combat Turn. Not together with Seize the Initiative",
     "Blitzangriff: Würfle in dieser Kampfrunde 5W6 für deine Initiative. Nicht zusammen mit Die Initiative ergreifen"),
    ("dead-mans-trigger", "Dead Man's Trigger: Just before you pass out or die: 3 hits on BOD + WIL, {body-and-will} dice, give you one last action, but no movement",
     "Späte Rache: Kurz bevor du bewusstlos wirst oder stirbst: 3 Erfolge auf KON + WIL, {body-and-will} Würfel, geben dir eine letzte Handlung, aber keine Bewegung"),
    ("get-it-back", "Get it back: 1 point after a good meal and 8 hours of sleep. The gamemaster can give you one for a brave, clever or funny moment",
     "Zurückgewinnen: 1 Punkt nach einem guten Essen und 8 Stunden Schlaf. Der Spielleiter kann dir einen für einen mutigen, klugen oder lustigen Moment geben"),
    ("burn", "Burn a point: Your Edge itself drops by 1, until you raise it again with Karma. Either succeed at once with 4 net hits, or survive what would have killed you",
     "Einen Punkt verheizen: Dein Edge selbst sinkt um 1, bis du es mit Karma wieder steigerst. Entweder gelingt dir sofort etwas mit 4 Nettoerfolgen, oder du überlebst, was dich getötet hätte"),
], [("Your luck. Spend 1 point on something you do yourself, and no more than 1 on the same test or action",
    "Dein Glück. Gib 1 Punkt für etwas aus, das du selbst tust, und nie mehr als 1 für dieselbe Probe oder Handlung")])
card(HEALING, "first-aid", ("First Aid", 205), ("Erste Hilfe", 204), [
    ("test", "Test: First Aid + LOG [Mental] (2){first-aid}", "Probe: Erste Hilfe + LOG [Geistig] (2){first-aid}"),
    ("heals", "Heals: 1 box for each net hit, up to your rating of {first-aid-rating}. Half, rounded up, through full-body armor",
     "Heilt: 1 Kästchen je Nettoerfolg, höchstens deine Stufe von {first-aid-rating}. Durch eine Ganzkörperpanzerung die Hälfte, aufgerundet",
     when(trained("first-aid"))),
    ("heals-untrained", "Heals: 1 box for each net hit. Untrained, roll LOG - 1 + the rating of the medkit, which is also the most boxes you heal",
     "Heilt: 1 Kästchen je Nettoerfolg. Ohne die Fertigkeit würfle LOG - 1 + die Stufe des Medkits; so viele Kästchen heilst du auch höchstens",
     f'unless = {trained("first-aid")}'),
    ("when", "When: Within 1 hour, once for each set of wounds. Magic may follow it, but not come before it",
     "Wann: Innerhalb von 1 Stunde, einmal für jeden Satz von Verletzungen. Magie darf danach kommen, aber nicht davor"),
    ("needs", "Needs: A medkit, applied with a Complex Action", "Braucht: Ein Medkit, angelegt mit einer Komplexen Handlung"),
    ("in-combat", "In combat: One Combat Turn for each box, with a Complex Action in each",
     "Im Kampf: Eine Kampfrunde für jedes Kästchen, mit je einer Komplexen Handlung"),
    ("critical-glitch", "Critical glitch: 1D3 more boxes of damage", "Kritischer Patzer: 1W3 Kästchen Schaden mehr"),
])
card(HEALING, "rest", ("Rest", 206), ("Ruhe", 205), [
    ("stun", "Stun: BOD + WIL: {stun-recovery} dice for each hour of rest", "Geistig: KON + WIL: {stun-recovery} Würfel für jede Stunde Ruhe"),
    ("physical", "Physical: BOD + BOD: {physical-recovery} dice for each day of rest, once no Stun is left",
     "Körperlich: KON + KON: {physical-recovery} Würfel für jeden Tag Ruhe, sobald kein Geistiger Schaden mehr da ist"),
    ("both", "Both: 1 box for each hit, and one die less on each further roll. Wounds take no dice from it",
     "Beide: 1 Kästchen je Erfolg, und ein Würfel weniger bei jedem weiteren Wurf. Verletzungen kosten dabei keine Würfel"),
    ("medicine", "Medicine: +1 die for each hit on Medicine + LOG [Mental], with 10 minutes of care an hour for Stun, 30 a day for Physical. Once for each set of wounds, also after First Aid or magic. Not in combat{medicine}",
     "Medizin: +1 Würfel je Erfolg auf Medizin + LOG [Geistig], bei 10 Minuten Pflege in der Stunde für Geistigen, 30 am Tag für Körperlichen Schaden. Einmal für jeden Satz von Verletzungen, auch nach Erster Hilfe oder Magie. Nicht im Kampf{medicine}"),
    ("end", "Out of dice: What is left then heals only with treatment", "Ohne Würfel: Was dann noch da ist, heilt nur mit Behandlung"),
    ("glitch", "Glitch: Takes twice as long; a critical one adds 1D3 boxes too",
     "Patzer: Dauert doppelt so lange; ein Kritischer bringt auch 1W3 Kästchen dazu"),
    ("fatigue", "Fatigue: BOD + WIL: {body-and-will} dice to resist it", "Erschöpfung: KON + WIL: {body-and-will} Würfel, um ihr zu widerstehen"),
])
card(HEALING, "dying", ("Dying", 209), ("Sterben", 207), [
    ("overflow", "Overflow: Past the last Physical box, one more every {body} minutes until you are stabilized",
     "Überschuss: Nach dem letzten Körperlichen Kästchen kommt alle {body} Minuten eins dazu, bis du stabilisiert bist"),
    ("dead", "Dead: With more than {overflow} boxes of overflow", "Tot: Mit mehr als {overflow} überschüssigen Kästchen"),
    ("stabilize", "Stabilize: First Aid or Medicine + LOG [Mental] (3), -2 dice for each further try{stabilize}",
     "Stabilisieren: Erste Hilfe oder Medizin + LOG [Geistig] (3), -2 Würfel für jeden weiteren Versuch{stabilize}"),
    ("or-with", "Or with: A medkit or autodoc alone, rating × 2 dice, or the spell Stabilize. Heal does not help",
     "Oder mit: Einem Medkit oder Autodoc allein, Stufe × 2 Würfel, oder dem Zauber Stabilisieren. Heilen hilft nicht"),
])
card(HEALING, "healing-modifiers", ("Healing modifiers", 208), ("Heilungsmodifikatoren", 206), [
    ("indoors", "-1: Indoors; none in a sterile clinic", "-1: Drinnen; keiner in einer sterilen Klinik"),
    ("street", "-2: Street or wilderness", "-2: Straße oder Wildnis"),
    ("combat", "-3: Combat, bad weather, swamp", "-3: Kampf, schlechtes Wetter, Sumpf"),
    ("fire", "-4: Fire, severe storm", "-4: Feuer, starker Sturm"),
    ("supplies", "-3: No medical supplies; -1 if improvised", "-3: Keine medizinischen Vorräte; -1, wenn improvisiert"),
    ("remote", "-2: From afar, through a medkit or autodoc", "-2: Aus der Ferne, durch ein Medkit oder Autodoc"),
    ("uncooperative", "-2: Patient does not cooperate", "-2: Der Patient macht nicht mit"),
    ("awakened", "-2: Patient is Awakened or Emerged", "-2: Der Patient ist Erwacht oder Technomancer"),
    ("implants", "-1: For every 2 full points of Essence the patient has lost to implants",
     "-1: Für je 2 volle Punkte Essenz, die der Patient durch Implantate verloren hat"),
    ("medkit", "+: Rating of a wireless medkit, on dice and limit", "+: Stufe eines Medkits mit WiFi, auf Würfel und Limit"),
], [("For First Aid, Medicine and stabilizing", "Für Erste Hilfe, Medizin und das Stabilisieren")])

# Core p.134, 141, GRW p.134, 141.
USING = "using-skills"
card(USING, "climbing", ("Climbing", 134), ("Klettern", 134), [
    ("test", "Climb: Complex Action, Gymnastics + STR [Physical]", "Klettern: Komplexe Handlung, Akrobatik + STR [Körperlich]"),
    ("up", "Up: 1 m per hit with gear, per 2 hits without", "Hinauf: 1 m je Erfolg mit Ausrüstung, je 2 Erfolge ohne"),
    ("down", "Down: 1 m per hit without gear; with gear, rappel", "Hinunter: 1 m je Erfolg ohne Ausrüstung; mit Ausrüstung: abseilen"),
    ("across", "Across: Only with gear: 1 m per 2 hits, upside down per 3 hits",
     "Seitwärts: Nur mit Ausrüstung: 1 m je 2 Erfolge, kopfüber je 3 Erfolge"),
    ("dice", "Dice: +2 with gear. +1 on a fence, 0 on a tree, -3 on a brick wall, -5 on a smooth wall; -2 if wet, -4 if greased",
     "Würfel: +2 mit Ausrüstung. +1 am Zaun, 0 am Baum, -3 an einer Ziegelwand, -5 an einer glatten Wand; -2, wenn nass, -4, wenn eingefettet"),
    ("rappel", "Rappel: Complex Action, Free-Fall + BOD [Physical] (2): 20 m, and 1 m more per hit. Any other action in that phase: -2 dice on both. To stop, make the test again",
     "Abseilen: Komplexe Handlung, Freifall + KON [Körperlich] (2): 20 m, und 1 m mehr je Erfolg. Jede andere Handlung in dieser Phase: -2 Würfel auf beide. Zum Anhalten lege die Probe noch einmal ab"),
    ("fall", "Failed: REA + STR to hold on, or you fall, about 20 m per Combat Turn. In your next phase, try again with -2 dice",
     "Misslungen: REA + STR, um dich festzuhalten, sonst fällst du, etwa 20 m je Kampfrunde. In deiner nächsten Phase noch ein Versuch mit -2 Würfeln"),
    ("secured", "Secured: With gear, whoever secured you also rolls Free-Fall + LOG [Mental] against half your BOD, rounded down, to catch you",
     "Gesichert: Mit Ausrüstung würfelt auch, wer dich sichert: Freifall + LOG [Geistig] gegen deine halbe KON, abgerundet, um dich zu halten"),
])
card(USING, "social-tests", ("Social tests", 141), ("Soziale Proben", 141), [
    ("con", "Con: Con + CHA [Social]", "Überreden: Überreden + CHA [Sozial]"),
    ("etiquette", "Etiquette: Perception + CHA [Social]", "Gebräuche: Wahrnehmung + CHA [Sozial]"),
    ("impersonation", "Impersonation: Perception + INT [Mental]", "Verkörperung: Wahrnehmung + INT [Geistig]"),
    ("intimidation", "Intimidation: CHA + WIL", "Einschüchtern: CHA + WIL"),
    ("leadership", "Leadership: Leadership + WIL [Social]", "Führung: Führung + WIL [Sozial]"),
    ("negotiation", "Negotiation: Negotiation + CHA [Social]", "Verhandlung: Verhandlung + CHA [Sozial]"),
    ("performance", "Performance: CHA + WIL", "Vorführung: CHA + WIL"),
], [("You roll the skill + CHA [Social]. This is what the other side rolls, and you when someone tries it on you",
     "Du würfelst die Fertigkeit + CHA [Sozial]. Das hier würfelt die andere Seite, und du, wenn es jemand bei dir versucht")])

PASS, ACTIONS, AROUND, CHANGES = "action-phase", "actions", "attack-conditions", "attack-modifiers"

card(PASS, "initiative-pass", ("Initiative Pass", 158), ("Initiativedurchgang", 160), [], [
    ("Still above 0 after the pass: you act again", "Nach dem Durchgang noch über 0: Du handelst noch einmal"),
    ("Only one of the Simple Actions can be an attack", "Nur eine der Einfachen Handlungen darf ein Angriff sein"),
    ("The Free Action can wait for later in the pass", "Die Freie Handlung kann bis später im Durchgang warten"),
    ("Interrupts at any time, if your score pays",
     "Unterbrechungen jederzeit, wenn dein Ergebnis reicht"),
    ("Surprised: -10, no defense. Wounds lower the score too",
     "Überrascht: -10, keine Verteidigung. Verletzungen senken den Wert"),
    ("Delayed action: -1 die", "Verzögerte Handlung: -1 Würfel"),
])
card(PASS, "firing-modes", ("Firing modes", 180), ("Feuermodi", 181), [
    ("single-shot", "Single shot (SS): Simple | 1 | –", "Einzelschuss (EM): Einfach | 1 | –", when(SS)),
    ("semi-automatic", "Semi-automatic (SA): Simple | 1 | –", "Halbautomatisch (HM): Einfach | 1 | –", when(SA)),
    ("semi-automatic-burst", "Semi-automatic burst (SA): Complex | 3 | -2 dice",
     "Halbautomatische Salve (HM): Komplex | 3 | -2 Würfel", when(SA)),
    ("double-tap", "Double-Tap (SA): Complex | 2 | –, but +1 DV", "Doppeltreffer (HM): Komplex | 2 | –, aber Schaden +1", when(SA, RG)),
    ("burst", "Burst (BF): Simple | 3 | -2 dice", "Salve (SM): Einfach | 3 | -2 Würfel", when(BF)),
    ("long-burst", "Long burst (BF): Complex | 6 | -5 dice", "Lange Salve (SM): Komplex | 6 | -5 Würfel", when(BF)),
    ("aimed-burst", "Aimed Burst (BF): Complex | 3 | –, but +1 DV", "Gezielte Salve (SM): Komplex | 3 | –, aber Schaden +1", when(BF, RG)),
    ("full-auto-short", "Full auto (FA), short: Simple | 6 | -5 dice", "Vollautomatisch (AM), kurz: Einfach | 6 | -5 Würfel", when(FA)),
    ("full-auto", "Full auto (FA): Complex | 10 | -9 dice", "Vollautomatisch (AM): Komplex | 10 | -9 Würfel", when(FA)),
    ("brain-blaster", "Brain Blaster (FA): Complex | 6 | –, but +2 DV",
     "Gezieltes Automatikfeuer (AM): Komplex | 6 | –, aber Schaden +2", when(FA, RG)),
    ("suppressive-fire", "Suppressive fire (FA): Complex | 20 | REA + Edge", "Sperrfeuer (AM): Komplex | 20 | REA + Edge", when(FA)),
    ("enhanced-suppression", "Enhanced Suppression (FA): Complex | 20 | Same, if prone too",
     "Verbessertes Sperrfeuer (AM): Komplex | 20 | Ebenso, auch liegend", when(FA, RG)),
    ("recoil", "Recoil: -1 die for each round beyond the RC, added up until you stop shooting",
     "Rückstoß: -1 Würfel je Schuss über der RK, addiert, bis du nicht mehr schießt", when(BURSTS)),
    ("below-zero", "Below 0: What this takes beyond the target's last die, you get as extra dice",
     "Unter 0: Was dies über den letzten Würfel des Ziels hinaus abzieht, bekommst du als Würfel dazu", when(BURSTS)),
    ("several-targets", "Several targets: Multiple Attacks with one burst take 6 rounds or more, at least 3 for each target, and targets within 1 meter; each loses its rounds - 1 in dice",
     "Mehrere Ziele: Mehrfachangriffe mit einem Feuerstoß brauchen mindestens 6 Schuss, 3 oder mehr je Ziel, und Ziele innerhalb von 1 Meter; jedes verliert seine Schüsse - 1 an Würfeln", when(BURSTS)),
    ("too-few-rounds", "Too few rounds: the target loses one die less for each that is missing",
     "Zu wenig Munition: Das Ziel verliert je fehlendem Schuss 1 Würfel weniger", when(BURSTS)),
], further=(119, 120))

card(ACTIONS, "free", ("Free", 163), ("Frei", 165), [
    ("call-a-shot", "Call a Shot: With an attack, for -4 dice", "Ziel ansagen: Bei einem Angriff, für -4 Würfel"),
    ("multiple-attacks", "Multiple Attacks: Splits the dice; up to half the skill in attacks",
     "Mehrfachangriffe: Teilt die Würfel; Angriffe bis zur halben Fertigkeit"),
    ("run", "Run: In each Initiative Pass while you run", "Laufen: In jedem Initiativedurchgang, in dem du läufst"),
    ("drop-prone", "Drop Prone: Not while surprised", "Sich hinwerfen: Nicht, wenn du überrascht bist"),
    ("drop-object", "Drop Object: Or one from each hand", "Fallen lassen: Einen Gegenstand, oder einen aus jeder Hand"),
    ("speak", "Speak, Gesture: A short phrase or a few signs", "Sprechen, Zeichen: Ein kurzer Satz oder ein paar Gesten"),
    ("linked-device", "Linked Device: Switch what is linked to you by DNI",
     "Verlinktes Gerät: Schalte um, was per DNI verbunden ist"),
    ("eject-clip", "Eject Clip: Of a smartgun", "Ladestreifen: Den einer Smartgun auswerfen", when(aid("smartlink"), GUNS)),
    ("pre-emptive-defense", "Pre-emptive Defense: -5: Dodge, Block or Parry all Combat Turn",
     "Präventive Abwehr: -5: Nahkampfabwehr für die ganze Kampfrunde", when(RG)),
], further=(122, 122))
SHOOTS = any_of(GUNS, wields("archery"), wields("throwing-weapons"))
card(ACTIONS, "simple", ("Simple", 164), ("Einfach", 166), [
    ("fire-weapon", "Fire Weapon: Not in the modes that are Complex", "Waffe abfeuern: Nicht in den Modi, die Komplex sind", when(GUNS)),
    ("fire-bow", "Fire Bow: With the arrow nocked, which is a Simple Action too",
     "Pfeil abschießen: Ist er eingelegt; auch das ist Einfach", when(wields("archery"))),
    ("throw-weapon", "Throw Weapon: One that is ready", "Werfen: Eine Waffe, die bereit ist", when(wields("throwing-weapons"))),
    ("ready-weapon", "Ready Weapon: Draw it or pick it up", "Waffe bereitmachen: Ziehe sie oder hebe sie auf",
     f"unless = {wields('throwing-weapons')}"),
    ("ready-throwing-weapons", "Ready Weapon: Draw it, or {throwing-weapons} small throwing weapons",
     "Waffe bereitmachen: Ziehe sie, oder {throwing-weapons} kleine Wurfwaffen", when(wields("throwing-weapons"))),
    ("quick-draw", "Quick Draw: And attack: skill + REA (3); quick-draw holster (2)",
     "Schnellziehen: Und angreifen: Fertigkeit + REA (3), Holster (2)",
     when(any_of(wields("pistols"), wields("throwing-weapons")))),
    ("take-aim", "Take Aim: +1 die or Accuracy, up to +{aim}. Other actions end it",
     "Zielen: +1 Würfel oder Präzision, bis +{aim}, am Stück", when(SHOOTS)),
    ("take-cover", "Take Cover: Not while surprised", "In Deckung gehen: Nicht, wenn du überrascht bist"),
    ("clip", "Clip: Remove one, or insert one", "Ladestreifen: Einen herausnehmen oder einen einschieben", when(GUNS)),
    ("device-mode", "Device Mode: Switch a gun, vision or wireless by hand",
     "Gerätemodus: Schalte Waffe, Sicht oder WiFi von Hand um"),
    ("observe", "Observe in Detail: Perception Test", "Genau beobachten: Wahrnehmungsprobe"),
    ("pick-up", "Pick Up, Put Down: An object within reach", "Aufheben, ablegen: Einen Gegenstand in Reichweite"),
    ("stand-up", "Stand Up: If wounded with BOD + WIL (2): {body-and-will} dice",
     "Aufstehen: Verletzt mit KON + WIL (2): {body-and-will} Würfel"),
    ("reckless-spell", "Reckless Spell: Cast at once, for 3 more Drain", "Schnellzaubern: Zaubere sofort, für 3 mehr Entzug", when(q("spells"))),
    ("activate-focus", "Activate Focus: One that you carry", "Fokus aktivieren: Einen, den du bei dir hast", when(fact("gear-of", "foci"))),
    ("spirits", "Spirits: Call, command or dismiss", "Geister: Rufen, befehligen oder entlassen", when(trained("summoning"))),
    ("shift-perception", "Shift Perception: To the astral plane or back", "Wahrnehmung: In den Astralraum oder zurück verlagern", when(PERCEIVES)),
    ("push", "Push: Unarmed: out of your Reach, no damage", "Wegstoßen: Waffenlos: aus deiner Reichweite, kein Schaden", when(RG)),
    ("shove", "Shove: Unarmed, running: STR + net hits above its Physical limit move the target net hits meters",
     "Wegdrängen: Waffenlos, laufend: STR + Nettoerfolge über dem Körperlichen Limit: Ziel weicht Nettoerfolge Meter", when(RG)),
], further=(123, 123))
card(ACTIONS, "complex", ("Complex", 167), ("Komplex", 168), [
    ("melee-attack", "Melee Attack: With a weapon or unarmed", "Nahkampfangriff: Mit einer Waffe oder waffenlos"),
    ("fire-weapon", "Fire Weapon: In the modes that are Complex", "Waffe abfeuern: In den Modi, die Komplex sind", when(BURSTS)),
    ("mounted-weapon", "Mounted Weapon: Fire one that is ready", "Montierte Waffe: Feuere eine ab, die bereit ist", when(q("mounted-weapon"))),
    ("load-bow", "Load, Fire Bow: Both in one", "Pfeil und Schuss: Einlegen und abschießen in einem", when(wields("archery"))),
    ("reload", "Reload: Whatever has no clip", "Nachladen: Was keinen Ladestreifen hat", when(GUNS)),
    ("cast-spell", "Cast Spell: Or several, with Multiple Attacks", "Zauber wirken: Oder mehrere, mit Mehrfachangriffe", when(q("spells"))),
    ("summon", "Summon: A spirit", "Herbeirufen: Einen Geist", when(trained("summoning"))),
    ("banish", "Banish: A spirit", "Verbannen: Einen Geist", when(trained("banishing"))),
    ("projection", "Projection: Leave your body for the astral plane", "Projektion: Verlasse deinen Körper in den Astralraum", when(MAGICIAN)),
    ("matrix-action", "Matrix Action: Most of them", "Matrixhandlung: Die meisten", when(q("persona"))),
    ("jump-in", "Jump In: Into a vehicle or drone", "Hineinspringen: In ein Fahrzeug oder eine Drohne", when(fact("gear", "cyber/control-rig"))),
    ("sprint", "Sprint: Running + STR [{physical-limit}]", "Sprinten: Laufen + STR [{physical-limit}]"),
    ("use-skill", "Use Skill: Any other one", "Fertigkeit: Jede andere einsetzen"),
    ("sacrifice-move", "Sacrifice Move: Shove with STR + BOD; both end up prone",
     "Niederrennen: Wegdrängen mit STR + KON; beide fallen", when(RG)),
    ("reading-the-defense", "Reading the Defense: Skill + INT (3): +3 dice on your next melee attack on that opponent",
     "Schwachstellen: Fertigkeit + INT (3): +3 Würfel auf deinen nächsten Nahkampfangriff gegen ihn", when(RG)),
    ("playing-possum", "Playing Possum: Look beaten: who believes it has no defense",
     "Verletzung vortäuschen: Wer es glaubt, hat keine Verteidigung", when(RG, any_of(trained("con"), trained("performance")))),
], further=(123, 122))
SEE_POWERS = "see Adept powers, page {page:adept-powers}", "siehe Adeptenkräfte, Seite {page:adept-powers}"
SEE_INITIATION = "see Initiation, page {page:initiation}", "siehe Initiation, Seite {page:initiation}"
def own(id, en, de, price, see, depends):
    return id, f"{en}: {price}: {see[0]}", f"{de}: {price}: {see[1]}", depends
card(ACTIONS, "interrupt", ("Interrupt", 167), ("Unterbrechung", 169), [
    ("dodge-block-parry", "In Melee: -5: Dodge, Block or Parry: a skill on one defense",
     "Im Nahkampf: -5: Ausweichen, Blocken oder Parieren: eine Fertigkeit auf eine Verteidigung"),
    ("full-defense", "Full Defense: -10: +{willpower} dice on defense all Combat Turn",
     "Volle Abwehr: -10: +{willpower} Würfel für die ganze Kampfrunde"),
    ("intercept", "Intercept: -5: hit who passes within 1 meter + Reach", "Abfangen: -5: triff, wer bis 1 Meter + Reichweite entfernt vorbeikommt"),
    ("hit-the-dirt", "Hit the Dirt: -5: prone, out of suppressive fire", "Volle Deckung: -5: zu Boden, aus dem Sperrfeuer"),
    ("push", "Push: -5: who comes into your Reach", "Wegstoßen: -5: wer in deine Reichweite kommt", when(RG)),
    ("dive-for-cover", "Dive for Cover: -5: prone behind cover within 4 meters", "In Deckung werfen: -5: hinter Deckung, bis 4 Meter weit", when(RG)),
    ("run-for-your-life", "Run for Your Life: -5: away from a grenade or area spell, with the movement you have left",
     "Lauf um dein Leben: -5: weg von Granate oder Flächenzauber, mit deiner übrigen Bewegung"),
    ("dive-on-the-grenade", "Dive on the Grenade: -5: if you can still reach it: take all its damage alone; gas spreads half as far",
     "Auf die Granate werfen: -5: wenn du sie noch erreichst: nimm ihren ganzen Schaden allein; Gas breitet sich halb so weit aus"),
    ("protecting-the-principal", "Protecting the Principal: -5, 1 Edge: take a hit for someone within 2 meters, without defense",
     "Dazwischengehen: -5, 1 Edge: fange ohne Verteidigung einen Treffer für jemanden bis 2 Meter weit ab", when(RG)),
    ("right-back-at-ya", "Right Back at Ya!: -10: AGI (2), then throw it back at -2 dice",
     "Zurück an den Absender: -10: GES (2), dann Wurf mit -2 Würfeln", when(RG, trained("throwing-weapons"))),
    own("counterstrike", "Counterstrike", "Gegenangriff", "-5", SEE_POWERS, power("counterstrike")),
    own("riposte", "Riposte", "Riposte", "-5", SEE_POWERS, power("riposte")),
    own("missile-parry", "Missile Parry", "Geschossparade", "-5", SEE_POWERS, power("missile-parry")),
    own("absorption", "Absorption", "Absorption", "-5", SEE_INITIATION, metamagic("absorption")),
    own("reflect-spell", "Reflect Spell", "Zauber Spiegeln", "-7", SEE_INITIATION, metamagic("reflection")),
    own("shift-spell", "Shift Spell", "Zauber Umlenken", "-5, 1 Edge", SEE_INITIATION, metamagic("reflection")),
    own("greater-reflection", "Greater Reflection", "Verbessertes Spiegeln", "-10, 1 Edge", SEE_INITIATION, metamagic("reflection")),
    own("harmonious-reflection", "Harmonious Reflection", "Harmonische Spiegelung", "-5", SEE_INITIATION, metamagic("harmonious-reflection")),
], [("At any time, paid with Initiative Score that you still have", "Jederzeit, bezahlt mit Initiativeergebnis, das du noch hast")], further=(124, 124))

card(AROUND, "conditions", ("Conditions of an attack", 175), ("Bedingungen eines Angriffs", 176), [
    ("none", "–: Clear | Full, no glare | Light breeze | Short", "–: Frei | Gut, keine Blendung | Leichte Brise | Kurz"),
    ("light", "-1: Light rain, fog, smoke | Partial, weak glare | Light | Medium",
     "-1: Leichter Regen, Nebel, Rauch | Teilweise, schwache Blendung | Leicht | Mittel"),
    ("moderate", "-3: Moderate | Dim, moderate glare | Moderate | Long", "-3: Mittel | Schwach, mittlere Blendung | Steife Brise | Lang"),
    ("heavy", "-6: Heavy | Dark, blinding glare | Strong | Extreme", "-6: Stark | Dunkel, starke Blendung | Sturm | Extrem"),
    ("more", "-10: Two or more at -6 |  |  | ", "-10: Zwei oder mehr mit -6 |  |  | "),
    ("low-light", "Low-light vision: partial and dim light count as full light",
     "Restlichtverstärkung: Teilweises und schwaches Licht gelten als gutes", when(aid("low-light"))),
    ("thermographic", "Thermographic vision: visibility and light one row up", "Infrarotsicht: Sicht und Licht eine Zeile höher", when(aid("thermographic"))),
    ("flare-compensation", "Flare compensation: glare two rows up", "Blitzkompensation: Blendung zwei Zeilen höher", when(aid("flare-compensation"))),
    ("ultrasound", "Ultrasound: visibility one row up and no penalty for light, within 50 meters",
     "Ultraschall: Sicht eine Zeile höher und kein Malus für Licht, innerhalb von 50 Metern", when(aid("ultrasound"))),
    ("smartlink", "Smartlink: wind one row up", "Smartlink: Wind eine Zeile höher", when(aid("smartlink"))),
    ("magnification", "Image magnification: range one row up, after a Take Aim",
     "Sichtvergrößerung: Entfernung eine Zeile höher, nach einmal Zielen", when(aid("magnification"))),
], [
    ("Only the worst one counts; two in the same row count as the next row", "Nur das Schlimmste zählt; zwei in derselben Zeile zählen wie die nächste"),
    ("In melee: visibility and light only", "Im Nahkampf: nur Sicht und Licht"),
])

ONE_MAIN_HAND = f"unless = {fact('quality', 'quality/ambidextrous')}"
card(CHANGES, "ranged-attack", ("Ranged attack", 176), ("Fernkampfangriff", 179), [
    ("take-aim", "+1: Each Take Aim, on dice or Accuracy", "+1: Jedes Zielen, auf Würfel oder Präzision"),
    ("running", "-2: Running", "-2: Im Laufen"),
    ("moving-vehicle", "-2: From a moving vehicle", "-2: Aus einem fahrenden Fahrzeug"),
    ("off-hand", "-2: With the off hand, or a weapon in each", "-2: Mit der Nebenhand, oder mit je einer Waffe", ONE_MAIN_HAND),
    ("in-melee", "-3: While in melee", "-3: Während du im Nahkampf bist"),
    ("camera", "-3: From cover, through a camera", "-3: Aus der Deckung, durch eine Kamera"),
    ("called-shot", "-4: Called shot", "-4: Angesagtes Ziel"),
    ("blind-fire", "-6: Blind fire", "-6: Blind feuern"),
])
card(CHANGES, "melee-attack", ("Melee attack", 187), ("Nahkampfangriff", 188), [
    ("charging", "+2: Charging", "+2: Sturmangriff"),
    ("better-position", "+2: Better position", "+2: Bessere Position"),
    ("touch", "+2: Only to touch; a tie is enough", "+2: Nur berühren; Gleichstand genügt"),
    ("friends", "+1: Friends in the same melee", "+1: Freunde im selben Nahkampf"),
    ("prone-opponent", "+1: Opponent is prone", "+1: Der Gegner liegt am Boden"),
    ("prone", "-1: While prone", "-1: Während du am Boden liegst"),
    ("off-hand", "-2: With the off hand", "-2: Mit der Nebenhand", ONE_MAIN_HAND),
    ("called-shot", "-4: Called shot", "-4: Angesagtes Ziel"),
])
card(CHANGES, "called-shots", ("Called shots", 195), ("Angesagte Ziele", 195), [
    ("vitals", "Vitals: +2 DV", "Verletzliche Stelle: Schaden +2"),
    ("harder-knock", "Harder Knock: Stun damage becomes Physical", "Härterer Treffer: Geistiger Schaden wird Körperlich"),
    ("split-damage", "Split Damage: Half of it Stun, on a target in armor", "Schaden teilen: Die Hälfte Geistig, bei einem Ziel in Panzerung"),
    ("shake-up", "Shake Up: Target loses 5 Initiative Score as well", "Vertreiben: Das Ziel verliert auch 5 vom Initiativeergebnis"),
    ("dirty-trick", "Dirty Trick: Target has -4 dice on the next action", "Schmutziger Trick: Das Ziel hat -4 Würfel auf die nächste Handlung"),
    ("blast-out-of-hands", "Blast out of Hands: No damage; the item flies net hits - 1 meters",
     "Aus der Hand schlagen: Kein Schaden; der Gegenstand fliegt Nettoerfolge - 1 Meter"),
    ("knock-down", "Knock Down: Melee, no damage: STR + net hits above the Physical limit of the target",
     "Niederschlag: Nahkampf, kein Schaden: STR + Nettoerfolge über dem Körperlichen Limit des Ziels"),
    ("trick-shot", "Trick Shot: Hits become dice to intimidate", "Kunstschuss: Erfolge werden Würfel zum Einschüchtern"),
    ("disarm", "Disarm: Unarmed, no damage: take the weapon with STR + net hits above the Physical limit of the target",
     "Entwaffnen: Waffenlos, kein Schaden: Nimm die Waffe mit STR + Nettoerfolgen über dem Körperlichen Limit des Ziels", when(RG)),
], further=(111, 111))
FINGERS = ("Finger Popper, -4, DV 2: resisted with BOD alone, and the item flies 1 meter more",
           "Durch die Finger, -4, Schaden 2: Widerstand nur mit KON, und der Gegenstand fliegt 1 Meter weiter")
MUCK = ("Here's Muck in Your Eye!, -4, DV 0: -5 dice on the next action", "Dreck im Auge, -4, Schaden 0: -5 Würfel auf die nächste Handlung")
SPOT = ("That Hit the Spot!, dice and DV of the place: eye blinded, ear deafened, arm drops the item, leg AGI (2) or prone",
        "Perfekter Treffer, Würfel und Schaden der Stelle: Auge geblendet, Ohr ertaubt, Arm lässt den Gegenstand fallen, Bein GES (2) oder zu Boden")
# By what the app sells; it has no ammunition of Run & Gun yet.
SHOTS = [
    ("apds", "APDS", "APDS", [
        ("Bulls-Eye Double-Tap or Burst, -4: AP of the weapon itself, times the rounds of the burst, up to ×3",
         "Doppeldurchschlag, -4: DK der Waffe selbst, mal die Schüsse der Salve, höchstens ×3"),
        ("Through and Through, minus Armor and half the BOD of the first target: takes 1 DV, the one behind it the rest",
         "Hintermann!, minus Panzerung und halbe KON des ersten Ziels: Es nimmt 1 Schaden, das dahinter den Rest")]),
    ("assault-cannon-rounds", "Assault cannon", "Sturmkanone", [
        ("Extreme Intimidation!, -4, DV 0: Composure (net hits) or -10 Initiative Score",
         "Extreme Einschüchterung, -4, Schaden 0: Selbstbeherrschung (Nettoerfolge) oder -10 Initiativeergebnis"),
        ("Up the Ante, dice of the place: doubles the most DV of a part of the body",
         "Auf die Zwölf, Würfel der Stelle: Verdoppelt den Maximalschaden einer Trefferzone")]),
    ("explosive-rounds", "Explosive", "Explosiv", [FINGERS, MUCK, ("Shake, Rattle, and Pop!, -4, DV 0: -6 Initiative Score",
        "Erschütternder Treffer, -4, Schaden 0: -6 Initiativeergebnis")]),
    ("flechette-rounds", "Flechette", "Flechette", [
        ("Nasty Finger Prick, -4, DV 2: Blast out of Hands, resisted with BOD alone",
         "Fingerfetzer, -4, Schaden 2: Aus der Hand schlagen, Widerstand nur mit KON"),
        ("On Pins and Needles, -4, DV 0: a shot for each square meter of rough ground; barefoot 3P, resisted with BOD alone",
         "Nagelbrett, -4, Schaden 0: Ein Schuss je Quadratmeter schwieriges Gelände; barfuß 3K, Widerstand nur mit KON"),
        ("Shredded Flesh, -4, DV 10: 1 Physical for each action until First Aid + LOG (4)",
         "Fleischfetzer, -4, Schaden 10: 1 Körperlich für jede Handlung bis Erste Hilfe + LOG (4)")]),
    ("gel-rounds", "Gel", "Gel", [
        ("Bellringer, -8, DV 4: -10 Initiative Score", "Glockenschlag, -8, Schaden 4: -10 Initiativeergebnis"),
        FINGERS,
        ("Spinner, -4, DV 2: -4 dice in the next Action Phase", "Karussell, -4, Schaden 2: -4 Würfel in der nächsten Handlungsphase"),
        ("Ricochet Shot, -6: off anything with Armor 7 or more; Composure (2) or -1 die on the next action",
         "Über Bande, -6: Prallt von allem mit Panzerung 7 oder mehr ab; Selbstbeherrschung (2) oder -1 Würfel auf die nächste Handlung")]),
    ("hollow-points", "Hollow points", "Hohlspitz", [FINGERS, MUCK]),
    ("injection-darts", "Injection darts", "Injektionspfeil", [
        ("Hit 'em Where It Counts, -6, DV 1: +2 Power, and the toxin acts one step faster",
         "Wo's weh tut, -6, Schaden 1: +2 Kraft, und das Toxin wirkt eine Stufe schneller"),
        ("Warning Shot, -6, DV 1: Composure (4), or the target comes round to you",
         "Warnschuss, -6, Schaden 1: Selbstbeherrschung (4), oder das Ziel lenkt ein")]),
    ("stick-n-shock", "Stick-n-Shock", "Schocker", [SPOT]),
    ("taser-darts", "Taser darts", "Taserpfeil", [SPOT]),
    ("tracer-rounds", "Tracer", "Leuchtspur", [("Flame On!, -6, DV 1: sets fire to what burns", "Flammenspur, -6, Schaden 1: Entzündet, was brennt")]),
]
card(CHANGES, "shots-by-ammunition", ("Shots by ammunition", 116, "rg"), ("Schüsse nach Munition", 116, "kf"), [
    (f"{id}-{i}", f"{en if i == 1 else ''}: {shot[0]}", f"{de if i == 1 else ''}: {shot[1]}", ammo(id))
    for id, en, de, shots in SHOTS for i, shot in enumerate(shots, 1)
], [("Instead of the -4 of other called shots. DV is the most it does", "Statt der -4 anderer angesagter Ziele. Mehr als den genannten Schaden macht es nicht")])
card(CHANGES, "defense", ("Defense", 189), ("Verteidigung", 191), [
    ("good-cover", "+4: Good cover, more than half of you", "+4: Gute Deckung, mehr als die Hälfte von dir"),
    ("partial-cover", "+2: Partial cover, more than a quarter", "+2: Teildeckung, mehr als ein Viertel"),
    ("vehicle", "+3: Inside a moving vehicle", "+3: In einem fahrenden Fahrzeug"),
    ("running", "+2: Running; +4 if you sprint", "+2: Im Laufen; +4, wenn du sprintest"),
    ("charge", "+1: Against a charge, with a delayed action", "+1: Gegen einen Sturmangriff, mit verzögerter Handlung"),
    ("reach", "±1: For each point of Reach you have more or less", "±1: Für jeden Punkt Reichweite, den du mehr oder weniger hast"),
    ("again", "-1: For each attack since your last Action Phase", "-1: Für jeden Angriff seit deiner letzten Handlungsphase"),
    ("prone", "-2: Prone; against shots only within 5 meters", "-2: Am Boden; gegen Schüsse nur innerhalb von 5 Metern"),
    ("area", "-2: Against an area", "-2: Gegen eine Fläche"),
    ("in-melee", "-3: Shot at while in melee", "-3: Beschossen, während du im Nahkampf bist"),
    ("burst", "-2: Against a burst, semi-automatic as well", "-2: Gegen eine Salve, auch halbautomatisch"),
    ("long-burst", "-5: Against a long burst, or full auto as a Simple Action", "-5: Gegen eine Lange Salve, oder Vollautomatisch als Einfache Handlung"),
    ("full-auto", "-9: Against full auto as a Complex Action", "-9: Gegen Vollautomatisch als Komplexe Handlung"),
    ("below-zero", "Below 0: What bursts and full auto take beyond your last die, the attacker gets as extra dice",
     "Unter 0: Was Salven und Automatikfeuer über deinen letzten Würfel hinaus abziehen, bekommt der Angreifer als Würfel dazu"),
    ("shotgun", "-1: Against a shotgun with narrow spread; medium -3, wide -5", "-1: Gegen Schrot in enger Streuung; mittlere -3, weite -5"),
    ("sensors", "Sensors: A vehicle that locks on to you takes its net hits from your dice. Against that, and to break it with a Complex Action: Sneaking + AGI [Physical]",
     "Sensoren: Ein Fahrzeug, das dich erfasst, zieht dir seine Nettoerfolge von den Würfeln ab. Dagegen, und um dich mit einer Komplexen Handlung zu lösen: Schleichen + GES [Körperlich]"),
    ("unaware", "none: Unaware of the attack: only dice for cover", "keine: Du bemerkst den Angriff nicht: nur Würfel für Deckung"),
])
card(CHANGES, "when-you-are-hit", ("When you are hit", 173), ("Wenn du getroffen wirst", 171), [
    ("stun", "Stun: Instead of Physical, if the DV with net hits is below your Armor with AP",
     "Geistig: Statt Körperlich, wenn der Schaden mit Nettoerfolgen unter deiner Panzerung mit DK liegt"),
    ("prone", "Prone: After more than {physical-limit} boxes from one attack, and always from 10",
     "Am Boden: Nach mehr als {physical-limit} Kästchen durch einen Angriff, und immer ab 10"),
])
card(CHANGES, "in-a-vehicle", ("In a vehicle", 205), ("Im Fahrzeug", 204), [
    ("cover", "+4: On defense, as good cover, if the vehicle is closed; another +3 while it moves",
     "+4: Auf Verteidigung, als Gute Deckung, wenn das Fahrzeug geschlossen ist; noch +3, während es fährt"),
    ("no-room", "-2: On defense, as there is no room to move", "-2: Auf Verteidigung, weil es eng ist"),
    ("armor", "Armor: Against damage, that of the vehicle adds to yours", "Panzerung: Gegen Schaden zählt die des Fahrzeugs zu deiner dazu"),
    ("both", "Both hit: By ramming, suppressive fire, shot and blasts. Any other attack hits either the vehicle or a passenger",
     "Beide getroffen: Durch Rammen, Sperrfeuer, Schrot und Explosionen. Jeder andere Angriff trifft entweder das Fahrzeug oder einen Insassen"),
    ("suppressive-fire", "Suppressive fire: Hit the Dirt does not get you out of it. No damage unless the DV exceeds the Armor of the vehicle; the driver can get all of you out with REA + Edge",
     "Sperrfeuer: Volle Deckung bringt dich nicht heraus. Kein Schaden, wenn er die Panzerung des Fahrzeugs nicht übersteigt; am Steuer bringt REA + Edge alle heraus"),
])
GRENADES = fact("gear-of", "grenades")
EXPLOSIVES = any_of(GRENADES, fact("gear-of", "rockets-and-missiles"))
LAUNCHES = when(EXPLOSIVES, wields("heavy-weapons"))
card(CHANGES, "grenades-and-rockets", ("Grenades and rockets", 181), ("Granaten und Raketen", 182), [
    ("throw", "Throw: Throwing Weapons + AGI [Physical] (3): lands where you want it",
     "Werfen: Wurfwaffen + GES [Körperlich] (3): landet, wo du willst", when(GRENADES)),
    ("launch", "Launch: Heavy Weapons + AGI [Accuracy] (3): lands where you want it, but does not go off within 5 meters",
     "Abfeuern: Schwere Waffen + GES [Präzision] (3): landet, wo du willst, geht aber unter 5 Metern nicht hoch", LAUNCHES),
    ("scatter-thrown", "Throw failed: Scatters 1D6 meters, aerodynamic 2D6, 1 less for each hit",
     "Wurf misslungen: Weicht 1W6 Meter ab, aerodynamisch 2W6, 1 weniger je Erfolg", when(GRENADES)),
    ("scatter-launched", "Launch failed: Grenades scatter 3D6 meters, missiles 4D6 less their Sensor, rockets 5D6, 1 less for each hit",
     "Schuss misslungen: Granaten weichen 3W6 Meter ab, Lenkraketen 4W6 weniger ihren Sensor, Raketen 5W6, 1 weniger je Erfolg", LAUNCHES),
    ("direction", "Direction: 2D6: 7 is past the target, 2 and 12 are back toward you",
     "Richtung: 2W6: 7 ist über das Ziel hinaus, 2 und 12 sind zurück zu dir", when(EXPLOSIVES)),
    ("timer", "Timer: Goes off in the next Combat Turn, at your Initiative Score of now - 10, or at its end if you have less than 10",
     "Zeitzünder: Geht in der nächsten Kampfrunde hoch, bei deinem jetzigen Initiativeergebnis - 10, oder an ihrem Ende, wenn du unter 10 bist", when(EXPLOSIVES)),
    ("impact", "Impact: An attack that the target defends against; without net hits it scatters, then goes off. Glitch: twice as far. Critical glitch: goes off on you",
     "Aufschlagzünder: Ein Angriff, gegen den sich das Ziel verteidigt; ohne Nettoerfolge weicht er ab und geht dann hoch. Patzer: doppelt so weit. Kritischer Patzer: geht bei dir hoch", when(EXPLOSIVES)),
    ("wireless", "Wireless: Goes off when you want: Free Action by DNI, else a Simple Action in a later Action Phase",
     "WiFi-Zünder: Geht hoch, wann du willst: Freie Handlung per DNI, sonst eine Einfache in einer späteren Handlungsphase", when(EXPLOSIVES)),
    ("walls", "Walls: One that holds throws the blast back; add up the DV of both", "Wände: Hält eine stand, wirft sie die Druckwelle zurück; zähle beide Schäden zusammen", when(EXPLOSIVES)),
    ("at-once", "Two at once: The higher DV + half the lower one, rounded up; the best AP improves by 1", "Zwei zugleich: Der höhere Schaden + die Hälfte des niedrigeren, aufgerundet; die beste DK verbessert sich um 1", when(EXPLOSIVES)),
])
card(CHANGES, "barriers", ("Barriers", 197), ("Barrieren", 196), [
    ("fragile", "1 / 2: Ordinary glass", "1 / 2: Gewöhnliches Glas"),
    ("cheap", "2 / 4: Drywall, door, tire", "2 / 4: Gipswand, Tür, Reifen"),
    ("average", "4 / 6: Furniture, plastic, ballistic glass", "4 / 6: Möbel, Plastik, Sicherheitsglas"),
    ("heavy", "6 / 8: Tree, hardwood, dataterm, light post", "6 / 8: Baum, Hartholz, Datenterminal, Laternenpfahl"),
    ("reinforced", "8 / 12: Security door, armored glass", "8 / 12: Sicherheitstür, Panzerglas"),
    ("structural", "10 / 16: Brick, plascrete", "10 / 16: Ziegel, Plasbeton"),
    ("heavy-structural", "12 / 20: Concrete, metal beam", "12 / 20: Beton, Metallträger"),
    ("armored", "14 / 24: Reinforced concrete", "14 / 24: Stahlbeton"),
    ("hardened", "16+ / 32+: Bunker", "16+ / 32+: Bunker"),
    ("body", "BOD / Armor: A body as a shield; if its BOD is higher than your STR, the difference is a penalty on AGI and REA",
     "KON / Panz.: Ein Körper als Schild; ist seine KON höher als deine STR, ist der Unterschied ein Malus auf GES und REA"),
    ("physical-barrier", "Hits / Hits: Your Physical Barrier, whole again at the start of each Combat Turn. Ends if it takes its Structure in boxes within one",
     "Erfolge / Erfolge: Deine Physische Barriere, zu Beginn jeder Kampfrunde wieder ganz. Endet, wenn sie in einer ihre Struktur an Kästchen nimmt",
     when('{ spells-among = { ids = ["spell/physical-barrier"], count = 1 } }')),
], [("Structure / Armor. As many boxes as its Structure for each square meter", "Struktur / Panzerung. So viele Kästchen wie seine Struktur je Quadratmeter")])
card(CHANGES, "through-barriers", ("Through a barrier", 197), ("Durch eine Barriere", 196), [
    ("hidden", "Hidden behind it: The attacker has -6 dice, the target no defense. If you can see through it, there is no cover either",
     "Dahinter verborgen: -6 Würfel für den Angriff, keine Verteidigung für das Ziel. Ist sie durchsichtig, gibt es auch keine Deckung"),
    ("held", "Held: Nothing gets through unless the DV with net hits exceeds its Armor with AP",
     "Gehalten: Nichts kommt durch, wenn der Schaden mit Nettoerfolgen ihre Panzerung mit DK nicht übersteigt"),
    ("piercing", "Bullets, points: It takes 1 box, 2 from 3 rounds, 3 from 6, 4 from 10; the rest goes through",
     "Kugeln, Spitzen: Sie nimmt 1 Kästchen, 2 bei 3 Schuss, 3 bei 6, 4 bei 10; der Rest geht durch"),
    ("other", "Anything else: It resists with Structure + Armor; only what exceeds its Structure goes through",
     "Alles andere: Sie widersteht mit Struktur + Panzerung; nur was ihre Struktur übersteigt, geht durch"),
    ("destroy", "To destroy it: Attack without defense; only a critical glitch misses. Stun does nothing. Charges on it and anti-vehicle rockets: base DV × 2",
     "Zerstören: Angriff ohne Verteidigung; nur ein Kritischer Patzer geht daneben. Geistiger Schaden bewirkt nichts. Sprengladungen daran und AF-Raketen: Grundschaden × 2"),
    ("hole", "Hole: 1 square meter each time the boxes reach its Structure", "Loch: 1 Quadratmeter, sooft die Kästchen ihre Struktur erreichen"),
])

# The places of a body: dice | most DV | effects. Where they are on the figure is in the layout.
card("body-parts", "body-parts", ("Parts of the body", 112, "rg"), ("Trefferzonen", 112, "kf"), [
    ("eye", "Eye: -10 | 1 | Stunned (3, -10), Blinded", "Auge: -10 | 1 | Betäubt (3, -10), Geblendet"),
    ("jaw", "Jaw: -8 | 2 | Stunned (2, -5), Unable to Speak", "Kiefer: -8 | 2 | Betäubt (2, -5), Sprachlos"),
    ("shoulder", "Shoulder, upper arm: -6 | 3 | Stunned (2, -5), One-Arm Bandit, Weak Side",
     "Schulter, Oberarm: -6 | 3 | Betäubt (2, -5), Einarmiger Bandit, Schwache Seite"),
    ("forearm", "Forearm: -6 | 2 | Broken Grip, Weak Side", "Unterarm: -6 | 2 | Gebrochener Griff, Schwache Seite"),
    ("hip", "Hip: -6 | 3 | Knockdown, Slowed", "Hüfte: -6 | 3 | Niederschlag, Verlangsamt"),
    ("thigh", "Thigh: -6 | 3 | Slowed, Winded", "Oberschenkel: -6 | 3 | Verlangsamt, Außer Atem"),
    ("shin", "Shin: -6 | 2 | Knockdown, Slowed, Winded", "Schienbein: -6 | 2 | Niederschlag, Verlangsamt, Außer Atem"),
    ("foot", "Foot: -8 | 1 | Stunned (3, -10), Slowed, Winded", "Fuß: -8 | 1 | Betäubt (3, -10), Verlangsamt, Außer Atem"),
    ("ear", "Ear: -10 | 1 | Stunned (3, -10), Deafened", "Ohr: -10 | 1 | Betäubt (3, -10), Ertaubt"),
    ("neck", "Neck: -8 | 10 | Stunned (3, -10), Bleedout", "Hals: -8 | 10 | Betäubt (3, -10), Verbluten"),
    ("sternum", "Sternum: -10 | 10 | Stunned (3, -10), Fatigued, Winded", "Brustbein: -10 | 10 | Betäubt (3, -10), Erschöpft, Außer Atem"),
    ("gut", "Gut: -6 | 8 | Stunned (2, -5), Nauseous, Slow Death", "Bauch: -6 | 8 | Betäubt (2, -5), Übelkeit, Langsamer Tod"),
    ("hand", "Hand: -8 | 1 | Stunned (2, -5), Broken Grip, Weak Side", "Hand: -8 | 1 | Betäubt (2, -5), Gebrochener Griff, Schwache Seite"),
    ("genitals", "Genitals: -10 | 4 | Stunned (4, -10), Nauseous, Buckled", "Genitalien: -10 | 4 | Betäubt (4, -10), Übelkeit, Gekrümmt"),
    ("knee", "Knee: -8 | 1 | Stunned (3, -10), Knockdown, Slowed, Winded", "Knie: -8 | 1 | Betäubt (3, -10), Niederschlag, Verlangsamt, Außer Atem"),
    ("ankle", "Ankle: -8 | 1 | Slowed, Winded", "Knöchel: -8 | 1 | Verlangsamt, Außer Atem"),
], [
    ("The dice of the place count instead of the -4 of other called shots", "Die Würfel der Stelle zählen statt der -4 anderer angesagter Ziele"),
    ("It never does more DV than the place allows", "Es macht nie mehr Schaden, als die Stelle zulässt"),
    ("Net hits add no DV here. Each one after the first buys one effect of the place",
     "Nettoerfolge erhöhen hier nicht den Schaden. Jeder nach dem ersten kauft eine Auswirkung der Stelle"),
    ("If the target takes no damage, there is no effect either", "Nimmt das Ziel keinen Schaden, gibt es auch keine Auswirkung"),
    ("An effect does not count twice; hitting the same place again makes it last longer",
     "Eine Auswirkung zählt nicht doppelt; triffst du dieselbe Stelle noch einmal, hält sie länger an"),
    ("1 Edge takes away 4 dice of the penalty of a called shot", "1 Edge nimmt 4 Würfel vom Malus eines angesagten Ziels"),
])
def effect(id, en, de, rows, notes=(), page=113):
    card("body-effects", id, (en, page, "rg"), (de, page, "kf"), rows, notes)
effect("shock", "Shock", "Schock", [
    ("stunned", "Stunned: BOD + WIL against the first number, or lose as much Initiative Score as the second",
     "Betäubt: KON + WIL gegen die erste Zahl, oder verliere so viel Initiativeergebnis wie die zweite"),
    ("nauseous", "Nauseous: BOD + WIL (4): for each hit too few a Combat Turn with -4 dice on everything",
     "Übelkeit: KON + WIL (4): für jeden fehlenden Erfolg eine Kampfrunde mit -4 Würfeln auf alles"),
    ("fatigued", "Fatigued: Resists half the DV once more as Stun, with BOD alone",
     "Erschöpft: Widersteht dem halben Schaden noch einmal als Geistigem, nur mit KON"),
])
effect("legs", "Legs", "Beine", [
    ("slowed", "Slowed: Walk and Run are halved, no sprint", "Verlangsamt: Gehen und Laufen sind halbiert, kein Sprinten"),
    ("winded", "Winded: No Complex Actions for DV Combat Turns", "Außer Atem: Keine Komplexen Handlungen für (Schaden) Kampfrunden"),
    ("knockdown", "Knockdown: STR + AGI (DV + 3), or prone", "Niederschlag: STR + GES (Schaden + 3), oder zu Boden"),
    ("buckled", "Buckled: BOD (DV): on the ground for a Combat Turn for each hit too few",
     "Gekrümmt: KON (Schaden): für jeden fehlenden Erfolg eine Kampfrunde am Boden"),
])
effect("bleeding", "Bleeding", "Blutung", [
    ("bleedout", "Bleedout: 1 Physical for each action but First Aid, not resisted, until First Aid + LOG (4)",
     "Verbluten: 1 Körperlich für jede Handlung außer Erster Hilfe, ohne Widerstand, bis Erste Hilfe + LOG (4)"),
    ("slow-death", "Slow Death: 2 Stun each minute, not resisted, until First Aid or Medicine + LOG (16, 1 minute). Only from a Physical hit that goes in",
     "Langsamer Tod: 2 Geistig jede Minute, ohne Widerstand, bis Erste Hilfe oder Medizin + LOG (16, 1 Minute). Nur durch einen Körperlichen Treffer, der eindringt"),
    ("heal", "Heal: The spell stops both, if it heals 1 box", "Heilen: Der Zauber beendet beides, wenn er 1 Kästchen heilt"),
])
effect("senses", "Senses", "Sinne", [
    ("blinded", "Blinded: -4 dice where sight counts; both eyes -8, and nothing to see for DV Combat Turns",
     "Geblendet: -4 Würfel, wo Sicht zählt; beide Augen -8, und für (Schaden) Kampfrunden nichts zu sehen"),
    ("deafened", "Deafened: -2 dice where hearing counts; both ears -4, and nothing to hear for DV Combat Turns",
     "Ertaubt: -2 Würfel, wo Gehör zählt; beide Ohren -4, und für (Schaden) Kampfrunden nichts zu hören"),
    ("unable-to-speak", "Unable to Speak: Only mumbles for DV hours", "Sprachlos: Murmelt nur noch, für (Schaden) Stunden"),
])
effect("arms", "Arms", "Arme", [
    ("broken-grip", "Broken Grip: Drops what the hand holds; it holds nothing for DV Combat Turns. -1 die to grapple for each arm",
     "Gebrochener Griff: Lässt fallen, was die Hand hält; sie hält für (Schaden) Kampfrunden nichts. -1 Würfel je Arm beim Festhalten"),
    ("weak-side", "Weak Side: -1 die on defense in melee as long as the grip is broken; from the shoulder -2, as long as the arm is",
     "Schwache Seite: -1 Würfel auf Verteidigung im Nahkampf, solange der Griff gebrochen ist; durch die Schulter -2, solange der Arm ausfällt"),
    ("one-arm-bandit", "One-Arm Bandit: Nothing with that arm for DV Combat Turns, then -6 dice with it until healed",
     "Einarmiger Bandit: Für (Schaden) Kampfrunden nichts mit diesem Arm, danach -6 Würfel damit, bis er geheilt ist"),
])
effect("vehicles", "Vehicles", "Fahrzeuge", [
    ("engine-block", "Engine block: -4: out of order", "Motorblock: -4: unbrauchbar"),
    ("tank", "Tank, battery: -6: out of order, and a leak", "Tank, Batterie: -6: unbrauchbar, und ein Leck"),
    ("axle", "Axle: -6, DV 6: Speed becomes 1", "Achse: -6, Schaden 6: Geschwindigkeit wird 1"),
    ("antenna", "Antenna: -8, DV 2: no communication, no wireless", "Antenne: -8, Schaden 2: keine Kommunikation, kein WiFi"),
    ("door-lock", "Door lock: -6, DV 0: the door does not open", "Türschloss: -6, Schaden 0: Die Tür geht nicht auf"),
    ("window-motor", "Window motor: -4, DV 0: the window does not open", "Fensterheber: -4, Schaden 0: Das Fenster geht nicht auf"),
], [("The numbers are the dice and the most DV. Only if the vehicle takes damage",
     "Die Zahlen sind die Würfel und der Maximalschaden. Nur, wenn das Fahrzeug Schaden nimmt")], page=115)

CASTING, ASTRAL = "casting", "astral-space"
# Core p.281-282, GRW p.279-280.
card(CASTING, "casting", ("Casting", 281), ("Zaubern", 279), [
    ("force", "Force: up to {twice-magic}, and at least 2 Drain", "Kraftstufe: bis zu {twice-magic}, und mindestens 2 Entzug", when(q("magic"))),
    ("drain", "Drain: Physical with more than {magic} hits on the spell", "Entzug: Körperlich bei mehr als {magic} Erfolgen für den Zauber", when(q("magic"))),
    ("sustain", "Sustaining: -2 dice on all tests for each spell", "Aufrechterhalten: -2 Würfel auf alle Proben für jeden Zauber", when(q("magic"))),
])

# Every kind of magician sees the astral plane, others only with the adept power (Core p.69);
# who has lost all Magic no more. Core p.312-316, GRW p.312-315.
SEES, PROJECTS = (q("magic"), PERCEIVES), (q("magic"), MAGICIAN)
def astral(id, en, de, rows, notes=(), sees=SEES):
    """`rows` as those of `card`, with a list of further facts and one that must not hold."""
    def row(id, en, de, facts=(), unless=None):
        return (id, en, de, when(*sees, *facts)) + ((f"unless = {unless}",) if unless else ())
    card(ASTRAL, id, en, de, [row(*r) for r in rows], notes)
ASSENSING, FIGHTS = trained("assensing"), trained("astral-combat")
astral("astral-perception", ("Astral Perception", 312), ("Astrale Wahrnehmung", 312), [
    ("start", "Start, end: A Simple Action. You see the astral plane over the physical one, even if blind",
     "Beginn, Ende: Eine Einfache Handlung. Du siehst die Astralebene über der physischen, selbst wenn du blind bist"),
    ("you-see", "You see: Auras of all that lives, spells, spirits, active foci. Lifeless things are grey shadows",
     "Du siehst: Auren von allem, was lebt, Zauber, Geister, aktive Foki. Lebloses ist ein grauer Schatten"),
    ("physical-tasks", "Physical tasks: -2 dice while you perceive", "Physische Aufgaben: -2 Würfel, solange du wahrnimmst"),
    ("beware", "Beware: You are present on both planes: what is astral can touch and attack you, and you it",
     "Vorsicht: Du bist auf beiden Ebenen präsent: Astrales kann dich berühren und angreifen, und du es"),
])
astral("reading-auras", ("Reading auras", 312), ("Auren lesen", 312), [
    ("test", "Test: Assensing + INT [Astral]{assensing}", "Probe: Askennen + INT [Astral]{assensing}", [ASSENSING]),
    ("one", "1 hit: Health and mood in general; mundane or Awakened",
     "1 Erfolg: Gesundheit und Stimmung allgemein; mundan oder Erwacht", [ASSENSING]),
    ("two", "2 hits: Cyberware; the kind of magic; an aura you have seen before",
     "2 Erfolge: Cyberware; die Art der Magie; eine Aura, die du schon einmal gesehen hast", [ASSENSING]),
    ("three", "3 hits: Alphaware; Essence, Magic or Force higher, lower or equal to yours; illness in general; astral signatures",
     "3 Erfolge: Alphaware; Essenz, Magie oder Kraftstufe höher, niedriger oder gleich deiner; Krankheiten allgemein; astrale Signaturen", [ASSENSING]),
    ("four", "4 hits: Bioware, betaware; exact Essence, Magic, Force; a signature's cause",
     "4 Erfolge: Bioware, Betaware; Essenz, Magie, Kraftstufe genau; die Ursache einer Signatur", [ASSENSING]),
    ("five", "5 hits: Deltaware, genes, nanotech; the exact illness; technomancers",
     "5 Erfolge: Deltaware, Gene, Nanotech; die genaue Krankheit; Technomancer", [ASSENSING]),
    ("untrained", "Without Assensing: You see what kind of aura it is, such as a spell or a spirit. To learn more you need the skill",
     "Ohne Askennen: Du siehst, was für eine Aura es ist, etwa ein Zauber oder ein Geist. Um mehr zu erfahren, brauchst du die Fertigkeit", [], ASSENSING),
])
# DE: the first net hit is for getting through. The barriers third, so that on most sheets both
# columns end about level.
astral("mana-barriers", ("Mana barriers", 316), ("Manabarrieren", 315), [
    ("press-through", "Press through: MAG + CHA [Astral] against Force × 2: {press-through} dice [{astral-limit}]. Each net hit beyond the first takes one more along: a friend, a spirit, a focus, a spell",
     "Durchdrücken: MAG + CHA [Astral] gegen Kraftstufe × 2: {press-through} Würfel [{astral-limit}]. Jeder Nettoerfolg nach dem ersten nimmt noch jemanden oder etwas mit: einen Freund, einen Geist, einen Fokus, einen Zauber"),
    ("break", "Break: Armor and Structure equal its Force, and are whole again each Combat Turn. Its creator notices",
     "Durchbrechen: Panzerung und Struktur sind gleich ihrer Kraftstufe und jede Kampfrunde wieder ganz. Ihr Erschaffer merkt es"),
], [("Wards, lodges and the like stop astral forms and active foci",
     "Hüter, Refugien und Ähnliches halten astrale Gestalten und aktive Foki auf")])
astral("astral-projection", ("Astral Projection", 313), ("Astrale Projektion", 313), [
    ("start", "Start: A Complex Action", "Beginn: Eine Komplexe Handlung"),
    ("time", "Time: At most {twice-magic} hours, MAG × 2. If you stay out longer, you die. The count starts anew only after as long a time in your body",
     "Zeit: Höchstens {twice-magic} Stunden, MAG × 2. Bleibst du länger draußen, stirbst du. Die Zählung beginnt erst neu, wenn du ebenso lange in deinem Körper warst"),
    ("initiative", "Initiative: {astral-initiative}", "Initiative: {astral-initiative}"),
    ("attributes", "Attributes: LOG {logic} stands in for AGI, WIL {willpower} for BOD, INT {intuition} for REA, CHA {charisma} for STR",
     "Attribute: LOG {logic} ersetzt GES, WIL {willpower} KON, INT {intuition} REA, CHA {charisma} STR"),
    ("movement", "Movement: Walk 100 meters, run 5 kilometers in a Combat Turn, through walls but not through the earth or astral barriers. Faster, across the globe in hours, you notice nothing on the way",
     "Bewegung: Gehen 100 Meter, Laufen 5 Kilometer je Kampfrunde, durch Wände, aber nicht durch die Erde oder astrale Barrieren. Schneller, in Stunden um die Welt, bemerkst du unterwegs nichts"),
    ("spells", "Spells: Mana spells only, and only on what is on the astral plane. An aura alone is no target",
     "Zauber: Nur Manazauber, und nur auf das, was auf der Astralebene ist. Eine Aura allein ist kein Ziel"),
    ("manifest", "Manifest: A Complex Action: be seen and heard on the physical plane, but not by devices. At most {manifest} minutes each time you project, MAG × 5",
     "Manifestieren: Eine Komplexe Handlung: auf der physischen Ebene zu sehen und zu hören sein, aber nicht für Geräte. Höchstens {manifest} Minuten je Projektion, MAG × 5"),
], [("You leave your body, which lies as if in a coma. Damage to one of the two is felt by both",
     "Du verlässt deinen Körper, der wie im Koma liegt. Schaden an einem der beiden trifft auch den anderen")], sees=PROJECTS)
astral("astral-combat", ("Astral combat", 315), ("Astralkampf", 314), [
    ("attack", "Attack: Astral Combat + WIL [Astral]{astral-combat}", "Angriff: Astralkampf + WIL [Astral]{astral-combat}", [FIGHTS]),
    ("untrained", "Attack: Needs the skill Astral Combat, which you lack", "Angriff: Braucht die Fertigkeit Astralkampf, die dir fehlt", [], FIGHTS),
    ("spells", "Spells: Mana spells work without it", "Zauber: Manazauber wirken auch ohne sie", [q("spells")], FIGHTS),
    ("damage", "Damage: CHA: {charisma}, plus 1 for each net hit. Stun or Physical, as you choose",
     "Schaden: CHA: {charisma}, plus 1 je Nettoerfolg. Geistig oder Körperlich, wie du willst", [FIGHTS]),
    ("weapon-focus", "Weapon focus: If active: its Accuracy is the limit, and its own damage, with CHA in place of STR",
     "Waffenfokus: Wenn aktiv: Seine Präzision ist das Limit, und sein eigener Schaden, mit CHA statt STR", [FIGHTS, fact("gear", "focus/weapon")]),
    ("defense", "Defense: INT + LOG: {astral-defense} dice", "Verteidigung: INT + LOG: {astral-defense} Würfel"),
    ("with-a-body", "With a body: While you only perceive, fight opponents who have a body with your usual skills and attributes",
     "Mit Körper: Solange du nur wahrnimmst, bekämpfst du Gegner mit einem Körper mit deinen üblichen Fertigkeiten und Attributen"),
], [("Against what is only astral. No ranged weapon works there", "Gegen das, was nur astral ist. Dort wirkt keine Fernkampfwaffe")])

# Core p.300-304, GRW p.299-302. What a spirit has at a Force is in spirits.toml.
CONJURING, SERVICES = "conjuring", "spirit-services"
SUMMONS, BINDS = (q("magic"), trained("summoning")), trained("binding")
def conjuring(section, id, en, de, rows):
    """`rows` as those of `card`, and whether they are only for who has Binding, or has it not."""
    def row(id, en, de, binds=None):
        return (id, en, de, when(*SUMMONS, *[BINDS][:binds is True])) + ((f"unless = {BINDS}",) if binds is False else ())
    card(section, id, en, de, [row(*r) for r in rows])
RANGE = ("range", "Range: They obey within {spirit-range} meters; farther away is a remote service",
         "Reichweite: Sie gehorchen im Umkreis von {spirit-range} Metern; weiter weg ist es ein Ferndienst")
conjuring(CONJURING, "summoning", ("Summoning", 300), ("Herbeirufen", 299), [
    ("test", "Test: A Complex Action, against the Force", "Probe: Eine Komplexe Handlung, gegen die Kraftstufe"),
    ("services", "Services: One for each net hit, until the next sunrise or sunset",
     "Dienste: Einer je Nettoerfolg, bis zum nächsten Sonnenauf- oder -untergang"),
    (*RANGE, True),
    ("drain", "Drain: Twice the hits it rolls, at least 2", "Entzug: Das Doppelte seiner Erfolge, mindestens 2",
     False),
])
conjuring(CONJURING, "binding", ("Binding", 300), ("Binden", 300), [
    ("test", "Test: Against twice the Force", "Probe: Gegen das Doppelte der Kraftstufe", True),
    ("services", "Services: One more for each net hit beyond the first", "Dienste: Einer mehr je Nettoerfolg nach dem ersten", True),
    ("drain", "Drain of both: Twice the hits it rolls, at least 2", "Entzug bei beidem: Das Doppelte seiner Erfolge, mindestens 2", True),
    ("at-a-time", "At a time: Up to {charisma} bound (Charisma); a Simple Action calls or dismisses one",
     "Zugleich: Bis zu {charisma} gebunden (Charisma); eine Einfache Handlung ruft oder entlässt einen", True),
])
conjuring(CONJURING, "command", ("Command", 302), ("Befehlen", 301), [(*RANGE, False)])
conjuring(CONJURING, "all-spirits", ("All spirits", 301), ("Alle Geister", 300), [
    ("armor", "Armor: Counts once it has materialized, but not against magic", "Panzerung: Zählt, sobald er materialisiert ist, aber nicht gegen Magie"),
    ("powers", "Powers: {spirit-powers}", "Kräfte: {spirit-powers}"),
    ("monitors", "Monitors: Once either is full, it is gone with all it still owes",
     "Monitore: Ist einer der beiden voll, ist er fort mit allem, was er noch schuldet"),
    ("skills", "Skills, rated its Force: {spirit-skills}", "Fertigkeiten, mit seiner Kraftstufe als Stufe: {spirit-skills}"),
    ("edge", "Edge: You can spend your own on their tests", "Edge: Du kannst dein eigenes für ihre Proben einsetzen"),
])
conjuring(SERVICES, "services-of-any-spirit", ("Services of any spirit", 302), ("Dienste jedes Geistes", 301), [
    ("combat", "Combat: A whole fight", "Kampf: Ein ganzer Kampf"),
    ("power", "Power: One of its powers while sustained; within a fight at no extra cost",
     "Kraft: Eine seiner Kräfte, solange er sie aufrechterhält; in einem Kampf ohne weitere Kosten"),
    ("task", "Task: Something in the physical world", "Aufgabe: Etwas in der physischen Welt"),
    ("remote", "Remote: Something out of range; a spirit that is not bound leaves after it",
     "Ferndienst: Etwas außer Reichweite; ein Geist, der nicht gebunden ist, geht danach"),
])
conjuring(SERVICES, "bound-spirits-also", ("Bound spirits also", 302), ("Gebundene Geister auch", 301), [
    ("aid", "Aid: Its Force in dice for a spell, preparation or ritual of its type, or for learning such a spell",
     "Hilfe: Seine Kraftstufe in Würfeln für einen Zauber, ein Präparat oder Ritual seiner Art oder das Lernen eines solchen Zaubers", True),
    ("sustain", "Sustain: A spell for you, for as many Combat Turns as its Force",
     "Aufrechterhalten: Einen Zauber für dich, so viele Kampfrunden wie seine Kraftstufe", True),
    ("bind", "Bind a spell: Sustains it without end, but loses 1 Force for good every day",
     "Zauber binden: Erhält ihn ohne Ende aufrecht, verliert aber jeden Tag für immer 1 Kraftstufe", True),
])

# Core p.250-256, GRW p.248-253. What a sprite has at a Level is in sprites.toml.
RESONANCE, COMPILING, TASKS = "resonance", "compiling", "sprite-tasks"
EMERGED = when(q("resonance"))
COMPILES, REGISTERS, DECOMPILES = (when(q("resonance"), trained(skill)) for skill in ("compiling", "registering", "decompiling"))
def resonance(section, id, en, de, rows, needs=EMERGED):
    """Each row is only for who has what `needs` says, unless it says so itself."""
    card(section, id, en, de, [row if len(row) > 3 else (*row, needs) for row in rows])
resonance(RESONANCE, "fading", ("Fading", 251), ("Schwund", 250), [
    ("least", "At least: 2, however low the Level", "Mindestens: 2, wie niedrig die Stufe auch ist"),
    ("heals", "Heals: Only with rest, not with first aid or medicine", "Heilt: Nur mit Ruhe, nicht durch Erste Hilfe oder Medizin"),
])
resonance(RESONANCE, "threading", ("Threading", 251), ("Weben", 249), [
    ("level", "Level: You choose it, up to {thrice-resonance}; it is the limit of the test", "Stufe: Du wählst sie, bis zu {thrice-resonance}; sie ist das Limit der Probe"),
    ("damage", "Fading: Stun, but Physical if more than {resonance} of your hits count", "Schwund: Geistig, aber Körperlich, wenn mehr als {resonance} deiner Erfolge zählen"),
    ("sustained", "Sustained: -2 dice on everything for each form you hold; all end if you pass out",
     "Aufrechterhalten: -2 Würfel auf alles für jede Form, die du hältst; alle enden, wenn du bewusstlos wirst"),
    ("permanent", "Permanent: Holds by itself once you have sustained it for its Level in Combat Turns",
     "Permanent: Hält von selbst, sobald du sie so viele Kampfrunden aufrechterhalten hast wie ihre Stufe"),
    ("target", "Target: You must have spotted it; noise and other grids cost dice", "Ziel: Du musst es entdeckt haben; Rauschen und andere Gitter kosten Würfel"),
])
resonance(RESONANCE, "living-persona", ("Living persona", 251), ("Lebende Persona", 249), [
    ("only", "Resonance: Works only with this persona, not with one on a commlink or cyberdeck",
     "Resonanz: Wirkt nur mit dieser Persona, nicht mit einer auf einem Kommlink oder Cyberdeck"),
    ("damage", "Damage: Matrix damage hits you as Stun", "Schaden: Matrixschaden trifft dich als Geistiger Schaden"),
    ("no-device", "No device: It runs no programs, can't be in a PAN, and its attributes can't be swapped",
     "Kein Gerät: Keine Programme, kein PAN, und ihre Attribute lassen sich nicht tauschen"),
])
resonance(COMPILING, "compiling", ("Compiling", 254), ("Kompilieren", 252), [
    ("test", "Test: A Complex Action, against the Level", "Probe: Eine Komplexe Handlung, gegen die Stufe"),
    ("tasks", "Tasks: One for each net hit; at 0 it is gone", "Aufgaben: Eine je Nettoerfolg; bei 0 ist es fort"),
    ("at-a-time", "At a time: One compiled sprite; registered ones don't count", "Zugleich: Ein kompiliertes Sprite; registrierte zählen nicht"),
    ("overwatch", "Overwatch: It has a score of its own, that rises by 2D6 every 15 minutes; once found, it is gone",
     "Overwatch: Es hat einen eigenen Wert, der alle 15 Minuten um 2W6 steigt; wird es gefunden, ist es fort"),
], COMPILES)
resonance(COMPILING, "registering", ("Registering", 254), ("Registrieren", 253), [
    ("test", "Test: Takes its Level in hours, then against twice the Level; neither of you can do anything else",
     "Probe: Dauert so viele Stunden wie seine Stufe, dann gegen das Doppelte der Stufe; ihr beide könnt sonst nichts tun"),
    ("tasks", "Tasks: One more for each net hit; its Overwatch Score is erased", "Aufgaben: Eine mehr je Nettoerfolg; sein Overwatch-Wert wird gelöscht"),
    ("at-a-time", "At a time: Up to {logic} registered (Logic); a Simple Action calls or dismisses one",
     "Zugleich: Bis zu {logic} registriert (Logik); eine Einfache Handlung ruft oder entlässt eines"),
], REGISTERS)
resonance(COMPILING, "decompiling", ("Decompiling", 256), ("Dekompilieren", 253), [
    ("test", "Test: A Complex Action, against its Level, and its owner's Resonance on top if it is registered",
     "Probe: Eine Komplexe Handlung, gegen seine Stufe, dazu die Resonanz des Besitzers, wenn es registriert ist"),
    ("tasks", "Tasks: Each net hit takes one from it; at 0 it is gone", "Aufgaben: Jeder Nettoerfolg nimmt ihm eine; bei 0 ist es fort"),
], DECOMPILES)
resonance(COMPILING, "all-sprites", ("All sprites", 254), ("Alle Sprites", 252), [
    ("fading", "Fading of all these tests: Twice the hits it rolls, at least 2, even if you fail",
     "Schwund all dieser Proben: Das Doppelte seiner Erfolge, mindestens 2, auch wenn du scheiterst"),
    ("attributes", "Device Rating and Resonance: As its Level", "Gerätestufe und Resonanz: Wie seine Stufe"),
    ("command", "Command: A Simple Action, and one of its tasks", "Befehl: Eine Einfache Handlung, und eine seiner Aufgaben"),
    ("link", "Link: You talk in thoughts as long as you are online", "Verbindung: Ihr sprecht in Gedanken, solange du online bist"),
    ("tracked", "Tracked: Whoever finds out where it is finds you", "Aufgespürt: Wer herausfindet, wo es ist, findet dich"),
], COMPILES)
resonance(TASKS, "tasks-of-any-sprite", ("Tasks of any sprite", 254), ("Aufgaben jedes Sprites", 253), [
    ("power", "Power: One use of one of its powers; sustaining it costs no more", "Kraft: Ein Einsatz einer seiner Kräfte; sie aufrechtzuerhalten kostet nichts weiter"),
    ("actions", "Matrix actions: One Combat Turn of them, for the same job", "Matrixhandlungen: Eine Kampfrunde lang, für dieselbe Sache"),
    ("combat", "Cybercombat: A whole fight", "Matrixkampf: Ein ganzer Kampf"),
    ("remote", "Remote: On another grid or in a host without you; a sprite that is not registered is gone after it",
     "Fernaufgabe: In einem anderen Gitter oder in einem Host ohne dich; ein Sprite, das nicht registriert ist, ist danach fort"),
])
resonance(TASKS, "registered-sprites-also", ("Registered sprites also", 256), ("Registrierte Sprites auch", 253), [
    ("threading", "Assist threading: Its Level in dice for one test", "Hilfe beim Weben: Seine Stufe in Würfeln für eine Probe"),
    ("study", "Aid study: Its Level in dice to learn one new complex form", "Lernhilfe: Seine Stufe in Würfeln, um eine neue Komplexe Form zu lernen"),
    ("sustain", "Sustain: A complex form for you, for as many Combat Turns as its Level",
     "Aufrechterhalten: Eine Komplexe Form für dich, so viele Kampfrunden wie seine Stufe"),
    ("standby", "Standby: Waits in the Resonance, safe and unseen, until you call it", "Standby: Wartet sicher und ungesehen in der Resonanz, bis du es rufst"),
    ("again", "Register again: Adds the net hits to its tasks", "Neu registrieren: Zählt die Nettoerfolge zu seinen Aufgaben", REGISTERS),
    ("loan", "Loan: Obeys someone else for as many tasks as you say", "Verleihen: Gehorcht jemand anderem für so viele Aufgaben, wie du sagst"),
])

# Core p.228-233, GRW p.225-230. The ways to be online have the ids of `SimMode`.
MATRIX = "matrix"
card(MATRIX, "ar", ("AR", 229), ("AR", 226), [],
     [("No biofeedback, no dumpshock", "Kein Biofeedback, kein Auswurfschock")])
card(MATRIX, "cold-sim", ("Cold-sim VR", 229), ("VR, kaltes Sim", 227), [],
     [("Biofeedback is Stun damage", "Biofeedback ist Geistiger Schaden"),
      ("Dumpshock 6S", "Auswurfschock 6G")])
card(MATRIX, "hot-sim", ("Hot-sim VR", 230), ("VR, heißes Sim", 227), [],
     [("+2 dice on Matrix actions", "+2 Würfel auf Matrixhandlungen"),
      ("Biofeedback is Physical damage", "Biofeedback ist Körperlicher Schaden"),
      ("Dumpshock 6P", "Auswurfschock 6K")])
card(MATRIX, "illegal-actions", ("Attack and Sleaze are illegal", 231), ("Angriff und Schleicher sind illegal", 228), [],
     [("The target's hits raise your Overwatch Score", "Die Erfolge des Ziels erhöhen deinen Overwatch-Wert"),
      ("Failed Attack: 1 box per net hit, no resistance", "Angriff misslungen: 1 Kästchen je Nettoerfolg, ohne Widerstand"),
      ("Failed Sleaze: the target gets a mark on you", "Schleicher misslungen: Das Ziel erhält eine Marke auf dir")])
card(MATRIX, "devices", ("Devices", 228), ("Geräte", 225), [
    ("defense", "WIL, LOG, INT: Dice to defend a device, by the attribute the action names",
     "WIL, LOG, INT: Würfel, mit denen sich ein Gerät verteidigt, je nach Attribut der Handlung"),
    ("resist", "Resist: Its dice against Matrix damage", "Widerstand: Seine Würfel gegen Matrixschaden"),
    ("monitor", "Monitor: No effect until it is full; then the device is bricked and stops working",
     "Monitor: Ohne Wirkung, bis er voll ist; dann ist das Gerät lahmgelegt und funktioniert nicht mehr"),
    ("repair", "Repair: Toolkit, 1 hour, Hardware + LOG [Mental]{hardware}; each hit removes a box or halves the time",
     "Reparieren: Werkzeugkasten, 1 Stunde, Hardware + LOG [Geistig]{hardware}; jeder Erfolg entfernt ein Kästchen oder halbiert die Zeit"),
])
card(MATRIX, "slaves", ("Slaves", 233), ("Slaves", 230), [
    ("defense", "Slave: Defends with the better ratings of itself and its master, but only with its own against a direct connection",
     "Slave: Verteidigt sich mit den besseren Werten von sich und seinem Master, gegen eine Direktverbindung aber nur mit seinen eigenen"),
    ("marks", "Marks: One on a slave is one on its master as well", "Marken: Eine auf einem Slave ist auch eine auf seinem Master"),
])

# Core p.230-231, 235-236, 247-248, 443, GRW p.227-228, 232-234, 244-245, 445.
SURROUNDINGS = "matrix-surroundings"
card(SURROUNDINGS, "noise", ("Noise", 231), ("Rauschen", 227), [
    ("distance", "Distance: Up to 100 m 0, 1 km 1, 10 km 3, 100 km 5, beyond 8", "Entfernung: Bis 100 m 0, 1 km 1, 10 km 3, 100 km 5, darüber 8"),
    ("spam", "Spam zone: Downtown 1, in a sprawl 2; major event or advertising 3; commercial area 4, in a sprawl 5; huge gathering, emergency 6",
     "Spam-Zone: Downtown 1, im Sprawl 2; Großereignis oder Werbung 3; Gewerbegebiet 4, im Sprawl 5; riesige Versammlung, Notfall 6"),
    ("static", "Static zone: Abandoned building 1, neighborhood 2; countryside, heavy rain or snow 3; wilderness, severe storm 4; satellite reception only 5; remote cave 6",
     "Matrixloch: Verlassenes Gebäude 1, Viertel 2; ländliches Gebiet, Starkregen oder Schneetreiben 3; Wildnis, starker Sturm 4; nur Satellitenempfang 5; abgelegene Höhle 6"),
    ("between", "In between: 1 per 5 m of dense foliage, 0.5 m of metal-laced wall or earth, 10 cm of fresh water, 1 cm of salt water. Wireless-negating paint: its rating. Faraday cage: no signal",
     "Dazwischen: 1 je 5 m dichtes Laubwerk, 0,5 m metallüberzogene Mauer oder Erde, 10 cm Süßwasser, 1 cm Salzwasser. WiFi-Abschirmung: ihre Stufe. Faradayscher Käfig: kein Signal"),
    ("jammer", "Jammer: Its rating, 1 less every 5 m (area) or 20 m (directional). A device that only needs its wireless loses it if that is more than its Device Rating + noise reduction",
     "Störsender: Seine Stufe, alle 5 m (Bereich) oder 20 m (zielgerichtet) 1 weniger. Ein Gerät ohne Matrixhandlungen verliert sein WiFi, wenn das mehr ist als seine Gerätestufe + Rauschunterdrückung"),
    ("jam-signals", "Jam Signals: 1 per hit", "Signal stören: 1 je Erfolg"),
], [("Add it all up and subtract your noise reduction: what is left are dice you lose on Matrix actions, but not on defense or resistance",
     "Zähle alles zusammen und zieh deine Rauschunterdrückung ab: So viele Würfel verlierst du auf Matrixhandlungen, aber nicht auf Verteidigung oder Widerstand"),
    ("None with a direct connection", "Keines bei einer Direktverbindung")])
card(SURROUNDINGS, "finding-icons", ("Finding icons", 235), ("Icons entdecken", 232), [
    ("near", "Near: Within 100 m or in the same host: by itself", "Nah: Innerhalb von 100 m oder im selben Host: von selbst"),
    ("far", "Far: Matrix Perception, a Computer + INT [Data Processing] test", "Fern: Matrixwahrnehmung, eine Probe auf Computer + INT [Datenverarbeitung]"),
    ("always", "Anywhere: Hosts, icons with your mark, and what you own", "Überall: Hosts, Icons mit deiner Marke und was dir gehört"),
    ("silent", "Running silent: Only near you. First a hit on Matrix Perception tells you that there is one; then roll Computer + INT [Data Processing] against LOG + Sleaze. Of several, chance picks one",
     "Schleichfahrt: Nur in deiner Nähe. Erst verrät dir ein Erfolg bei der Matrixwahrnehmung, dass es eines gibt; dann würfle Computer + INT [Datenverarbeitung] gegen LOG + Schleicher. Von mehreren bestimmt der Zufall eines"),
    ("lost", "Lost: Once it hides from you, reboots or jacks out", "Verloren: Sobald es sich vor dir versteckt, neu startet oder sich ausstöpselt"),
    ("you", "Yourself: Running silent is a Simple Action to start or end, and costs 2 dice on Matrix actions",
     "Du selbst: Schleichfahrt beginnt und endet mit einer Einfachen Handlung und kostet 2 Würfel auf Matrixhandlungen"),
])
card(SURROUNDINGS, "hosts", ("Hosts and IC", 247), ("Hosts und IC", 244), [
    ("attributes", "Attributes: Rating, rating + 1, + 2 and + 3, in any order, for its IC too. It defends with its rating in place of WIL, LOG or INT",
     "Attribute: Hoststufe, Hoststufe + 1, + 2 und + 3, in beliebiger Anordnung, auch für sein IC. Statt mit WIL, LOG oder INT verteidigt er sich mit seiner Stufe"),
    ("inside", "Inside: You reach only the icons in it, from outside none of them", "Drinnen: Du erreichst nur die Icons darin, von draußen keines davon"),
    ("convergence", "Convergence: The host gets 3 marks on you and launches IC; once you leave, the grid's demiGOD strikes",
     "Fokussierung: Der Host erhält 3 Marken auf dir und startet IC; sobald du ihn verlässt, schlägt der Halbgott des Gitters zu"),
    ("launch", "IC: One each Combat Turn, at most as many as the host's rating, and only one of each kind",
     "IC: Eines je Kampfrunde, höchstens so viele wie die Hoststufe, und von jeder Art nur eines"),
    ("attack", "Its attack: Rating × 2 [Attack]; Initiative: Data Processing + rating + 4D6",
     "Sein Angriff: Hoststufe × 2 [Angriff]; Initiative: Datenverarbeitung + Hoststufe + 4W6"),
    ("shared", "Shared: What the host or one IC has spotted or marked, all of them have", "Gemeinsam: Was der Host oder ein IC entdeckt oder markiert hat, haben sie alle"),
])

# Core p.199, 205, 318-319, GRW p.198, 204, 317, 319. Evasive driving is an Interrupt Action (DE wins).
GEAR = "gear"
card(GEAR, "vehicles-and-drones", ("Vehicles and drones", 199), ("Fahrzeuge und Drohnen", 198), [
    ("damage", "Damage: They ignore Stun damage, but electricity counts as Physical; no damage unless the DV exceeds the Armor",
     "Schaden: Geistiger Schaden betrifft sie nicht, Elektrizität gilt aber als Körperlich; kein Schaden, wenn der Schadenscode die Panzerung nicht übersteigt"),
    ("evasive-driving", "Evasive driving: Interrupt Action, -10 Initiative Score: +{intuition} dice on your Defense, but not against ramming",
     "Ausweichmanöver: Unterbrechungshandlung, Initiativeergebnis -10: +{intuition} Würfel auf deine Verteidigung, aber nicht gegen Rammen"),
    ("sensor-targeting", "Sensor targeting: Simple Action: Perception + INT [Sensor] against the sensor defense of the target. It loses your net hits in dice on defense, until it breaks the lock with a Complex Action",
     "Sensorerfassung: Einfache Handlung: Wahrnehmung + INT [Sensor] gegen die Sensorverteidigung des Ziels. Es verliert deine Nettoerfolge an Würfeln auf Verteidigung, bis es sich mit einer Komplexen Handlung löst", when(q("mounted-weapon"))),
    ("sensor-defense", "Sensor defense: With you at the controls: Sneaking, no higher than your skill with the vehicle, + REA [Handling]",
     "Sensorverteidigung: Wenn du steuerst: Schleichen, höchstens so hoch wie deine Fahrzeugfertigkeit, + REA [Handling]"),
    ("remote-control", "Remote control: Control Device, with your usual skill and attribute; the limit is the usual one or your Data Processing, whichever is lower",
     "Ferngesteuert: Gerät steuern, mit deiner üblichen Fertigkeit und deinem Attribut; das Limit ist das übliche oder deine Datenverarbeitung, je nachdem, was niedriger ist", when(q("persona"))),
    ("jumped-in", "Jumped in: {jumped-in}", "Hineingesprungen: {jumped-in}", when(fact("gear", "cyber/control-rig"))),
])
card(GEAR, "drones", ("Drones", 205), ("Drohnen", 204), [
    ("evasion", "Attacked: By itself it defends with Evasion", "Angegriffen: Von selbst verteidigt sie sich mit Ausweichen"),
    ("sensor-defense", "Sensor defense: By itself: Pilot + Stealth [Handling]", "Sensorverteidigung: Von selbst: Pilot + Stealth [Handling]"),
])
card(GEAR, "using-foci", ("Using foci", 318), ("Foki verwenden", 317), [
    ("switch", "Active: Simple Action to activate one, Free Action to end it",
     "Aktiv: Einfache Handlung, um einen zu aktivieren, Freie Handlung, um ihn zu beenden"),
    ("one", "One each: Only one focus adds its Force to a test", "Je einer: Nur ein Fokus gibt einer Probe seine Kraftstufe"),
    ("end", "End: All end if you pass out; one that you lose ends as well",
     "Ende: Alle enden, wenn du bewusstlos wirst; einer, den du verlierst, endet ebenfalls"),
    ("addiction", "Addiction: More active Force than {safe-force} risks focus addiction",
     "Abhängigkeit: Mehr aktive Kraftstufe als {safe-force} kann zu Fokusabhängigkeit führen"),
])

# Core p.363-364, 368-369, 387-389, GRW p.366-367, 371-372, 387-390. The rows named by numbers are
# for ratings, those of "public-awareness" from their number on.
PROFILE = "profile"
def ratings(id, en, de, rows):
    card(PROFILE, id, en, de, [(str(n), f"{n}: {en}", f"{n}: {de}") for n, (en, de) in enumerate(rows, 1)])
card(PROFILE, "street-cred", ("Street Cred", 368), ("Straßenruf", 371), [
    ("limit", "Limit: Raises your Social limit where your name is known", "Limit: Erhöht dein Soziales Limit, wo man deinen Namen kennt"),
    ("notoriety", "Clear your name: Give up 2 for good to remove 1 Notoriety", "Ruf retten: Gib 2 für immer auf, um 1 Schlechten Ruf loszuwerden"),
])
card(PROFILE, "notoriety", ("Notoriety", 368), ("Schlechter Ruf", 371), [
    ("help", "Help: The higher, the less contacts and others in the shadows want to help you",
     "Hilfe: Je höher, desto weniger wollen dir Connections und andere in den Schatten helfen"),
])
card(PROFILE, "public-awareness", ("Public Awareness", 369), ("Prominenz", 372), [
    ("0", "0–3: Known to the shadows only", "0–3: Nur in den Schatten bekannt"),
    ("4", "4–6: Known to those who watch the shadows", "4–6: Denen bekannt, die die Schatten beobachten"),
    ("7", "7–9: Known to journalists, police, officials", "7–9: Journalisten, Polizei, Beamten bekannt"),
    ("10", "10+: Known to everyone", "10+: Allen bekannt"),
])
ratings("fake-sin", ("Fake SIN", 363), ("Gefälschte SIN", 367), [
    ("Anyone's data: age, nation and sex may not fit", "Irgendjemandes Daten: Alter, Nation und Geschlecht passen vielleicht nicht"),
    ("Rough fit: the sex is right, age and nation nearly", "Passt grob: das Geschlecht stimmt, Alter und Nation beinahe"),
    ("Sex, age and nation fit; the rest is plainly made up", "Geschlecht, Alter und Nation passen; der Rest ist offensichtlich erfunden"),
    ("Sex, age and nation fit; survives a quick look", "Geschlecht, Alter und Nation passen; übersteht einen flüchtigen Blick"),
    ("All of it fits, with the biometrics and samples of someone else", "Alles passt, mit Biometrie und Proben von jemand anderem"),
    ("A second life: fitting biometrics with samples, and a believable history", "Ein zweites Leben: passende Biometrie mit Proben und ein glaubwürdiger Lebenslauf"),
])
card(PROFILE, "checking-a-fake", ("When a fake is checked", 364), ("Wenn eine Fälschung geprüft wird", 367), [
    ("test", "Test: The system rolls twice its Device Rating; its hits count against the rating of the SIN or license",
     "Probe: Das System würfelt mit dem Doppelten seiner Gerätestufe; seine Erfolge zählen gegen die Stufe der SIN oder Lizenz"),
    ("fewer", "Fewer hits than the rating: No problem", "Weniger Erfolge als die Stufe: Kein Problem"),
    ("equal", "As many: Something seems odd, the operator is told to look closer",
     "Genauso viele: Etwas wirkt seltsam, das Personal soll genauer hinsehen"),
    ("more", "More: Exposed, and burned. Every further use in that country fails",
     "Mehr: Aufgeflogen und verbrannt. Jede weitere Benutzung in diesem Land scheitert"),
])
ratings("connection", ("Connection", 387), ("Einfluss", 387), [
    ("Knows no one who matters", "Kennt niemanden von Bedeutung"),
    ("Has a friend or two", "Hat ein, zwei Freunde"),
    ("Has a few friends", "Hat ein paar Freunde"),
    ("Has a say in the neighborhood", "Hat im Viertel etwas zu sagen"),
    ("Has a say in the city", "Hat in der Stadt etwas zu sagen"),
    ("Known across the state", "Im ganzen Bundesland bekannt"),
    ("Known across the nation", "Im ganzen Land bekannt"),
    ("Known in several states", "In mehreren Bundesländern gut vernetzt"),
    ("Known on the continent", "Auf dem ganzen Kontinent gut vernetzt"),
    ("Known worldwide", "Weltweit gut vernetzt"),
    ("Known worldwide, high up", "Weltweit bestens vernetzt, weit oben"),
    ("A global power", "Eine Weltmacht"),
])
ratings("loyalty", ("Loyalty", 387), ("Loyalität", 387), [
    ("strictly business", "rein geschäftlich"),
    ("business with respect", "geschäftlich, mit Respekt"),
    ("an acquaintance of yours", "gute Bekanntschaft"),
    ("a friend of yours", "mit dir befreundet"),
    ("stands by you", "hält zu dir"),
    ("a friend for life", "Freundschaft fürs Leben"),
])
card(PROFILE, "asking-a-contact", ("Asking a contact", 389), ("Eine Connection fragen", 390), [
    ("reach", "To reach one: 2D6, at least as high as the Connection", "Erreichen: 2W6, mindestens so hoch wie der Einfluss"),
    ("price", "Price: Information costs about Connection × 100¥, goods or services up to Connection × 1,000¥; friends take up to Loyalty × 10% off",
     "Preis: Informationen kosten etwa Einfluss × 100¥, Waren oder Dienste bis zu Einfluss × 1.000¥; Freunde geben bis zu Loyalität × 10 % Nachlass"),
    ("haggling", "Haggling: Negotiation + CHA [Social]{negotiation}, and as many more dice as the Loyalty; each net hit is 10%",
     "Feilschen: Verhandlung + CHA [Sozial]{negotiation}, und so viele Würfel mehr wie die Loyalität; jeder Nettoerfolg sind 10 %"),
    ("favors", "Favors: Rated up to the Loyalty they are granted, others take a Negotiation Test; you owe one in return",
     "Gefallen: Mit einer Stufe bis zur Loyalität werden sie gewährt, andere brauchen eine Probe auf Verhandlung; dafür schuldest du einen"),
])
# RF p.176-179, SL-DE p.180-183. Where they differ on family, the newer German text holds: doing them
# a favor earns less, not asking one.
def dealing(id, en, de, rows):
    card(PROFILE, id, (*en, "rf"), (*de, "sl-de"), rows)
dealing("chips", ("Chips", 176), ("Gefallenpunkte", 180), [
    ("owing", "Owing: A favor done for you costs chips equal to its rating; paid back it is twice that, in favors, cash or goods",
     "Schulden: Ein Gefallen für dich kostet so viele Punkte wie seine Stufe; zurückgezahlt wird das Doppelte, in Gefallen, Geld oder Waren"),
    ("earning", "Earning: Favors you do a contact without asking for anything; 1 less from family",
     "Verdienen: Gefallen, die du einer Connection ohne Gegenleistung tust; 1 weniger bei Familie"),
    ("spending", "Spending: 1 die each on the Negotiation Test for a favor, at most 4; or services, as the gamemaster says",
     "Ausgeben: Je 1 Würfel auf die Verhandlung um einen Gefallen, höchstens 4; oder für Dienste, wie die Spielleitung sagt"),
    ("improving", "Loyalty +1: Chips and weeks equal to the new Loyalty, 1 chip less for family; per 2 points of Notoriety above Street Cred 1 Karma or 2 chips more",
     "Loyalität +1: So viele Punkte und Wochen wie die neue Loyalität, 1 Punkt weniger bei Familie; je 2 Schlechter Ruf über dem Straßenruf 1 Karma oder 2 Punkte mehr"),
    ("deadline", "Deadline: 4 weeks up to 100¥, 3 up to 1,000¥, 2 up to 10,000¥, 1 up to 100,000¥",
     "Frist: 4 Wochen bis 100¥, 3 bis 1.000¥, 2 bis 10.000¥, 1 bis 100.000¥"),
    ("overdue", "Overdue: Each week a Loyalty Test (weeks passed), or Loyalty -1",
     "Überfällig: Jede Woche eine Loyalitätsprobe (vergangene Wochen), sonst Loyalität -1"),
    ("refusing", "Refusing a favor you owe: Loyalty Test (chips it was worth)",
     "Geschuldeten Gefallen verweigern: Loyalitätsprobe (Punkte, die er wert war)"),
])
dealing("testing-loyalty", ("Testing loyalty", 177), ("Loyalität auf der Probe", 181), [
    ("test", "Loyalty Test: {intuition} dice from your INT, and the Loyalty; 1 more for family",
     "Loyalitätsprobe: {intuition} Würfel aus deiner INT und die Loyalität; 1 mehr bei Familie"),
    ("duress", "Under duress: Its hits are more dice for the contact to resist threats, torture or bribes",
     "Unter Druck: Ihre Erfolge sind zusätzliche Würfel der Connection gegen Drohung, Folter oder Bestechung"),
    ("family", "Family at work: Helps as if the Loyalty were 1 lower",
     "Familie bei der Arbeit: Hilft, als wäre die Loyalität um 1 niedriger"),
    ("losing-touch", "Losing touch: No contact for as many months as the Loyalty, then a Loyalty Test (2), or Loyalty -1",
     "Aus den Augen: So viele Monate wie die Loyalität ohne Kontakt, dann eine Loyalitätsprobe (2), sonst Loyalität -1"),
    ("intimidation", "Intimidation: Helps to haggle for something for nothing, but each time Loyalty -1, and it can never improve again",
     "Einschüchtern: Hilft, etwas umsonst auszuhandeln, aber jedes Mal Loyalität -1, und sie wird nie wieder besser"),
    ("con", "Con{con}: Once in a downtime, keeps the Loyalty; +1 with more net hits than the Loyalty, -1 if it fails. With debts or favors left undone a failed Loyalty Test takes 2, and you get 1 Notoriety",
     "Überreden{con}: Einmal zwischen zwei Runs, erhält die Loyalität; +1 bei mehr Nettoerfolgen als Loyalität, -1 bei Misslingen. Mit offenen Schulden oder Gefallen kostet eine misslungene Loyalitätsprobe 2, und du bekommst 1 Schlechten Ruf"),
    ("blackmail", "Blackmail: Works only by intimidation, without chips or lost Loyalty; a failed Loyalty Test ends it, with 1 Notoriety and people out for payback",
     "Erpressung: Geht nur mit Einschüchtern, ohne Punkte und Verlust von Loyalität; eine misslungene Loyalitätsprobe beendet sie, mit 1 Schlechtem Ruf und Leuten, die Rache wollen"),
    ("zero", "Loyalty 0: Lost by the next run unless you mend it, and all chips with it",
     "Loyalität 0: Zum nächsten Run verloren, wenn du sie nicht kittest, samt allen Gefallenpunkten"),
])
dealing("further-contacts", ("Further contacts", 177), ("Weitere Connections", 181), [
    ("know-a-guy", "I know a guy: Edge equal to twice the Connection brings back someone from your past, Loyalty 1, if the gamemaster agrees. It returns when you next earn Karma; to keep them, pay the usual Karma",
     "Ich kenne da jemanden: Edge in Höhe des doppelten Einflusses holt jemanden aus deiner Vergangenheit zurück, Loyalität 1, wenn die Spielleitung zustimmt. Es kommt wieder, wenn du Karma verdienst; zum Behalten zahlst du das übliche Karma"),
    ("networking", "Social networking: Leadership + CHA [Social]{leadership}; each hit lets one contact join in a Teamwork Test. Each takes the full price",
     "Soziale Netzwerke: Führung + CHA [Sozial]{leadership}; je Erfolg macht eine Connection bei einer Teamworkprobe mit. Jede nimmt den vollen Preis"),
])
dealing("do-i-know-you", ("Do I know you?", 179), ("Kennen wir uns?", 183), [
    ("test", "Memory Test: {memory} dice; others roll theirs to know you", "Erinnerungsvermögen: {memory} Würfel; andere würfeln mit ihrem, um dich zu kennen"),
    ("same-sprawl", "Threshold 5: Runners of the same sprawl", "Schwellenwert 5: Runner aus demselben Sprawl"),
    ("same-country", "Threshold 7: Runners of the same country; syndicates and police of the sprawl",
     "Schwellenwert 7: Runner aus demselben Land; Syndikate und Polizei des Sprawls"),
    ("same-continent", "Threshold 9: Runners of the same continent; syndicates and police of the country",
     "Schwellenwert 9: Runner vom selben Kontinent; Syndikate und Polizei des Landes"),
    ("public", "Threshold 10: Everyone else", "Schwellenwert 10: Alle anderen"),
    ("known", "Lower: By the Public Awareness of whoever is to be known, and but for everyone else, by the higher of their Street Cred and Notoriety, which also tells how they are seen",
     "Niedriger: Um die Prominenz der Person, und außer bei allen anderen um den höheren Wert von Straßenruf und Schlechtem Ruf, der auch sagt, wie man sie sieht"),
])

cards = ["# Rules in a few words, as cards of the play sheet (Core p.44-57, 134, 141, 158-200, 205-209, 228-236,\n# 247-248, 250-256, 281-282, 300-304, 312-316, 318-319, 363-369, 387-389, 443, RG p.111-126, RF p.176-179, GRW p.46-59, 134, 141, 163-198, 204-207, 225-234, 244-245, 248-253, 445, 279-280, 299-302, 312-315, 317-319, 366-372, 387-390, KF p.110-126, SL-DE p.180-183).\n"
         "# Their texts are in lang."]
for id, _, _, section in CARDS:
    rows = [f"    {{ id = {q(row[0])}{''.join(', ' + when for when in row[3:])} }},\n" for row in ROWS[id]]
    cards.append(f"[[rule-card]]\nid = {q('rule-card/' + id)}\nsection = {q(section)}\nrows = [\n{''.join(rows)}]")
write("data/rule-cards.toml", "\n\n".join(cards) + "\n")
for col, lang, book in ((1, "en", "sr5"), (2, "de", "sr5-de")):
    write(f"data/lang/{lang}/rule-cards.toml", texts(CARDS, col, book, choices=ROWS, notes=NOTES[lang], kind="rule-card", further=FURTHER[lang]))
print(len(CARDS), "cards")
