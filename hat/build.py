"""Makes the files of Dan's hat in ../mod: a unit for each side, its model and its script.

    python hat/build.py

Nothing of the game's own files is read or copied: the hat is made here, its band takes the player's colour by the name of
the game's own texture, and its laser is the game's own Light Laser Tower's, by name.
"""
import math
import struct
from pathlib import Path

import numpy as np

MOD = Path(__file__).resolve().parent.parent / "mod"

# ---- the looks: change these and build again

# The greys are numbers in the game's palette, from nearly black up. The hat's band has the player's colour, by the game's own
# textures for it.
BLACK, COAL, SOOT, SHINE = 95, 94, 93, 92
TEAM, TEAM_LIGHT = "colorsmd", "colorslt"

# The top hat, in the model's units: a commander is about 40 high. Angles are in degrees, and lean to the commander's left.
HAT = {
    "high": 27.0, "foot": 4.7, "top": 6.0,  # the crown: its height, and how far it is from its middle to its side at either end
    "brim": 8.6, "thick": 0.7, "curl": 1.6, "band": 4.2,
    "lean": -9, "crook": 30, "crook_at": 0.5,  # it leans one way, and from this part of its height on the other way
    "folds": ((-2.6, 1.0), (-1.3, 1.1), (0, 0.9), (1.3, 1.1), (2.6, 1.0)),  # around the bend: how far along, and how wide there
    "back": 5, "sides": 16, "neck": 3.1, "below": 2.0,  # the neck is what holds it on the head, under the brim
}


# Where the hat sits on each commander: from the middle of the piece that it is attached to (hats.lua names the piece).
SIDES = {
    "ARM": {"unit": "ARMDNHAT", "place": (0.0, 4.9, -0.3), "weapon": "ARM_LIGHTLASER", "number": 9871},
    "CORE": {"unit": "CORDNHAT", "place": (0.0, 11.7, -0.2), "weapon": "CORE_LIGHTLASER", "number": 9872},
}


class Shape:
    """Points and faces to put on a piece of a commander's model. The model looks to -z, and its right is at -x."""

    def __init__(self):
        self.points, self.faces = [], []

    def face(self, corners, inside, paint):
        """A face that is seen from the side away from `inside`: the game draws a face from one side only."""
        p = np.array(corners, float)
        out = np.cross(p[1] - p[0], p[2] - p[0])
        if out @ (p.mean(axis=0) - inside) < 0:
            p, out = p[::-1], -out
        self.points += [tuple(q) for q in p]
        n = len(self.points)
        self.faces.append((list(range(n - len(p), n)), paint(out / np.linalg.norm(out)) if callable(paint) else paint))


def black(out):
    """Black, with some shine where the light falls, so that its shape can be seen."""
    lit = out @ np.array((-0.45, 0.8, -0.4))
    return SHINE if lit > 0.88 else SOOT if lit > 0.6 else COAL if lit > 0 else BLACK


