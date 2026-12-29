//! Wiles: what a player remembers of its misfortunes, and Dan's odd ways to fight.
//!
//! For every player:
//! - the places where it lost extractors (`lost_extractor`, `resting`): one lost there again and again is left alone for a
//!   while, and longer each time, instead of being built again under the same bombers;
//! - how its army is to grow with the match (`growth`).
//!
//! For Dan (`dan.rs`):
//! - `fancy`: each of his waves is made of another sort of unit, the kinds that nobody else builds before the others: those that
//!   stun, those that climb or swim to where no one looks for them, a swarm of quick ones, those that shoot from far away;
//! - `raise`: units that raise the dead do it with the wrecks round his base;
//! - `bombs`: walking bombs creep to what is dear to the enemy;
//! - `veil`: his raiding party goes cloaked for a while, for energy;
//! - `capture`: his builders take what stands unguarded near them, as his commander does (`mod/capture.lua`);
//! - `decoys`: he has bases that only look like bases, of buildings that cost little and give next to nothing (`decoys/build.py`);
//! - `doubles`: and units that look like his commander, one in a false base and one with his army;
//! - `flight`: he keeps a second base far from the first, and an aircraft that takes his commander there when the first is
//!   about to fall, and home again when it is quiet.
//!
//! Units are told by what they can do, never by their names, so that those of other mods are used alike.

use crate::army::{self, wave, World};
use crate::game::{self, Cell, Def, Player, Unit};
use crate::keep;
use crate::knob::knob;
use crate::{dan, sight, terrain};

/// A place where extractors were lost: where, how many, and until which second of the match none is built there.
#[derive(Clone, Copy)]
#[repr(C)]
struct Lost {
    at: (i16, i16),
    times: u16,
    until: u16,
}

const LOST: usize = 12;

/// What is kept for a player, in a record of its own (`keep::WILES`): all 0 when the match begins.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Kept {
    /// The unit shut in by its factory, and since when (`plan::shut_in`).
    pub shut: u32,
    pub shut_since: u32,
    /// When a wave last left, and how many have.
    left_at: u32,
    waves: u32,
    /// The second base, 0 with none, and when a place for one was last looked for.
    refuge: (i16, i16),
    looked: u32,
    /// The flight: what it is at (`STAY` and the rest), since when, and since when the first base has been quiet.
    stage: u32,
    stage_at: u32,
    quiet_at: u32,
    /// The false bases, 0 with none, when their places were last looked for, and when a piece of one was last begun.
    decoys: [(i16, i16); DECOYS],
    sought: u32,
    piece_at: u32,
    /// When the next double is there (0: none is paid for), and when the last one came or fell.
    double_due: u32,
    double_at: u32,
    /// Since when the raiding party goes cloaked (0: it does not), and when it may again.
    veil_from: u32,
    veil_rest: u32,
    spare: u32,
    lost: [Lost; LOST],
}

/// The commander is where it belongs; it waits for the aircraft; it flies; it is at the second base.
const STAY: u32 = 0;
const WAIT: u32 = 1;
const FLY: u32 = 2;
const AWAY: u32 = 3;
/// The bit of `stage` for a flight home.
const HOMEWARD: u32 = 4;

pub fn kept(slot: u32) -> Kept {
    keep::WILES.get(slot as usize % 10)
}

pub fn keep(slot: u32, kept: Kept) {
    keep::WILES.set(slot as usize % 10, kept);
}

fn distance(a: Cell, b: Cell) -> i32 {
    (a.x - b.x).abs().max((a.y - b.y).abs())
}

fn cell_of(at: (i16, i16)) -> Cell {
    Cell { x: at.0 as i32, y: at.1 as i32 }
}

/// The minutes of the match.
pub fn minutes() -> u32 {
    game::ticks() / 1800
}

/// So much more for every so many minutes of the match, to `most`.
pub fn growth(every: u32, most: u32) -> u32 {
    minutes().checked_div(every).unwrap_or(0).min(most)
}

// ---- Extractors ----

/// The seconds a deposit rests after the second extractor lost there, and twice as long after each other (0: it never does).
const REST: u32 = knob!("LOST_REST", 90) as u32;

/// An extractor is lost.
pub fn lost_extractor(slot: u32, at: Cell, now: u32) {
    let mut k = kept(slot);
    let same = k.lost.iter().position(|l| l.times > 0 && distance(cell_of(l.at), at) <= 3);
    let i = same.unwrap_or_else(|| (0..LOST).min_by_key(|&i| (k.lost[i].times, k.lost[i].until)).unwrap_or(0));
    let Some(lost) = k.lost.get_mut(i) else { return };
    if same.is_none() {
        *lost = Lost { at: (at.x as i16, at.y as i16), times: 0, until: 0 };
    }
    lost.times = lost.times.saturating_add(1);
    let rest = if lost.times < 2 { 0 } else { REST << (lost.times as u32 - 2).min(2) };
    lost.until = (now / 30 + rest).min(u16::MAX as u32) as u16;
    keep(slot, k);
}

