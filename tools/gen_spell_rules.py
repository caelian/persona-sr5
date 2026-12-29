# Generates data/spell-rules.toml and its en/de text files.
# Usage: python -I tools/gen_spell_rules.py .
# What spells and rituals have in common, by keyword, category, type or range. Core p.281-297 /
# GRW p.279-296; the page of each rule is at its name.
# EN/DE differences (DE wins): only DE adds Counterspelling to the test against combat spells and
# has the example of how the Essence rounds (4.3: -2).
import sys, pathlib

sys.path.insert(0, str(pathlib.Path(__file__).parent))  # -I leaves tools/ off sys.path
from gen_common import q, strings, write, texts

R, NOTES = [], {"en": {}, "de": {}}
def r(id, en, de, applies, note):
    """`applies`: TOML lines a spell has to fit, all of them. `note`: (en, de)."""
    R.append((id, en, de, applies))
    NOTES["en"][id] = [note[0]]
    NOTES["de"][id] = [note[1]]

def keyword(category, id, en, de, note, prefix=""):
    """The keyword is the English name in lower case, as spells have it."""
    r(prefix + id, en, de, [f"category = {q(category)}", f"keyword = {q(en[0].lower())}"], note)

def ritual(id, en, de, note):
    r(f"ritual-{id}", en, de, ["ritual = true", f"keyword = {q(en[0].lower())}"], note)

AREAS = f"ranges = {strings(['line-of-sight-area', 'self-area'])}"

r("mana", ("Mana (M)", 282), ("Mana (M)", 280), ['type = "mana"'], (
    "Only affects living things and what is astrally active, on the plane the caster is on",
    "Wirkt nur auf Lebendes und astral Aktives, auf der Ebene, auf der der Zauberer ist"))
r("touch", ("Touch (T)", 282), ("Berührung (B)", 280), ['ranges = ["touch"]'], (
    "Touching an unwilling target takes an unarmed attack",
    "Ein unwilliges Ziel zu berühren braucht einen waffenlosen Angriff"))
r("area", ("Area (A)", 282), ("Fläche (F)", 280), [AREAS], (
    "A radius of Force meters, for friend and foe alike",
    "Ein Radius von Kraftstufe Metern, für Freund und Feind"))

keyword("combat", "direct", ("Direct", 283), ("Direkt", 286), (
    "Against Body if Physical, Willpower if Mana (+ Counterspelling); the target can't resist the damage",
    "Gegen Konstitution bei Physisch, Willenskraft bei Mana (+ Antimagie); dem Schaden kann das Ziel nicht widerstehen"))
keyword("combat", "indirect", ("Indirect", 283), ("Indirekt", 286), (
    "Against Reaction + Intuition (+ Counterspelling); the damage is resisted with Body + Armor",
    "Gegen Reaktion + Intuition (+ Antimagie); dem Schaden wird mit Konstitution + Panzerung widerstanden"))
r("indirect-area", ("Indirect (A)", 283), ("Indirekt (F)", 286),
  ['category = "combat"', 'keyword = "indirect"', AREAS], (
    "Threshold 3, scatter 2D6 m: hits above it are the net hits; below it, each hit takes 1 m off the scatter",
    "Schwellenwert 3, Abweichung 2W6 m: Erfolge darüber sind die Nettoerfolge; darunter senkt jeder Erfolg die Abweichung um 1 m"))
keyword("combat", "elemental", ("Elemental", 283), ("Elementar", 286), (
    "The damage also has the effects of its element",
    "Der Schaden hat auch die Wirkungen seines Elements"))

r("detection", ("Sense", 285), ("Sinn", 291), ['category = "detection"'], (
    "Reaches Force × Magic meters around the subject; more net hits tell more",
    "Reicht Kraftstufe × Magie Meter um das Ziel; mehr Nettoerfolge verraten mehr"))
keyword("detection", "active", ("Active", 285), ("Aktiv", 291), (
    "Against Willpower + Logic (+ Counterspelling), Force × 2 of magical objects, Object Resistance of others",
    "Gegen Willenskraft + Logik (+ Antimagie), Kraftstufe × 2 magischer Objekte, Objektwiderstand anderer"))
