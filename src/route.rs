//! What a wave of Dan's goes for, and the way it takes there (`dan.rs`).
//!
//! The others' waves go for the nearest building that they are strong enough for, by the way the game finds, which is the
//! shortest. Dan's go for what is worth most, of the one enemy he goes for: factories, better extractors, large energy
//! buildings before the small ones, and what stands beside other things of worth before what stands alone. And they go by the
//! way on which least fires at them.
//!
//! The map is taken as nodes, two blocks of the survey (`terrain`) a side. A step from a node to the next costs its length, and
//! more by how strong the enemies are, against the wave, that reach the node: everyone's, not only those of the enemy he
//! goes for, as the way may lead past another's base. One search from where the wave is gives the cheapest way to every node, so
//! what a building's way costs counts when the target is chosen, as its worth does.
//!
//! The way is given to the wave as a few stops, each where the straight line on from the one before would cost clearly more than
//! the way does. The wave gathers at each (`wave::gather`), so it goes on together, and the last stop is outside the reach of what
//! guards the target.
//!
//! What is asked of the enemy is asked of `sight`: with `Level::fog` it is what the player has seen.

use crate::army::{self, World};
use crate::dan;
use crate::game::{self, Cell, Def, Unit};
use crate::keep::{GUNS as LIST, NODES as TABLE};
use crate::knob::knob;
use crate::sight::{self, Known};
use crate::terrain;

/// The nodes along a side of the map, two blocks of the survey each.
pub const SIDE: usize = terrain::SIDE / 2;
pub const NODES: usize = SIDE * SIDE;

/// How much longer a way may be to keep clear of enemies as strong as the wave: this many times the length of the step.
const DANGER: f32 = knob!("DAN_DANGER", 8);
/// Enemies this many times as strong as the wave count as no stronger than that.
const MOST: f32 = 3.0;
/// A fighting unit that moves is reckoned with this many cells around it, and at this share of its strength: it will be
/// somewhere else when the wave comes.
const ROAM: i32 = 14;
const ROAMS: f32 = 0.5;
/// What is added to a tower's reach, in cells.
const MARGIN: i32 = 3;
/// A building's worth is divided by the cost of the way to it, in cells of safe ground, and so many more.
const FAR: f32 = knob!("DAN_ROUTE_FAR", 60);
/// A straight line may cost this many times what the way does before a stop is put on the way.
const STRAIGHT: f32 = 1.15;
/// The last stop is no nearer the target than this, in cells.
const LAST: i32 = 20;
/// What stands this near a building, in cells, adds this share of its worth to it.
const BESIDE: i32 = 12;
const BESIDES: f32 = 0.3;

/// A node: what the way to it costs (tenths of a node's side), how much a step there is dearer for the danger (tenths), the
/// neighbour the way comes from, and the areas of the survey of the ways in it, as bits.
#[derive(Clone, Copy)]
pub struct Node {
    cost: u32,
    areas: u16,
    danger: u8,
    /// The neighbour's number in `STEPS`, with `QUEUED` while the node waits to be spread from.
    from: u8,
}

const FREE: u32 = u32::MAX;
const QUEUED: u8 = 0x80;
const NOWHERE: u8 = 0x7f;
const STEPS: [(i32, i32); 8] = [(1, 0), (0, 1), (-1, 0), (0, -1), (1, 1), (-1, 1), (-1, -1), (1, -1)];

pub const STOPS: usize = 6;

/// The way of a wave: where it gathers one after another, and the next of them.
#[derive(Clone, Copy)]
pub struct Route {
    stops: [(i16, i16); STOPS],
    count: u8,
    next: u8,
}

pub const NO_ROUTE: Route = Route { stops: [(0, 0); STOPS], count: 0, next: 0 };

impl Route {
    /// Where the wave goes next, and whether that is the last stop before the target.
    pub fn stop(&self) -> Option<(Cell, bool)> {
        (self.next < self.count).then(|| {
            let (x, y) = self.stops[self.next as usize % STOPS];
            (Cell { x: x as i32, y: y as i32 }, self.next + 1 == self.count)
        })
    }