/// Whether a deposit rests. The places are read once for a search (`resting_places`).
pub fn rests(places: &[Option<Cell>; LOST], at: Cell) -> bool {
    places.iter().flatten().any(|&l| distance(l, at) <= 3)
}

pub fn resting_places(slot: u32, now: u32) -> [Option<Cell>; LOST] {
    kept(slot).lost.map(|l| (l.times > 0 && (l.until as u32) > now / 30).then(|| cell_of(l.at)))
}

// ---- Waves ----

/// A wave sets out.
pub fn wave_left(slot: u32, now: u32) {
    let mut k = kept(slot);
    (k.left_at, k.waves) = (now, k.waves + 1);
    keep(slot, k);
}

/// After so many seconds with no wave out, Dan goes for whichever enemy he is strong enough for, and not for the best alone.
const RESTLESS: u32 = knob!("DAN_RESTLESS", 150) as u32;

pub fn restless(slot: u32, now: u32) -> bool {
    RESTLESS > 0 && now > 30 * 300 && now.wrapping_sub(kept(slot).left_at) >= 30 * RESTLESS
}

/// How much more than for its worth Dan wants a type: many times for the sort of unit his next wave is to be made of, and nothing
/// for more units that stun than a third of the army, as those kill nothing.
pub fn fancy(player: Player, def: Def) -> f32 {
    if !dan::on() {
        return 1.0;
    }
    // (Not the scout cars: ten of them were half his army, and killed nothing.)
    let quick = def.speed() >= 2.0 && def.metal_cost() <= 200.0 && def.metal_cost() >= knob!("DAN_QUICK_LEAST", 60);
    let climbs = def.max_slope() >= 40;
    let swims = def.max_water_depth() >= 100;
    let far = def.steady_range() >= 600;
    let match_of_wave = match (kept(player.slot()).waves + player.slot()) % 4 {
        0 => climbs || def.stuns(),
        1 => quick,
        2 => swims,
        _ => far,
    };
    let odd = if match_of_wave { knob!("DAN_FANCY", 4) } else if def.stuns() || climbs || swims { 1.5 } else { 1.0 };
    if def.stuns() {
        let (mut stun, mut all) = (0, 0);
        for unit in player.units().filter(|u| army::is_fighter(u.def())) {
            all += 1;
            stun += unit.def().stuns() as u32;
        }
        // What stuns is worth much where others kill what it holds fast.
        return if 3 * stun <= all { 4.0 * odd } else { 0.0 };
    }
    odd
}

/// The least a type is worth, as a share of the best its factory makes, for Dan to make it all the same.
pub const FANCY_LEAST: f32 = 0.2;

/// The walking bombs and the raisers Dan keeps, and the army he has before them.
const BOMBS: u32 = knob!("DAN_BOMBS", 3) as u32;
const RAISERS: u32 = knob!("DAN_RAISERS", 2) as u32;
const SPECIAL_AFTER: u32 = 4;

/// What Dan's factories make beside his army: an aircraft to carry his commander, a unit that raises the dead, walking bombs.
pub fn special(factory: Unit, player: Player, fighters: u32) -> Option<u32> {
    if !dan::on() {
        return None;
    }
    let owned = |test: &dyn Fn(Def) -> bool| player.units().filter(|u| test(u.def())).count() as u32;
    let commander = player.units().find(|u| u.def().is_commander()).map(Unit::def);
    let carries = |d: Def| commander.is_some_and(|c| d.lifts(c));
    let raises = |d: Def| d.mobile() && d.raises();
    let cheapest = |test: &dyn Fn(Def) -> bool| factory.def().builds().filter(|&k| test(Def::of_kind(k))).min_by(|&a, &b| Def::of_kind(a).metal_cost().total_cmp(&Def::of_kind(b).metal_cost()));
    if FLIGHT && minutes() >= FLIGHT_AFTER && owned(&carries) == 0 {
        if let Some(kind) = cheapest(&carries) {
            return Some(kind);
        }
    }
    if fighters < SPECIAL_AFTER {
        return None;
    }
    if owned(&raises) < RAISERS {
        if let Some(kind) = cheapest(&raises) {
            return Some(kind);
        }
    }
    if owned(&|d| d.is_bomb()) < BOMBS.min(1 + fighters / 4) {
        return cheapest(&|d| d.is_bomb());
    }
    None
}

/// How odd a factory's units are, for the choice between two advanced ones that cost about the same: how many sorts of its units
/// nobody else would build.
pub fn oddities(def: Def) -> u32 {
    def.builds().map(Def::of_kind).filter(|d| d.mobile() && (d.stuns() || d.raises() || d.is_bomb() || d.max_slope() >= 40 || d.max_water_depth() >= 100)).count() as u32
}