keyword("detection", "passive", ("Passive", 285), ("Passiv", 291), (
    "The hits replace the Mental limit of Perception Tests with this sense; Counterspelling doesn't help against it",
    "Die Erfolge ersetzen das Geistige Limit bei Wahrnehmungsproben mit diesem Sinn; Antimagie hilft nicht dagegen"))
keyword("detection", "directional", ("Directional", 285), ("Gerichtet", 291), (
    "Works in one direction, like sight", "Wirkt in eine Richtung, wie Sehen"))
keyword("detection", "area", ("Area", 285), ("Ungerichtet", 291), (
    "Works in all directions at once, like hearing", "Wirkt in alle Richtungen zugleich, wie Hören"), "detection-")
keyword("detection", "extended-area", ("Extended area", 285), ("Erweitert", 291), (
    "Works in all directions at once and reaches ten times as far",
    "Wirkt in alle Richtungen zugleich und reicht zehnmal so weit"))
keyword("detection", "psychic", ("Psychic", 285), ("Übersinnlich", 291), (
    "A sense of its own kind, such as telepathy", "Ein Sinn eigener Art, etwa Telepathie"))

r("health", ("Healing", 287), ("Heilung", 281), ['category = "health"'], (
    "Can't heal Stun damage or psychological conditions",
    "Kann weder Geistigen Schaden noch psychische Störungen heilen"))
keyword("health", "essence", ("Essence", 288), ("Essenz", 281), (
    "-1 die per point the target's Essence is below its maximum, rounded up: -2 dice for Essence 4.3",
    "-1 Würfel pro Punkt, den die Essenz des Ziels unter ihrem Maximum liegt, aufgerundet: -2 Würfel bei Essenz 4,3"))
keyword("health", "negative", ("Negative", 18, "ssp"), ("Negativ", 16, "sz"), (
    "Against Body (+ Counterspelling); does its net hits as damage unless the spell says otherwise",
    "Gegen Konstitution (+ Antimagie); verursacht seine Nettoerfolge als Schaden, wenn der Zauber nichts anderes sagt"))

r("illusion-mana", ("Mana (M)", 290), ("Mana (M)", 283), ['category = "illusion"', 'type = "mana"'], (
    "Against Logic + Willpower; doesn't fool cameras and other devices, nor Assensing",
    "Gegen Willenskraft + Logik; täuscht weder Kameras und andere Geräte noch Askennen"))
r("illusion-physical", ("Physical (P)", 290), ("Physisch (P)", 283), ['category = "illusion"', 'type = "physical"'], (
    "Against Intuition + Logic, Object Resistance of devices",
    "Gegen Logik + Intuition, Objektwiderstand von Geräten"))
keyword("illusion", "obvious", ("Obvious", 290), ("Offensichtlich", 283), (
    "Entertains, but nobody takes it for real", "Unterhält, aber niemand hält sie für real"))
keyword("illusion", "realistic", ("Realistic", 290), ("Realistisch", 283), (
    "Seems completely real", "Erscheint vollkommen real"))
keyword("illusion", "single-sense", ("Single-sense", 290), ("Monosensorisch", 283), (
    "Fools one sense only", "Täuscht nur einen Sinn"))
keyword("illusion", "multi-sense", ("Multi-sense", 290), ("Vollsensorisch", 283), (
    "Fools all senses", "Täuscht alle Sinne"))

keyword("manipulation", "damaging", ("Damaging", 292), ("Schaden", 288), (
    "Damage Value Force, hits don't add to it, AP 0; resisted with Body + Armor",
    "Schadenscode Kraftstufe, Erfolge erhöhen ihn nicht, DK 0; Widerstand mit Konstitution + Panzerung"))
keyword("manipulation", "environmental", ("Environmental", 292), ("Umgebung", 288), (
    "Has no target, only an area", "Hat kein Ziel, nur einen Bereich"))
keyword("manipulation", "mental", ("Mental", 292), ("Beherrschung", 288), (
    "Against Logic + Willpower; for a Complex Action the target rolls it again, with Force fewer dice, each hit takes 1 net hit away, at 0 the spell ends",
    "Gegen Willenskraft + Logik; mit einer Komplexen Handlung würfelt das Ziel erneut, mit Kraftstufe Würfeln weniger, jeder Erfolg nimmt 1 Nettoerfolg, bei 0 endet der Zauber"))
