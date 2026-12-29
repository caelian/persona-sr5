# Generates data/contact-roles.toml and its en/de text files, sorted by id.
# Usage: python -I tools/gen_contact_roles.py .
import pathlib, re, sys
sys.path.insert(0, str(pathlib.Path(__file__).parent))
from gen_common import q, texts, write

# English|German, or one name for both. Most are contacts of the rulebooks and have the name they
# have there, in German the plain form where the book names a woman. Any other that suits the
# setting is as good, so none cites a book.
ROLES = """
Arms Dealer|Waffenhändler
Assassin|Profikiller
Bartender|Barkeeper
Beat Cop|Streifenpolizist
Black Market Dealer|Schwarzmarkthändler
Blogger
Bodyguard|Leibwächter
Bookie|Buchmacher
Border Patrol Agent|Grenzschützer
Bouncer|Rausschmeißer
Bounty Hunter|Kopfgeldjäger
BTL Dealer|BTL-Dealer
Chop Shop Mechanic|Kfz-Mechaniker
Church Pastor|Pastor
City Official|Stadtbeamter
Club Kid|Partygirl
Club Owner|Clubbesitzer
Coast Guard Captain|Captain der Küstenwache
Company Suit|Konzernagent
Con Fanatic|Supernerd
Corporate Administrator|Konzernassistent
Corporate Janitor|Konzernhausmeister
Corporate Mage|Konzernmagier
Corporate Security Contractor|Konzernsicherheitsanbieter
Corporate Wageslave|Lohnsklave
Coyote|Schmuggler
Crusading Reporter|Investigativjournalist
Cybernetic Technician|Cyberwaretechniker
Decker
Disavowed Spy|Ehemaliger Spion
Drone Dealer|Drohnenhändler
Fence|Hehler
Fixer|Schieber
Forger|Fälscher
Gambler|Glücksspieler
Gang Boss|Gangboss
Go-Ganger
Government Official|Bundesagent
Handler|Führungsoffizier
ID Manufacturer|SIN-Fälscher
Informant
International Courier|Internationaler Kurier
Junkyard Operator|Schrottplatzbesitzer
Knight Errant Dispatcher|Knight-Errant-Einsatzkoordinator
Lone Star Detective|Lone-Star-Kommissar
Mafia Capo|Mafia-Capo
Mafia Consigliere|Mafia-Consigliere
Mechanic|Mechaniker
Media Mogul|Medienbeauftragter
Media Producer|Medienproduzent
Mercenary NCO|Söldner-Unteroffizier
Metahuman Rights Activist|Metamenschenrechtsaktivist
Mr. Johnson
News Reporter|Reporter
Ork Underground Elder|Ältester des Ork-Untergrunds
Paramedic|Rettungssanitäter
Parazoologist|Parazoologe
Parole Officer|Bewährungshelfer
Pawn Broker|Pfandleiher
Pharmacy Tech|Pharmazeut
Pilot
Police Detective|Kriminalpolizist
Popular MeFeed Personality|MeFeed-Promi
Prison Guard|Gefängniswärter
Private Investigator|Privatdetektiv
Recicladore|Reciclador
Rent-a-Cop|Mietbulle
Retired Street Samurai|Ehemaliger Straßensamurai
Rigger
Rockstar
Safehouse Master|Herbergsvater
Screamsheet Editor|Schundblatt-Redakteur
Script Kiddie|Script-Kid
Sprawl Ganger|Sprawlganger
Squatter
Store Owner|Ladenbesitzer
Street Doc|Straßendoc
Street Hustler|Straßengauner
Street Kid|Straßenjunge
Street Mage|Straßenmagier
Street Performer|Straßenkünstler
Street Shaman|Straßenschamane
Street Vendor|Straßenhändler
Studio Musician|Studiomusiker
Talismonger|Taliskrämer
Tanamous Member|Organhändler
Target Range Operator|Schießstandbesitzer
Taxi Driver|Taxifahrer
Technomancer
TerraFirst! Activist|TerraFirst!-Aktivist
Ticket Scalper|Ticketverkäufer
Triad Member|Triadenmitglied
Tribal Leader|Stammesführer
Tribal Official|Stammesbeamter
Trid Pirate|Trideopirat
University Professor|Universitätsprofessor
Used Car Salesman|Gebrauchtwagenhändler
Wizgang Leader|Wizgang-Anführer
Yakuza Member|Yakuza-Mitglied
""".strip().splitlines()

def slug(s):
    return re.sub(r"[^a-z0-9]+", "-", s.lower()).strip("-")

R = sorted((slug(en), (en,), (de or en,)) for en, _, de in (role.partition("|") for role in ROLES))
# No name twice, as old files are read by it.
assert all(len(set(names)) == len(R) for names in zip(*R))

head = "# What a contact is. Suggestions: any other is allowed too.\n\n"
write("data/contact-roles.toml", head + "\n".join(f'[[contact-role]]\nid = {q("contact-role/" + r[0])}\n' for r in R))
write("data/lang/en/contact-roles.toml", texts(R, 1, kind="contact-role"))
write("data/lang/de/contact-roles.toml", texts(R, 2, kind="contact-role"))
print(len(R), "contact roles")
