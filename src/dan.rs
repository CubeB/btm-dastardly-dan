//! Dastardly Dan: a second personality of the same computer player, for the players that the match gives him, or that the setting
//! `dan` names in a btm that has no such thing (`mod-0.5`).
//!
//! Dan digs in, and strikes out from there. He builds more gun towers than the others, on every side of his base, and builds them
//! sooner, and keeps more of his army at home. After the first minutes his scouts are a raiding party, that goes for whatever
//! nobody guards. His waves are clearly stronger than what they go for, each of another sort of odd unit (`wiles`), and they go,
//! with his bombers and his ships, for one enemy: the one that is doing best in the match (`choose`), or while that one is too
//! strong for him for whoever is not. He defends himself against all of them.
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

/// The units he keeps out as scouts (`raid::pass`), until this second of the match, and as raiders from then on; and whether he knows of his enemies only what those and the rest have seen,
/// whatever the level.
const SCOUTS: usize = knob!("DAN_SCOUTS", 2) as usize;
const RAIDERS: usize = knob!("DAN_RAIDERS", 4) as usize;
const RAIDS_FROM: u32 = knob!("DAN_RAIDS_FROM", 330) as u32;
const FOG: bool = knob!("DAN_FOG", 1) != 0.0;

/// Whether his party still only looks.
pub fn scouting() -> bool {
    on() && game::ticks() < 30 * RAIDS_FROM
}

/// Nobody: a player's number is below 10.
const NOBODY: u32 = u32::MAX;

#[derive(Clone, Copy)]
struct Pass {
    /// Dan plays the player of this pass.
    on: bool,
    /// Whom he goes for.
    prey: u32,
    /// He goes for anyone (`wiles::restless`).
    restless: bool,
}

static mut PASS: Pass = Pass { on: false, prey: NOBODY, restless: false };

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
    unsafe { PASS = Pass { on, prey: NOBODY, restless: false } }
}

/// Dan's number for something, or everyone else's.
pub fn or<T>(dan: T, other: T) -> T {
    if pass().on { dan } else { other }
}

pub fn on() -> bool {
    pass().on
}

/// Whether the player of the pass goes for an enemy: Dan for the one that does best only, unless that one has been too strong for
/// him for a while, and any other for all.
pub fn hunts(slot: u32) -> bool {
    let pass = pass();
    !pass.on || pass.restless || pass.prey == slot
}

/// Looks who does best, before all else of the pass.
pub fn look(slot: u32, memory: &mut Memory) {
    if !pass().on {
        return;
    }
    memory.prey = choose(slot, memory.prey.wrapping_sub(1)).map_or(0, |p| p + 1);
    // SAFETY: as `pass`.
    unsafe {
        PASS.prey = memory.prey.wrapping_sub(1);
        PASS.restless = crate::wiles::restless(slot, game::ticks());
    }
    let leads = memory.prey != 0 && standing(Player::of_slot(slot)) > BETTER * standing(Player::of_slot(memory.prey - 1));
    keep::tell(slot, 0, memory.prey as u8);
    keep::tell(slot, 2, leads as u8);
}

/// His army sets out.
pub fn leaves(slot: u32) {
    crate::wiles::wave_left(slot, game::ticks());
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

/// The match's level as Dan plays it: his raiders only scout at first, he knows no more than he has seen, his commander doesn't walk up to an
/// enemy to fire its D-gun, he has more gun towers, some on Easy too, and goes for a commander only with a large wave.
pub fn level(level: Level) -> Level {
    Level {
        fog: level.fog || FOG,
        raid: if game::ticks() < 30 * RAIDS_FROM { SCOUTS } else { RAIDERS },
        dgun: level.dgun.min(2),
        towers: if level.towers == 0 { 3 } else { knob!("DAN_TOWERS", 12) as u32 },
        strike: level.strike.max(knob!("DAN_STRIKE", 9) as u32),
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