    pub fn pass_stop(&mut self) {
        self.next = self.next.saturating_add(1).min(self.count);
    }

    fn add(&mut self, at: Cell) {
        // One too many takes the place of the last.
        let i = (self.count as usize).min(STOPS - 1);
        self.stops[i] = (at.x as i16, at.y as i16);
        self.count = i as u8 + 1;
    }
}

/// An enemy that fires: where it is, how far it reaches in cells, and its power.
#[derive(Clone, Copy)]
pub struct Gun {
    x: i16,
    y: i16,
    reach: i16,
    fixed: bool,
    power: f32,
}

pub const GUNS: usize = 128;

/// The enemies that fire: the first `count` of the table `keep::GUNS`.
struct Guns {
    count: usize,
}

fn distance(a: Cell, b: Cell) -> i32 {
    (a.x - b.x).abs().max((a.y - b.y).abs())
}

impl Gun {
    fn cell(&self) -> Cell {
        Cell { x: self.x as i32, y: self.y as i32 }
    }
}

impl Guns {
    #[inline(never)]
    fn look(slot: u32) -> Guns {
        let mut guns = Guns { count: 0 };
        for k in sight::enemy(slot).filter(army::wave::guards_of) {
            let fixed = !k.def.mobile() || k.def.is_commander();
            let reach = if fixed { (k.def.steady_range() >> 4) + MARGIN } else { ROAM.max(k.def.steady_range() >> 4) };
            let gun = Gun { x: k.cell.x as i16, y: k.cell.y as i16, reach: reach as i16, fixed, power: army::wave::power_of(&k) };
            if guns.count < GUNS {
                LIST.set(guns.count, gun);
                guns.count += 1;
            } else if let Some((i, near)) = LIST.iter().enumerate().min_by_key(|(_, g)| distance(g.cell(), k.cell)) {
                LIST.set(i, Gun { power: near.power + gun.power, ..near });
            }
        }
        guns
    }

    fn iter(&self) -> impl Iterator<Item = Gun> + '_ {
        LIST.first(self.count)
    }

    /// The power of what guards a place: what stands near it, and the towers that reach it.
    fn at(&self, at: Cell) -> f32 {
        self.iter().filter(|g| distance(g.cell(), at) <= if g.fixed { army::GUARD.max(g.reach as i32) } else { army::GUARD }).map(|g| g.power).sum()
    }
}

/// The cells of a node's side.
fn side() -> i32 {
    2 * terrain::block_side()
}

fn node_of(at: Cell) -> usize {
    let along = |v: i32| (v / side()).clamp(0, SIDE as i32 - 1) as usize;
    along(at.y) * SIDE + along(at.x)
}

fn middle_of(node: usize) -> Cell {
    let at = |v: usize| v as i32 * side() + side() / 2;
    Cell { x: at(node % SIDE), y: at(node / SIDE) }
}

fn neighbour(node: usize, step: usize) -> Option<usize> {
    let (dx, dy) = STEPS[step];
    let (x, y) = ((node % SIDE) as i32 + dx, (node / SIDE) as i32 + dy);
    (x >= 0 && y >= 0 && x < SIDE as i32 && y < SIDE as i32).then(|| y as usize * SIDE + x as usize)
}

/// What a step to a node costs that is so many tenths of a side long.
fn step_cost(length: u32, danger: u8) -> u32 {
    length * (10 + danger as u32) / 10
}

