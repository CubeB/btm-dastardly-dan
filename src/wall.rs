//! The outside of the base: where the plan's own gun towers go, where a lost one is built again, and the dragon's
//! teeth in front of a tower built where one was lost. A part of the guard.
//!
//! The towers of `Want::Tower` go just outside the outermost buildings on the side of the nearest enemy base, so the
//! place moves out as the base grows. A tooth is a map feature once it is finished, and no unit: no list of them is
//! kept. The places of a row are worked out anew each time from the tower and the raid, and a place with something on
//! it is passed over, so a whole row orders nothing and a broken one is mended.

use super::*;

/// Whether the plan's gun towers go outside the outermost buildings of the base (0: at `World::front`).
const WALL: bool = knob!("WALL", 1) != 0.0;
/// The cells they stand beyond the building that reaches farthest towards the enemy.
const WALL_MARGIN: i32 = knob!("WALL_MARGIN", 4) as i32;
/// A building this many cells or less to a side of the line to the enemy is on that side of the base.
const WALL_WIDE: i32 = knob!("WALL_WIDE", 16) as i32;
/// The farthest from home the place goes: a site of the first ring around it (`PITCH`) is then still within
/// `BASE_OUT`, where a gun tower is counted as one of these (`at_base`).
const WALL_MOST: i32 = BASE_OUT - PITCH;
/// Whether a gun tower of the plan's want goes where one was lost in the base, once it is quiet there.
pub(super) const REBUILD_FRONT: bool = knob!("REBUILD_FRONT", 1) != 0.0;
/// A gun tower this near the place where one was lost has taken its place: the first two rings of sites around it
/// (`PITCH`) are this near, for where wreckage lies on the first.
const REBUILT: i32 = 2 * PITCH + 1;
/// While a place where a tower was lost is not quiet yet, no tower of the plan's want is built for this many ticks after
/// the loss: it would go up under the fire that the last one fell to.
const REBUILD_WAIT: u32 = 3600;
/// The dragon's teeth of a row (0: none are built).
pub(super) const TEETH: i32 = knob!("TEETH", 7) as i32;
/// The open cells between a gun tower and its row, and between two teeth. In 480 duels of a tower against three to six units
/// (`duel` in the AI Plus repository) the closed row right at the tower did best by far: a light laser tower stood in 12 of 24 with it, in 3 without
/// one, in 5 with the five open teeth four cells out that these rows were at first, and in 9 with a second tower in its place.
const TEETH_OUT: i32 = knob!("TEETH_OUT", 0) as i32;
const TEETH_GAP: i32 = knob!("TEETH_GAP", 0) as i32;
/// The open cells between a tooth and any other building, for units to pass.
const TEETH_CLEAR: i32 = knob!("TEETH_CLEAR", 2) as i32;
/// Whether every gun tower gets a row, and not only one that stands where one was lost, while the stores of metal and energy
/// are filled to these shares: a tooth costs little metal, but 250 to 300 energy.
const TEETH_ALL: bool = knob!("TEETH_ALL", 1) != 0.0;
const TEETH_METAL: f32 = knob!("TEETH_METAL", 0.2);
const TEETH_ENERGY: f32 = knob!("TEETH_ENERGY", 0.4);
/// That row comes before what else there is to build while the player has this many constructors (after it they never got to it).
pub const TEETH_BUILDERS: u32 = knob!("TEETH_BUILDERS", 3) as u32;

/// A tooth: a building on land that turns into a map feature, has no weapon, and builds and makes nothing.
pub fn is_tooth(def: Def) -> bool {
    !def.mobile() && def.is_feature() && !def.needs_water() && !def.is_builder() && !def.armed() && !def.extracts_metal() && !def.makes_metal() && def.energy_out() <= 0.0
}

/// Where the nearest enemy base is: the factory of an enemy nearest home that the player knows of, which does not move
/// as the army's target does, or with none known the target.
fn enemy_base(slot: u32, world: &World) -> Cell {
    let factories = sight::enemy(slot).filter(|k| !k.def.mobile() && k.def.is_builder()).map(|k| k.cell);
    let nearest = factories.min_by_key(|&c| (distance(c, world.home), c.y, c.x));
    nearest.unwrap_or_else(|| world.target.map_or(world.home, |t| sight::cell(slot, t)))
}

