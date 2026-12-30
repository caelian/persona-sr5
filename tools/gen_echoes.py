# Generates data/echoes.toml and its en/de text files.
# Usage: python -I tools/gen_echoes.py .
# Pages: Core p.258 / GRW p.256-257. Every common and hacking program of gear.toml has an echo that
# copies it: run this again after adding programs there.
import sys, pathlib, tomllib

sys.path.insert(0, str(pathlib.Path(__file__).parent))  # -I leaves tools/ off sys.path
from gen_common import q, root, write, texts

def load(path):
    return tomllib.loads((root / "data" / path).read_text(encoding="utf8"))

E = []
def e(id, en, de, page_de, fields):
    E.append((id, (en, 258), (de, page_de), fields))

def modify(stat):
    return f"effects = [{{ modify = {{ stat = {stat}, by = 1 }} }}]"
def upgrade(attribute, en, de, page_de):
    e(f"{attribute}-upgrade", f"{en} Upgrade", f"{de}-Upgrade", page_de,
      ["times = 2", modify(f"{{ matrix = {q(attribute)} }}")])

upgrade("attack", "Attack", "Angriffs", 256)
upgrade("data-processing", "Data Processing", "Datenverarbeitungs", 256)
upgrade("firewall", "Firewall", "Firewall", 257)
upgrade("sleaze", "Sleaze", "Schleicher", 257)
e("mind-over-machine", "Mind over Machine", "Maschinenbeherrschung", 257, ["times = 3", 'gear = "cyber/control-rig"'])
e("neurofilter", "NeuroFilter", "Neurofilter", 257, ["times = 2", modify(q("biofeedback-filtering"))])
e("overclocking", "Overclocking", "Übertakten", 257, [modify(q("hot-sim-dice"))])
e("resonance-link", "Resonance Link", "Resonanzverbindung", 257, ["unmodelled = true"])

names = {lang: load(f"lang/{lang}/gear.toml") for lang in ("en", "de")}
for gear in load("gear.toml")["gear"]:
    # An agent is no common or hacking program (Core p.246, GRW p.243).
    if gear["category"] == "programs" and gear["id"] != "software/agent":
        en, de = (names[lang][gear["id"]]["name"] for lang in ("en", "de"))
        id = gear["id"].split("/")[1]
        e(f"resonance-{id}", f"Resonance [{en}]", f"Resonanz-[{de}]", 257, [f"gear = {q(gear['id'])}"])

# What the data can't express.
NOTES_EN = {"resonance-link": [
    "An empathic link to a technomancer of your choice, in one direction",
    "You sense their mood, and when they are attacked, under stress, in pain or in danger",
]}
NOTES_DE = {"resonance-link": [
    "Eine empathische Verbindung zu einem Technomancer deiner Wahl, in eine Richtung",
    "Du spürst seine Stimmung und wenn er angegriffen wird, unter Stress steht, Schmerzen hat oder in Gefahr ist",
]}

entries = ["# Echoes (Core p.258, GRW p.256-257), one per grade of submersion.\n"
           "# `times` = how many grades can give it; `gear` = it gives the benefits of this item,\n"
           "# its Rating being how many grades gave it. `effects` as in metamagics.toml."]
for id, _, _, fields in E:
    entries.append("\n".join(["[[echo]]", f"id = {q('echo/' + id)}", *fields]))

write("data/echoes.toml", "\n\n".join(entries) + "\n")
write("data/lang/en/echoes.toml", texts(E, 1, "sr5", notes=NOTES_EN, kind="echo"))
write("data/lang/de/echoes.toml", texts(E, 2, "sr5-de", notes=NOTES_DE, kind="echo"))
print(len(E), "echoes")