// ---- Those who raise the dead, and the walking bombs ----

/// How far from itself a raiser looks for wrecks, in cells, and how far from the base it goes.
const WRECKS: i32 = 28;
const RAISE_OUT: i32 = knob!("DAN_RAISE_OUT", 72) as i32;

fn threatened(slot: u32, at: Cell, within: i32) -> bool {
    sight::enemy(slot).any(|k| k.def.armed() && !k.unfinished && k.fresh() && distance(k.cell, at) <= within.max((k.def.steady_range() >> 4) + 4))
}

/// A raiser with nothing to do raises the dearest unit that lies near it, or goes home.
fn raise(slot: u32, unit: Unit, home: Cell) {
    let from = unit.cell();
    let size = game::map_size();
    let mut best: Option<(f32, Cell)> = None;
    let mut last = u32::MAX;
    for y in (from.y - WRECKS).max(0)..(from.y + WRECKS).min(size.y) {
        let row = game::metal_row(y);
        for x in (from.x - WRECKS).max(0)..(from.x + WRECKS).min(size.x) {
            // Most of what lies about is trees: only what has metal is looked at.
            if !row.feature(x) {
                last = u32::MAX;
                continue;
            }
            let at = Cell { x, y };
            if distance(at, home) > RAISE_OUT || last == y as u32 {
                continue;
            }
            let Some(kind) = game::wreck(at) else { continue };
            last = y as u32;
            let def = Def::of_kind(kind);
            let worth = if def.mobile() && !def.is_commander() && def.armed() { army::metal(def) } else { 0.0 };
            let rating = worth / (distance(at, from) + 16) as f32;
            if worth > 0.0 && best.is_none_or(|(b, _)| rating > b) && terrain::joined(from, at) && !threatened(slot, at, 12) {
                best = Some((rating, at));
            }
        }
    }
    match best {
        Some((_, at)) => {
            game::order_raise(unit, at);
        }
        None if distance(from, home) > 12 => game::order_move(unit, army::world_pos(home)),
        None => {}
    }
}

/// A walking bomb goes for the intruder that comes near it, or for the dearest building of the enemy's that it can walk to.
fn creep(slot: u32, unit: Unit, world: &World) {
    let from = unit.cell();
    if let Some(intruder) = world.intruder.filter(|i| distance(sight::cell(slot, *i), from) <= 24 && !i.def().flies()) {
        if unit.order_target() != Some(intruder) {
            game::order_attack_unit(unit, intruder);
        }
        return;
    }
    if !unit.free() {
        return;
    }
    let worth = |k: &sight::Known| army::metal(k.def) / (distance(k.cell, from) + 64) as f32;
    let target = sight::enemy(slot).filter(|k| !k.def.mobile() && !k.unit.submerged() && terrain::joined(from, k.cell)).max_by(|a, b| worth(a).total_cmp(&worth(b)));
    if let Some(target) = target {
        game::order_attack_unit(unit, target.unit);
    }
}

// ---- The second base and the flight there ----

const FLIGHT: bool = knob!("DAN_FLIGHT", 1) != 0.0;
/// The minutes before the aircraft is made and a second base is begun, and the metal a second that must come in for that.
const FLIGHT_AFTER: u32 = knob!("DAN_FLIGHT_AFTER", 8) as u32;
const REFUGE_INCOME: f32 = knob!("DAN_REFUGE_INCOME", 6);
/// The second base is at least this many cells from the first.
const REFUGE_FAR: i32 = knob!("DAN_REFUGE_FAR", 60) as i32;
/// What stands this near its middle is part of it.
const REFUGE_WIDE: i32 = 16;
/// The seconds a commander waits for its aircraft, and those the first base must be quiet before it comes home.
const WAITS: u32 = 60;
const QUIET: u32 = knob!("DAN_FLIGHT_QUIET", 75) as u32;

/// The middle of the second base, when there is a place for one.
pub fn refuge(slot: u32) -> Option<Cell> {
    let k = kept(slot);
    (FLIGHT && dan::on() && k.refuge != (0, 0)).then(|| cell_of(k.refuge))
}

/// Whether the commander is on its way out or away, and so none of the plan's builders.
pub fn away(slot: u32) -> bool {
    dan::on() && FLIGHT && kept(slot).stage & 3 != STAY
}

/// Whether metal is to be had for the second base.
fn affords(player: Player) -> bool {
    minutes() >= FLIGHT_AFTER && player.metal_income() >= REFUGE_INCOME
}