/// The point outside the base, towards the enemy: `WALL_MARGIN` beyond the farthest of the base's buildings on that
/// side, no nearer home than `World::front` is and no farther than `WALL_MOST`. Towers are not counted among the
/// buildings, or each would move the next one out.
fn outside(player: Player, world: &World) -> Cell {
    if !WALL {
        return world.front;
    }
    let (home, enemy) = (world.home, enemy_base(player.slot(), world));
    let enemy = if dan::on() && DAN_ROUND { side(player, home, enemy) } else { enemy };
    let (dx, dy) = (enemy.x - home.x, enemy.y - home.y);
    let (far, square) = (dx.abs().max(dy.abs()).max(1), (dx * dx + dy * dy).max(1));
    if dx == 0 && dy == 0 {
        return world.front;
    }
    let mut reach = 0;
    for unit in player.units() {
        let def = unit.def();
        if def.mobile() || def.armed() || def.needs_water() || is_tooth(def) || distance(unit.cell(), home) > BASE_OUT {
            continue;
        }
        let (x, y) = (unit.cell().x - home.x, unit.cell().y - home.y);
        if (x * dy - y * dx).abs() / far <= WALL_WIDE {
            reach = reach.max((x * dx + y * dy) * far / square);
        }
    }
    let least = distance(home, crate::army::front(home, enemy));
    let out = (reach + WALL_MARGIN).min(WALL_MOST).max(least);
    Cell { x: home.x + dx * out / far, y: home.y + dy * out / far }
}

/// Whether Dan's gun towers go on every side of his base.
const DAN_ROUND: bool = knob!("DAN_ROUND", 1) != 0.0;
/// The metal of a side's buildings that counts as much as the side having an enemy.
const DAN_DEAR: f32 = knob!("DAN_ROUND_DEAR", 1200);

/// The side of Dan's base that wants a gun tower most: a point far out on it. The nearest enemy's counts three times and that of
/// each other enemy base he knows of once more, a side counts for what he has built there, and each tower on it takes from that.
fn side(player: Player, home: Cell, enemy: Cell) -> Cell {
    const OUT: i32 = 64;
    let mut best = (0.0, enemy);
    for (dx, dy) in [(OUT, 0), (45, 45), (0, OUT), (-45, 45), (-OUT, 0), (-45, -45), (0, -OUT), (45, -45)] {
        // Within an eighth of the round, to either side of the direction.
        let faces = |at: Cell| {
            let (x, y) = (at.x - home.x, at.y - home.y);
            let along = x * dx + y * dy;
            along > 0 && (x * dy - y * dx).abs() * 5 <= along * 3
        };
        let mut want = 0.5 + if faces(enemy) { 3.0 } else { 0.0 };
        want += sight::enemy(player.slot()).filter(|k| !k.def.mobile() && k.def.is_builder() && faces(k.cell)).count().min(2) as f32 * 0.5;
        let (mut built, mut guns) = (0.0, 0);
        for unit in player.units().filter(|u| distance(u.cell(), home) <= BASE_OUT) {
            let (def, at) = match unit.order().filter(|o| unit.def().mobile() && o.kind() == game::ORDER_BUILD) {
                Some(order) => (Def::of_kind(order.build_kind()), order.cell()),
                None => (unit.def(), unit.cell()),
            };
            if def.mobile() || !faces(at) {
                continue;
            }
            if is_gun(def) {
                guns += 1;
            } else if !def.armed() && !is_tooth(def) && distance(at, home) >= 6 {
                built += def.metal_cost();
            }
        }
        want += (built / DAN_DEAR).min(3.0);
        let want = want / (1 + guns) as f32;
        if want > best.0 {
            best = (want, Cell { x: home.x + dx, y: home.y + dy });
        }
    }
    best.1
}

/// Whether a gun tower stands, or is ordered, where one was lost.
fn rebuilt(at: Cell, player: Player) -> bool {
    player.units().any(|u| {
        if u.def().mobile() {
            u.order().is_some_and(|o| o.kind() == game::ORDER_BUILD && is_gun(Def::of_kind(o.build_kind())) && distance(o.cell(), at) <= REBUILT)
        } else {
            is_gun(u.def()) && distance(u.cell(), at) <= REBUILT
        }
    })
}

impl Memory {
    /// The place the plan's next gun tower is built around: where one was lost in the base last, if it is quiet there
    /// and no other has taken its place, and else the point outside the base. None while the enemy that killed one in
    /// the base is still about (`REBUILD_WAIT`).
    pub fn tower_place(&self, player: Player, world: &World, now: u32) -> Option<Cell> {
        let slot = player.slot();
        if REBUILD_FRONT && TOWERS_AGAIN > 0 && Memory::ON {
            let open = |r: &Raid| r.towers > 0 && distance(r.at, world.home) <= BASE_OUT && !rebuilt(r.at, player);
            if raids(slot).filter(open).any(|r| now.wrapping_sub(r.tick) < REBUILD_WAIT && !self.safe(r.at, slot, now)) {
                return None;
            }
            if let Some(raid) = raids(slot).filter(open).filter(|r| self.safe(r.at, slot, now)).max_by_key(|r| r.tick) {
                return Some(raid.at);
            }
        }
        Some(outside(player, world))
    }
}

