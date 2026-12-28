"""Makes the files of Dan's decoy buildings in ../mod: for each a unit and its script, and their lines in mod.json.

    python decoys/build.py

A decoy looks like a building of the game, by the name of its model, and costs a fraction of it, falls at once, and gives next
to nothing. Nothing of the game's own files is read or copied: the numbers are the decoys' own.
"""
import re
import struct
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "hat"))
import build as hat  # noqa: E402  (its instructions of a unit's script)

MOD = HERE.parent / "mod"

# By the end of the unit's name: the end of the name of what it looks like, what the player reads, its class, what it costs in metal
# and energy, the work it takes, its health, and the energy it gives.
KINDS = {
    "LAB": ("LAB", "Kbot Lab", "Produces Kbots", "PLANT", 60, 300, 900, 400, 0),
    "AVP": ("AVP", "Adv. Vehicle Plant", "Produces Vehicles", "PLANT", 110, 500, 1500, 500, 0),
    "SOL": ("SOLAR", "Solar Collector", "Produces Energy", "ENERGY", 25, 100, 400, 100, 2),
    "LLT": ("LLT", "Light Laser Tower", "Light Laser Tower", "FORT", 30, 150, 500, 150, 0),
    "FUS": ("FUS", "Fusion Reactor", "Produces Energy", "ENERGY", 140, 700, 2000, 500, 8),
}
FOOT = {"ARMLAB": (6, 6), "CORLAB": (6, 6), "ARMAVP": (6, 6), "CORAVP": (8, 6), "ARMSOLAR": (5, 5), "CORSOLAR": (5, 5),
        "ARMLLT": (2, 2), "CORLLT": (2, 2), "ARMFUS": (5, 4), "CORFUS": (5, 5)}
# What a unit is called differently on the other side.
NAMES = {"ARMDNLLT": "L.L.T.", "CORDNFUS": "Fusion Power Plant"}
FIRST = 9873


def script():
    """A building that does nothing: made, and fallen apart."""
    h = hat
    scripts = {
        "Create": [h.PUSH, 0, h.RETURN],
        "SweetSpot": [h.LOCAL, h.PUSH, 0, h.SET_ARG, 0, h.PUSH, 0, h.RETURN],
        "Killed": [h.LOCAL, h.LOCAL, h.PUSH, 1, h.SET_ARG, 1, h.PUSH, h.SHATTER, h.EXPLODE, 0, h.PUSH, 0, h.RETURN],
    }
    names, words, starts = ["base"], [], []
    for code in scripts.values():
        starts.append(len(words))
        words += code
    code_at = 44
    starts_at = code_at + 4 * len(words)
    names_at = starts_at + 4 * len(starts)
    pieces_at = names_at + 4 * len(scripts)
    text_at = pieces_at + 4 * len(names)
    text, places = bytearray(), []
    for n in (*scripts, *names):
        places.append(text_at + len(text))
        text += n.encode() + b"\0"
    head = (4, len(scripts), len(names), len(words), 0, 0, starts_at, names_at, pieces_at, code_at, text_at)
    return struct.pack(f"<{11 + len(words) + len(starts) + len(places)}I", *head, *words, *starts, *places) + bytes(text)


def unit(side, end, number):
    like, name, text, kind, metal, energy, work, health, gives = KINDS[end]
    own = f"{side}DN{end}"
    wide, deep = FOOT[side + like]
    keys = {
        "UnitName": own, "Version": 1, "Side": "CORE" if side == "COR" else side, "Objectname": side + like, "Designation": "DD", "Name": NAMES.get(own, name), "Description": text,
        # The game takes no unit without exactly this text (specs/presentation-battle.md of btm, 4.C.3).
        "Copyright": "Copyright 1997 Humongous Entertainment. All rights reserved.",
        "UnitNumber": number, "Category": f"{'CORE' if side == 'COR' else side} {kind} NOWEAPON NOTAIR NOTSUB", "TEDClass": kind,
        "FootprintX": wide, "FootprintZ": deep, "YardMap": "o", "MaxSlope": 10, "MaxWaterDepth": 0, "BMcode": 0, "ThreeD": 1, "ZBuffer": 1, "Scale": 1,
        "BuildCostMetal": metal, "BuildCostEnergy": energy, "BuildTime": work, "MaxDamage": health, "SightDistance": 120, "RadarDistance": 0,
        "canmove": 0, "canstop": 0, "canattack": 0, "Builder": 0, "EnergyMake": gives, "EnergyUse": 0,
        "ExplodeAs": "SMALL_BUILDINGEX", "SelfDestructAs": "SMALL_BUILDING",
    }
    return own.lower(), ("[UNITINFO]\n\t{\n" + "".join(f"\t{k}={v};\n" for k, v in keys.items()) + "\t}\n").encode("ascii")


def main():
    lines, number, cob = [], FIRST, script()
    for side in ("ARM", "COR"):
        for end in KINDS:
            low, text = unit(side, end, number)
            number += 1
            for path, data in ((f"units/{low}.fbi", text), (f"scripts/{low}.cob", cob)):
                (MOD / path).write_bytes(data)
                lines.append(f'    {{"kind": "data", "path": "{path}", "digest": "{"0" * 64}"}}')
    manifest = MOD / "mod.json"
    text = manifest.read_text(encoding="utf-8")
    # The lines of an earlier run go first.
    text = re.sub(r',\n    \{"kind": "data", "path": "(?:units|scripts)/(?:arm|cor)dn(?!hat)[^\n]*?\}(?=,?\n)', "", text)
    text = re.sub(r'(cordnhat\.cob", "digest": "[0-9a-f]*"\})', lambda m: m[1] + "".join(",\n" + line for line in lines), text)
    manifest.write_text(text, encoding="utf-8", newline="\n")
    print(f"{len(lines)} files; pack.py writes their digests")


main()
