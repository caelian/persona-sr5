# Generates data/matrix-actions.toml and its en/de text files.
# Usage: python -I tools/gen_matrix_actions.py .
# Only the test reaches the data; type, marks and defense wait here for the play sheet.
# Fields: id, (en name, page), (de name, page), type, marks, test (skill, attribute, limit) or None, defense.
# Pages: Core p.238-243, GRW p.234-241. EN/DE differences outside the test (DE wins when used):
# Send Message marks EN "n/a (or 1)" / DE 1; Matrix Search type EN special / DE heading "je nach
# Handlung", index "Speziell"; Erase Mark DE adds "or be its owner"; Control Device EN lists a
# stray "Standard" action type.
import sys, pathlib

root = pathlib.Path(sys.argv[1])

A = []
def a(id, en, de, kind, marks, test, defense):
    A.append((id, en, de, kind, marks, test, defense))

a("brute-force", ("Brute Force", 238), ("Brute Force", 234), "complex", "none",
  ("cybercombat", "logic", "attack"), "Willpower + Firewall")
a("change-icon", ("Change Icon", 238), ("Icon verändern", 237), "simple", "owner", None, None)
a("check-overwatch-score", ("Check Overwatch Score", 238), ("Overwatch-Wert bestimmen", 239), "simple", "none",
  ("electronic-warfare", "logic", "sleaze"), "6 dice")
a("control-device", ("Control Device", 238), ("Gerät steuern", 237), "variable", "1 free / 2 simple / 3 complex",
  ("electronic-warfare", "intuition", "sleaze"), "Intuition + Firewall; device branch: as action")
a("crack-file", ("Crack File", 238), ("Datei cracken", 235), "complex", "1",
  ("hacking", "logic", "attack"), "Protection Rating x 2")
a("crash-program", ("Crash Program", 238), ("Programm abstürzen lassen", 239), "complex", "1",
  ("cybercombat", "logic", "attack"), "Intuition + Firewall")
a("data-spike", ("Data Spike", 239), ("Datenspike", 236), "complex", "none",
  ("cybercombat", "logic", "attack"), "Intuition + Firewall")
a("disarm-data-bomb", ("Disarm Data Bomb", 239), ("Datenbombe entschärfen", 235), "complex", "none",
  ("software", "intuition", "firewall"), "Data Bomb Rating x 2")
a("edit-file", ("Edit File", 239), ("Datei editieren", 235), "complex", "1",
  ("computer", "logic", "data-processing"), "Intuition + Firewall")
a("enter-exit-host", ("Enter/Exit Host", 239), ("Host betreten/verlassen", 237), "complex", "1", None, None)
a("erase-mark", ("Erase Mark", 239), ("Marke löschen", 238), "complex", "3 on the icon (DE: or its owner)",
  ("computer", "logic", "attack"), "Willpower + Firewall")
a("erase-matrix-signature", ("Erase Matrix Signature", 239), ("Matrixsignatur löschen", 238), "complex", "none",
  ("computer", "resonance", "attack"), "Signature Rating x 2")
a("format-device", ("Format Device", 239), ("Gerät formatieren", 236), "complex", "3",
  ("computer", "logic", "sleaze"), "Willpower + Firewall")
a("full-matrix-defense", ("Full Matrix Defense", 240), ("Volle Matrixabwehr", 241), "interrupt", "owner", None, None)
a("grid-hop", ("Grid Hop", 240), ("Gitterwechsel", 237), "complex", "none", None, None)
a("hack-on-the-fly", ("Hack on the Fly", 240), ("Eiliges Hacken", 236), "complex", "none",
  ("hacking", "logic", "sleaze"), "Intuition + Firewall")
a("hide", ("Hide", 240), ("Verstecken", 241), "complex", "none",
  ("electronic-warfare", "intuition", "sleaze"), "Intuition + Data Processing")