/// What the second base still needs, and what a builder can build of it: gun towers and energy, a tower against aircraft, and then
/// a factory, one at a time.
pub fn refuge_needs(builder: Unit, player: Player) -> Option<(u32, Cell)> {
    let at = refuge(player.slot())?;
    let commander = builder.def().is_commander();
    if !commander && (!affords(player) || distance(builder.cell(), at) > 160) {
        return None;
    }
    if threatened(player.slot(), at, 20) {
        return None;
    }
    let (mut guns, mut energy, mut air, mut factories) = (0, 0, 0, 0);
    for unit in player.units() {
        let def = unit.def();
        let (def, cell) = match unit.order().filter(|o| def.mobile() && o.kind() == game::ORDER_BUILD) {
            Some(order) => (Def::of_kind(order.build_kind()), order.cell()),
            None => (def, unit.cell()),
        };
        if def.mobile() || distance(cell, at) > REFUGE_WIDE {
            continue;
        }
        // One thing at a time, but for the commander, which has nothing else to do.
        if !commander && (unit.unfinished() || unit.def().mobile()) {
            return None;
        }
        guns += crate::plan::guard::is_gun(def) as u32;
        air += (def.anti_air().is_some() && def.armed()) as u32;
        energy += (!def.armed() && !def.extracts_metal() && def.energy_out() >= 10.0) as u32;
        factories += def.is_builder() as u32;
    }
    let cheapest = |test: &dyn Fn(Def) -> bool| builder.def().builds().filter(|&k| test(Def::of_kind(k))).min_by(|&a, &b| Def::of_kind(a).metal_cost().total_cmp(&Def::of_kind(b).metal_cost()));
    let land = |d: Def| !d.mobile() && !d.needs_water();
    let kind = if guns < 1 {
        cheapest(&|d| crate::plan::guard::is_gun(d))
    } else if energy < 1 {
        cheapest(&|d| land(d) && !d.armed() && !d.extracts_metal() && !d.is_builder() && d.energy_out() >= 10.0 && !d.needs_vent())
    } else if air < 1 {
        cheapest(&|d| land(d) && d.armed() && d.anti_air().is_some())
    } else if guns < 3 {
        cheapest(&|d| crate::plan::guard::is_gun(d))
    } else if factories < 1 && (commander || player.metal_income() >= 2.0 * REFUGE_INCOME) {
        cheapest(&|d| land(d) && d.is_builder() && d.builds().any(|k| crate::plan::is_constructor(Def::of_kind(k)) && !Def::of_kind(k).flies()))
    } else {
        None
    };
    kind.map(|k| (k, at))
}

/// Looks for the place of a second base: of what the player has afield, the building farthest from its enemies.
fn choose_refuge(slot: u32, home: Cell) -> Option<Cell> {
    let mut best: Option<(i32, Cell)> = None;
    for unit in Player::of_slot(slot).units().filter(|u| !u.def().mobile() && !u.def().is_decoy() && !u.unfinished() && !u.def().needs_water()) {
        let at = unit.cell();
        if distance(at, home) < REFUGE_FAR || threatened(slot, at, 24) {
            continue;
        }
        let far = sight::enemy(slot).filter(|k| !k.def.mobile()).map(|k| distance(k.cell, at)).min().unwrap_or(256);
        if far >= 40 && best.is_none_or(|(b, _)| far > b) {
            best = Some((far, at));
        }
    }
    best.map(|(_, at)| at)
}

/// Whether the first base is about to fall: what attacks it is more than its guard and its towers can meet, or the commander is
/// badly hurt with enemies about.
fn falling(base: &wave::Base, commander: Unit) -> bool {
    let hurt = commander.health_percent() < 45 && base.attackers >= 2;
    hurt || (base.attackers >= 4 && base.attack > 0.9 * (base.guard + base.towers))
}

/// A cell to set the commander down on, beside the middle of a base.
fn landing(commander: Unit, around: Cell) -> Cell {
    let pass = commander.def().pass_map();
    let open = |c: Cell| commander.def().sets_down(c) && pass.as_ref().is_none_or(|p| p.open(Cell { x: c.x - p.footprint().x / 2, y: c.y - p.footprint().y / 2 }));
    for out in 3i32..16 {
        // The square ring so far out, every second cell of it.
        for i in (0..8 * out).step_by(2) {
            let (side, along) = (i / (2 * out), i % (2 * out) - out);
            let (dx, dy) = [(along, out), (out, -along), (-along, -out), (-out, along)][side as usize];
            let at = Cell { x: around.x + dx, y: around.y + dy };
            if open(at) {
                return at;
            }
        }
    }
    around
}

