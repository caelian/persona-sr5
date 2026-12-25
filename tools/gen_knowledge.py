# Generates data/knowledge-skills.toml and its en/de text files.
# Usage: python -I tools/gen_knowledge.py .
import re, sys, pathlib, unicodedata

sys.path.insert(0, str(pathlib.Path(__file__).parent))  # -I leaves tools/ off sys.path
from gen_common import q, write

# Where a name comes from: (Core page, GRW page). Knowledge skills are free to make up, so
# what no list in the books names cites the rule that says so.
RULE = (147, 148)
EXAMPLE = (149, 149)  # the table of examples
COMMON = (88, 73)  # the list of the common ones in 2075
LANGUAGE = (150, 151)

# Those the requirements of qualities name: Forbidden Arcana / Verbotene Künste.
REQUIRED = {"magical-theory": (32, 36), "magical-traditions": (40, 41), "psychology": (39, 40), "zoology": (37, 37)}

# Whose specializations are the usual answers to an open one of other skills.
ANSWERS = {"corporations": "corporation"}

E = []
def kind(name, page, *entries):
    """Each entry: "English|Deutsch" (one name if both are the same), its usual
    specializations written the same way, and the page if it is another one."""
    for entry in entries:
        names, specs, *own = entry if isinstance(entry, tuple) else (entry, "")
        E.append((name, names, [s.strip() for s in specs.split(";") if s.strip()], own[0] if own else page))