a("invite-mark", ("Invite Mark", 240), ("Marke einladen", 238), "simple", "owner", None, None)
a("jack-out", ("Jack Out", 240), ("Ausstöpseln", 234), "simple", "owner",
  ("hardware", "willpower", "firewall"), "Logic + Attack, if link-locked")
a("jam-signals", ("Jam Signals", 240), ("Signal stören", 239), "complex", "owner",
  ("electronic-warfare", "logic", "attack"), None)
a("jump-into-rigged-device", ("Jump Into Rigged Device", 241), ("In ein Gerät springen", 238), "complex", "3",
  ("electronic-warfare", "logic", "data-processing"), "Willpower + Firewall")
a("matrix-perception", ("Matrix Perception", 241), ("Matrixwahrnehmung", 239), "complex", "none",
  ("computer", "intuition", "data-processing"), "Logic + Sleaze, silent icons only")
a("matrix-search", ("Matrix Search", 241), ("Matrixsuche", 238), "special", "none",
  ("computer", "intuition", "data-processing"), None)
a("reboot-device", ("Reboot Device", 242), ("Gerät neu starten", 236), "complex", "3",
  ("computer", "logic", "data-processing"), "Willpower + Firewall")
a("send-message", ("Send Message", 242), ("Nachricht übermitteln", 239), "simple", "1 (EN: n/a or 1)", None, None)
a("set-data-bomb", ("Set Data Bomb", 242), ("Datenbombe legen", 236), "complex", "1",
  ("software", "logic", "sleaze"), "Device Rating x 2")
a("snoop", ("Snoop", 242), ("Übertragung abfangen", 241), "complex", "1",
  ("electronic-warfare", "intuition", "sleaze"), "Logic + Firewall")
a("spoof-command", ("Spoof Command", 242), ("Befehl vortäuschen", 234), "complex", "1 on the imitated icon",
  ("hacking", "intuition", "sleaze"), "Logic + Firewall")
a("switch-interface-mode", ("Switch Interface Mode", 243), ("Interfacemodus wechseln", 237), "simple", "owner", None, None)
a("trace-icon", ("Trace Icon", 243), ("Icon aufspüren", 237), "complex", "2",
  ("computer", "intuition", "data-processing"), "Willpower + Sleaze")

NOTES = {
    "control-device": [
        "# Ruling (user): the test is the device action's own skill + attribute, or this one when",
        "# that action has no test (Core p.238 / GRW p.237); Codeslinger and Codeblock apply to",
        "# both. The device action's pool needs the device (stage 9).",
    ],
    "erase-matrix-signature": [
        "# Ruling (user): a character without a Resonance attribute cannot take this action.",
    ],
}

def q(s):
    return '"' + s.replace('"', '\\"') + '"'

assert len(A) == 30 and len({x[0] for x in A}) == 30

rules = ["# Matrix actions (Core p.237-243, GRW p.234-241). `test` is absent for actions without one;\n"
         "# `limit` names the Matrix attribute that limits it."]
for id, en, de, kind, marks, test, defense in A:
    lines = NOTES.get(id, []) + ["[[matrix-action]]", f"id = {q(id)}"]
    if test:
        skill, attr, limit = test
        lines.append(f"test = {{ skill = {q(skill)}, attribute = {q(attr)}, limit = {q(limit)} }}")
    rules.append("\n".join(lines))

def texts(col, book):
    return "\n\n".join(
        f"[{x[0]}]\nname = {q(x[col][0])}\nsource = {{ book = {q(book)}, page = {x[col][1]} }}" for x in A
    ) + "\n"

def write(rel, text):
    (root / rel).write_bytes(text.encode("utf-8"))

write("data/matrix-actions.toml", "\n\n".join(rules) + "\n")
write("data/lang/en/matrix-actions.toml", texts(1, "sr5"))
write("data/lang/de/matrix-actions.toml", texts(2, "grw"))
print(len(A), "matrix actions,", sum(1 for x in A if x[5]), "with a test")