fn flight(slot: u32, base: &wave::Base, world: &World, now: u32) {
    let me = Player::of_slot(slot);
    let mut k = kept(slot);
    let Some(commander) = me.units().find(|u| u.def().is_commander() && !u.unfinished()) else {
        if k.stage != STAY {
            k.stage = STAY;
            keep(slot, k);
        }
        return;
    };
    if (k.refuge == (0, 0) || threatened(slot, cell_of(k.refuge), 16)) && k.stage & 3 == STAY && affords(me) && now.wrapping_sub(k.looked) >= 300 {
        k.looked = now;
        k.refuge = choose_refuge(slot, world.home).map_or((0, 0), |c| (c.x as i16, c.y as i16));
    }
    if base.attacked() || k.quiet_at == 0 {
        k.quiet_at = now;
    }
    let carrier = me.units().filter(|u| !u.unfinished() && u.def().lifts(commander.def())).min_by_key(|u| (u.cargo() != Some(commander), distance(u.cell(), commander.cell())));
    let refuge = (k.refuge != (0, 0)).then(|| cell_of(k.refuge));
    let homeward = k.stage & HOMEWARD != 0;
    let go = |k: &mut Kept, stage: u32| (k.stage, k.stage_at) = (stage, now);
    match (k.stage & 3, carrier, refuge) {
        (STAY, Some(carrier), Some(_)) if commander.carrier().is_none() => {
            if distance(commander.cell(), world.home) <= army::DEFEND && falling(base, commander) {
                go(&mut k, WAIT);
                game::order_load(carrier, commander);
                game::order_halt(commander);
            } else if carrier.free() && distance(carrier.cell(), world.home) > 10 {
                game::order_move(carrier, army::world_pos(world.home));
            }
        }
        (WAIT, Some(carrier), Some(refuge)) => {
            if carrier.cargo() == Some(commander) {
                go(&mut k, FLY | homeward as u32 * HOMEWARD);
                game::order_unload(carrier, landing(commander, if homeward { world.home } else { refuge }));
            } else if now.wrapping_sub(k.stage_at) >= 30 * WAITS {
                go(&mut k, if homeward { AWAY } else { STAY });
            } else {
                let waited = now.wrapping_sub(k.stage_at) / 30;
                // (Close by a tower the transport can't come down to it, and tries again and again: it steps aside.)
                if waited % 20 == 14 {
                    let at = landing(commander, commander.cell());
                    game::order_move(commander, army::world_pos(at));
                } else if waited % 20 < 14 && carrier.order().is_none_or(|o| o.kind() != game::ORDER_LOAD) {
                    game::order_load(carrier, commander);
                }
                // It stands still for it.
                if waited % 20 < 14 && commander.order().is_some_and(|o| !o.is_free()) && commander.special_target().is_none() {
                    game::order_halt(commander);
                }
            }
        }
        (FLY, Some(carrier), Some(refuge)) => {
            if carrier.cargo().is_none() {
                go(&mut k, if homeward { STAY } else { AWAY });
                k.quiet_at = now;
            } else if carrier.order().is_none_or(|o| o.kind() != game::ORDER_UNLOAD || !commander.def().sets_down(o.cell())) {
                // (The engine tries a place where it does not fit again and again.)
                game::order_unload(carrier, landing(commander, if homeward { world.home } else { refuge }));
            }
        }
        (AWAY, carrier, Some(refuge)) => {
            let stands = me.units().any(|u| !u.def().mobile() && u.def().is_builder() && distance(u.cell(), world.home) <= army::DEFEND);
            if stands && now.wrapping_sub(k.quiet_at) >= 30 * QUIET {
                match carrier {
                    Some(carrier) => {
                        go(&mut k, WAIT | HOMEWARD);
                        game::order_load(carrier, commander);
                        game::order_halt(commander);
                    }
                    None => go(&mut k, STAY),
                }
            } else if let Some(carrier) = carrier.filter(|c| c.free() && distance(c.cell(), refuge) > 10) {
                game::order_move(carrier, army::world_pos(refuge));
            }
        }
        // The aircraft is lost, or the place.
        (STAY, ..) => {}
        _ => go(&mut k, STAY),
    }
    keep(slot, k);
}

/// Whether the first base is lost with the commander away: the second is the player's base from then on.
pub fn moved(slot: u32, home: Cell) -> Option<Cell> {
    let k = kept(slot);
    if !dan::on() || k.stage != AWAY || k.refuge == (0, 0) {
        return None;
    }
    let stands = Player::of_slot(slot).units().any(|u| !u.def().mobile() && u.def().is_builder() && distance(u.cell(), home) <= army::DEFEND);
    if stands {
        return None;
    }
    let to = cell_of(k.refuge);
    keep(slot, Kept { refuge: (0, 0), stage: STAY, ..k });
    Some(to)
}

// ---- The raiding party's cloak ----