kind("street", RULE,
    # Who is who
    ("Seattle Street Gangs|Straßengangs von Seattle", "Ancients; Brain Eaters; Crimson Crush; Halloweeners; 405 Hellhounds; Rusted Stilettos; [Gang]", EXAMPLE),
    ("Street Gang Identification|Gangidentifizierung", "Colors|Farben; Tags|Graffiti-Tags; Tattoos|Tätowierungen", COMMON),
    ("Street Gang Politics|Politik der Straßengangs", "[Gang]; [District]|[Stadtteil]"),
    ("Go-Gangs", "Ancients; 405 Hellhounds; [Go-Gang]"),
    ("Fixers|Schieber", "Gear|Ausrüstung; Information|Informationen; Jobs|Aufträge; [City]|[Stadt]", COMMON),
    ("Mr. Johnsons", "Government|Regierung; Syndicates|Syndikate; [Corporation]|[Konzern]", COMMON),
    ("Fences|Hehler", "Art|Kunst; Electronics|Elektronik; Magical Goods|Magische Güter; Vehicles|Fahrzeuge; [City]|[Stadt]"),
    ("Shadowrunner Reputations|Ruf von Shadowrunnern", "Deckers|Decker; Magicians|Zauberer; Riggers|Rigger; Street Samurai|Straßensamurai; [City]|[Stadt]"),
    ("Local Deckers|Ortsansässige Decker", "Data Brokers|Datenhändler; [City]|[Stadt]; [Decker Crew]|[Deckergruppe]"),
    ("Local Technomancers|Ortsansässige Technomancer", "[City]|[Stadt]; [Tribe]|[Stamm]"),
    ("Riggers|Rigger", "Drone Jockeys|Drohnenrigger; Getaway Drivers|Fluchtfahrer; Smugglers|Schmuggler", COMMON),
    ("Bounty Hunters|Kopfgeldjäger", "Ghoul Bounties|Ghulkopfgelder; [City]|[Stadt]"),
    ("Assassin Networks|Attentäternetzwerke", "Corporate Assassins|Konzernattentäter; [Assassin]|[Attentäter]; [Syndicate]|[Syndikat]"),
    ("Information Brokers|Informationshändler", "Blackmail|Erpressung; Corporate Secrets|Konzerngeheimnisse; [City]|[Stadt]"),
    # Crime
    ("Organized Crime|Organisiertes Verbrechen", "Koshari; Mafia; Triads|Triaden; Vory; Yakuza; [Syndicate]|[Syndikat]", COMMON),
    ("Hong Kong Triads|Triaden von Hongkong", "Black Chrysanthemums|Schwarze Chrysanthemen; Red Dragons|Rote Drachen; Yellow Lotus|Gelber Lotus", EXAMPLE),
    ("Ghost Cartels|Geisterkartelle", "Tempo; [Cartel]|[Kartell]"),
    ("Black Market Pipelines|Schwarzmarktrouten", "Augmentations|Bodytech; Drugs|Drogen; Vehicles|Fahrzeuge; Weapons|Waffen", COMMON),
    ("Smuggling Routes|Schmuggelrouten", "Caribbean League|Karibische Liga; Trans-Polar Aleut|Trans-Polar-Aleut; [Border]|[Grenze]"),
    ("Smugglers|Schmuggler", "Cargo|Fracht; Coyotes|Schleuser; T-Bird Pilots|T-Bird-Piloten", COMMON),
    ("Smuggler Safe Houses|Schmugglerverstecke", "Airstrips|Landepisten; Hidden Coves|Versteckte Buchten; [Region]"),
    ("BTL Dealers|BTL-Dealer", "Chip Houses|Chiphäuser; Personafix; [District]|[Stadtteil]"),
    ("Street Drug Dealers|Drogendealer", "Cram; Novacoke; Tempo; [District]|[Stadtteil]"),
    ("Organlegging Rings|Organhändlerringe", "Body Shops|Schlachthäuser; Second-Hand Cyberware|Gebrauchte Cyberware; Tamanous"),
    ("Bunraku Parlors|Bunraku-Salons", "Personafixes; Yakuza Parlors|Yakuza-Salons; [City]|[Stadt]"),
    ("Underground Gambling|Illegales Glücksspiel", "Bookmakers|Buchmacher; Card Rooms|Kartenrunden; Pit Fights|Grubenkämpfe; [City]|[Stadt]"),
    ("Chop Shops|Ausschlachter", "Drones|Drohnen; Motorcycles|Motorräder; [City]|[Stadt]"),
    ("SIN Forgers|SIN-Fälscher", "Forged Licenses|Gefälschte Lizenzen; [City]|[Stadt]; [Nation]"),
    ("Money Laundering|Geldwäsche", "Casinos|Kasinos; Credsticks|Credsticks; Shell Companies|Briefkastenfirmen"),
    ("Protection Rackets|Schutzgelderpressung", "Mafia; Yakuza; [District]|[Stadtteil]"),
    ("Talislegging|Talisschmuggel", "Awakened Critter Parts|Critterteile; Foci|Foki; Telesma"),
    ("Black Clinics|Schattenkliniken", "Bioware; Cyberware; Tamanous; [City]|[Stadt]"),
    # Places
    ("Runner Hangouts|Runnertreffpunkte", "Dante's Inferno; Penumbra; Big Rhino; [Bar or Club]|[Bar oder Club]; [Matrix Host]|[Matrixhost]", COMMON),
    ("Safe Houses|Verstecke", "Corporate Districts|Konzernviertel; [City]|[Stadt]"),
    ("Street Clinics|Straßenkliniken", "Cyberdocs; Free Clinics|Kostenlose Kliniken; Magical Healing|Magische Heilung; [City]|[Stadt]"),
    ("Dive Bars|Billige Spelunken", "[Bar]; [District]|[Stadtteil]"),
    ("Charity Shelters|Notunterkünfte", "Food Banks|Tafeln; [City]|[Stadt]"),
    ("Sniper Nests|Scharfschützennester", "Rooftops|Dächer; [District]|[Stadtteil]"),
    ("Squats and Abandoned Buildings|Besetzte und verlassene Häuser", "Subway Stations|U-Bahn-Stationen; Warehouses|Lagerhäuser; [District]|[Stadtteil]"),
    ("Ork Underground|Ork-Untergrund", "Hidden Entrances|Versteckte Eingänge; Black Markets|Schwarzmärkte; Skraacha"),
    ("Sewers and Service Tunnels|Kanalisation und Wartungstunnel", "Sewer Dwellers|Kanalbewohner; Subway Tunnels|U-Bahn-Tunnel; [City]|[Stadt]"),
    ("Barrens Survival|Überleben in den Barrens", "Glow City; Puyallup; Redmond; Scavenging|Müllsammeln"),
    ("Dead Zones|Funklöcher", "Spam Zones|Spam-Zonen; Static Zones|Matrixlöcher; [City]|[Stadt]"),
    ("Drop Points|Tote Briefkästen", "Matrix; [City]|[Stadt]; [District]|[Stadtteil]"),
    ("Back Alleys and Shortcuts|Hintergassen und Abkürzungen", "Rooftops|Dächer; [District]|[Stadtteil]"),
    ("Seattle City Knowledge|Wissen über Seattle", "Downtown; Everett; Redmond; Tacoma; Tarislar; [District]|[Stadtteil]", COMMON),
    ("Denver City Knowledge|Wissen über Denver", "Border Checkpoints|Grenzposten; Ghostwalker; [Sector]|[Sektor]", COMMON),
    ("Chicago City Knowledge|Wissen über Chicago", "Containment Zone|Sperrzone; Cermak Blast|Cermak-Explosion; [District]|[Stadtteil]", COMMON),
    ("Hong Kong City Knowledge|Wissen über Hongkong", "Harbor|Hafen; Kowloon; [District]|[Stadtteil]", COMMON),
    ("Berlin City Knowledge|Wissen über Berlin", "Anarchist Districts|Anarchobezirke; Corporate Districts|Konzernbezirke; [District]|[Bezirk]", COMMON),
    ("Rhine-Ruhr City Knowledge|Wissen über Rhein-Ruhr-Plex", "Düsseldorf; Essen; Cologne|Köln; [District]|[Stadtteil]", COMMON),
    # Life on the street
    ("Sprawl Life|Leben im Sprawl", "Scavenging|Müllsammeln; Soup Kitchens|Suppenküchen; Squats|Unterkünfte; Street Docs|Straßendocs", EXAMPLE),
    ("Street Rumors|Straßengerüchte", "Corporate Rumors|Konzerngerüchte; Magical Rumors|Magische Gerüchte; [District]|[Stadtteil]"),
    ("Street Magicians|Straßenmagier", "Adepts|Adepten; Shamans|Schamanen; Talismongers; [City]|[Stadt]"),
    ("Law Enforcement Tactics|Taktiken der Ordnungskräfte", "Knight Errant; Lone Star; Raids|Razzien; [Agency]|[Behörde]"),
    ("Patrol Routes|Streifenrouten", "Drones|Drohnen; Watcher Spirits|Watcher; [District]|[Stadtteil]"),
    ("Border Patrol Tactics|Taktiken der Grenzpatrouillen", "Drones|Drohnen; NAN; [Border]|[Grenze]"),
    ("Security Companies|Sicherheitsfirmen", "Hard Corps; Knight Errant; Lone Star; Seattle Sec Corps; [Company]|[Firma]", EXAMPLE),
    ("Ares Macrotechnology", "Ares Arms; AresSpace; Damien Knight; Seattle Operations|Geschäfte in Seattle", EXAMPLE),
    # The ten of 2075 and Spinrad Global, which joined them as NeoNET fell.
    ("Corporations|Konzerne", "Ares Macrotechnology; Aztechnology; Evo Corporation; Horizon Group; Mitsuhama Computer Technologies; NeoNET; Renraku Computer Systems; Saeder-Krupp Heavy Industries; Shiawase Corporation; Spinrad Global; Wuxing Incorporated"),
    ("UCAS Politics|Politik der UCAS", "Congressional|Kongress; Presidential|Präsident; [Lobby Group]|[Lobbygruppe]; [State]|[Bundesstaat]", EXAMPLE),
    ("Neo-Anarchists|Neo-Anarchisten", "Black Star; Manifestos|Manifeste; [Group]|[Gruppe]"),
    ("Policlubs", "Alamos 20,000; Humanis; Mothers of Metahumans; Ork Rights Committee; Sons of Sauron; TerraFirst!; [Policlub]"),
    ("Ghoul Communities|Ghulgemeinschaften", "Etiquette|Umgangsformen; Food Supply|Nahrungsbeschaffung; [City]|[Stadt]"),
    ("Urban Critters|Critter der Großstadt", "Devil Rats|Teufelsratten; Ghouls|Ghule; Technocritters|Technocritter; [Critter]"),
    ("Magic Threats|Magische Bedrohungen", "Insect Spirits|Insektengeister; Shedim; Toxics|Toxische", COMMON),
    ("Vices|Laster", "BTLs; Drugs|Drogen; Gambling|Glücksspiel", COMMON),
)

