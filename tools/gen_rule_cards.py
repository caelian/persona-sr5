# Generates data/rule-cards.toml and its en/de text files.
# Usage: python -I tools/gen_rule_cards.py .
# Rules of the play sheet, worded for someone new to the game. A row is "title: text"; what stands
# in braces is a value of the character, or "page:" with the section that a pointer leads to, see
# play_sheet/rule_cards.rs. Core p.44-57, 205-209 / GRW p.46-59, 204-207.
# EN/DE differences (DE wins): Dead Man's Trigger allows any action but no movement, only one use
# of Edge for the Initiative in a Combat Turn, no wound modifiers for recovery.
import sys, pathlib

sys.path.insert(0, str(pathlib.Path(__file__).parent))  # -I leaves tools/ off sys.path
from gen_common import q, write, texts

CARDS, ROWS, NOTES = [], {}, {"en": {}, "de": {}}
def card(section, id, en, de, rows, note=None):
    """`rows`: (id, en, de) or (id, en, de, TOML of what it depends on). `note`: (en, de)."""
    CARDS.append((id, en, de, section))
    ROWS[id] = rows
    if note:
        NOTES["en"][id], NOTES["de"][id] = [note[0]], [note[1]]

ROLL, HEALING = "how-to-roll", "edge-and-healing"

card(ROLL, "kinds-of-tests", ("Kinds of tests", 47), ("Arten von Proben", 49), [
    ("success", "Success Test: Reach the number of hits the gamemaster asks for: the threshold",
     "Erfolgsprobe: Erreiche so viele Erfolge, wie der Spielleiter verlangt: den Schwellenwert"),
    ("opposed", "Opposed Test: Someone rolls against you, such as a guard you sneak past. Whoever has more hits wins",
     "Vergleichende Probe: Jemand würfelt gegen dich, etwa eine Wache, an der du vorbeischleichst. Wer mehr Erfolge hat, gewinnt"),
    ("extended", "Extended Test: Long work. Roll again and again, each time with one die less, and add up the hits",
     "Ausgedehnte Probe: Eine lange Arbeit. Würfle immer wieder, jedes Mal mit einem Würfel weniger, und zähle die Erfolge zusammen"),
    ("teamwork", "Teamwork Test: One of you leads, the others roll first. Each hit of theirs is a die for the leader, up to the leader's rating",
     "Teamworkprobe: Einer führt an, die anderen würfeln zuerst. Jeder ihrer Erfolge ist ein Würfel für den Anführer, höchstens so viele wie seine Stufe"),
    ("no-skill", "No skill: Tests of attributes alone have no limit",
     "Ohne Fertigkeit: Proben nur auf Attribute haben kein Limit"),
])
card(ROLL, "glitches", ("Glitches", 45), ("Patzer", 47), [
    ("critical", "Critical glitch: A glitch without a single hit: now it gets really bad",
     "Kritischer Patzer: Ein Patzer ohne einen einzigen Erfolg: Jetzt wird es richtig schlimm"),
    ("way-out", "Way out: Spend Edge: see Edge and healing, page {page:edge-and-healing}",
     "Ausweg: Gib Edge aus: siehe Edge und Heilung, Seite {page:edge-and-healing}"),
])
card(ROLL, "around-a-roll", ("Instead of a roll, and after it", 45), ("Statt eines Wurfs und danach", 47), [
    ("buy", "Buy hits: 1 hit for every 4 dice, without a roll, if the gamemaster agrees",
     "Erfolge kaufen: 1 Erfolg für je 4 Würfel, ohne Wurf, wenn der Spielleiter zustimmt"),
    ("again", "Try again: After a failed test: -2 dice on the second try, -4 on the third, and so on, until you take a break. A new attack is no further try",
     "Noch einmal: Nach einer misslungenen Probe: -2 Würfel beim zweiten Versuch, -4 beim dritten und so weiter, bis du eine Pause machst. Ein neuer Angriff ist kein weiterer Versuch"),
])
card(ROLL, "thresholds", ("How hard is it?", 45), ("Wie schwer ist es?", 47), [
    ("easy", "Easy: 1 hit, or 6 in an Extended Test", "Leicht: 1 Erfolg, oder 6 bei einer Ausgedehnten Probe"),
    ("average", "Average: 2, or 12", "Durchschnittlich: 2, oder 12"),
    ("hard", "Hard: 4, or 18", "Schwierig: 4, oder 18"),
    ("very-hard", "Very hard: 6, or 24", "Sehr schwierig: 6, oder 24"),
    ("extreme", "Extreme: 8 to 10, or 30 and more", "Extrem schwierig: 8 bis 10, oder 30 und mehr"),
], ("How many hits the gamemaster asks for", "Wie viele Erfolge der Spielleiter verlangt"))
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
    ("magic", "MAG: Magic: How strong your magic is", "MAG: Magie: Wie stark deine Magie ist", 'if = "magic"'),
    ("resonance", "RES: Resonance: How strong your Resonance is", "RES: Resonanz: Wie stark deine Resonanz ist", 'if = "resonance"'),
    ("essence", "ESS: Essence: How much of you is still natural. Implants lower it; 0 is death",
     "ESS: Essenz: Wie viel an dir noch natürlich ist. Implantate senken sie; 0 ist der Tod"),
])

