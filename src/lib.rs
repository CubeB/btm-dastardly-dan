#![no_std]
// What only `mod-0.5` uses is left out of the other edition's module.
#![cfg_attr(not(feature = "settings"), allow(dead_code))]
//! Dastardly Dan, from `ai_plus`: a computer player for btm, as a mod. The module looks at the game's records and sends the orders
//! and builds it wants, in one of two ways (btm's `specs/hooks.md`), by the hooks that the edition's `mod.json` asks for:
//!
//! - `mod`: in `ComputerTurn`, which btm raises for the players that the match gives to one of the mod's `computers`, and for no
//!   other. Dan plays those, and the game's own computer player and other mods play theirs.
//! - `mod-0.5`, for a btm that has no `ComputerTurn`: in `GameFrame`, with a no to `AllowComputerPlay` for each player it plays
//!   for. A setting says which of them Dan plays, and the module plays the others as AI Plus does.
//!
//! It is not written to a behavioural spec and reproduces nothing of the original's computer player.
//!
//! A handler module keeps nothing between two calls but its store. So each pass begins by loading what is kept (`keep`)
//! and clearing the tables of a pass (`begin`), and ends by saving what is kept.

mod air;
mod army;
mod audit;
mod caution;
mod dan;
mod energy;
mod escort;
mod fight;
mod game;
mod keep;
mod knob;
mod level;
#[cfg(feature = "matchlog")]
mod matchlog;
mod plan;
mod raid;
mod roulette;
mod route;
mod sight;
mod terrain;
mod wiles;

use game::{ticks, Player};
use knob::knob;

/// A player's plan is looked at again every 30 ticks, a second of the game, as `GameFrame`'s phase goes round. `mod.json` asks
/// for every third phase: a player's pass is at the phase three times its number, so no two players are planned for in the
/// same tick.
const PHASES_A_PLAYER: i32 = 3;
#[cfg(not(feature = "settings"))]
const PHASES: u32 = 30;

/// The players the mod plays for, a bit each, of those the computer plays: for a match of one build against another.
const PLAYERS: u32 = knob!("PLAYERS", 1023) as u32;

/// Whether Dan plays the players of this mod, or AI Plus, which is built from the same source with the feature `plus`.
const DAN: bool = knob!("DAN", if cfg!(feature = "plus") { 0 } else { 1 }) != 0.0;

/// The places of the settings in the `mod.json` of `mod-0.5`: who plays the computer players that Dan doesn't, 0 this mod, as
/// AI Plus does, and 1 the game's own computer player; and the level of all.
const OTHERS: u32 = 1;
const LEVEL: u32 = 2;

/// What the mod keeps for a player, but for what the parts keep themselves.
#[derive(Clone, Copy)]
struct PlayerState {
    plan: plan::Memory,
    army: army::Memory,
    air: air::Memory,
    sea: plan::sea::Memory,
    dan: dan::Memory,
}

const NO_PLAYER: PlayerState = PlayerState { plan: plan::NO_MEMORY, army: army::NO_MEMORY, air: air::NO_MEMORY, sea: plan::sea::NO_MEMORY, dan: dan::NO_MEMORY };
static mut STATE: PlayerState = NO_PLAYER;

const KEPT: usize = size_of::<PlayerState>();

fn kept() -> keep::Kept {
    keep::Kept::of(&raw mut STATE)
}

/// Whether the mod plays for a player: one the computer plays, in a skirmish or a multiplayer match. A campaign mission's
/// computer player has orders of the mission's own, so it is left to the game.
#[cfg(feature = "settings")]
fn plays(player: i32) -> bool {
    if !(0..10).contains(&player) || PLAYERS & (1 << player) == 0 || game::is_campaign() {
        return false;
    }
    keep::open();
    // (Until it is settled who Dan is, in the first tick, the game's own computer player plays for nobody.)
    if keep::dan().players & keep::KNOWN != 0 && !dan::plays(player as u32) && keep::setting(OTHERS) != 0 {
        return false;
    }
    let player = Player::of_slot(player as u32);
    player.live() && player.is_computer()
}

fn forget_match() {
    terrain::forget();
    plan::sea::forget();
    sight::forget_all();
    roulette::forget();
}

fn forget_player() {
    // SAFETY: the module runs on one thread.
    unsafe { STATE = NO_PLAYER };
    raid::forget();
    energy::forget();
    army::forget();
    audit::forget();
}

/// Forgets what an earlier call left in the window, and begins the pass of a player.
fn begin(dan: bool, computer: u32) {
    dan::begin(dan);
    level::begin(computer);
    roulette::begin();
    game::begin();
    audit::clear();
    sight::begin();
    army::begin();
    air::begin();
    plan::begin();
}