const VEIL: bool = knob!("DAN_VEIL", 1) != 0.0;
/// The most units that go cloaked, and the metal the dearest of them costs.
const VEIL_MOST: usize = knob!("DAN_VEIL_MOST", 5) as usize;
const VEIL_DEAR: f32 = knob!("DAN_VEIL_DEAR", 400);
/// What each takes in energy a second, and as much again for so much metal of its cost.
const VEIL_COST: f32 = knob!("DAN_VEIL_COST", 6);
const VEIL_METAL: f32 = 30.0;
/// The seconds they go cloaked at most, and those until they may again.
const VEIL_LASTS: u32 = knob!("DAN_VEIL_LASTS", 60) as u32;
const VEIL_RESTS: u32 = knob!("DAN_VEIL_RESTS", 90) as u32;
/// It ends for all of them once one is this near an armed enemy, in cells, or has its target in reach.
const VEIL_NEAR: i32 = knob!("DAN_VEIL_NEAR", 9) as i32;

fn veil(slot: u32, home: Cell, k: &mut Kept, now: u32) {
    let me = Player::of_slot(slot);
    let party = || me.units().filter(|u| crate::raid::holds(slot, *u) && !u.def().flies() && !u.def().cloaks() && army::metal(u.def()) <= VEIL_DEAR).take(VEIL_MOST);
    let cost = |u: Unit| VEIL_COST + army::metal(u.def()) / VEIL_METAL;
    let seen = |u: Unit| {
        let near = sight::enemy(slot).any(|e| e.def.armed() && !e.unfinished && e.fresh() && distance(e.cell, u.cell()) <= VEIL_NEAR);
        near || u.order_target().is_some_and(|t| distance(sight::cell(slot, t), u.cell()) <= (u.def().steady_range() >> 4) + 2)
    };
    let stored = me.energy() / me.energy_capacity().max(1.0);
    if k.veil_from == 0 {
        let out = party().filter(|u| distance(u.cell(), home) > 24).count();
        if VEIL && !dan::scouting() && now >= k.veil_rest && out >= 2 && stored > 0.4 && !party().any(seen) {
            k.veil_from = now;
        }
    } else if now.wrapping_sub(k.veil_from) >= 30 * VEIL_LASTS || stored < 0.15 || party().count() == 0 || party().any(seen) {
        (k.veil_from, k.veil_rest) = (0, now + 30 * VEIL_RESTS);
    }
    let on = k.veil_from != 0;
    for unit in me.units().filter(|u| !u.def().cloaks()) {
        let goes = on && party().any(|p| p == unit);
        if goes {
            game::pay(unit, cost(unit), 0.0);
        }
        if unit.veiled() != goes {
            game::veil(unit, goes);
        }
    }
}

// ---- What others left unguarded ----

const CAPTURE: bool = knob!("DAN_CAPTURE", 1) != 0.0;
/// How far a builder goes to capture, in cells, the least that what it takes is worth in metal, and how many do it at once.
const CAPTURE_NEAR: i32 = knob!("DAN_CAPTURE_NEAR", 22) as i32;
const CAPTURE_LEAST: f32 = 40.0;
const CAPTURE_MOST: usize = knob!("DAN_CAPTURE_MOST", 2) as usize;

/// Sends a builder to capture the best of the enemies' units near it that can't fight and that nothing guards. Whether there is one.
pub fn capture(builder: Unit, slot: u32) -> bool {
    if !CAPTURE || !dan::on() || builder.def().flies() {
        return false;
    }
    let taking = |u: &Unit| *u != builder && u.def().mobile() && u.order_target().is_some_and(|t| t.owner() != slot) && u.order().is_some_and(|o| o.kind() == game::ORDER_RECLAIM || o.kind() == game::ORDER_CAPTURE);
    if Player::of_slot(slot).units().filter(taking).count() >= CAPTURE_MOST {
        return false;
    }
    let from = builder.cell();
    let worth = |k: &sight::Known| army::metal(k.def) / (distance(k.cell, from) + 8) as f32;
    let fits = |k: &sight::Known| {
        let still = !k.def.mobile() || k.def.speed() < 1.2;
        distance(k.cell, from) <= CAPTURE_NEAR && k.fresh() && still && !k.unfinished && !k.def.armed() && !k.def.flies() && !k.def.is_commander() && !k.def.is_feature() && !k.unit.submerged()
            && army::metal(k.def) >= CAPTURE_LEAST && terrain::joined(from, k.cell) && !threatened(slot, k.cell, 8)
    };
    let best = sight::enemy(slot).filter(fits).max_by(|a, b| worth(a).total_cmp(&worth(b)));
    best.is_some_and(|k| game::order_capture(builder, k.unit))
}

// ---- False bases ----

