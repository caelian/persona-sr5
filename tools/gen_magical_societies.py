# Generates data/magical-societies.toml and its en/de text files.
# Usage: python -I tools/gen_magical_societies.py .
# Pages: Street Grimoire p.57-76 / Strassengrimoire p.59-81; State of the Art ADL p.116-120.
# What only a German book has keeps its German name in English too.
# Dues not in nuyen name their currency, of data/currencies.toml.
import sys, pathlib

sys.path.insert(0, str(pathlib.Path(__file__).parent))  # -I leaves tools/ off sys.path
from gen_common import q, write, texts

YEAR, MONTH = True, False
S, NOTES_EN, NOTES_DE = [], {}, {}
# dues = (nuyen, YEAR or MONTH) or (amount, YEAR or MONTH, currency), or what the books say of them instead, in both languages.
def s(id, en, de, dues, areas_en, areas_de):
    S.append((id, en, de, dues if isinstance(dues[1], bool) else None))
    NOTES_EN[id] = [f"Areas of expertise: {areas_en}"]
    NOTES_DE[id] = [f"Fachgebiete: {areas_de}"]
    if not isinstance(dues[1], bool):
        NOTES_EN[id].append(f"Dues: {dues[0]}")
        NOTES_DE[id].append(f"Beiträge: {dues[1]}")
def sg(id, en, page, de, page_de, *rest):
    s(id, (en, page, "sg"), (de, page_de, "sg-de"), *rest)
def german(id, name, page, book, *rest):
    s(id, (name, page, book), (name, page, book), *rest)

NONE = ("none", "keine")
UNKNOWN = ("unknown", "unbekannt")

sg("astral-space-preservation-society", "Astral Space Preservation Society (ASPS)", 57, "Astral Space Preservation Society (ASPS)", 59, (100, YEAR),
   "aspected domains, astral space, mana ebbs and warps", "ausgerichtete Domänen, Astralraum, Manablasen und -verzerrungen")
sg("united-talismongers-association", "United Talismongers Association (UTA)", 58, "United Talismongers Association (UTA)", 62, (500, YEAR),
   "enchanting, foci, reagents, telesma", "Verzauberungen, Foki, Reagenzien, Telesma")
sg("illuminates-of-the-new-dawn", "Illuminates of the New Dawn (IOND)", 59, "Illuminates of the New Dawn (IOND)", 60, (200, MONTH),
   "laws and magic, magic artifacts", "Gesetze und Magie, magische Artefakte")
sg("gate-of-ishtar", "The Gate of Ishtar", 59, "Tor von Ishtar", 62, (500, YEAR),
   "laws and magic, magical security, metaplanes", "Gesetze und Magie, magische Sicherheit, Metaebenen")
sg("vigilant-iron-schooling-house", "Vigilant Iron Schooling House", 60, "Vigilant Iron Schooling House", 63, (50, MONTH),
   "adept combat, adept powers", "Adeptenkampf, Adeptenkräfte")
sg("mitsuhama-research-unit-13", "Mitsuhama Research Unit 13", 61, "Mitsuhama Forschungseinheit 13", 65,
   ("none, members are Mitsuhama employees", "keine, die Mitglieder sind Mitsuhama-Angestellte"),
   "combat spells, magical security", "Kampfzauber, magische Sicherheit")
sg("dunkelzahn-institute-of-magical-research", "Dunkelzahn Institute of Magical Research (DIMR)", 62, "Dunkelzahn-Institut für magische Forschung (DIMF)", 66, (350, MONTH),
   "laws and magic, magic artifacts", "Gesetze und Magie, magische Artefakte")
sg("mystic-crusaders", "Mystic Crusaders", 62, "Mystic Crusaders", 67, NONE,
   "arcane history, Awakened threats", "arkane Geschichte, Erwachte Bedrohungen")
sg("malakim", "Malakim", 63, "Malakim", 68,
   ("unknown, possibly a piece of the member's soul", "unbekannt, möglicherweise ein Teil der Seele des Mitglieds"),
   "Ares operations, insect spirits", "Unternehmungen von Ares, Insektengeister")
sg("brotherhood-of-the-iron-crescent", "Brotherhood of the Iron Crescent", 64, "Bruderschaft des Eisernen Halbmondes", 68, (200, YEAR),
   "adept combat, combat spells", "Adeptenkampf, Kampfzauber")
sg("gladio", "Gladio", 64, "Gladio", 68, (500, YEAR), "adept combat", "Adeptenkampf")
sg("pathfinders", "Pathfinders", 65, "Pathfinders", 69,
   ("none, members are PCC employees", "keine, die Mitglieder sind Angestellte des PCC"),
   "astral phenomena, magical security", "astrale Phänomene, magische Sicherheit")
sg("ordo-maximus", "Ordo Maximus", 65, "Ordo Maximus", 70, (700, YEAR),
   "arcane history, arcane research, the Infected", "arkane Geschichte, arkane Forschung, die Infizierten")
