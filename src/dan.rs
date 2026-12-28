//! Dastardly Dan: a second personality of the same computer player, for the players that the match gives him, or that the setting
//! `dan` names in a btm that has no such thing (`mod-0.5`).
//!
//! Dan turtles. He raids nobody, builds more gun towers than the others and builds them sooner, keeps more of his army at
//! home, and sends it out only as a large wave that is clearly stronger than what it goes for. And when he goes out, with his
//! army, his bombers or his ships, it is always for one enemy: the one that is doing best in the match (`choose`). He defends
//! himself against all of them.
//!
//! What he does otherwise than the others is a number at the place where theirs is, picked with `or`: with no Dan in the match
//! each is what it was. His hat and his colour are not the AI's: `mod/hats.lua` and `mod/colour.lua`. Who he is, the scripts say, in
//! the end of the store (`keep::DAN`, `mod/hats.lua`).

use crate::army;
use crate::game::{self, Player};
use crate::keep;
use crate::knob::knob;
use crate::level::Level;

/// The enemy that Dan goes for is changed when another's standing is this many times its own: of two that are about even, he
/// does not go now for the one and now for the other.
const BETTER: f32 = knob!("DAN_BETTER", 1.15);
/// What an enemy's standing is made of, in metal: what it has standing, its armed units once more, what it makes in this many
/// seconds, a share of the energy it makes, and so much for each unit it has destroyed.
const SECONDS: f32 = knob!("DAN_SECONDS", 120);
const ENERGY: f32 = knob!("DAN_ENERGY", 2);
const KILL: f32 = knob!("DAN_KILL", 15);

/// The units he keeps out as scouts (`raid::pass`), and whether he knows of his enemies only what those and the rest have seen,
/// whatever the level.
const SCOUTS: usize = knob!("DAN_SCOUTS", 2) as usize;
const FOG: bool = knob!("DAN_FOG", 1) != 0.0;

/// Nobody: a player's number is below 10.
const NOBODY: u32 = u32::MAX;

#[derive(Clone, Copy)]
struct Pass {
    /// Dan plays the player of this pass.
    on: bool,
    /// Whom he goes for.
    prey: u32,
}

static mut PASS: Pass = Pass { on: false, prey: NOBODY };

/// What is kept for a player: whom Dan goes for, as the player's number + 1.
#[derive(Clone, Copy)]
pub struct Memory {
    prey: u32,
}

pub const NO_MEMORY: Memory = Memory { prey: 0 };

fn pass() -> Pass {
    // SAFETY: the module runs on one thread; only `begin` and `look` write.
    unsafe { *(&raw const PASS) }
}

/// Whether Dan plays a player, by what the scripts say (`mod-0.5`).
pub fn plays(slot: u32) -> bool {
    keep::dan().players & (1 << slot) != 0
}

/// Begins the pass of a player, that Dan plays or not.
pub fn begin(on: bool) {
    // SAFETY: as `pass`.
    unsafe { PASS = Pass { on, prey: NOBODY } }
}

/// Dan's number for something, or everyone else's.
pub fn or<T>(dan: T, other: T) -> T {
    if pass().on { dan } else { other }
}

pub fn on() -> bool {
    pass().on
}

/// Whether the player of the pass goes for an enemy: Dan for the one that does best only, and any other for all.
pub fn hunts(slot: u32) -> bool {
    let pass = pass();
    !pass.on || pass.prey == slot
}

/// Looks who does best, before all else of the pass.
pub fn look(slot: u32, memory: &mut Memory) {
    if !pass().on {
        return;
    }
    memory.prey = choose(slot, memory.prey.wrapping_sub(1)).map_or(0, |p| p + 1);
    // SAFETY: as `pass`.
    unsafe { PASS.prey = memory.prey.wrapping_sub(1) }
    let leads = memory.prey != 0 && standing(Player::of_slot(slot)) > BETTER * standing(Player::of_slot(memory.prey - 1));
    keep::tell(slot, 0, memory.prey as u8);
    keep::tell(slot, 2, leads as u8);
}

/// His army sets out.
pub fn leaves(slot: u32) {
    if pass().on {
        keep::tell(slot, 1, keep::told(slot, 1).wrapping_add(1));
    }
}

/// The enemy that does best, `now` being the one that did: that one, while no other is clearly better.
fn choose(slot: u32, now: u32) -> Option<u32> {
    let me = Player::of_slot(slot);
    let enemy = |s: u32| s < 10 && s != slot && !me.allied_with(s) && Player::of_slot(s).live();
    let mut best: Option<(f32, u32)> = None;
    for s in (0..10).filter(|&s| enemy(s)) {
        let standing = standing(Player::of_slot(s)) * if s == now { BETTER } else { 1.0 };
        if best.is_none_or(|(b, _)| standing > b) {
            best = Some((standing, s));
        }
    }
    best.map(|(_, s)| s)
}

/// How well a player does. The whole of it is on the game's own scores or on the map, and Dan knows it at every level; where the
/// enemy's units are he knows as his level says.
fn standing(player: Player) -> f32 {
    let mut metal = 0.0;
    for unit in player.units().filter(|u| !u.unfinished()) {
        let worth = army::metal(unit.def());
        metal += if unit.def().armed() { 2.0 * worth } else { worth };
    }
    metal + SECONDS * player.metal_income() + ENERGY * player.energy_income() + KILL * player.kills() as f32
}

/// The match's level as Dan plays it: his raiders only scout, he knows no more than he has seen, his commander doesn't walk up to an
/// enemy to fire its D-gun, he has more gun towers, some on Easy too, and goes for a commander only with a large wave.
pub fn level(level: Level) -> Level {
    Level {
        fog: level.fog || FOG,
        raid: SCOUTS,
        dgun: level.dgun.min(2),
        towers: if level.towers == 0 { 3 } else { knob!("DAN_TOWERS", 12) as u32 },
        strike: level.strike.max(knob!("DAN_STRIKE", 14) as u32),
        ..level
    }
}

/// With `DAN_TRACE`, debug words of a pass: 3 whom Dan goes for (-1: nobody), 4 to 10 the way of his wave (`route::trace`), 11 how
/// many units it is, and whether it has gathered x 100.
pub fn trace(slot: u32, army: &army::Memory) {
    if pass().on && knob!("DAN_TRACE", 0) != 0.0 {
        game::mark(3, pass().prey as i32);
        army.trace_way(slot);
    }
}
