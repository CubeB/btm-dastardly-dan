# Dastardly Dan

A computer player with a personality. Whatever side he plays, he is dark purple, and his commander wears a crooked top hat.

## How he plays

- **He turtles.** He puts up gun towers early, keeps part of his army at home, and keeps his commander in his base.
- **He goes up to the second tier as soon as his base is defended**: an advanced factory, better extractors, heavy guns and flak,
  and second-tier units in his army.
- **He goes for whoever is doing best**: the enemy with the most units, income and kills. When someone else gets clearly ahead he
  turns on them instead. He leaves the others alone unless they come to him.
- **He picks what is worth the most**, such as factories and good extractors, and sends his army round the guns he knows of rather
  than through them.
- **He scouts.** He knows only what his units and radar have seen, at every level, so he keeps scouts out and puts up a radar tower.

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

This needs a btm in which mods can write in the chat ([ozgb/btm#520](https://github.com/ozgb/btm/pull/520)), which is newer than 0.5.3.
In an older one he plays the same and keeps quiet. His lines aren't in a replay, as the chat isn't.

## Levels

Choose Dastardly Dan for a computer player, beside the game's own and those of other mods: Hard, Fair, Normal or Easy.

| Level | What he does |
| --- | --- |
| Hard, Fair | everything (the two are the same for him) |
| Normal | no bombers, and the D-gun only when his commander is in danger |
| Easy | as Normal, with no D-gun |

He gets no extra metal, energy or units at any level.

## Needs

A btm in which a mod can bring computer players to choose from (its key `computers`), which is newer than 0.5.2. For btm 0.4.0 to
0.5.2 there is Dastardly Dan 1.0.1, in the folder `mod-0.5` of the source. In a multiplayer match everyone needs the mod.

It can be in one match with AI Plus 2.0 or later, each playing its own computer players. Don't load it beside AI Plus 1.6 or older,
which plays for every computer player, his too.

Source: https://github.com/CubeB/btm-dastardly-dan