def top_hat(place):
    n, back = HAT["sides"], math.radians(HAT["back"])
    tip = np.array(((1, 0, 0), (0, math.cos(back), -math.sin(back)), (0, math.sin(back), math.cos(back))))
    bend, lean, crook = HAT["high"] * HAT["crook_at"], HAT["lean"], HAT["crook"]
    first, last = HAT["folds"][0][0], HAT["folds"][-1][0]

    def aside(along):
        """How far the crown leans at a place along it."""
        return math.radians(lean + (crook - lean) * min(1, max(0, (along - bend - first) / (last - first))))

    def middle(along):
        """The middle of the crown there: straight, then around the bend, then straight again."""
        steps = np.linspace(0, along, 200)
        way = np.array([(math.sin(aside(s)), math.cos(aside(s)), 0) for s in (steps[1:] + steps[:-1]) / 2])
        return tip @ (way.sum(axis=0) * along / 199) + place

    def ring(wide, along, curl=0.0):
        """The points around the crown; `curl` turns them up at the sides, as a top hat's brim is."""
        a, out = aside(along), []
        for i in range(n):
            turn = 2 * math.pi * (i + 0.5) / n
            x, y, z = wide * math.cos(turn), curl * math.cos(turn) ** 2, wide * math.sin(turn)
            out.append(middle(along) + tip @ np.array((x * math.cos(a) + y * math.sin(a), y * math.cos(a) - x * math.sin(a), z)))
        return out

    shape, thick, foot = Shape(), HAT["thick"], HAT["foot"]

    def wall(low, high, inside, paint):
        for k in range(n):
            m = (k + 1) % n
            shape.face([high[k], high[m], low[m], low[k]], inside, paint)

    wide = lambda along: foot + (HAT["top"] - foot) * along / HAT["high"]  # noqa: E731
    edge, over = ring(HAT["brim"], 0, HAT["curl"]), ring(HAT["brim"], thick, HAT["curl"])
    band = thick + HAT["band"]
    wall(ring(HAT["neck"], -HAT["below"]), ring(HAT["neck"], 0), middle(-1), black)
    wall(ring(HAT["neck"], 0), edge, middle(50), black)
    wall(edge, over, middle(0), black)
    wall(over, ring(foot, thick), middle(-50), black)
    wall(ring(foot, thick), ring(wide(band), band), middle(2), lambda out: TEAM_LIGHT if out[0] < -0.5 and out[2] < 0.3 else TEAM)
    rings = [(band, 1.0), *((bend + along, part) for along, part in HAT["folds"]), (HAT["high"], 1.0)]
    for (a, thin), (b, broad) in zip(rings, rings[1:]):
        wall(ring(wide(a) * thin, a), ring(wide(b) * broad, b), middle((a + b) / 2), black)
    shape.face(ring(HAT["top"], HAT["high"]), middle(bend), SHINE)
    return shape


def model(place):
    shape = top_hat(place)
    n = len(shape.points)
    x = z = HAT["brim"]
    base = {"name": "base", "parent": None, "offset": (0, 0, 0), "points": shape.points + [(x, place[1], z), (-x, place[1], z), (-x, place[1], -z), (x, place[1], -z)],
            # the first face is the one that the game draws the selection box from
            "faces": [([n, n + 1, n + 2, n + 3], None)] + shape.faces}
    # the laser comes from under the brim
    return [base, {"name": "flare", "parent": "base", "offset": (place[0], place[1] - 1.0, place[2]), "points": [(0.0, 0.0, 0.0)], "faces": []}]


def three_do(pieces):
    """Records of 52 bytes for the pieces, then what they point at (files/src/three_do.rs of btm)."""
    out, names = bytearray(52 * len(pieces)), {}

    def add(data):
        out.extend(bytes(-len(out) % 4))
        out.extend(data)
        return len(out) - len(data)

    def text(t):
        if t not in names:
            names[t] = add(t.encode() + b"\0")
        return names[t]

    def fixed(v):
        return struct.pack("<3i", *(round(c * 65536) for c in v))

    for i, p in enumerate(pieces):
        faces = b"".join(struct.pack("<8i", t if isinstance(t, int) else 0, len(c), 0, add(struct.pack(f"<{len(c)}H", *c)), text(t) if isinstance(t, str) else 0, 0, 0, 0) for c, t in p["faces"])
        points = add(b"".join(map(fixed, p["points"])))
        after = [k for k, q in enumerate(pieces) if k > i and p["parent"] and q["parent"] == p["parent"]]
        below = [k for k, q in enumerate(pieces) if q["parent"] == p["name"]]
        struct.pack_into("<4i", out, 52 * i, 1, len(p["points"]), len(p["faces"]), 0 if p["parent"] is None else -1)
        out[52 * i + 16 : 52 * i + 28] = fixed(p["offset"])
        struct.pack_into("<6i", out, 52 * i + 28, text(p["name"]), 0, points, add(faces) if faces else 0, 52 * after[0] if after else 0, 52 * below[0] if below else 0)
    return bytes(out)


# ---- the script (.cob), in the instructions of specs/scripts.md of btm