/// A site for a gun tower of the plan's want around `place`: the place itself where it is free, or the nearest that is;
/// where a tower was lost only one that takes its place (`REBUILT`), and else outside the base, or at `World::front`. It
/// is within `BASE_OUT` of home: one farther off would not be counted, and towers would be built without end.
pub fn tower_site(def: Def, place: Cell, builder: Unit, player: Player, memory: &super::super::Memory, world: &World, now: u32) -> Option<Cell> {
    if !WALL && place == world.front {
        return base_site(def, place, builder, player, memory, now);
    }
    let foot = def.footprint();
    let middle = |at: Cell| Cell { x: at.x + foot.x / 2, y: at.y + foot.y / 2 };
    let outer = outside(player, world);
    let find = |around: Cell, most: i32| {
        let first = Cell { x: around.x - foot.x / 2, y: around.y - foot.y / 2 };
        // The search of the plan begins a step to one side of the place.
        let there = def.site_metal(first) == Some(0)
            && !crowded(first, def, player, memory, now)
            && !memory.barred(around, builder.kind())
            && !vent::spoils(def, first, memory)
            && !danger::Threats::sites(builder, around, 0, memory.anchor).bars(around);
        let site = if there { Some(first) } else { base_site(def, around, builder, player, memory, now) };
        site.filter(|&at| distance(middle(at), around) <= most && distance(middle(at), world.home) <= BASE_OUT && terrain::joined(builder.cell(), at))
    };
    let again = if place != outer { find(place, REBUILT) } else { None };
    again.or_else(|| find(outer, i32::MAX)).or_else(|| find(world.front, i32::MAX))
}

/// A quotient with no panic in it: the compiler's check of a division takes room in the module's data.
fn over(a: i32, b: i32) -> i32 {
    a.checked_div(b).unwrap_or(0)
}

/// Whether ground is within `TEETH_CLEAR` of a building or a factory's apron (but right at a gun tower), or is kept or held for an order to build.
fn spoken_for(at: Cell, size: Cell, player: Player, memory: &super::super::Memory, now: u32) -> bool {
    let over = |(first, other): (Cell, Cell)| at.x < first.x + other.x && first.x < at.x + size.x && at.y < first.y + other.y && first.y < at.y + size.y;
    let building = |u: Unit| {
        let (def, foot) = (u.def(), u.def().footprint());
        if def.mobile() {
            return false;
        }
        let (first, size) = claim(Cell { x: u.cell().x - foot.x / 2, y: u.cell().y - foot.y / 2 }, def);
        let clear = if is_gun(def) { 0 } else { TEETH_CLEAR };
        over((Cell { x: first.x - clear, y: first.y - clear }, Cell { x: size.x + 2 * clear, y: size.y + 2 * clear }))
    };
    // An ally's factory needs its way out too.
    let allied = |p: &Player| p.slot() != player.slot() && p.live() && player.allied_with(p.slot());
    player.units().any(building) || (0..10).map(Player::of_slot).filter(allied).flat_map(Player::units).any(building) || memory.fresh(now).any(|s| over((s.at, s.size))) || held().iter().any(|&ground| over(ground))
}

/// The metal under a tooth at `at` where one can be built there: none where the build test says no, or where anything
/// lies on the ground (a tooth that stands, wreckage, a vent).
fn open_ground(def: Def, at: Cell) -> Option<u32> {
    let metal = def.site_metal(at)?;
    let foot = def.footprint();
    let clear = (at.y..at.y + foot.y).all(|y| {
        let row = game::metal_row(y);
        (at.x..at.x + foot.x).all(|x| !row.feature(x))
    });
    clear.then_some(metal)
}