/// `AllowComputerPlay`: no for a player the mod plays for.
#[cfg(feature = "settings")]
#[no_mangle]
pub extern "C" fn allow_computer_play(_hook: i32, args: *const i32, _count: i32, _current: *const i32, out: *mut i32) -> i32 {
    // SAFETY: the engine gives the hook's one word at `args`, the player's number, and a word for the answer at `out`.
    if plays(unsafe { args.read() }) {
        unsafe { out.write(2) };
    }
    0
}

/// `GameFrame`: the pass of the player whose turn the tick is.
#[cfg(feature = "settings")]
#[no_mangle]
pub extern "C" fn game_frame(_hook: i32, args: *const i32, _count: i32, _current: *const i32, _out: *mut i32) -> i32 {
    // SAFETY: the engine gives the hook's two words at `args`: the tick, and its phase.
    let phase = unsafe { args.add(1).read() };
    let player = phase / PHASES_A_PLAYER;
    if phase % PHASES_A_PLAYER == 0 && plays(player) {
        keep::wipe();
        turn(player as u32, dan::plays(player as u32), keep::setting(LEVEL));
    }
    0
}

/// `ComputerTurn`: the turn of a player that the match gave to one of the mod's `computers`, raised in every tick.
#[cfg(not(feature = "settings"))]
#[no_mangle]
pub extern "C" fn computer_turn(_hook: i32, args: *const i32, _count: i32, _current: *const i32, _out: *mut i32) -> i32 {
    // SAFETY: the engine gives the hook's two words at `args`: the player's number, and the place in the list of `computers`.
    let (player, computer) = unsafe { (args.read(), args.add(1).read()) };
    let ours = (0..10).contains(&player) && PLAYERS & (1 << player) != 0;
    if ours && ticks() % PHASES == (PHASES_A_PLAYER * player) as u32 && Player::of_slot(player as u32).live() {
        keep::wipe();
        turn(player as u32, DAN, computer as u32);
    }
    0
}

/// `GameFrame`: the match log's look, and nothing else.
#[cfg(feature = "matchlog")]
#[no_mangle]
pub extern "C" fn log_frame(_hook: i32, args: *const i32, _count: i32, _current: *const i32, _out: *mut i32) -> i32 {
    // SAFETY: the engine gives the hook's two words at `args`: the tick, and its phase.
    matchlog::frame(unsafe { args.add(1).read() });
    0
}

/// The pass of a player, that Dan plays or not, at a level. A function of its own, so that a hook's has nothing on the stack
/// (`wipe`).
#[inline(never)]
fn turn(player: u32, dan: bool, computer: u32) {
    keep::open();
    begin(dan, computer);
    keep::load(player, forget_match, forget_player);
    // SAFETY: the module runs on one thread, and `load` and `save` hold no reference to it.
    pass(player, unsafe { &mut *(&raw mut STATE) });
    keep::save(player);
    // SAFETY: as above.
    #[cfg(feature = "matchlog")]
    matchlog::turn(player, unsafe { &*(&raw const STATE) });
    game::tell(player);
}

fn pass(player: u32, s: &mut PlayerState) {
    let now = ticks();
    let me = Player::of_slot(player);
    let Some(home) = s.plan.settle(me) else { return };
    // Wiles: with the first base gone and the commander away, the second is the base.
    let home = wiles::moved(player, home).map_or(home, |to| s.plan.move_home(to));
    dan::look(player, &mut s.dan);
    terrain::survey(me.units().map(|u| u.def()).find(|d| d.is_commander()));
    if level::fog() {
        sight::update(player, now);
    }
    let world = army::look(player, home, s.army.stuck());
    caution::begin(world.home);
    air::look(player, &mut s.air, &world);
    plan::sea::look(player, &mut s.sea, &world, s.army.stuck(), s.plan.land_full(), now);
    army::navy(plan::sea::navy());
    plan::pass(player, &mut s.plan, &world, now);
    raid::pass(player, &s.army, &world, now);
    army::pass(player, &mut s.army, &world, now);
    air::pass(player, &mut s.air, &world);
    plan::sea::pass(player, &mut s.sea, &world, now);
    sight::scout(player, &world);
    fight::pass(player, &world);
    wiles::pass(player, &s.army, &world, now);
    // The commander: whatever the parts above ordered it to do, it does not go into an enemy's base.
    caution::pass(player, &world);
    sight::trace(player);
    air::trace(&s.air);
    plan::sea::trace(&s.sea, &world);
    army::trace(player, &s.army, &world);
    air::account(&s.air);
    dan::trace(player, &s.army);
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    // The mod is dropped for the rest of the match, and btm says so.
    core::arch::wasm32::unreachable()
}