kind("academic", RULE,
    # The Sixth World
    ("Magical Theory|Magietheorie", "Conjuring|Beschwören; Enchanting|Verzaubern; Spell Design|Spruchentwicklung; Astral Space|Astralraum"),
    ("Magical Traditions|Magische Traditionen", "Black Magic|Schwarze Magie; Chaos Magic|Chaosmagie; Hermeticism|Hermetik; Shamanism|Schamanismus; [Tradition]"),
    ("Magic Groups|Magische Gruppen", "Atlantean Foundation; Black Lodge|Schwarze Loge; Illuminates of the New Dawn; [Group]|[Gruppe]", COMMON),
    ("Metaplanes|Metaebenen", "Astral Quests|Astralqueste; Elemental Planes|Elementarebenen; [Metaplane]|[Metaebene]"),
    ("Aetherology|Ätherologie", "Background Counts|Hintergrundstrahlung; Mana Storms|Manastürme; Maya Cloud|Maya-Wolke; Watergate Rift|Watergate-Riss"),
    ("Alchera|Alcherae", "Predicting Manifestations|Vorhersage von Manifestationen; [Site]|[Ort]"),
    ("Mana Lines and Places of Power|Manalinien und Kraftorte", "Brocken; Crater Lake; Externsteine; Mount Shasta; Stonehenge; [Site]|[Ort]"),
    ("Spirits|Geister", "Free Spirits|Freie Geister; Insect Spirits|Insektengeister; Nature Spirits|Naturgeister; [Spirit Type]|[Geisterart]"),
    ("Dragons|Drachen", "Dunkelzahn; Ghostwalker; Hestaby; Lofwyr; Feathered Serpents|Gefiederte Schlangen; [Dragon]|[Drache]", COMMON),
    ("Parazoology|Parazoologie", "Behavior|Verhalten; Infected|Infizierte; Powers|Kräfte; [Critter]", COMMON),
    ("Parabotany|Parabotanik", "Carnivorous|Fleischfressende; Medicinal|Heilpflanzen; Reagents|Reagenzien"),
    ("HMHVV Research|MMVV-Forschung", "Ghouls|Ghule; Strains|Stämme; Vampires|Vampire"),
    ("Fourth World Myths|Mythen der Vierten Welt", "Atlantis; Horrors|Schrecken; Immortals|Unsterbliche"),
    ("Awakened Archaeology|Erwachte Archäologie", "Artifacts|Artefakte; Pyramids|Pyramiden; [Site]|[Ort]"),
    ("Resonance Theory|Resonanztheorie", "Dissonance|Dissonanz; Resonance Realms|Resonanzräume; Sprites"),
    ("Artificial Intelligences|Künstliche Intelligenzen", "AI Rights|KI-Rechte; Deus; Megaera; [AI]|[KI]"),
    ("Metahuman Biology|Metamenschliche Biologie", "Changelings; Troll Physiology|Trollphysiologie; [Metatype]|[Metatyp]"),
    ("Cognitive Fragmentation Disorder (CFD)|Kognitives Fragmentierungssyndrom (KFS)", "Boston Outbreak|Ausbruch in Boston; Symptoms|Symptome; Treatment|Behandlung"),
    ("Orichalcum and Telesma|Orichalkum und Telesma", "Radicals|Radikale; Refining|Veredelung"),
    # History and politics
    ("History|Geschichte", "American|Amerika; Ancient|Antike; Asian|Asien; European|Europa; Medieval|Mittelalter; Modern|Moderne; [Nation]; [Era]|[Epoche]", EXAMPLE),
    ("Military History|Militärgeschichte", "Amazonian-Aztlan War|Krieg Amazonien–Aztlan; EuroWars|Eurokriege; World Wars|Weltkriege; [War]|[Krieg]"),
    ("History of the Awakening|Geschichte des Erwachens", "Goblinization|Goblinisierung; Great Ghost Dance|Großer Geistertanz; VITAS"),
    ("Matrix History|Geschichte der Matrix", "Crash 2.0; Crash of '29|Crash von '29; Early Deckers|Erste Decker"),
    ("History of Native American Nations|Geschichte der NAN", "Relocation Camps|Umsiedlungslager; Sioux Nation|Sioux-Nation; Treaty of Denver|Vertrag von Denver; [Nation]"),
    ("Corporate History|Konzerngeschichte", "Corp Wars|Konzernkriege; Shiawase Decision|Shiawase-Urteil; [Corporation]|[Konzern]"),
    ("National Politics|Nationale Politik", "Intelligence Services|Geheimdienste; [Nation]; [Party]|[Partei]", COMMON),
    ("International Relations|Internationale Beziehungen", "Border Disputes|Grenzkonflikte; Extraterritoriality|Exterritorialität; [Nation]"),
    ("Tír Tairngire Society|Gesellschaft von Tír Tairngire", "Etiquette|Etikette; Nobility|Adel; Rinelle"),
    ("Tír na nÓg Society|Gesellschaft von Tír na nÓg", "Danaan Families|Danaan-Familien; Veil|Schleier; Paths|Pfade"),
    ("Politics of the Allied German States|Politik der ADL", "Berlin; Black Forest Troll Republic|Trollrepublik Schwarzwald; Pomorya; [State]|[Land]"),
    ("Magical Law|Magierecht", "Extraterritorial|Exterritorial; Licensing|Lizenzierung; Summoned Spirits|Beschworene Geister"),
    ("Law|Jura", "Civil|Zivilrecht; Corporate|Konzernrecht; Criminal|Strafrecht; International|Völkerrecht; [Nation]"),
    ("Corporate Court|Konzerngerichtshof", "Justices|Richter; Rulings|Urteile; Zurich-Orbital|Zürich-Orbital"),
    ("Anarchism|Anarchie", "Berlin; Communes|Kommunen; Theory|Theorie"),
    # Humanities
    ("Literature|Literatur", "Early Twentieth Century|Frühes 20. Jahrhundert; Japanese|Japanisch; Poetry|Lyrik; Science Fiction; [Author]|[Autor]", EXAMPLE),
    ("Art History|Kunstgeschichte", "Elven|Elfenkunst; Digital|Digitale Kunst; Forgeries|Fälschungen; Modern|Moderne"),
    ("Musicology|Musikwissenschaft", "Classical|Klassik; Folk|Volksmusik; [Instrument]"),
    ("Philosophy|Philosophie", "Eastern|Östliche; Ethics|Ethik; Logic|Logik; Transhumanism|Transhumanismus"),
    ("Religion", "Christianity|Christentum; Islam; Neo-Paganism|Neuheidentum; Shinto; [Religion]"),
    ("Linguistics|Linguistik", "Ancient Languages|Alte Sprachen; Metahuman Languages|Metamenschliche Sprachen; Slang"),
    ("Archaeology|Archäologie", "Egyptian|Ägypten; Maya; Pre-Awakening|Vor dem Erwachen; [Culture]|[Kultur]"),
    ("Anthropology|Anthropologie", "Cultural|Kulturen; Metahuman|Metamenschen; Tribal|Stämme"),
    ("Sociology|Soziologie", "Corporate Enclaves|Konzernenklaven; Metahumanity|Metamenschheit; SINless|SINlose"),
    ("Psychology|Psychologie", "Criminal|Kriminalpsychologie; Cyberpsychosis|Cyberpsychose; Manipulation|Beeinflussung; Simsense Addiction|Simsinnsucht"),
    ("Criminology|Kriminologie", "Gangs; Serial Offenders|Serientäter; Syndicates|Syndikate"),
    ("Economics|Wirtschaftswissenschaften", "Macro-Economics|Volkswirtschaft; Micro-Economics|Betriebswirtschaft; Nuyen Markets|Nuyenmärkte", EXAMPLE),
    # Sciences
    ("Biology|Biologie", "Anatomy|Anatomie; Microbiology|Mikrobiologie; Parazoology|Parazoologie; Physiology|Physiologie", EXAMPLE),
    ("Zoology|Zoologie", "Birds|Vögel; Insects|Insekten; Mammals|Säugetiere; Marine|Meerestiere"),
    ("Botany|Botanik", "Crops|Nutzpflanzen; Forests|Wälder; Toxins|Pflanzengifte"),
    ("Genetics|Genetik", "Bioware; Cloning|Klonen; Genetech|Gentech; Metahuman Genes|Metamenschliche Gene"),
    ("Chemistry|Chemie", "Industrial Chemicals|Industriechemikalien; Inorganic|Anorganische; Organic|Organische; Pharmaceuticals|Pharmazeutika", EXAMPLE),
    ("Physics|Physik", "Astrophysics|Astrophysik; Ballistics|Ballistik; Nuclear|Kernphysik"),
    ("Mathematics|Mathematik", "Cryptography|Kryptografie; Probability|Wahrscheinlichkeit; Statistics|Statistik"),
    ("Geology|Geologie", "Minerals|Mineralien; Oil and Gas|Öl und Gas; Volcanoes|Vulkane"),
    ("Geography|Geographie", "Arctic|Arktis; Caribbean|Karibik; Toxic Zones|Giftzonen; [Region]"),
    ("Ecology|Ökologie", "Oceans|Ozeane; Pollution|Umweltverschmutzung; Restoration|Renaturierung"),
    ("Astronomy|Astronomie", "Halley's Comet|Halleyscher Komet; Mars; Orbital Habitats|Orbitalhabitate"),
    ("Medicine|Medizin", "Awakened Diseases|Erwachte Krankheiten; Neurology|Neurologie; Surgery|Chirurgie; Toxicology|Toxikologie"),
    ("Matrix Design|Matrixdesign", "Host Architecture|Hostarchitektur; Protocols|Protokolle; User Interfaces|Benutzeroberflächen"),
)

