//! Fighting units that cover the constructors at work away from the base, and the extractors there that no gun tower covers
//! (`SENTRIES`): a unit that waits for the next wave does it for nothing. A part of the army.
//!
//! Nothing is kept of it: at each pass the units that are near such a constructor and have nothing to do are told off
//! to it anew, the nearest first, so that the same ones stay with it while it works there and go with it when it goes
//! on. They are units that wait at home for the next wave, and leave with it like the rest. A constructor counts them as
//! cover (`plan::danger`): it works on under fire that they can answer, and leaves when they cannot.

use crate::army::{self, World};
use crate::game::{Cell, Player, Unit};
use crate::knob::knob;
use crate::plan;
use crate::{sight, terrain};

/// The fighting units that go with one constructor (0: none do), and with all of a player's.
const EACH: usize = knob!("ESCORTS", 2) as usize;
const MOST: usize = 8;
const ALL: usize = knob!("ESCORTS_MOST", 3) as usize;
/// The extractors with a unit each, for Dan and for the others, and how near one a gun tower covers it, in cells.
const SENTRIES: usize = knob!("SENTRIES", 2) as usize;
const DAN_SENTRIES: usize = knob!("DAN_SENTRIES", 3) as usize;
const COVERED: i32 = 14;
/// How far from the constructor they may be, in cells.
const NEAR: i32 = knob!("ESCORT_NEAR", 40) as i32;
/// They stay within this many cells of it.
const BY: i32 = 6;
/// An enemy this near the constructor is gone for, and followed no farther from it than `LEASH`.
const THREAT: i32 = 20;
const LEASH: i32 = 28;

fn distance(a: Cell, b: Cell) -> i32 {
    (a.x - b.x).abs().max((a.y - b.y).abs())
}

/// Who goes with whom in this pass.
pub struct Escorts {
    pairs: [Option<(Unit, Unit)>; MOST],
}

/// Tells off the units of `idle`, which are free for it, to the constructors away from the base.
pub fn assign<I: Iterator<Item = Unit>>(slot: u32, world: &World, idle: impl Fn() -> I) -> Escorts {
    let mut found = Escorts { pairs: [None; MOST] };
    let mut count = 0;
    let most = ALL.min(MOST);
    if EACH == 0 {
        return found;
    }
    for constructor in Player::of_slot(slot).units().filter(|&u| plan::works_afield(u, world.home)) {
        for _ in 0..EACH {
            if count >= most {
                return found;
            }
            let at = constructor.cell();
            let fits = |u: &Unit| !u.def().flies() && distance(u.cell(), at) <= NEAR && found.with(*u).is_none() && terrain::joined(u.cell(), at);
            let Some(unit) = idle().filter(fits).min_by_key(|u| distance(u.cell(), at)) else { break };
            if let Some(pair) = found.pairs.get_mut(count) {
                *pair = Some((unit, constructor));
            }
            count += 1;
        }
    }
    // The bare extractors away from the base, the farthest out first: the cheapest unit that is near.
    let me = Player::of_slot(slot);
    let guns = |at: Cell| me.units().any(|u| plan::guard::is_gun(u.def()) && distance(u.cell(), at) <= COVERED);
    let bare = |u: &Unit| u.def().extracts_metal() && !u.unfinished() && distance(u.cell(), world.home) > plan::guard::BASE_OUT && !guns(u.cell());
    for _ in 0..crate::dan::or(DAN_SENTRIES, SENTRIES).min(MOST - count) {
        let kept = |e: Unit| found.pairs.iter().flatten().any(|&(_, by)| distance(by.cell(), e.cell()) <= COVERED);
        let Some(extractor) = me.units().filter(|u| bare(u) && !kept(*u)).max_by_key(|u| distance(u.cell(), world.home)) else { break };
        let at = extractor.cell();
        let fits = |u: &Unit| !u.def().flies() && distance(u.cell(), at) <= 2 * NEAR && found.with(*u).is_none() && terrain::joined(u.cell(), at);
        let Some(unit) = idle().filter(fits).min_by_key(|u| (distance(u.cell(), at) > BY, u.def().metal_cost() as i32)) else { break };
        if let Some(pair) = found.pairs.get_mut(count) {
            *pair = Some((unit, extractor));
        }
        count += 1;
    }
    found
}

impl Escorts {
    /// The constructor a unit goes with.
    pub fn with(&self, unit: Unit) -> Option<Unit> {
        self.pairs.iter().flatten().find(|(escort, _)| *escort == unit).map(|&(_, constructor)| constructor)
    }
}

/// What an escort does: goes for an enemy near its constructor, or else goes to it. One that an enemy led away from it, or
/// that is on its way somewhere else, is called back.
pub fn follow(slot: u32, unit: Unit, constructor: Unit) {
    let at = constructor.cell();
    let out = distance(unit.cell(), at);
    let going = unit.going_to();
    // By the constructor a unit may be on its way for good, to a cell that something stands on.
    if unit.free() || (going.is_some() && out <= BY) {
        let threat = |k: &sight::Known| k.def.mobile() && k.def.armed() && !k.def.flies() && !k.def.is_commander() && !k.unfinished && k.fresh() && distance(k.cell, at) <= THREAT;
        if let Some(enemy) = sight::enemy(slot).filter(threat).min_by_key(|k| distance(k.cell, at)) {
            army::strike(unit, enemy.unit);
        } else if out > BY {
            crate::game::order_move(unit, army::world_pos(at));
        }
    } else if going.map_or(out > LEASH, |to| distance(to, at) > 2 * BY) {
        crate::game::order_move(unit, army::world_pos(at));
    }
}

/// Whether an escort is on its way to its constructor, or by it, and not to an enemy near home: it is called back.
pub fn elsewhere(unit: Unit, intruder: Cell) -> bool {
    unit.going_to().is_some_and(|to| distance(to, intruder) > 2 * BY)
}