sg("vigor-sanguis", "Vigor Sanguis", 66, "Vigor Sanguis", 70, UNKNOWN,
   "laws and magic, magic artifacts", "Gesetze und Magie, magische Artefakte")
sg("black-lodge", "The Black Lodge", 66, "Die Schwarze Loge", 71, UNKNOWN,
   "arcane research, dark magic, magic and politics, magic secrets", "arkane Forschungen, dunkle Magie, Magie und Politik, magische Geheimnisse")
sg("brotherhood-of-darkness", "The Brotherhood of Darkness", 67, "Die Bruderschaft der Dunkelheit", 71, (800, YEAR),
   "dark magic, magic artifacts", "dunkle Magie, magische Artefakte")
sg("benandanti-xxv", "Benandanti XXV", 67, "Benandanti XXV", 72, NONE,
   "arcane history, astral phenomena, draconic magic, theoretical magic", "arkane Geschichte, astrale Phänomene, Drachenmagie, theoretische Magie")
sg("children-of-the-dragon", "Children of the Dragon", 68, "Kinder des Drachen", 72, (600, YEAR), "draconic magic", "Drachenmagie")
sg("technomagicians", "The Technomagicians", 69, "Die Technozauberer", 73, (50, MONTH), "technology and magic", "Technologie und Magie")
sg("painted-horse-lodge", "The Painted Horse Lodge", 69, "Die Loge des Bunten Pferdes", 74, (200, YEAR),
   "mentor spirits, shamanic magic", "Schutzgeister, Schamanenmagie")
sg("shasta-shamans", "Shasta Shamans", 70, "Shasta-Schamanen", 74, (1000, YEAR),
   "astral phenomena, draconic magic, shamanic magic", "astrale Phänomene, Drachenmagie, Schamanenmagie")
sg("mana", "Mana", 70, "Mana", 75, NONE, "combat magic, wizzer gangs", "Kampfmagie, Wiz-Gangs")
sg("society-of-the-phoenix-arisen", "Society of the Phoenix Arisen", 70, "Gesellschaft des Auferstandenen Phönix", 75, (200, YEAR),
   "magical burnout, technology and magic", "magisches Ausbrennen, Technologie und Magie")
sg("aleph-society", "Aleph Society", 71, "Aleph Society", 76, (500, YEAR),
   "free spirits, magical burnout", "freie Geister, magisches Ausbrennen")
sg("order-of-st-sylvester", "Order of St. Sylvester", 71, "Orden des Heiligen Sylvester", 76,
   ("a tithe is expected, members set the amount", "ein Zehnt wird erwartet, die Mitglieder legen ihn selbst fest"),
   "arcane history, astral phenomena, Catholic Church, magical theory", "arkane Geschichte, astrale Phänomene, katholische Kirche, Magietheorie")
sg("jamil-islamyah", "Jamil Islamyah", 74, "Jamil Islamyah", 78, NONE,
   "covert magic, fundamentalist Islam, magical theory", "verdeckter Magieeinsatz, fundamentalistischer Islam, Magietheorie")
sg("cracking-the-bones", "Cracking the Bones", 74, "Die Knochenbrecher", 78, (200, YEAR),
   "astral phenomena, conjuring, vodou magic", "astrale Phänomene, Beschwörung, Voodoo-Magie")
sg("planestriders", "Planestriders", 75, "Ebenenwanderer", 79,
   ("none official, members are expected to contribute to the society's well-being", "nicht offiziell, ein Beitrag zum Wohlergehen der Gesellschaft wird erwartet"),
   "astral phenomena, metaplanes", "astrale Phänomene, Metaebenen")
sg("society-of-hawks", "Society of Hawks", 75, "Gesellschaft der Falken", 79, (1000, MONTH),
   "famous mages and shamans, magic artifacts, magic theory", "berühmte Magier und Schamanen, magische Artefakte, Magietheorie")
sg("dead-warlocks", "Dead Warlocks", 75, "Dead Warlocks", 79, (250, YEAR), "combat magic, wizzer gangs", "Kampfmagie, Wiz-Gangs")
sg("hermetic-order-of-the-auric-aurora", "Hermetic Order of the Auric Aurora", 76, "Hermetischer Orden der Goldenen Morgenröte", 80, (200, MONTH),
   "defensive magic, hermetic magic, wizzer gangs", "defensive Magie, hermetische Magie, Wiz-Gangs")
sg("rat-pack", "The Rat Pack", 76, "The Rat Pack", 80,
   ("none, members are expected to give part of what societal activities earn", "keine, ein Teil der Einkünfte aus gesellschaftlichen Aktivitäten wird erwartet"),
   "covert magic, healing magic, shamanic magic", "geheime Magieanwendung, Heilmagie, schamanische Magie")
