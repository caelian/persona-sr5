# Generates data/matrix-actions.toml, data/resonance-actions.toml and their en/de text files.
# Usage: python -I tools/gen_matrix_actions.py .
# Only the test reaches the data; type, marks and defense wait here for the play sheet.
# Fields: id, (en name, page), (de name, page), type, marks, test (skill, attribute, limit) or None, defense.
# Pages: Core p.238-243, GRW p.234-241. EN/DE differences outside the test (DE wins when used):
# Send Message marks EN "n/a (or 1)" / DE 1; Matrix Search type EN special / DE heading "je nach
# Handlung", index "Speziell"; Erase Mark DE adds "or be its owner"; Control Device EN lists a
# stray "Standard" action type.
import sys, pathlib

sys.path.insert(0, str(pathlib.Path(__file__).parent))  # -I leaves tools/ off sys.path
from gen_common import root, q, write, texts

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
  ("hacking", "logic", "attack"), "Protection Rating × 2")
a("crash-program", ("Crash Program", 238), ("Programm abstürzen lassen", 239), "complex", "1",
  ("cybercombat", "logic", "attack"), "Intuition + Firewall")
a("data-spike", ("Data Spike", 239), ("Datenspike", 236), "complex", "none",
  ("cybercombat", "logic", "attack"), "Intuition + Firewall")
a("disarm-data-bomb", ("Disarm Data Bomb", 239), ("Datenbombe entschärfen", 235), "complex", "none",
  ("software", "intuition", "firewall"), "Data Bomb Rating × 2")
a("edit-file", ("Edit File", 239), ("Datei editieren", 235), "complex", "1",
  ("computer", "logic", "data-processing"), "Intuition + Firewall")
a("enter-exit-host", ("Enter/Exit Host", 239), ("Host betreten/verlassen", 237), "complex", "1", None, None)
a("erase-mark", ("Erase Mark", 239), ("Marke löschen", 238), "complex", "3 on the icon (DE: or its owner)",
  ("computer", "logic", "attack"), "Willpower + Firewall")
a("erase-matrix-signature", ("Erase Matrix Signature", 239), ("Matrixsignatur löschen", 238), "complex", "none",
  ("computer", "resonance", "attack"), "Signature Rating × 2")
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
  ("software", "logic", "sleaze"), "Device Rating × 2")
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
        "# both. The device action's own dice are with the device, e.g. a mounted weapon.",
    ],
    "erase-matrix-signature": [
        "# Ruling (user): a character without a Resonance attribute cannot take this action.",
    ],
}

# What the test in the table doesn't say: (en, de).
TOLD = {
    "control-device": (
        "What has a test of its own, such as firing a mounted weapon, takes its skill and attribute instead; its limit is the usual one or Data Processing, whichever is lower",
        "Was eine eigene Probe hat, etwa eine montierte Waffe abfeuern, nimmt deren Fertigkeit und Attribut; das Limit ist das übliche oder Datenverarbeitung, je nachdem, was niedriger ist",
    ),
}

def told(language):
    return {id: [texts[language]] for id, texts in TOLD.items()}

assert len(A) == 30 and len({x[0] for x in A}) == 30

rules = ["# Matrix actions (Core p.237-243, GRW p.234-241). `test` is absent for actions without one;\n"
         "# `limit` names the Matrix attribute that limits it."]
for id, en, de, kind, marks, test, defense in A:
    lines = NOTES.get(id, []) + ["[[matrix-action]]", f"id = {q('matrix-action/' + id)}"]
    if test:
        skill, attr, limit = test
        lines.append(f"test = {{ skill = {q('skill/' + skill)}, attribute = {q(attr)}, limit = {q(limit)} }}")
    rules.append("\n".join(lines))

write("data/matrix-actions.toml", "\n\n".join(rules) + "\n")
write("data/lang/en/matrix-actions.toml", texts(A, 1, "sr5", kind="matrix-action", notes=told(0)))
write("data/lang/de/matrix-actions.toml", texts(A, 2, "sr5-de", kind="matrix-action", notes=told(1)))
print(len(A), "matrix actions,", sum(1 for x in A if x[5]), "with a test")

# Fields: id, (en name, page), (de name, page), type, test (skill, limit) or None, defense.
# Pages: Core p.250-251, GRW p.248-250. Threading takes the defense of the form; Kill Complex Form
# is an action of its own in DE only, EN has the test in the text.
R = [
    ("call-dismiss-sprite", ("Call/Dismiss Sprite", 250), ("Sprite aktivieren/deaktivieren", 248), "simple", None, None),
    ("command-sprite", ("Command Sprite", 250), ("Sprite befehligen", 248), "simple", None, None),
    ("compile-sprite", ("Compile Sprite", 250), ("Sprite kompilieren", 249), "complex",
     ("compiling", "level"), "Level"),
    ("decompile-sprite", ("Decompile Sprite", 250), ("Sprite dekompilieren", 248), "complex",
     ("decompiling", "social"), "Level (+ compiler's Resonance if registered)"),
    ("kill-complex-form", ("Kill Complex Form", 251), ("Komplexe Form abschießen", 248), "complex",
     ("software", "mental"), "Level + threader's Resonance"),
    ("register-sprite", ("Register Sprite", 250), ("Sprite registrieren", 249), "complex",
     ("registering", "level"), "Level × 2"),
    ("thread-complex-form", ("Thread Complex Form", 250), ("Komplexe Form weben", 248), "complex",
     ("software", "level"), "special"),
]

rules = ["# Resonance actions (Core p.250-251, GRW p.248-250). `test` is absent for actions without one,\n"
         "# the others add Resonance to the skill. `limit` is absent where it is the Level of the\n"
         "# complex form or sprite."]
for id, en, de, kind, test, defense in R:
    lines = ["[[resonance-action]]", f"id = {q('resonance-action/' + id)}"]
    if test:
        skill, limit = test
        limit = "" if limit == "level" else f", limit = {q(limit)}"
        lines.append(f"test = {{ skill = {q('skill/' + skill)}{limit} }}")
    rules.append("\n".join(lines))

write("data/resonance-actions.toml", "\n\n".join(rules) + "\n")
write("data/lang/en/resonance-actions.toml", texts(R, 1, "sr5", kind="resonance-action"))
write("data/lang/de/resonance-actions.toml", texts(R, 2, "sr5-de", kind="resonance-action"))