PUSH, ARG, SET_ARG, LOCAL, RETURN, START = 0x10021001, 0x10021002, 0x10023002, 0x10022000, 0x10065000, 0x10061000
GET, LESS, RANDOM, SLEEP, SMOKE, EXPLODE, JUMP, UNLESS = 0x10042000, 0x10051000, 0x10041000, 0x10013000, 0x1000F000, 0x10071000, 0x10064000, 0x10066000
SHATTER, FALL, SMOKING, NO_HEAT = 1, 4, 8, 32


def script(names):
    """What the game asks the unit for by name."""
    piece = names.index
    answer = lambda n: [LOCAL, PUSH, piece(n), SET_ARG, 0, PUSH, 0, RETURN]  # noqa: E731
    scripts = {
        "Create": [PUSH, 0, RETURN],
        "AimPrimary": [LOCAL, LOCAL, PUSH, 1, RETURN],  # it can fire any way at once
        "FirePrimary": [PUSH, 0, RETURN],
        "QueryPrimary": answer("flare"),
        "AimFromPrimary": answer("flare"),
        "SweetSpot": answer("base"),
        "Killed": [LOCAL, LOCAL, PUSH, 1, SET_ARG, 1, PUSH, SHATTER | NO_HEAT, EXPLODE, piece("base"), PUSH, 0, RETURN],
    }
    words, starts = [], []
    for code in scripts.values():
        starts.append(len(words))
        labels, at = {}, len(words)
        for w in code:
            if isinstance(w, str) and w[0] == ":":
                labels[w[1:]] = at
            else:
                at += 1
        words += [labels[w[1:]] if isinstance(w, str) else w for w in code if not (isinstance(w, str) and w[0] == ":")]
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


# ---- the unit


def unit(side, s):
    keys = {
        "UnitName": s["unit"], "Version": 1, "Side": side, "Objectname": s["unit"], "Designation": "DD", "Name": "Dan's Top Hat", "Description": "Flying top hat",
        # The game takes no unit without exactly this text (specs/presentation-battle.md of btm, 4.C.3).
        "Copyright": "Copyright 1997 Humongous Entertainment. All rights reserved.",
        "UnitNumber": s["number"], "Category": f"{side} VTOL WEAPON NOTSUB", "TEDClass": "VTOL",
        "FootprintX": 1, "FootprintZ": 1, "MaxSlope": 255, "MaxWaterDepth": 255, "BMcode": 1, "ThreeD": 1, "ZBuffer": 1, "Scale": 1,
        "BuildCostMetal": 262, "BuildCostEnergy": 2546, "BuildTime": 4662, "MaxDamage": 750, "SightDistance": 300, "RadarDistance": 0,
        "Canfly": 1, "HoverAttack": 1, "SteeringMode": 1, "MaxVelocity": 6, "BrakeRate": 4, "Acceleration": 0.2, "TurnRate": 1000, "cruisealt": 60,
        "BankScale": 0, "ShootMe": 1, "canmove": 0, "canstop": 0, "canattack": 1, "Builder": 0,
        "DefaultMissionType": "VTOL_standby", "firestandorders": 1, "StandingFireOrder": 0, "mobilestandorders": 1, "StandingMoveOrder": 0,
        "EnergyMake": 0, "EnergyUse": 0, "Weapon1": s["weapon"], "ExplodeAs": "SMALL_UNITEX", "SelfDestructAs": "SMALL_UNIT",
    }
    return "[UNITINFO]\n\t{\n" + "".join(f"\t{k}={v};\n" for k, v in keys.items()) + "\t}\n"


def main():
    for side, s in SIDES.items():
        pieces, low = model(s["place"]), s["unit"].lower()
        files = {
            f"objects3d/{low}.3do": three_do(pieces),
            f"scripts/{low}.cob": script([p["name"] for p in pieces]),
            f"units/{low}.fbi": unit(side, s).encode("ascii"),
        }
        for path, data in files.items():
            (MOD / path).parent.mkdir(parents=True, exist_ok=True)
            (MOD / path).write_bytes(data)
            print(f"mod/{path}: {len(data)} bytes")


if __name__ == "__main__":
    main()