kind("professional", RULE,
    # Security and law
    ("Security Procedures|Sicherheitsprozeduren", "Corporate|Konzerne; Matrix; Prisons|Gefängnisse; Private|Privat"),
    ("Security Design|Sicherheitsdesign", "Alarm Systems|Alarmanlagen; Magical|Magisch; Matrix; Physical|Physisch"),
    ("Corporate Security|Konzernsicherheit", "Red Samurai|Rote Samurai; Zero Zones|Nullzonen; [Corporation]|[Konzern]", COMMON),
    ("Magical Security|Magische Sicherheit", "Awakened Guards|Erwachte Wachen; Spirits|Geister; Wards|Hüter"),
    ("Matrix Security|Matrixsicherheit", "Grid Overwatch Division; Hosts; Intrusion Countermeasures|ICs; Security Spiders|Sicherheitsspinnen"),
    ("Police Procedures|Polizeiprozeduren", "Aztechnology; Knight Errant; Lone Star; [Agency]|[Behörde]", EXAMPLE),
    ("Forensics|Forensik", "Ballistics|Ballistik; DNA|DNS; Matrix; Ritual Links|Rituelle Verbindungen"),
    ("Bodyguarding|Personenschutz", "Celebrities|Prominente; Executives|Führungskräfte; Motorcades|Konvois"),
    ("Private Investigation|Privatermittlungen", "Missing Persons|Vermisste; Surveillance|Überwachung; [City]|[Stadt]"),
    ("Drone Security|Drohnensicherheit", "Aerial|Luft; Countermeasures|Gegenmaßnahmen; Patrol Patterns|Patrouillenmuster"),
    ("Hostage Negotiation|Geiselverhandlungen", "Corporate Policy|Konzernrichtlinien; Ransoms|Lösegeld"),
    ("Intelligence Tradecraft|Geheimdiensthandwerk", "Codes; Counterintelligence|Spionageabwehr; Dead Drops|Tote Briefkästen"),
    ("Customs Regulations|Zollvorschriften", "CAS; Seaports|Seehäfen; UCAS; [Nation]"),
    # Military
    ("Military|Militär", "Air Force|Luftwaffe; Army|Armee; Marines|Marineinfanterie; Navy|Marine; Special Forces|Spezialtruppen", EXAMPLE),
    ("Small Group Tactics|Kleingruppentaktik", "Ambushes|Hinterhalte; Astral Support|Astrale Unterstützung; Room Clearing|Häuserkampf"),
    ("Mercenary Companies|Söldnereinheiten", "10,000 Daggers; Free Marine Corps; Desert Wars|Wüstenkriege; [Company]|[Einheit]"),
    ("Military Vehicles|Militärfahrzeuge", "Aircraft|Luftfahrzeuge; Armor|Panzer; Naval|Marine"),
    ("Weapon Design|Waffendesign", "Blades|Klingen; Explosives|Sprengstoffe; Firearms|Feuerwaffen"),
    ("Bomb Disposal|Kampfmittelräumung", "Improvised Devices|Improvisierte Sprengsätze; Mines|Minen"),
    # Corporate world
    ("Business|Wirtschaft", "Digital Accountancy|Elektronische Buchführung; Distribution|Logistik; Finance|Finanzen; Manufacturing|Herstellende Industrie; Small Business|Kleinunternehmen", EXAMPLE),
    ("Corporate Culture|Konzernkultur", "Etiquette|Etikette; Wageslave Life|Leben als Lohnsklave; [Corporation]|[Konzern]"),
    ("Corporate Politics|Konzernpolitik", "Mergers|Fusionen; Succession Struggles|Nachfolgekämpfe; [Corporation]|[Konzern]", COMMON),
    ("Corporate Finance|Konzernfinanzen", "Audits|Buchprüfung; Corporate Scrip|Konzernscrip; Shell Companies|Briefkastenfirmen"),
    ("Corporate Logos|Konzernlogos", "Defunct Corporations|Untergegangene Konzerne; Subsidiaries|Tochterfirmen; [Corporation]|[Konzern]"),
    ("Research and Development|Forschung und Entwicklung", "Cyberware; Lab Procedures|Laborprozeduren; Prototypes|Prototypen; [Corporation]|[Konzern]"),
    ("Stock Market|Aktienmarkt", "Boston; Futures|Termingeschäfte; Insider Trading|Insiderhandel; Tokyo|Tokio; [Corporation]|[Konzern]"),
    ("Public Relations|Öffentlichkeitsarbeit", "Crisis Management|Krisenmanagement; Horizon Group; Social Media|Soziale Netzwerke"),
    ("Human Resources|Personalwesen", "Extraction Targets|Extraktionsziele; Loyalty Programs|Loyalitätsprogramme; Recruiting|Anwerbung"),
    ("Insurance|Versicherungen", "DocWagon Contracts|DocWagon-Verträge; Insurance Fraud|Versicherungsbetrug; Valuables|Wertgegenstände"),
    ("Shipping and Logistics|Transport und Logistik", "Air Freight|Luftfracht; Container Ports|Containerhäfen; Rail|Schiene; Tracking|Sendungsverfolgung"),
    ("Real Estate|Immobilien", "Arcologies|Arkologien; Barrens; Commercial|Gewerbe"),
    ("Retail Operations|Einzelhandel", "Loss Prevention|Diebstahlschutz; McHugh's; Stuffer Shack; [Chain]|[Kette]"),
    ("Advertising|Werbung", "AR Billboards|AR-Werbetafeln; Subliminals|Unterschwelliges; [Brand]|[Marke]"),
    ("Government Procedures|Behördenabläufe", "Permits|Genehmigungen; SIN Registration|SIN-Registrierung; Taxes|Steuern; [Nation]"),
    ("Politics|Politik", "Campaigns|Wahlkampf; Lobbying|Lobbyarbeit; Seattle; [City]|[Stadt]"),
    # Media
    ("Journalism|Journalismus", "Investigative|Investigativ; Pirate Broadcasts|Piratensender; War Reporting|Kriegsberichte"),
    ("Trideo Production|Trideoproduktion", "News|Nachrichten; Special Effects|Spezialeffekte; [Studio]"),
    ("Simsense Production|Simsinnproduktion", "BTL Conversion|BTL-Umwandlung; Editing|Schnitt; Emotive Tracks|Emotionsspuren"),
    ("Music Industry|Musikindustrie", "Talent Scouting|Talentsuche; Touring|Tourneen; [Label]"),
    # Trades
    ("Architecture|Architektur", "Arcologies|Arkologien; Commercial|Bürobauten; Residential|Wohnhäuser", EXAMPLE),
    ("Engineering|Technik", "Chemical|Chemische Industrie; Civil|Bauwesen; Electrical|Elektrotechnik; Mechanical|Maschinenbau; Nuclear|Nukleartechnik", EXAMPLE),
    ("Construction|Bauwesen", "Demolition|Abriss; High-Rises|Hochhäuser; Tunnels|Tunnel"),
    ("Operating Systems|Betriebssysteme", "Commlinks|Kommlinks; Cyberdecks; Vehicles|Fahrzeuge"),
    ("Drones|Drohnen", "Ares Macrotechnology; Mitsuhama Computer Technologies; Renraku Computer Systems; Steel Lynx; [Manufacturer]|[Hersteller]"),
    ("Power Grids|Stromnetze", "Fusion; Solar; Sprawl Infrastructure|Sprawl-Infrastruktur"),
    ("Medical Practice|Arztpraxis", "Billing|Abrechnung; DocWagon; Pharmacy|Pharmazie; Triage"),
    ("Augmentation Clinics|Bodytech-Kliniken", "Betaware; Deltaware; [Clinic]|[Klinik]"),
    ("Talismongering|Handel mit magischen Gütern", "Foci|Foki; Reagents|Reagenzien; Telesma"),
    ("Paranormal Animal Handling|Haltung von Paratieren", "Barghests; Critter Trafficking|Critterhandel; [Critter]"),
    ("Farming|Landwirtschaft", "Hydroponics|Hydrokultur; Soy|Soja; Urban|Urbane Landwirtschaft"),
    ("Fishing Industry|Fischerei", "Krill Farms|Krillfarmen; Trawlers|Trawler"),
    ("Mining|Bergbau", "Deep Sea|Tiefsee; Reagents|Reagenzien; Safety|Sicherheit"),
    ("Seafaring|Seefahrt", "Navigation; Pirates|Piraten; [Port]|[Hafen]"),
    ("Aviation|Luftfahrt", "Air Traffic Control|Flugsicherung; Suborbitals|Suborbitalflüge; Zeppelins|Zeppeline"),
    ("Trucking|Fernverkehr", "Convoys|Konvois; Road Trains|Lastzüge; [Route]"),
    ("Space Operations|Raumfahrt", "Orbital Habitats|Orbitalhabitate; Zero Gravity|Schwerelosigkeit; Zurich-Orbital|Zürich-Orbital"),
    ("Waste Disposal|Entsorgung", "Recycling; Toxic Waste|Giftmüll"),
    ("Hospitality|Gastgewerbe", "Coffin Hotels|Sarghotels; Kitchens|Küchen; Luxury Hotels|Luxushotels"),
    ("Funeral Services|Bestattungswesen", "Cremation|Einäscherung; Record Keeping|Sterberegister"),
    ("Teaching|Lehrberuf", "Corporate Schools|Konzernschulen; Thaumaturgy|Thaumaturgie"),
)

