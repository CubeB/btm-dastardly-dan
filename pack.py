#!/usr/bin/env python3
"""Writes into a mod folder's mod.json what follows from its module: its digest, and the imports it has.

    python3 pack.py FOLDER     build.sh runs it; the manifest is mod/mod.json, and another folder gets a copy
                               mod-0.5, the edition for btm 0.4 and 0.5, has its own manifest and README.md, and gets the scripts and
                               models of mod, but for the chat's, which needs a later btm
"""
import hashlib
import json
import os
import pathlib
import re
import shutil
import sys

HERE = pathlib.Path(__file__).resolve().parent
MODULE = "ai_plus.wasm"


def imports(module):
    """The names a module imports from the group `hooks`."""
    at = 8

    def number():
        nonlocal at
        value = shift = 0
        while True:
            byte = module[at]
            at += 1
            value |= (byte & 0x7F) << shift
            shift += 7
            if byte < 0x80:
                return value

    def text():
        nonlocal at
        size = number()
        at += size
        return module[at - size:at].decode()

    while at < len(module):
        section, size = module[at], 0
        at += 1
        size = number()
        end = at + size
        if section != 2:
            at = end
            continue
        names = []
        for _ in range(number()):
            group, name, kind = text(), text(), module[at]
            at += 1
            if kind == 0:  # a function: its type
                number()
            elif kind == 3:  # a global: its type and whether it is mutable
                at += 2
            else:  # a memory or a table: its limits
                at += kind == 1
                if number() & 1:
                    number()
                number()
            if group == "hooks":
                names.append(name)
        return sorted(names)
    return []


# The most of the window that the module's data may take (`DATA` in src/keep.rs): the rest is its stack.
DATA = 17408 if os.environ.get("KNOB_LOG_ALL", "0") != "0" else 14592  # more in a test build with the match log


def data_size(module):
    """The bytes of the module's data, from its first section, `dylink.0`."""
    at = 8
    assert module[at] == 0 and module[at + 3:at + 11] == b"dylink.0" and module[at + 11] == 1, "not a relocatable module"
    size = shift = 0
    for byte in module[at + 13:]:
        size |= (byte & 0x7F) << shift
        shift += 7
        if byte < 0x80:
            return size


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    folder = pathlib.Path(sys.argv[1])
    source = HERE / "mod" / "mod.json"
    if sys.argv[1] == "mod-0.5":
        source = folder / "mod.json"
        for path in (HERE / "mod").rglob("*"):
            to = folder / path.relative_to(HERE / "mod")
            if path.is_file() and path.name not in ("mod.json", "README.md", MODULE, "talk.lua", "chat.lua"):
                to.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(path, to)
    manifest = folder / "mod.json"
    text = source.read_text(encoding="utf-8")
    module = (folder / MODULE).read_bytes()
    # btm-lobby takes a mod only with the digest of every file.
    files = 0

    def digest(found):
        nonlocal files
        files += 1
        return f'{found[1]}, "digest": "{hashlib.sha256((folder / found[2]).read_bytes()).hexdigest()}"'

    text = re.sub(r'("(?:name|path)": "([^"]*)"), "digest": "[0-9a-f]*"', digest, text)
    text, lists = re.subn(r'"imports": \[[^\]]*\]', '"imports": ' + json.dumps(imports(module)), text)
    if files != len(json.loads(text)["parts"]) or lists != 1:
        sys.exit("mod.json has no digest for every part, or no single list of imports")
    if data_size(module) > DATA:
        sys.exit(f"the module's data takes {data_size(module)} bytes of the {DATA} it may")
    if os.environ.get("KNOB_LOG_ALL", "0") != "0" and '"log_frame"' not in text:  # the match log's hooks, in a test build, as AI Plus has them
        extra = [{"hook": "GameFrame", "part": MODULE, "export": "log_frame", "filter": {"subjects": list(range(1, 30, 3))}}]
        extra += [{"hook": h, "part": MODULE, "export": e} for h, e in (
            ("UnitCreated", "log_unit_created"), ("UnitFinished", "log_unit_finished"), ("UnitDestroyed", "log_unit_destroyed"),
            ("PlayerDefeated", "log_player_defeated"), ("MatchEnded", "log_match_ended"))]
        text, hooks = re.subn(r'"hooks": \[', lambda m: m[0] + "".join("\n    " + json.dumps(e) + "," for e in extra), text, count=1)
        if hooks != 1:
            sys.exit("mod.json has no hooks")
    json.loads(text)
    manifest.write_text(text, encoding="utf-8", newline="\n")
    print(f"{folder / MODULE}: {len(module)} bytes, {data_size(module)} of data")


main()
