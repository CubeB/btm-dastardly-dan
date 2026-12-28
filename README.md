# Dastardly Dan

A computer player with a personality for [btm](https://github.com/ozgb/btm), as a mod: dark purple, a crooked top hat on his commander, a
turtle that goes up to the second tier behind his towers and only ever goes for whoever is doing best. What it does in play is in
[mod/README.md](mod/README.md).

There are two editions, built from the same source:

| Folder | Version | For | Who he plays |
| --- | --- | --- | --- |
| `mod-0.5` | 1.0.1 | btm 0.4.0 to 0.5.2 | the computer player that the setting `dan` names; AI Plus, which is in the mod, plays the others |
| `mod` | 2.1 | a btm with [ozgb/btm#517](https://github.com/ozgb/btm/pull/517), in no release yet | those that the match gives him; it goes with AI Plus 2.0 in one match |

He is a second personality of [AI Plus](https://github.com/CubeB/btm-ai), and this repository starts from it, at its commit a0cdfed: how
that plays, how it is built and how it is measured is in [AI-PLUS.md](AI-PLUS.md).

| Where | What |
| --- | --- |
| `src/dan.rs` | who he is, whom he goes for, and his level. His other numbers are the `DAN_` ones beside those of AI Plus, each picked with `dan::or`, so a player who isn't Dan plays as AI Plus does |
| `src/route.rs` | what he attacks, by its worth, and the way there past the guns he knows of |
| `mod/hats.lua` | which players he plays, written to the end of the mod's store; and the hat: worn, taken off, flown and aimed |
| `mod/colour.lua` | the dark purple, a client script |
| `mod/talk.lua` | what he says in the chat and when: picked by the match script, alike on every computer, and put behind what the AI keeps in the store |
| `mod/chat.lua` | writes that on the screen, and answers people, a client script |
| `hat/build.py` | makes the hat's model, script and unit files: `python hat/build.py`. It reads nothing of the game |

Build both with `BTM=PATH sh build.sh` and `BTM=PATH sh build.sh mod-0.5` (see AI-PLUS.md), and play them with

    btm-playtest --game DIR --mod-dir mod-0.5
    btm-playtest --game DIR --mod-dir mod-0.5 --mod-setting "1:dan=Player 3" --mod-setting "1:others=The game's own"
    btm-playtest --game DIR --mod-dir mod --scenario FILE      # with a line `player1.computer 1 hard` in FILE