/// Fills the table: the areas of each node, the danger there for a wave of a strength, and no way to any.
#[inline(never)]
fn survey(guns: &Guns, strength: f32) {
    let side = side();
    for y in 0..SIDE {
        let mut power = [0.0f32; SIDE];
        let at = y as i32 * side + side / 2;
        for gun in guns.iter() {
            // Half a node more: a node's middle may be out of reach where a part of it is not.
            let reach = gun.reach as i32 + side / 2;
            let down = (gun.y as i32 - at).abs();
            if down > reach {
                continue;
            }
            let across = army::sqrt((reach * reach - down * down) as f32) as i32;
            let first = ((gun.x as i32 - across - side / 2 + side - 1) / side).max(0) as usize;
            let last = (gun.x as i32 + across - side / 2) / side;
            if last < 0 {
                continue;
            }
            let count = if gun.fixed { gun.power } else { ROAMS * gun.power };
            for p in power.iter_mut().take((last as usize + 1).min(SIDE)).skip(first) {
                *p += count;
            }
        }
        let mut row = [Node { cost: FREE, areas: 0, danger: 0, from: NOWHERE }; SIDE];
        for (x, node) in row.iter_mut().enumerate() {
            node.areas = terrain::areas_of_node(x, y);
            node.danger = (10.0 * DANGER * (power[x] / strength.max(1.0)).min(MOST)) as u8;
        }
        TABLE.set_all(y * SIDE, &row);
    }
}

/// Finds the cheapest way from a node to every other that a unit of the areas `afoot` can walk to.
#[inline(never)]
fn spread(from: usize, afoot: u16) {
    let queue = &crate::keep::NODES_NEXT;
    TABLE.set(from, Node { cost: 0, ..TABLE.get(from) });
    queue.set(0, from as u16);
    let (mut head, mut waiting) = (0, 1);
    while waiting > 0 {
        let at = queue.get(head) as usize;
        head = (head + 1) % NODES;
        waiting -= 1;
        let mut node = TABLE.get(at);
        node.from &= !QUEUED;
        TABLE.set(at, node);
        for step in 0..STEPS.len() {
            let Some(to) = neighbour(at, step) else { continue };
            let mut next = TABLE.get(to);
            if next.areas & node.areas & afoot == 0 && at != from {
                continue;
            }
            let cost = node.cost + step_cost(if step < 4 { 10 } else { 14 }, next.danger.max(node.danger));
            if next.areas & afoot == 0 || cost >= next.cost {
                continue;
            }
            let queued = next.from & QUEUED != 0;
            next.cost = cost;
            next.from = step as u8 | QUEUED;
            TABLE.set(to, next);
            if !queued {
                queue.set((head + waiting) % NODES, to as u16);
                waiting += 1;
            }
        }
    }
}

/// The cost of the way to a place: to its node, or the one beside it (a building's own ground may be closed).
fn cost_to(at: Cell) -> Option<(u32, usize)> {
    let node = node_of(at);
    let beside = (0..STEPS.len()).filter_map(|s| neighbour(node, s));
    core::iter::once(node).chain(beside).map(|n| (TABLE.get(n).cost, n)).filter(|&(cost, _)| cost != FREE).min_by_key(|&(cost, n)| (n != node, cost))
}

/// What a building is worth to its owner, in metal.
fn worth(def: Def, unfinished: bool) -> f32 {
    let metal = army::metal(def);
    let worth = if def.extracts_metal() {
        metal + knob!("DAN_EXTRACTOR_WORTH", 350) * def.extraction() * 1000.0
    } else if def.is_builder() {
        1.5 * metal
    } else if def.armed() {
        0.25 * metal
    } else {
        metal
    };
    if unfinished { 0.5 * worth } else { worth }
}

fn known_building(k: &Known) -> bool {
    !k.def.mobile() && dan::hunts(k.unit.owner())
}

/// What a wave of a strength that stands at `from` goes for, and its way there; none that it is `odds` times as strong as what
/// guards it. `areas`: where its units can walk.
#[inline(never)]
pub fn choose(slot: u32, world: &World, strength: f32, from: Cell, odds: f32, walks: impl Fn(Cell) -> bool) -> Option<(Unit, Route)> {
    if terrain::block_side() == 0 {
        return None;
    }
    let guns = Guns::look(slot);
    survey(&guns, strength);
    // A wave where the land is split goes over the water: every node is open to it.
    let afoot = if world.split { u16::MAX } else { terrain::areas_near(from) };
    spread(node_of(from), afoot);
    let mut best: Option<(f32, Known)> = None;
    for k in sight::enemy(slot).filter(known_building) {
        if k.unit.submerged() || !(world.split || walks(k.cell)) || guns.at(k.cell) * odds > strength {
            continue;
        }
        let Some((cost, _)) = cost_to(k.cell) else { continue };
        let beside: f32 = sight::enemy(slot).filter(known_building).filter(|o| o.unit != k.unit && distance(o.cell, k.cell) <= BESIDE).map(|o| worth(o.def, o.unfinished)).sum();
        let score = (worth(k.def, k.unfinished) + BESIDES * beside) / (cost as f32 / 10.0 * side() as f32 + FAR);
        if best.is_none_or(|(b, _)| score > b) {
            best = Some((score, k));
        }
    }
    let (_, target) = best?;
    let (_, end) = cost_to(target.cell)?;
    Some((target.unit, way(node_of(from), end, target.cell, afoot)))
}

