# Dastardly Dan

A computer player with a personality. Whatever side he plays, he is dark purple, and his commander wears a crooked top hat.

## How he plays

- **He digs in, and strikes out from there.** Gun towers go up on every side of his base, first where an enemy or something dear is.
  A closed row of dragon's teeth goes up right in front of them, when he has metal and energy to spare, and first where one was lost.
- **He goes for whoever is doing best**, and picks what is worth the most, round the guns he knows of rather than through them. When
  he has sent nobody out for a while he goes for anyone he is strong enough for.
- **He likes odd units.** Each of his waves is made of another sort: climbers and units that stun, a swarm of quick ones, those that
  swim, those that shoot from far away. Walking bombs creep up on what is dear to you, and units that can raise the dead do it with the
  wrecks round his base.
- **He holds his ground early.** Where an enemy starts near him two gun towers go up in his first minutes, a tower that was begun gets
  finished, and his commander comes home to fight a small raid himself.
- **On an island he goes to sea.** A shipyard comes early, and construction ships and aircraft claim the deposits under and across the water.
- **He attacks together.** A wave waits until its units are there before it goes in, nobody follows it one by one, and where a wave was
  lost the next has to be clearly stronger. His tanks no longer drive into your towers by themselves.
- **He raids.** After the first minutes a party of three or more goes for whatever nobody guards, and what is left of it comes home.
- **He scouts.** He knows only what his units and radar have seen, at every level.
- **He rolls.** With Factory Roulette 0.10.2 to 0.12.1 in the match he plays by its rules, and builds only what is in his slots.
- **He goes up to the second tier** once his base is defended.
- **He takes what lies about.** His builders take houses, cars and wrecks apart for their metal. Where there are few deposits he lives on that.
- **He makes do with the land he has.** When it is full he builds closer together, clears trees, and puts tidal generators, metal makers
  and shipyards on the water. Where there are few deposits he makes metal from energy, early and with up to 16 metal makers. Guns that
  reach far answer ships off his coast.

## His tricks

| Trick | What limits it |
| --- | --- |
| **His raiders go cloaked** | at most five cheap units, for a minute, and then not for a minute and a half. It costs him energy each second, and ends for all of them once one is near an armed enemy or has its target in reach |
| **His construction units capture**, as commanders do | only what can't shoot and nothing guards, two at once, and it takes twice as long as a commander takes |
| **False bases** | a factory, solar collectors, towers and a fusion reactor that only look like it. They cost a fraction, fall at once and give next to nothing |
| **Decoy commanders**, hat and all | up to three, one at a time. They cost him 150 metal and 1,000 energy each and do a third of the damage |
| **A second base** | from the eighth minute on, when he can afford one. When the first is about to fall, an air transport flies his commander there, and home again when it is quiet. Shoot it down and he has a problem |

## The hat

The hat is a unit. When an enemy hits his commander it flies off his head, circles him and shoots at the enemies near him, with the
laser of a Light Laser Tower and as fast as one. Once nobody has hit him for six seconds and no armed enemy is near, it goes back on.

You can shoot it down. He gets a new one 45 seconds later. It mends while he wears it, and it dies with him. His decoy commanders wear
one too.

It works with [Veterans](https://github.com/HectorBailey/btm-veterans): the hat earns ranks for its kills, and then hits harder and
faster as a Light Laser Tower of its rank does. A new hat starts again with none.

## The chat

He talks in the chat, and answers when you write his name, or a short "hi" or "gg", to everyone. He says one thing a minute at the most,
and nothing twice in a match. He never sees what you write to your allies, to your enemies or to one player.

This needs btm 0.5.4 or later, in which mods can write in the chat ([ozgb/btm#520](https://github.com/ozgb/btm/pull/520)).
In an older one he plays the same and keeps quiet. His lines aren't in a replay, as the chat isn't.

### Answers of his own

With a btm that lets mods ask a language model, he can make up his answers to what people write to him. It is off unless the host turns it on, in the host's btm
settings (`llm` and `llm_key`): only the host's computer asks, with the host's key, and everyone reads the answer. What people write to him then goes to that service.
Without it, or when no answer comes, he uses the lines he has.

## Levels

Choose Dastardly Dan for a computer player, beside the game's own and those of other mods: Hard, Fair, Normal or Easy.

| Level | What he does |
| --- | --- |
| Hard, Fair | everything (the two are the same for him) |
| Normal | no bombers, and the D-gun only when his commander is in danger |
| Easy | as Normal, with no D-gun |

At any level he gets no extra metal or energy. What he makes cheaper than others do is in the table of his tricks: the false bases and the
decoy commanders.

## Needs

btm 0.5.4 or later, in which a mod can name the players of its AI (the key `player` in `computers`), and btm-lobby 0.4.5 or later,
which reads that key. For btm 0.5.3 there is Dastardly Dan 2.2, and for btm 0.4.0 to 0.5.2 1.0.1, in the folder `mod-0.5` of the source.
In a multiplayer match everyone needs the mod.

It can be in one match with AI Plus 2.0 or later, each playing its own computer players. Don't load it beside AI Plus 1.6 or older,
which plays for every computer player, his too.

Source: https://github.com/CubeB/btm-dastardly-dan
