# Dastardly Dan

A computer player with a personality for [btm](https://github.com/ozgb/btm), as a mod: dark purple, a crooked top hat on his commander, dug
in behind his towers and full of tricks, and out for whoever is doing best. What it does in play is in
[mod/README.md](mod/README.md).

There are two editions. `mod-0.5` stays as it is, built from commit b438e01, and has none of what is new since:

| Folder | Version | For | Who he plays |
| --- | --- | --- | --- |
| `mod-0.5` | 1.0.1 | btm 0.4.0 to 0.5.2 | the computer player that the setting `dan` names; AI Plus, which is in the mod, plays the others |
| `mod` | 2.4 | btm 0.5.4 and later | those that the match gives him; it goes with AI Plus 2 in one match |

He is a second personality of [AI Plus](https://github.com/CubeB/btm-ai), and this repository starts from it, at its commit a0cdfed: how
that plays, how it is built and how it is measured is in [AI-PLUS.md](AI-PLUS.md).

| Where | What |
| --- | --- |
| `src/dan.rs` | who he is, whom he goes for, and his level. His other numbers are the `DAN_` ones beside those of AI Plus, each picked with `dan::or`, so a player who isn't Dan plays as AI Plus does |
| `src/route.rs` | what he attacks, by its worth, and the way there past the guns he knows of |
| `src/wave.rs`, `src/raid.rs` | how his waves and raiders keep together: nobody goes in alone |
| `src/scrap.rs` | metal from houses, cars and wrecks, the same file as in AI Plus, whose README has the figures; so has it those for the dragon's teeth (`src/wall.rs`) |
| `src/wiles.rs` | his tricks: the odd units of his waves, the second base and the flight there, the raiders' cloak, what he captures, the false bases, the decoy commanders, and those who raise the dead |
| `mod/capture.lua` | how his construction units capture: the engine lets only commanders, so theirs is an order to reclaim that hurts nothing, and the script hands the unit over when the time is up. And the damage that the decoy commanders don't do |
| `decoys/build.py` | makes the buildings of the false bases: `python decoys/build.py`. They show the game's own models by name, and hold nothing of the game |
| `mod/hats.lua` | which players he plays, written to the end of the mod's store; and the hat: worn, taken off, flown and aimed |
| `mod/colour.lua` | the dark purple, a client script |
| `mod/talk.lua` | what he says in the chat and when: picked by the match script, alike on every computer, and put behind what the AI keeps in the store |
| `mod/chat.lua` | writes that on the screen, and answers people, a client script |
| `hat/build.py` | makes the hat's model, script and unit files: `python hat/build.py`. It reads nothing of the game |

Build `mod` with `BTM=PATH sh build.sh` (see AI-PLUS.md), and play them with

    btm-playtest --game DIR --mod-dir mod-0.5
    btm-playtest --game DIR --mod-dir mod-0.5 --mod-setting "1:dan=Player 3" --mod-setting "1:others=The game's own"
    btm-playtest --game DIR --mod-dir mod --scenario FILE      # with a line `player1.computer 1 hard` in FILE