card(HEALING, "edge", ("Edge", 56), ("Edge", 58), [
    ("push-the-limit", "Push the Limit: +{edge} dice, and no limit on your hits. Each 6 is a hit and is rolled again. If you decide after the roll, only the added dice do that",
     "Die Grenzen sprengen: +{edge} Würfel und kein Limit für deine Erfolge. Jede 6 ist ein Erfolg und wird noch einmal gewürfelt. Entscheidest du dich erst nach dem Wurf, gilt das nur für die zusätzlichen Würfel"),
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
], ("Your luck. Spend 1 point on something you do yourself, and no more than 1 on the same test or action",
    "Dein Glück. Gib 1 Punkt für etwas aus, das du selbst tust, und nie mehr als 1 für dieselbe Probe oder Handlung"))
card(HEALING, "first-aid", ("First Aid", 205), ("Erste Hilfe", 204), [
    ("test", "Test: First Aid + LOG [Mental] (2){first-aid}", "Probe: Erste Hilfe + LOG [Geistig] (2){first-aid}"),
    ("heals", "Heals: 1 box for each net hit, up to your rating of {first-aid-rating}. Half, rounded up, through full-body armor",
     "Heilt: 1 Kästchen je Nettoerfolg, höchstens deine Stufe von {first-aid-rating}. Durch eine Ganzkörperpanzerung die Hälfte, aufgerundet",
     'if = "first-aid"'),
    ("heals-untrained", "Heals: 1 box for each net hit. Untrained, roll LOG - 1 + the rating of the medkit, which is also the most boxes you heal",
     "Heilt: 1 Kästchen je Nettoerfolg. Ohne die Fertigkeit würfle LOG - 1 + die Stufe des Medkits; so viele Kästchen heilst du auch höchstens",
     'unless = "first-aid"'),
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
    ("medicine", "Medicine: +1 die for each hit on Medicine + LOG [Mental], with 10 minutes of care an hour for Stun, 30 a day for Physical. Not in combat{medicine}",
     "Medizin: +1 Würfel je Erfolg auf Medizin + LOG [Geistig], bei 10 Minuten Pflege in der Stunde für Geistigen, 30 am Tag für Körperlichen Schaden. Nicht im Kampf{medicine}"),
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
], ("For First Aid, Medicine and stabilizing", "Für Erste Hilfe, Medizin und das Stabilisieren"))

cards = ["# Rules in a few words, as cards of the play sheet (Core p.44-57, 205-209, GRW p.46-59, 204-207).\n"
         "# Their texts are in lang."]
for id, _, _, section in CARDS:
    rows = [f"    {{ id = {q(row[0])}{''.join(', ' + when for when in row[3:])} }},\n" for row in ROWS[id]]
    cards.append(f"[[rule-card]]\nid = {q('rule-card/' + id)}\nsection = {q(section)}\nrows = [\n{''.join(rows)}]")
write("data/rule-cards.toml", "\n\n".join(cards) + "\n")
for col, lang, book in ((1, "en", "sr5"), (2, "de", "sr5-de")):
    write(f"data/lang/{lang}/rule-cards.toml", texts(CARDS, col, book, choices=ROWS, notes=NOTES[lang], kind="rule-card"))
print(len(CARDS), "cards")