kind("interest", RULE,
    # Sports
    ("Sports|Sport", "Baseball; Basketball; Football; Hockey|Eishockey; MMA|Mixed Martial Arts; Soccer|Fußball; [Team]", EXAMPLE),
    ("Urban Brawl|Stadtkrieg", "[Player]|[Spieler]; [Season]|[Saison]; [Team]"),
    ("Combat Biking|Combatbiking", "Texas Rattlers; [Player]|[Spieler]; [Team]"),
    ("Desert Wars|Wüstenkriege", "Betting|Wetten; [Season]|[Saison]; [Team]"),
    ("Miracle Shooter", "[League]|[Liga]; [Player]|[Spieler]"),
    ("Court Ball|Ōllamaliztli", "Mesoamerican Origins|Mesoamerikanische Ursprünge; [Player]|[Spieler]; [Team]"),
    ("Martial Arts Legends|Kampfsportlegenden", "[Fighter]|[Kämpfer]; [Style]|[Stil]"),
    ("Street Racing|Straßenrennen", "Tuning; [City]|[Stadt]; [Driver]|[Fahrer]"),
    ("Drone Racing|Drohnenrennen", "Tuning; [Drone Model]|[Drohnenmodell]; [Pilot]"),
    ("Professional Wrestling|Profi-Wrestling", "Troll League|Trollliga; [Wrestler]"),
    # Music
    ("Club Music|Clubmusik", "Astral Rock; Electron Wave; Goblin Rock; Powernoize; Rockabilly; Sinthcore; WizPunk", EXAMPLE),
    ("Orxploitation", "CrimeTime; Orxanne; [Artist]|[Künstler]"),
    ("Elven Folk|Elfenfolk", "Deirdre; [Artist]|[Künstler]; [Instrument]"),
    ("Classic Rock", "Concrete Dreams; Maria Mercurial; [Band]"),
    ("Underground Concerts|Untergrundkonzerte", "[Band]; [Venue]|[Veranstaltungsort]"),
    ("Vinyl Records|Schallplatten", "Jazz; Twentieth Century|20. Jahrhundert; [Artist]|[Künstler]"),
    # Trideo, Matrix, games
    ("Matrix Games|Matrixspiele", "Dawn of Atlantis III; Dragon Storm; Grand Larceny; Killing Floor; Shadowrun Online; [Game]|[Spiel]", EXAMPLE),
    ("Popular Trideo Shows|Beliebte Trideoserien", "Cree & Dido; Neil the Ork Barbarian; Toxic Hunter; Water Margin; [Show]|[Serie]"),
    ("Simsense Stars|Simsinnstars", "Horizon Contracts|Horizon-Verträge; [Star]; [Studio]"),
    ("Vintage Simsense|Historisches Simsinn", "Early Chips|Frühe Chips; [Star]"),
    ("Flatvid Classics|Flachfilmklassiker", "Horror; Noir; Samurai; Westerns|Western; [Director]|[Regisseur]"),
    ("Anime and Manga|Anime und Manga", "Mecha; Magical Girls; [Series]|[Serie]"),
    ("Pirate Trideo|Piratentrideo", "KSAF; [Station]|[Sender]"),
    ("Matrix Memes|Matrix-Memes", "Viral Hoaxes|Virale Scherze; [Meme]"),
    ("Shadow Host Lore|Legenden der Schattenhosts", "Denver Nexus|Denver-Nexus; JackPoint; Shadowland"),
    ("Famous Hacks|Berühmte Hacks", "Crash 2.0; FastJack; [Hacker]"),
    ("Retro Computers|Retrocomputer", "Early Cyberdecks|Frühe Cyberdecks; Fuchi Industrial Electronics; Game Consoles|Spielkonsolen"),
    ("Tabletop Games|Gesellschaftsspiele", "Chess|Schach; Go; Mahjong; Roleplaying Games|Rollenspiele; [Game]|[Spiel]"),
    ("Gambling Card Games|Glücksspiel mit Karten", "Blackjack; Cheating|Falschspielen; Poker"),
    # Food, drink and vices
    ("Street Drugs|Straßendrogen", "BTLs; Cram; Deepweed; Novacoke; Tempo", EXAMPLE),
    ("Elven Wine|Elfenwein", "Forged Vintages|Gefälschte Jahrgänge; Tír Tairngire; [Vineyard]|[Weingut]"),
    ("Soykaf Blends|Soykafsorten", "Real Coffee|Echter Kaffee; [Brand]|[Marke]"),
    ("Beer|Bier", "Homebrew|Selbstgebrautes; Dwarven Breweries|Zwergenbrauereien; [Brewery]|[Brauerei]"),
    ("Fine Spirits|Edle Spirituosen", "Sake; Vodka|Wodka; Whiskey|Whisky"),
    ("Cocktails", "Synthahol; [Bar or Club]|[Bar oder Club]"),
    ("Tobacco|Tabak", "Cigars|Zigarren; Ritual Tobacco|Ritualtabak"),
    ("Street Food|Straßenküche", "Noodle Stands|Nudelstände; Soy Dishes|Sojagerichte; [City]|[Stadt]"),
    ("Real Food Cooking|Kochen mit echten Zutaten", "Baking|Backen; French|Französisch; Japanese|Japanisch; [Cuisine]|[Landesküche]"),
    ("Troll Cuisine|Trollküche", "Barbecue|Grillen; Feasts|Gelage"),
    # Style and arts
    ("Fashion|Modeszene", "Harajuku; London; New York; Paris; [Designer]", EXAMPLE),
    ("Armored Fashion|Gepanzerte Mode", "Couture; Discreet Armor|Unauffällige Panzerung"),
    ("Tattoos|Tätowierungen", "Gang Marks|Gangzeichen; Nanotattoos; Yakuza Irezumi|Yakuza-Irezumi; [Artist]|[Künstler]"),
    ("Graffiti", "AR Tags|AR-Tags; Political|Politisch; [Artist]|[Künstler]"),
    ("Dance|Tanz", "Ballroom|Gesellschaftstanz; Breakdancing|Breakdance; Tribal|Stammestänze"),
    ("Poetry|Lyrik", "Haiku; Ork Slam|Ork-Slam; Sperethiel Verse|Sperethiel-Verse; [Poet]|[Dichter]"),
    ("Theater", "Improvisation; Kabuki; Shakespeare; [Playwright]|[Dramatiker]"),
    ("Romance Novels|Liebesromane", "Corporate Affairs|Konzernaffären; Vampires|Vampire; [Author]|[Autor]"),
    ("Celebrity Gossip|Promiklatsch", "Elven Nobility|Elfenadel; Runner Legends|Runnerlegenden; [Celebrity]|[Prominenter]"),
    # Collecting and tinkering
    ("Vintage Firearms|Historische Schusswaffen", "Revolvers|Revolver; World Wars|Weltkriege; [Manufacturer]|[Hersteller]"),
    ("Historical Swords|Historische Schwerter", "European|Europäische; Katana; Restoration|Restaurierung"),
    ("Classic Cars|Oldtimer", "Combustion Engines|Verbrennungsmotoren; Muscle Cars; [Make]|[Marke]"),
    ("Motorcycles|Motorräder", "Choppers|Chopper; Harley-Davidson; Yamaha Rapier; [Make]|[Marke]"),
    ("Model Building|Modellbau", "Drones|Drohnen; Ships|Schiffe; Trains|Eisenbahnen"),
    ("Twentieth Century Trivia|Wissenswertes aus dem 20. Jahrhundert", "Advertising|Werbung; Pop Culture|Popkultur; Politics|Politik"),
    ("Paper Books|Papierbücher", "First Editions|Erstausgaben; Occult|Okkultes; [Author]|[Autor]"),
    ("Corporate Memorabilia|Konzern-Sammlerstücke", "Fuchi Industrial Electronics; [Corporation]|[Konzern]"),
    # Outdoors
    ("Wilderness Survival|Überleben in der Wildnis", "Arctic|Arktis; Desert|Wüste; Forest|Wald; [Region]", COMMON),
    ("Dragon Spotting|Drachenbeobachtung", "Feathered Serpents|Gefiederte Schlangen; [Dragon]|[Drache]; [Region]"),
    ("Critter Watching|Critterbeobachtung", "Birds|Vögel; Sasquatches; [Critter]"),
    ("Hunting|Jagd", "Paranormal Game|Parawild; [Region]; [Quarry]|[Beutetier]"),
    ("Pets|Haustiere", "Awakened|Erwachte; Cats|Katzen; Dogs|Hunde; [Breed]|[Rasse]"),
    ("Rooftop Gardening|Dachgärtnern", "Awakened Herbs|Erwachte Kräuter; Vegetables|Gemüse"),
    ("Parkour", "Urban Brawl Parkour|Stadtkrieg-Parkour; [City]|[Stadt]"),
    # Oddities
    ("Conspiracy Theories|Verschwörungstheorien", "Corporate Court|Konzerngerichtshof; Dunkelzahn's Death|Dunkelzahns Tod; Immortal Elves|Unsterbliche Elfen; [Theory]|[Theorie]"),
    ("Urban Legends|Großstadtlegenden", "Haunted Hosts|Spukhosts; Sewers|Kanalisation; [City]|[Stadt]; [Legend]|[Legende]"),
    ("Ghost Stories|Geistergeschichten", "Haunted Places|Spukorte; Shedim; [City]|[Stadt]"),
    ("Fortune Telling|Wahrsagerei", "Astrology|Astrologie; I Ching|I Ging; Tarot"),
    ("True Crime|Wahre Verbrechen", "Heists|Raubüberfälle; Unsolved Cases|Ungelöste Fälle; [Case]|[Fall]"),
    ("Failed Cyberware|Gescheiterte Cyberware", "Recalls and Lawsuits|Rückrufe und Prozesse; [Manufacturer]|[Hersteller]"),
)