sg("sisterhood-of-ariadne", "Sisterhood of Ariadne", 76, "Schwesternschaft der Ariadne", 81, (450, MONTH),
   "divination, healing magic, shamanic magic", "Weissagung, Heilmagie, schamanische Magie")

german("cimbrica-arcanum", "Nautische Verbindung Cimbrica Arcanum", 61, "sg-de", (150, MONTH, "euro"),
       "nautical magic, magical theory, seafaring", "nautische Magie, Magietheorie, Seefahrt")
german("perchtenschwestern", "Perchtenschwestern", 61, "sg-de",
       ("none, members are expected to work some hours a month for the group", "keine, einige Arbeitsstunden im Monat für die Gruppe werden erwartet"),
       "healing spells, arcane flora, eco-activists", "Heilzauber, arkane Flora, Ökoaktivisten")
german("magnifike-loge-der-heiligen-eris", "Die Magnifike Loge der Heiligen Eris", 63, "sg-de",
       ("every fifth nuyen earned", "jeder 5. verdiente Nuyen"),
       "magic and Matrix, mind-expanding and magical drugs, free spirits, demonology, chaos magic, sabotage, breaking bindings",
       "Magie und Matrix, bewusstseinserweiternde und magische Drogen, freie Geister, Dämonologie, Chaosmagie, Sabotage, Brechen von Bindungen")
german("divinanten-von-gold-und-wasser", "Die Divinanten von Gold und Wasser (DGW)", 69, "sg-de", (150, MONTH, "proteus-scrip"),
       "magic and technology, fringe science, maritime alchemy", "Magie und Technik, Grenzwissenschaften, maritime Alchemie")
german("blocksberggruppe", "Blocksberggruppe", 116, "sota-adl", NONE,
       "eco-activists, healing spells, paganism", "Ökoaktivisten, Heilzauber, Heidentum")
german("manouches", "Manouches", 116, "sota-adl", NONE,
       "culture of the Sinti and Roma, mythology, prophecies", "Kultur der Sinti und Roma, Mythologie, Prophezeiungen")
german("mephisto", "Mephisto", 117, "sota-adl", (250, MONTH, "euro"),
       "alchemy, magical research, magic and corporations, academic magic", "Alchemie, magische Forschung, Magie und Konzerne, universitäre Magie")
german("nihil-sine-causa", "Nihil sine causa", 117, "sota-adl", (12000, MONTH, "euro"),
       "magical theory, magic and society, magic and politics", "Magietheorie, Magie und Gesellschaft, Magie und Politik")
german("nothung", "Nothung", 118, "sota-adl", (800, YEAR, "euro"),
       "ritual magic, Norse and Germanic magic, dragons", "Ritualmagie, nordische und germanische Magie, Drachen")
german("st-michaels-zirkel", "St.-Michaels-Zirkel", 118, "sota-adl", (100, MONTH, "euro"),
       "academic magic, fencing, dragons", "universitäre Magie, Fechtkampf, Drachen")
german("thelem-svetovid", "Thelem Svetovid", 119, "sota-adl", (1100, YEAR, "euro"),
       "ecology, ecological magic, magical natural phenomena, magical cleansing", "Ökologie, ökologische Magie, magische Naturphänomene, magische Reinigung")
german("verein-erwachter-veranstaltungsmagier", "Verein Erwachter Veranstaltungsmagier (VEV)", 119, "sota-adl", (120, YEAR, "euro"),
       "illusion spells, magic and society, entertainment, manipulation", "Illusionszauber, Magie und Gesellschaft, Unterhaltung, Manipulation")
german("ziesak-kommune", "Ziesak-Kommune", 120, "sota-adl", (120, MONTH, "euro"),
       "animistic magic, Troll Republic, toxic spirits, magical renaturation", "animistische Magie, Trollrepublik, Giftgeister, magische Renaturierung")

entries = ["# Magical societies one can join (Street Grimoire p.57-76, SG-DE p.59-81; State of the Art ADL\n"
           "# p.116-120). `dues` a month, or a year with `dues-per-year`, in nuyen or the `currency`; without\n"
           "# them the notes tell what the books say."]
for id, _, _, dues in S:
    lines = ["[[magical-society]]", f"id = {q('magical-society/' + id)}"]
    if dues:
        lines.append(f"dues = {dues[0]}")
        lines += ["dues-per-year = true"] * dues[1]
        lines += [f"currency = {q('currency/' + currency)}" for currency in dues[2:]]
    entries.append("\n".join(lines))

write("data/magical-societies.toml", "\n\n".join(entries) + "\n")
write("data/lang/en/magical-societies.toml", texts(S, 1, "sg", notes=NOTES_EN, kind="magical-society"))
write("data/lang/de/magical-societies.toml", texts(S, 2, "sg-de", notes=NOTES_DE, kind="magical-society"))
print(len(S), "magical societies")