const DECOYS: usize = 2;
/// The minutes before the first false base and the second, and the metal a second that must come in for one and for two.
const DECOY_AFTER: u32 = knob!("DAN_DECOY_AFTER", 9) as u32;
const DECOY_AGAIN: u32 = knob!("DAN_DECOY_AGAIN", 16) as u32;
const DECOY_INCOME: f32 = knob!("DAN_DECOY_INCOME", 4);
/// How far from his own a false base is, in cells: at least, and at most.
const DECOY_FAR: i32 = knob!("DAN_DECOY_FAR", 40) as i32;
const DECOY_MOST: i32 = knob!("DAN_DECOY_MOST", 72) as i32;
/// What stands this near its middle is part of it.
const DECOY_WIDE: i32 = 14;
/// The seconds between two pieces of one.
const DECOY_EVERY: u32 = knob!("DAN_DECOY_EVERY", 40) as u32;
/// The pieces of one, in the order they are built, by the ends of their names.
const PIECES: [&[u8; 5]; 8] = [b"DNLAB", b"DNSOL", b"DNLLT", b"DNSOL", b"DNAVP", b"DNLLT", b"DNSOL", b"DNFUS"];

fn place(at: (i16, i16)) -> Option<Cell> {
    (at != (0, 0)).then(|| cell_of(at))
}

/// Where a false base would stand: open ground well apart from his own bases and from the enemies', where one who comes for him
/// sees it before the real one, but not on the way there.
fn choose_decoy(slot: u32, world: &World, k: &Kept) -> Option<Cell> {
    let size = game::map_size();
    let home = world.home;
    let enemy = world.target.map_or(Cell { x: size.x / 2, y: size.y / 2 }, |t| sight::cell(slot, t));
    let toward = (enemy.x - home.x, enemy.y - home.y);
    let far = distance(home, enemy).max(1);
    let mut best: Option<(i32, Cell)> = None;
    for out in (DECOY_FAR..=DECOY_MOST).step_by(8) {
        for (dx, dy) in [(8, 0), (7, 3), (6, 6), (3, 7), (0, 8), (-3, 7), (-6, 6), (-7, 3), (-8, 0), (-7, -3), (-6, -6), (-3, -7), (0, -8), (3, -7), (6, -6), (7, -3)] {
            let at = Cell { x: home.x + dx * out / 8, y: home.y + dy * out / 8 };
            if at.x < DECOY_WIDE || at.y < DECOY_WIDE || at.x >= size.x - DECOY_WIDE || at.y >= size.y - DECOY_WIDE || !terrain::joined(home, at) {
                continue;
            }
            // How far it is from the straight way to the enemy.
            let aside = ((at.x - home.x) * toward.1 - (at.y - home.y) * toward.0).abs() / far;
            let apart = |c: Option<Cell>| c.is_none_or(|c| distance(c, at) >= DECOY_FAR);
            if aside < 20 || !apart(place(k.refuge)) || !k.decoys.iter().all(|&d| apart(place(d))) || threatened(slot, at, 20) {
                continue;
            }
            if sight::enemy(slot).any(|e| !e.def.mobile() && distance(e.cell, at) < DECOY_FAR) {
                continue;
            }
            let rating = distance(at, enemy);
            if best.is_none_or(|(b, _)| rating < b) {
                best = Some((rating, at));
            }
        }
    }
    best.map(|(_, at)| at)
}

/// Looks for the places of the false bases, one that enemies hold being given up.
fn decoys(slot: u32, world: &World, k: &mut Kept, now: u32) {
    if knob!("DAN_DECOYS", 1) == 0.0 || now.wrapping_sub(k.sought) < 450 {
        return;
    }
    k.sought = now;
    let income = Player::of_slot(slot).metal_income();
    for i in 0..DECOYS {
        let due = if i == 0 { minutes() >= DECOY_AFTER } else { minutes() >= DECOY_AGAIN && income >= 2.0 * DECOY_INCOME };
        if due && k.decoys[i] == (0, 0) && income >= DECOY_INCOME {
            k.decoys[i] = choose_decoy(slot, world, k).map_or((0, 0), |c| (c.x as i16, c.y as i16));
        }
    }
}

/// The next piece of a false base, and where: one that he has none of there, or that has fallen, while no enemy is about.
pub fn decoy_needs(builder: Unit, player: Player, now: u32) -> Option<(u32, Cell)> {
    if !dan::on() || builder.def().is_commander() || builder.def().is_double() || player.metal_income() < DECOY_INCOME {
        return None;
    }
    let slot = player.slot();
    let k = kept(slot);
    if now.wrapping_sub(k.piece_at) < 30 * DECOY_EVERY {
        return None;
    }
    for at in k.decoys.iter().filter_map(|&d| place(d)) {
        if distance(builder.cell(), at) > 96 || threatened(slot, at, 20) {
            continue;
        }
        for (i, name) in PIECES.iter().enumerate() {
            let Some(kind) = builder.def().of_side(*name) else { continue };
            // So many of the sort come before this one.
            let before = PIECES[..i].iter().filter(|n| *n == name).count();
            let there = |u: &Unit| match u.order().filter(|o| u.def().mobile() && o.kind() == game::ORDER_BUILD) {
                Some(order) => order.build_kind() == kind && distance(order.cell(), at) <= DECOY_WIDE,
                None => u.kind() == kind && distance(u.cell(), at) <= DECOY_WIDE,
            };
            if player.units().filter(there).count() <= before {
                return Some((kind, at));
            }
        }
    }
    None
}

