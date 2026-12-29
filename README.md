# Dastardly Dan

A computer player with a personality for [btm](https://github.com/ozgb/btm), as a mod: dark purple, a crooked top hat on his commander, dug
in behind his towers and full of tricks, and out for whoever is doing best. What it does in play is in
[mod/README.md](mod/README.md).

There are two editions. `mod-0.5` stays as it is, built from commit b438e01, and has none of what is new since:

| Folder | Version | For | Who he plays |
| --- | --- | --- | --- |
| `mod-0.5` | 1.0.1 | btm 0.4.0 to 0.5.2 | the computer player that the setting `dan` names; AI Plus, which is in the mod, plays the others |
| `mod` | 2.5 | btm 0.5.4 and later | those that the match gives him; it goes with AI Plus 2 in one match |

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

## Since 2.4: the first minutes, and islands (2.5)

From the log of a person's match on AA NUG Squeeze, in which he sat between three allied people: he had one extractor for two and a half
minutes, a geothermal plant at five, two towers at seven, and nine Peewees took his base while his commander was 44 cells away. He shares what
AI Plus 2.4 does on islands (its README), and has these of his own, each behind a knob:

- **Two towers early** (`src/plan.rs`, `DAN_SOON`) come before the next extractor where an enemy that can walk to him started within 200 cells.
  Farther off they cost more than they save: 10 per cent of the metal of 14 minutes on Ring Atoll.
- **A tower that was begun is finished** (`src/danger.rs`). One scout car drove his builder from towers that were 71 and 86 per cent done, and
  they fell apart. Now it stays when it can finish in time (`DAN_TOWER_STAYS`), or somebody goes back (`DAN_TOWER_BACK`).
- **His commander fights small raids** (`src/fight.rs`, `src/plan.rs`): he comes home for one that he and the guns there can beat (`DAN_CALLED`),
  and walks up to raiders in his base when he would last 350 ticks under their fire (`DAN_STAND`).
- **No geothermal plant** (`src/vent.rs`) before 6 extractors and 3 towers. And two scout cars at a time, not six (`DAN_SCOUTS`).
- **On an island** the shipyard comes after five extractors, and the enemies' starts are enough to tell that ships reach them (`src/sea.rs`).

Measured on that map between three allied AI Plus, 14 minutes, four seeds, the figures of 2.4 and then those of 2.5 (metal, and what was destroyed and lost in metal):

| Seed | Metal made | Destroyed | Lost | His vehicle plant fell at |
| --- | --- | --- | --- | --- |
| 5 | 2,339, 3,975 | 3,319, 3,921 | 2,292, 1,651 | 6.2, 11.7 minutes |
| 12 | 4,230, 4,271 | 2,804, 2,592 | 3,434, 3,635 | 10.9, 12.9 |
| 31 | 4,222, 4,050 | 2,251, 3,220 | 2,490, 2,161 | 8.5, 12.6 |
| 77 | 4,396, 4,083 | 1,902, 3,664 | 2,850, 1,791 | 8.6, it stood |

On three of the four the first tower stands at five minutes and the second before eight; on seed 5 the first is there at nine.

On an island seat he had made 16,268 and 16,594 metal at 20 minutes on two seeds, and 8,063 and 8,160 before the shipyard came early. With the seats
changed he makes what 2.4 did on Ring Atoll, to within 2 per cent, and 6 per cent more on Town & Country in 10 minutes.