keyword("manipulation", "physical", ("Physical", 292), ("Transformation", 288), (
    "Against Body + Strength, Object Resistance of objects",
    "Gegen Konstitution + Stärke, Objektwiderstand von Objekten"))

r("blood", ("Blood", 125, "fa"), ("Blut", 122, "vk"), ['keyword = "blood"'], (
    "Takes at least 1 Blood Magic Point from Sacrifice, spent on the Force, the Magic that keeps Drain Stun, or less Drain",
    "Braucht mindestens 1 Blutmagiepunkt aus Opferung, ausgegeben für die Kraftstufe, die Magie, mit der Entzug Geistig bleibt, oder weniger Entzug"))

ritual("adept", ("Adept", 122, "sg"), ("Adept", 142, "sg-de"), (
    "Only for adepts and mystic adepts, without help from a group unless it says so",
    "Nur für Adepten und Magieradepten, ohne Hilfe einer Gruppe, wenn nicht anders angegeben"))
ritual("anchored", ("Anchored", 296), ("Verankert", 296), (
    "Needs an object or symbol as its anchor; if that is moved, the ritual ends",
    "Braucht ein Objekt oder Symbol als Anker; wird der bewegt, endet das Ritual"))
ritual("blood", ("Blood", 122, "sg"), ("Blut", 142, "sg-de"), (
    "Takes the death of a sapient being", "Erfordert den Tod eines Wesens mit Bewusstsein"))
ritual("contractual", ("Contractual", 122, "sg"), ("Kontrakt", 142, "sg-de"), (
    "Needs two or more willing participants and forms a bond between them",
    "Braucht zwei oder mehr freiwillige Partner und schafft ein Band zwischen ihnen"))
ritual("mana", ("Mana", 122, "sg"), ("Domäne", 142, "sg-de"), (
    "Only on a mana line or in a domain", "Nur auf einer Manalinie oder in einer Domäne"))
ritual("material-link", ("Material link", 296), ("Materielle Verbindung", 295), (
    "Needs something that was part of the target: hair or blood lasts hours, larger samples days",
    "Braucht etwas, das Teil des Ziels war: Haar oder Blut hält Stunden, größere Proben Tage"))
ritual("minion", ("Minion", 297), ("Diener", 295), (
    "Creates a servant bound to the leader, who can have Charisma of them at most",
    "Erschafft einen Diener des Ritualleiters, der höchstens Charisma davon haben kann"))
ritual("organic-link", ("Organic link", 122, "sg"), ("Biologische Verbindung", 142, "sg-de"), (
    "Needs remains of something that lived; no sympathetic or symbolic link instead",
    "Braucht Überreste von etwas, das lebte; keine Sympathetische oder Symbolische Verbindung stattdessen"))
ritual("spell", ("Spell", 297), ("Zauber", 296), (
    "Works with a spell the leader knows, with the modifiers their mentor spirit gives it; can be dispelled",
    "Wirkt mit einem Zauber, den der Ritualleiter kennt, samt Modifikatoren durch dessen Schutzgeist; kann gebannt werden"))
ritual("spotter", ("Spotter", 297), ("Späher", 296), (
    "If the leader can't see the target, a participant or a spirit bound to one has to assense it",
    "Sieht der Ritualleiter das Ziel nicht, muss ein Teilnehmer oder ein an einen gebundener Geist es askennen"))

rules = ["# What a keyword, category, type or range of spells and rituals means (Core p.281-297, GRW\n"
         "# p.279-296, the keywords of rituals SG p.122, SG-DE p.142). A rule applies to the spells that\n"
         "# fit all it names; `ritual` rules to rituals instead."]
for id, _, _, applies in R:
    rules.append("\n".join(["[[spell-rule]]", f"id = {q('spell-rule/' + id)}"] + applies))
write("data/spell-rules.toml", "\n\n".join(rules) + "\n")
for col, lang, book in ((1, "en", "sr5"), (2, "de", "sr5-de")):
    write(f"data/lang/{lang}/spell-rules.toml", texts(R, col, book, notes=NOTES[lang], kind="spell-rule"))
print(len(R), "rules")