# The lingos (Core p.150, GRW p.151) are specializations of the languages they come from.
SPOKEN = "Read/Write|Lesen und Schreiben; Speak|Sprechen"
CORP = "; Corp|Kon; Milspec; Street|Straßensprache"
def language(names, more=""):
    return (names, SPOKEN + (";" + more if more else ""))

kind("language", LANGUAGE,
    language("English|Englisch", "Cityspeak|Seattle Speak; Creole|Kreolisch; 'l33tspeak|l33tspeak; Orbital" + CORP),
    language("Japanese|Japanisch", "Cityspeak|Seattle Speak" + CORP),
    language("Mandarin", CORP), language("Cantonese|Kantonesisch", "Street|Straßensprache"),
    language("Spanish|Spanisch", CORP), language("Aztlaner Spanish|Aztlaner Spanisch", CORP),
    language("German|Deutsch", CORP), language("French|Französisch", "Creole|Kreolisch" + CORP),
    language("Russian|Russisch", CORP), language("Italian|Italienisch", "Street|Straßensprache"),
    # Metahuman and others
    language("Sperethiel", "Tír na nÓg Dialect|Dialekt von Tír na nÓg; Tír Tairngire Dialect|Dialekt von Tír Tairngire"),
    language("Or'zet"),
    ("Dragonspeak|Drachensprache", ""), ("Sasquatch", ""), ("Naga", ""),
    # Native American Nations
    language("Lakota"), language("Dakota"), language("Diné|Diné (Navajo)"), language("Cherokee"), language("Cree"),
    language("Salish"), language("Nahuatl"), language("Mayan|Maya"), language("Quechua"), language("Inuktitut"),
    # The rest of the world
    *map(language, ["Arabic|Arabisch", "Hebrew|Hebräisch", "Turkish|Türkisch", "Farsi", "Hindi", "Urdu", "Bengali|Bengalisch",
        "Korean|Koreanisch", "Vietnamese|Vietnamesisch", "Thai|Thailändisch", "Tagalog", "Indonesian|Indonesisch",
        "Portuguese|Portugiesisch", "Dutch|Niederländisch", "Danish|Dänisch", "Norwegian|Norwegisch", "Swedish|Schwedisch",
        "Finnish|Finnisch", "Polish|Polnisch", "Czech|Tschechisch", "Hungarian|Ungarisch", "Romanian|Rumänisch",
        "Greek|Griechisch", "Ukrainian|Ukrainisch", "Serbo-Croatian|Serbokroatisch", "Albanian|Albanisch", "Romani",
        "Irish Gaelic|Irisch-Gälisch", "Welsh|Walisisch", "Swahili|Suaheli", "Yoruba", "Zulu", "Amharic|Amharisch",
        "Haitian Creole|Haitianisches Kreol", "Sign Language|Gebärdensprache"]),
    ("Latin|Latein", "Hermetic Texts|Hermetische Texte; Liturgy|Liturgie"),
    ("Ancient Greek|Altgriechisch", "Philosophical Texts|Philosophische Texte"),
    ("Sanskrit", "Religious Texts|Religiöse Texte"),
    ("Ancient Egyptian|Altägyptisch", "Hieroglyphs|Hieroglyphen"),
)

