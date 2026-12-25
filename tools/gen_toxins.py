# Toxins for gen_gear.py, a dose each: Core p.408-410 / GRW p.410-412.
# Both books print the same values.
from gen_common import q

R, F = "restricted", "forbidden"
DISORIENTATION, NAUSEA, PARALYSIS, TRUTH = "disorientation", "nausea", "paralysis", "truth-serum"

FEATURES = [
    (DISORIENTATION, ("Disorientation: -2 dice for 10 minutes", 409), ("Desorientierung: -2 Würfel für 10 Minuten", 410)),
    (NAUSEA, ("Nausea: no actions for 3 Combat Turns if more Power is left than Willpower; wound modifiers doubled for 10 minutes", 409),
     ("Übelkeit: 3 Kampfrunden handlungsunfähig, wenn mehr Kraft übrig ist als Willenskraft; Verletzungsmodifikatoren 10 Minuten lang verdoppelt", 410)),
    (PARALYSIS, ("Paralysis for 1 hour: no physical actions if more Power is left than Reaction, else -2 dice", 409),
     ("Lähmung für 1 Stunde: keine körperlichen Handlungen, wenn mehr Kraft übrig ist als Reaktion, sonst -2 Würfel", 410)),
    (TRUTH, ("Truth serum: after that, Willpower -3 for another hour, at least 1", 410),
     ("Wahrheitsserum: danach eine weitere Stunde Willenskraft -3, mindestens 1", 412)),
    *((f"inert-after-{n}", (f"Inert after {n} minute{'s' * (n > 1)} in air", 410),
       (f"Nach {n} Minute{'n' * (n > 1)} an der Luft wirkungslos", 412)) for n in (1, 2, 10)),
]

GAS = ("contact", "inhalation")

def doses(*vectors):
    """What holds a dose of a substance with one of the vectors."""
    return f"doses = [{', '.join(map(q, vectors))}]"

# DMSO carries anything through the skin; a patch is as good (ruling, user 2026-12-25).
ANY_DOSE = doses("contact", "ingestion", "inhalation", "injection")

def add(g, feature):
    for id, en, de, page, de_page, vectors, speed, penetration, power, damage, effects, avail, legality, cost in [
        ("cs-tear-gas", "CS/tear gas", "CS-/Tränengas", 409, 411, GAS, 1, 0, 8, "stun",
         [DISORIENTATION, NAUSEA, "inert-after-2"], 4, R, 20),
        ("gamma-scopolamine", "Gamma-scopolamine", "Gamma-Skopolamin", 410, 412, ["injection"], 0, 0, 12, None,
         [PARALYSIS, TRUTH], 14, F, 200),
        ("narcoject", "Narcoject", "Narcoject", 410, 412, ["injection"], 0, 0, 15, "stun", [], 8, R, 50),
        ("nausea-gas", "Nausea gas", "Brechreiz-Gas", 410, 411, ["inhalation"], 3, 0, 9, None,
         [DISORIENTATION, NAUSEA, "inert-after-2"], 6, R, 25),
        ("neuro-stun-viii", "Neuro-Stun VIII", "Neuro-Stun VIII", 410, 412, GAS, 1, 0, 15, "stun",
         [DISORIENTATION, "inert-after-10"], 12, R, 60),
        ("neuro-stun-ix", "Neuro-Stun IX", "Neuro-Stun IX", 410, 412, GAS, 1, 0, 15, "stun",
         [DISORIENTATION, "inert-after-1"], 13, R, 60),
        ("neuro-stun-x", "Neuro-Stun X", "Neuro-Stun X", 410, 412, GAS, 1, -2, 15, "stun",
         [DISORIENTATION, "inert-after-1"], 14, R, 100),
        ("pepper-punch", "Pepper punch", "Pepper Punch", 410, 412, GAS, 1, 0, 11, "stun", [NAUSEA], 0, None, 5),
        ("seven-7", "Seven-7", "Seven-7", 410, 412, GAS, 1, -2, 12, "physical",
         [DISORIENTATION, NAUSEA, "inert-after-10"], 20, F, 1000),
    ]:
        values = [f"power = {power}"]
        values += [f"penetration = {penetration}"] * bool(penetration) + [f"speed = {speed}"] * bool(speed)
        values += [f"damage = {q(damage)}"] if damage else []
        g(id, (en, page), (de, de_page), "toxins", cost, avail, legality,
          extra=[f"vectors = [{', '.join(map(q, vectors))}]", f"toxin = {{ {', '.join(values)} }}"]
          + ([feature(*effects)] if effects else []))
