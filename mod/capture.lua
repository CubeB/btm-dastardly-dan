-- What Dan's construction units take. A commander can capture and the game lets no other unit: the AI (src/wiles.rs) gives its
-- construction units the order to reclaim an enemy's unit, and here such work does the unit no harm. Once it has taken twice the
-- time a commander takes to capture it, the unit is his.
--
-- And his doubles, units that look like his commander: they and their hats do little damage.

local PULSE = 15              -- the ticks of work that one hit of a reclaiming unit stands for
local LONGER = 2              -- how many times a commander's time it takes
local FORGET = 300            -- work that rests for so many ticks begins anew
local RECLAIM = 5             -- the damage kind of reclaiming
local WEAK = 0.3              -- the share of its damage that a double does

local DOUBLES = {}
for _, name in ipairs {"ARMDECOM", "CORDECOM"} do
  local kind = Unit.findType(name)
  if kind then DOUBLES[kind] = true end
end
local HATS = {}
for _, name in ipairs {"ARMDNHAT", "CORDNHAT"} do
  local kind = Unit.findType(name)
  if kind then HATS[kind] = true end
end

local PLACE = 184320 - 64     -- `DAN_AT` in src/keep.rs: a bit for each player that Dan plays (hats.lua)
local function isDan(player)
  return string.unpack("<I4", Store.read(Mod.index, PLACE, 4)) & 1 << player ~= 0
end

local work = {}               -- by the unit taken: `by` the player, `done` the ticks of work, `last` the tick of the last hit

-- The ticks it takes: a commander's (specs/orders.md of btm, `Capture`), times LONGER.
local function takes(unit, kind)
  local energy, metal = Read.unitType(kind, "energy"), Read.unitType(kind, "metal")
  local time = math.min(1800, energy * 30 // 2000 + metal * 30 // 140 + 150)
  local health, most = Unit.health(unit)
  return LONGER * time * (health + most) // (2 * most)
end

Mod.on("DamageAmount", function(unit, unitType, attacker, kind, amount)
  if attacker < 0 or amount <= 0 then return end
  local player = Unit.player(attacker)
  if not player or not isDan(player) then return end
  if kind ~= RECLAIM then
    local doer = Unit.type(attacker)
    if HATS[doer] then doer = Unit.type(Read.unit(attacker, "carrier") or attacker) end
    if DOUBLES[doer] then return math.max(1, math.floor(amount * WEAK)) end
    return
  end
  local owner = Unit.player(unit)
  if owner == player or Read.player(player, "allied")[owner] then return end
  local w, tick = work[unit], Game.tick()
  if not w or w.by ~= player or w.kind ~= unitType or tick - w.last > FORGET then
    w = {by = player, kind = unitType, done = 0}
    work[unit] = w
  end
  w.done, w.last = w.done + PULSE, tick
  if w.done >= takes(unit, unitType) then
    work[unit] = nil
    Mod.change("PLAYERS_GIVE_UNIT", {unit = unit, player = player})
  end
  return 0
end)

Mod.on("UnitDestroyed", function(unit) work[unit] = nil end)
