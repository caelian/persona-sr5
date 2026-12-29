# Generates data/sprites.toml, data/sprite-powers.toml and their en/de text files.
# Usage: python -I tools/gen_sprites.py .
# Pages: Core p.256-259 / GRW p.254-256; the values are the same in both.
# EN/DE differences (DE wins, used in the notes below): Suppression says to round up, Hash that
# its time is per use.
import sys, pathlib

sys.path.insert(0, str(pathlib.Path(__file__).parent))  # -I leaves tools/ off sys.path
from gen_common import q, strings, write, texts

P, NOTES = [], {"en": {}, "de": {}}
def p(id, en, de, test, notes):
    """`test`: (skill, Matrix attribute that is the limit). `notes`: (en, de) each."""
    P.append((id, en, de, test))
    NOTES["en"][id] = [n[0] for n in notes]
    NOTES["de"][id] = [n[1] for n in notes]

PERSONA = ("Against Intuition + Firewall", "Gegen Intuition + Firewall")
p("camouflage", ("Camouflage", 256), ("Tarnung", 254), None, [
    ("Hides a file in another: only a Matrix Perception Test for that very file finds it, the sprite needs one too",
     "Verbirgt eine Datei in einer anderen: Nur eine Matrixwahrnehmungsprobe nach genau dieser Datei findet sie, auch das Sprite braucht eine")])
p("cookie", ("Cookie", 256), ("Cookie", 254), ("hacking", "sleaze"), [
    PERSONA,
    ("The persona carries a file running silent, protected with the Level, that logs what it does; net hits are the detail",
     "Die Persona trägt eine Datei auf Schleichfahrt, geschützt mit der Stufe, die aufzeichnet, was sie tut; Nettoerfolge sind die Genauigkeit")])
p("diagnostics", ("Diagnostics", 257), ("Diagnose", 254), ("hardware", "data-processing"), [
    ("With any hits, +1 limit to use or repair the device and +1 die per hit, while the sprite does nothing else",
     "Bei Erfolgen Limit +1 für Benutzen oder Reparieren des Geräts und +1 Würfel pro Erfolg, solange das Sprite nichts anderes tut")])
p("electron-storm", ("Electron Storm", 257), ("Elektronensturm", 254), ("cybercombat", "attack"), [
    PERSONA,
    ("DV Level Matrix damage at once and with each further action, and 2 noise, until the sprite takes Matrix damage",
     "Matrixschaden in Höhe der Stufe sofort und mit jeder weiteren Handlung, dazu Rauschen 2, bis das Sprite Matrixschaden nimmt")])
p("gremlins", ("Gremlins", 257), ("Gremlins", 254), ("hardware", "attack"), [
    ("Against Device Rating + Firewall", "Gegen Gerätestufe + Firewall"),
    ("The device glitches, critically with 4 net hits", "Das Gerät hat einen Patzer, mit 4 Nettoerfolgen einen kritischen")])
p("hash", ("Hash", 257), ("Hash", 254), None, [
    ("Only the sprite can open the file it carries, for Level × 10 Combat Turns per use; the file is lost if the sprite is destroyed",
     "Nur das Sprite kann die Datei öffnen, die es trägt, für Stufe × 10 Kampfrunden pro Einsatz; wird es zerstört, ist die Datei verloren")])
p("stability", ("Stability", 257), ("Stabilität", 254), None, [
    ("On a persona or device it has a mark on: no glitches, critical ones are normal ones",
     "Auf eine Persona oder ein Gerät mit einer Marke des Sprites: keine Patzer, kritische sind normale")])
p("suppression", ("Suppression", 257), ("Unterdrücken", 254), None, [
    ("IC of the host it is in starts Level / 2 Combat Turns later, rounded up",
     "IC des Hosts, in dem es ist, startet Stufe / 2 Kampfrunden später, aufgerundet")])
p("watermark", ("Watermark", 257), ("Wasserzeichen", 254), None, [
    ("A message on an icon that only Resonance beings see, until it is erased",
     "Eine Botschaft auf einem Icon, die nur Resonanzwesen sehen, bis sie gelöscht wird")])

S = []
def s(id, en, de, attributes, initiative, skills, powers):
    """`attributes`: Attack, Sleaze, Data Processing, Firewall."""
    S.append((id, en, de, attributes, initiative, skills, powers))

s("courier", ("Courier Sprite", 259), ("Kurier-Sprite", 256), (0, 3, 1, 2), 1,
  ["computer", "hacking"], ["cookie", "hash"])
s("crack", ("Crack Sprite", 259), ("Infiltrator-Sprite", 255), (0, 3, 2, 1), 2,
  ["computer", "electronic-warfare", "hacking"], ["suppression"])
s("data", ("Data Sprite", 259), ("Daten-Sprite", 255), (-1, 0, 4, 1), 4,
  ["computer", "electronic-warfare"], ["camouflage", "watermark"])
s("fault", ("Fault Sprite", 259), ("Stör-Sprite", 256), (3, 0, 1, 2), 1,
  ["computer", "cybercombat", "hacking"], ["electron-storm"])
s("machine", ("Machine Sprite", 259), ("Maschinen-Sprite", 256), (1, 0, 3, 2), 3,
  ["computer", "electronic-warfare", "hardware"], ["diagnostics", "gremlins", "stability"])

assert {x for sprite in S for x in sprite[6]} == {x[0] for x in P}

MATRIX = ["attack", "sleaze", "data-processing", "firewall"]
sprites = ["# Sprites (Core p.258-259, GRW p.255-256). `attributes` are added to the Level, `initiative`\n"
           "# to Level × 2. The skills have the Level as their rating (example Core p.254)."]
for id, _, _, attributes, initiative, skills, powers in S:
    values = ", ".join(f"{a} = {n}" for a, n in zip(MATRIX, attributes))
    sprites.append("\n".join([
        "[[sprite]]", f"id = {q('sprite/' + id)}", f"attributes = {{ {values} }}",
        f"initiative = {initiative}", f"skills = {strings(['skill/' + x for x in skills])}",
        f"powers = {strings(['sprite-power/' + x for x in powers])}"]))

powers = ["# Sprite powers (Core p.256-257, GRW p.254). `test` is absent for powers without one, the\n"
          "# others add the Level to the skill; `limit` is the sprite's Matrix attribute."]
for id, _, _, test in P:
    lines = ["[[sprite-power]]", f"id = {q('sprite-power/' + id)}"]
    if test:
        lines.append(f"test = {{ skill = {q('skill/' + test[0])}, limit = {q(test[1])} }}")
    powers.append("\n".join(lines))

write("data/sprites.toml", "\n\n".join(sprites) + "\n")
write("data/sprite-powers.toml", "\n\n".join(powers) + "\n")
for col, lang, book in ((1, "en", "sr5"), (2, "de", "sr5-de")):
    write(f"data/lang/{lang}/sprites.toml", texts(S, col, book, kind="sprite"))
    write(f"data/lang/{lang}/sprite-powers.toml", texts(P, col, book, notes=NOTES[lang], kind="sprite-power"))
print(len(S), "sprites,", len(P), "powers")