/// A piece of a false base is begun.
pub fn decoy_begun(slot: u32, now: u32) {
    let mut k = kept(slot);
    k.piece_at = now;
    keep(slot, k);
}

// ---- Doubles of the commander ----

/// The minutes before the first double, and those for one more, to so many.
const DOUBLE_AFTER: u32 = knob!("DAN_DOUBLE_AFTER", 6) as u32;
const DOUBLE_EACH: u32 = 7;
const DOUBLE_MOST: u32 = knob!("DAN_DOUBLES", 3) as u32;
/// What one takes, the seconds it takes to make, and those until the next.
const DOUBLE_METAL: f32 = knob!("DAN_DOUBLE_METAL", 150);
const DOUBLE_ENERGY: f32 = knob!("DAN_DOUBLE_ENERGY", 1000);
const DOUBLE_TAKES: u32 = 30;
const DOUBLE_RESTS: u32 = 90;

fn doubles(slot: u32, world: &World, memory: &army::Memory, k: &mut Kept, now: u32) {
    let me = Player::of_slot(slot);
    let Some(commander) = me.units().find(|u| u.def().is_commander()) else { return };
    let mine = || me.units().filter(|u| u.def().is_double() && !u.unfinished());
    let most = if minutes() < DOUBLE_AFTER { 0 } else { (1 + (minutes() - DOUBLE_AFTER) / DOUBLE_EACH).min(DOUBLE_MOST) };
    let factory = me.units().find(|u| !u.def().mobile() && u.def().is_builder() && !u.unfinished());
    if let (Some(factory), Some(kind)) = (factory, commander.def().of_side(b"DECOM")) {
        if k.double_due == 0 {
            if (mine().count() as u32) < most && now.wrapping_sub(k.double_at) >= 30 * DOUBLE_RESTS && me.metal() >= DOUBLE_METAL && me.energy() >= DOUBLE_ENERGY {
                game::pay(factory, DOUBLE_ENERGY, DOUBLE_METAL);
                k.double_due = now + 30 * DOUBLE_TAKES;
            }
        } else if now >= k.double_due {
            (k.double_due, k.double_at) = (0, now);
            game::create(slot, kind, landing(commander, factory.cell()));
        }
    }
    // The first stands in a false base, the second goes with his army as a commander that repairs it would, and so on.
    for (i, unit) in mine().enumerate() {
        let base = place(k.decoys[i / 2 % DECOYS]).or(place(k.decoys[0]));
        let leader = me.units().filter(|u| memory.in_wave(*u) && !u.def().flies()).max_by_key(|u| u.def().max_health());
        match (i % 2, base, leader) {
            (1, _, Some(leader)) => {
                if unit.guard().is_none_or(|o| o.target() != Some(leader)) {
                    game::order_guard(unit, leader);
                }
            }
            (_, base, _) => {
                let stand = base.unwrap_or(world.front);
                if distance(unit.cell(), stand) > 8 && unit.going_to().is_none_or(|to| distance(to, stand) > 8) {
                    game::order_move(unit, army::world_pos(stand));
                }
            }
        }
    }
}

/// Dan's own passes, after the army's.
#[inline(never)]
pub fn pass(slot: u32, memory: &army::Memory, world: &World, now: u32) {
    if !dan::on() {
        return;
    }
    let me = Player::of_slot(slot);
    // One of them each second, as each looks at much of the map.
    let turn = (now / 30) as usize;
    let raisers = || me.units().filter(|u| u.def().mobile() && u.def().raises() && !u.unfinished());
    if let Some(unit) = raisers().nth(turn % raisers().count().max(1)) {
        // What it raised is hurt, and it would follow that across the map to mend it.
        let strays = unit.order().is_some_and(|o| o.kind() == game::ORDER_REPAIR && o.target().is_some_and(|t| t.def().mobile() && distance(t.cell(), unit.cell()) > 8));
        if unit.free() || (strays && distance(unit.cell(), world.home) > 16) {
            raise(slot, unit, world.home);
        }
    }
    let bombs = || me.units().filter(|u| u.def().is_bomb() && !u.unfinished());
    if let Some(unit) = bombs().nth(turn % bombs().count().max(1)) {
        creep(slot, unit, world);
    }
    if FLIGHT {
        let fighters = me.units().filter(|u| army::is_fighter(u.def()) && !u.unfinished());
        flight(slot, &wave::look(slot, world, memory, fighters), world, now);
    }
    let mut k = kept(slot);
    decoys(slot, world, &mut k, now);
    doubles(slot, world, memory, &mut k, now);
    veil(slot, world.home, &mut k, now);
    keep(slot, k);
}