/// The most nodes of a way that are looked at.
const LONGEST: usize = 192;

/// The stops of the way from a node to another beside the target.
#[inline(never)]
fn way(from: usize, end: usize, target: Cell, afoot: u16) -> Route {
    let mut route = NO_ROUTE;
    let mut nodes = [0u16; LONGEST];
    let mut count = 0;
    let mut at = end;
    // From the target back: the last stop is where nothing reaches the way any more, and not close by.
    let mut out = false;
    while at != from {
        let node = TABLE.get(at);
        out |= node.danger == 0 && distance(middle_of(at), target) >= LAST;
        if out && count < LONGEST {
            nodes[count] = at as u16;
            count += 1;
        }
        let step = (node.from & !QUEUED) as usize;
        if step >= STEPS.len() {
            return NO_ROUTE;
        }
        // Against the step that led here: the opposite one is two on among the four, and among the other four.
        let back = if step < 4 { (step + 2) % 4 } else { 4 + (step - 2) % 4 };
        let Some(before) = neighbour(at, back) else { return NO_ROUTE };
        at = before;
    }
    // `nodes` runs from the last stop back to the start.
    let mut here = from;
    let mut left = count;
    while left > 0 {
        let mut next = left - 1;
        for i in 0..left {
            let to = nodes[i] as usize;
            let cost = (TABLE.get(to).cost - TABLE.get(here).cost.min(TABLE.get(to).cost)) as f32;
            if line(here, to, afoot).is_some_and(|straight| straight as f32 <= STRAIGHT * cost + 10.0) {
                next = i;
                break;
            }
        }
        here = nodes[next] as usize;
        left = next;
        route.add(terrain::open_cell(here % SIDE, here / SIDE, afoot).unwrap_or(middle_of(here)));
    }
    route
}

/// What the straight line between two nodes costs, if the ground is open all along it.
fn line(from: usize, to: usize, afoot: u16) -> Option<u32> {
    let (x0, y0) = ((from % SIDE) as i32, (from / SIDE) as i32);
    let (dx, dy) = ((to % SIDE) as i32 - x0, (to / SIDE) as i32 - y0);
    let steps = dx.abs().max(dy.abs());
    let (mut cost, mut x, mut y) = (0, x0, y0);
    let mut danger = TABLE.get(from).danger;
    for i in 1..=steps {
        let round = |d: i32| (2 * d * i + d.signum() * steps) / (2 * steps);
        let (nx, ny) = (x0 + round(dx), y0 + round(dy));
        let node = TABLE.get(ny as usize * SIDE + nx as usize);
        if node.areas & afoot == 0 {
            return None;
        }
        cost += step_cost(if nx != x && ny != y { 14 } else { 10 }, node.danger.max(danger));
        danger = node.danger;
        (x, y) = (nx, ny);
    }
    Some(cost)
}

/// With `DAN_TRACE`, the way in the debug words: 4 how many stops it has x 100 + the next, 5 to 10 the stops, x times 4096 plus y.
pub fn trace(route: &Route) {
    game::mark(4, route.count as i32 * 100 + route.next as i32);
    for (i, (x, y)) in route.stops.iter().enumerate() {
        game::mark(5 + i, if i < route.count as usize { *x as i32 * 4096 + *y as i32 } else { -1 });
    }
}