def slug(s):
    plain = unicodedata.normalize("NFKD", s).encode("ascii", "ignore").decode()
    return re.sub(r"[^a-z0-9]+", "-", plain.lower().replace("'", "")).strip("-")

def both(s):
    en, _, de = s.partition("|")
    return en, de or en

entries = [(slug(both(n)[0]), k, both(n), [(slug(both(s)[0]), both(s)) for s in specs], page) for k, n, specs, page in E]

head = """# Knowledge skills and languages to choose from; any other is allowed too (Core p.147, GRW p.148).
# A character's are free text: where a requirement names one, the name has to match one in
# `lang/*/knowledge-skills.toml`. `specializations`: usual ones, any other is allowed too;
# one named in brackets, such as "[Team]", asks for the team instead. `answers`: the open one
# of other skills that the specializations of this skill are the usual answers to.
"""
write("data/knowledge-skills.toml", head + "".join(
    f"\n[[knowledge-skill]]\nid = {q('knowledge-skill/' + id)}\nkind = {q(k)}\n"
    + (f"specializations = [{', '.join(q(s) for s, _ in specs)}]\n" if specs else "")
    + (f"answers = {q(ANSWERS[id])}\n" if id in ANSWERS else "")
    for id, k, _, specs, _ in entries))
for i, (lang, book, other) in enumerate([("en", "sr5", "fa"), ("de", "sr5-de", "vk")]):
    tables = []
    for id, _, names, specs, page in entries:
        where = (other, REQUIRED[id][i]) if id in REQUIRED else (book, page[i])
        table = f"[{q('knowledge-skill/' + id)}]\nname = {q(names[i])}\nsource = {{ book = {q('book/' + where[0])}, page = {where[1]} }}\n"
        if specs:
            table += f"\n[{q('knowledge-skill/' + id)}.specializations]\n" + "".join(f"{s} = {q(name[i])}\n" for s, name in specs)
        tables.append(table)
    write(f"data/lang/{lang}/knowledge-skills.toml", "\n".join(tables))