/// The next free place of the row in front of a tower, towards `from`: the first cell of the tooth that goes there. None where
/// the row stands, or where it would shut a way: past one of its ends at the least the ground is open.
fn next_place(def: Def, tower: Unit, from: Cell, fits: impl Fn(Cell) -> bool) -> Option<Cell> {
    let (at, foot) = (tower.cell(), def.footprint());
    let (dx, dy) = (from.x - at.x, from.y - at.y);
    let far = dx.abs().max(dy.abs()).max(1);
    let out = (tower.def().footprint().x + 1 + foot.x) / 2 + TEETH_OUT;
    let middle = Cell { x: at.x + over(dx * out, far), y: at.y + over(dy * out, far) };
    let step = foot.x.max(foot.y) + TEETH_GAP;
    // The places of the row from its middle outwards, to one side and the other in turn: the first cell of each.
    let place = |i: i32| {
        let k = if i % 2 == 1 { (i + 1) / 2 } else { -(i / 2) };
        Cell { x: middle.x - over(dy * k * step, far) - foot.x / 2, y: middle.y + over(dx * k * step, far) - foot.y / 2 }
    };
    if open_ground(def, place(TEETH)).is_none() && open_ground(def, place(TEETH + 1)).is_none() {
        return None;
    }
    // A place with far more metal than the others is a deposit, which a tooth would take from an extractor.
    let plain = (0..TEETH).filter_map(|i| open_ground(def, place(i))).min()?;
    (0..TEETH).map(place).find(|&first| open_ground(def, first).is_some_and(|metal| metal <= 2 * plain) && fits(first))
}

/// Orders a constructor to build the next dragon's tooth in front of a gun tower: one that stands where one was lost, on the
/// side the raid came from, or with `all` any near the builder that has no whole row, on the side of the nearest enemy, while
/// the stores have it to spare. One tooth is on order at a time.
pub fn teeth(builder: Unit, player: Player, memory: &mut super::super::Memory, world: &World, all: bool, now: u32) -> bool {
    if TEETH <= 0 || builder.def().is_commander() {
        return false;
    }
    let teeth = builder.def().builds().filter(|&kind| is_tooth(Def::of_kind(kind)));
    let Some(kind) = teeth.min_by(|&a, &b| Def::of_kind(a).metal_cost().total_cmp(&Def::of_kind(b).metal_cost())) else { return false };
    let ordered = |u: Unit| u != builder && u.def().mobile() && u.order().is_some_and(|o| o.kind() == game::ORDER_BUILD && is_tooth(Def::of_kind(o.build_kind())));
    if player.units().any(ordered) {
        return false;
    }
    let (def, slot) = (Def::of_kind(kind), player.slot());
    let foot = def.footprint();
    let centre = |first: Cell| Cell { x: first.x + foot.x / 2, y: first.y + foot.y / 2 };
    let next = |tower: Unit, from: Cell| {
        // With no enemy known the row goes to the front, and not between the tower and the base.
        let from = if from == world.home { world.front } else { from };
        next_place(def, tower, from, |first| {
            !spoken_for(first, foot, player, memory, now) && !memory.barred(centre(first), builder.kind()) && !vent::spoils(def, first, memory) && terrain::joined(builder.cell(), centre(first))
        })
    };
    let stands = |u: &Unit| !u.unfinished() && is_gun(u.def());
    let mut place = None;
    for raid in raids(slot).filter(|r| r.towers > 0) {
        // One row for a place that was raided: at the tower nearest to it.
        let Some(tower) = player.units().filter(stands).filter(|u| distance(u.cell(), raid.at) <= COVER).min_by_key(|u| distance(u.cell(), raid.at)) else { continue };
        let at = tower.cell();
        let walk = distance(builder.cell(), at);
        let near = walk <= POST_NEAR || (walk <= POST_WALK && !left_to_nearer(builder, at, player, 1));
        if !near || !memory.guard.safe(raid.at, slot, now) || !memory.guard.safe(at, slot, now) {
            continue;
        }
        let known = (raid.from.x != raid.at.x || raid.from.y != raid.at.y) && distance(raid.from, at) > 2;
        place = next(tower, if known { raid.from } else { enemy_base(slot, world) });
        if place.is_some() {
            break;
        }
    }
    let spare = || TEETH_ALL && all && player.metal() >= TEETH_METAL * player.metal_capacity() && player.energy() >= TEETH_ENERGY * player.energy_capacity();
    if place.is_none() && spare() {
        let enemy = enemy_base(slot, world);
        let near = |u: &Unit| stands(u) && distance(u.cell(), builder.cell()) <= POST_NEAR && memory.guard.safe(u.cell(), slot, now);
        place = player.units().filter(near).find_map(|tower| next(tower, enemy));
    }
    let Some(first) = place else { return false };
    game::order_build(builder, kind, first);
    memory.remember(first, foot, Want::OtherTower, now, centre(first), builder);
    if audit::ON {
        audit::ordered(builder, Want::Post, centre(first), 0);
    }
    true
}
