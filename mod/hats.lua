-- Dan's top hat. It is a unit of its own (units/armdnhat.fbi, units/cordnhat.fbi) that sits on the head of his commander. When an
-- enemy hits the commander it lifts off, circles him and fires at the enemies near him with the laser of a Light Laser Tower.
-- Once nobody has hit him for a while and no armed enemy is near, it goes back on.

local TICKS = 30              -- ticks in a second at normal speed

local CALM = 6 * TICKS        -- it goes back on this long after the last hit
local NEAR = 380              -- and with no armed enemy this near the commander: a little more than its laser reaches
local LOOK = 10               -- how often it looks for whom to shoot at, in ticks
local LIFT = 24               -- the ticks it takes to lift off, and to settle again
local ROUND = 3 * TICKS       -- the ticks of one round
local OUT, UP = 46, 26        -- how far from the commander it circles, and how far above where it sits
local LEAN = 3200             -- how far it leans into the round, 65536 to a full turn
local SPIN = 3000             -- how far it can turn in a tick, 65536 to a full turn
local MEND = 25               -- the health it gets back each second on his head
local AGAIN = 45 * TICKS      -- a hat that was shot down is made again after this long

-- What wears a hat: the commanders, and the decoys, which are to look just like them. The number of the piece the hat sits on
-- (a unit's script gives its pieces their numbers), and how high that piece is on one that stands.
local WEARERS = {
  {name = "ARMCOM", hat = "ARMDNHAT", piece = 7, high = 34}, {name = "ARMDECOM", hat = "ARMDNHAT", piece = 7, high = 34},
  {name = "CORCOM", hat = "CORDNHAT", piece = 0, high = 24}, {name = "CORDECOM", hat = "CORDNHAT", piece = 0, high = 24},
}

local wearers, wearerTypes = {}, {}   -- by unit type
local hatTypes = {}
for _, w in ipairs(WEARERS) do
  local kind, hat = Unit.findType(w.name), Unit.findType(w.hat)
  if kind and hat then
    wearers[kind] = {hat = hat, piece = w.piece, high = w.high}
    wearerTypes[#wearerTypes + 1] = kind
    hatTypes[#hatTypes + 1] = hat
  end
end

-- Who is Dastardly Dan: the players that the match gave him. Where btm has no such thing (the edition for btm 0.4 and 0.5), the
-- setting `dan` says which of the computer players he plays: the first of them, all of them, or the one of a number.
-- The answer lies in the end of the mod's store, behind what the AI keeps there, for this mod's other parts (src/keep.rs and
-- colour.lua): a bit for each player, with bit 31 once it is settled.

local PLACE = 184320 - 64     -- `DAN_AT` in src/keep.rs
local KNOWN = 1 << 31

local FIRST, ALL = 0, 1       -- the choices of the setting before those of the numbers

local function read()
  return (string.unpack("<I4", Store.read(Mod.index, PLACE, 4)))
end

local function write(bits)
  Store.write(PLACE, string.pack("<I4", bits | KNOWN))
end

-- A turn of one of his players, in each tick. A btm that has no such hook raises an error for its name.
pcall(Mod.on, "ComputerTurn", function(player)
  local bits = read()
  if bits & 1 << player == 0 then write(bits | 1 << player) end
end)

-- By the setting. The computer players of a campaign mission are left as they are.
local choice = Mod.setting(1)
if choice then
  Mod.on("GameStart", function(gameType)
    local bits = 0
    for p = 0, 9 do
      if gameType ~= 1 and Read.player(p, "controller") == 2 and (choice == ALL or choice == FIRST and bits == 0 or choice == p + 2) then
        bits = bits | 1 << p
      end
    end
    write(bits)
  end)
end

-- Whether Dan plays a player.
local function isDan(player)
  return read() & 1 << player ~= 0
end

-- The heads, in the order they came. Each: `unit` the commander, `kind` its row of `wearers`, `hat` the hat's unit number, `asked` the
-- tick a new hat was asked for, `due` the tick from which it may have a new one, `out` whether the hat is off his head, `lift` how far
-- off, 0 to LIFT, `turn` where in its round it is, `face` its heading, `hit` the tick of the last hit, `foe` who did it, `near` whether an armed enemy is near.
local heads = {}

local function headOf(unit)
  for _, h in ipairs(heads) do
    if h.unit == unit then return h end
  end
end

local function enemy(player, other)
  return other and other ~= player and not Read.player(player, "allied")[other]
end

-- Puts a hat on its commander's head.
local function wear(h)
  h.out, h.lift = false, 0
  Mod.change("UNITS_ATTACH_TO_PIECE", {unit = h.hat, target = h.unit, piece = h.kind.piece, mode = 0})
end

-- Once a second: finds the commanders with no hat, and mends the hats that are worn.
local function upkeep(tick)
  for player = 0, 9 do
    if isDan(player) then
      local units, kinds, building = Read.units({"type", "building"}, player)
      for i, unit in ipairs(units) do
        local kind = wearers[kinds[i]]
        if kind and not building[i] and not headOf(unit) then
          heads[#heads + 1] = {unit = unit, kind = kind, due = 0, out = false, lift = 0, turn = 0, hit = -CALM, near = false}
        end
      end
    end
  end
  for _, h in ipairs(heads) do
    if not h.hat then
      if tick >= h.due and tick - h.hit >= CALM and (not h.asked or tick - h.asked > 2 * TICKS) then
        local x, y, z = Unit.position(h.unit)
        h.asked = tick
        Mod.change("UNITS_CREATE", {player = Unit.player(h.unit), type = h.kind.hat, pos = {x, y + h.kind.high, z}})
      end
    elseif not h.out then
      if Read.unit(h.hat, "carrier") ~= h.unit then wear(h) end
      local health, most = Unit.health(h.hat)
      if health < most then
        Mod.change("UNITS_SET_HEALTH", {unit = h.hat, health = math.min(most, health + MEND), dying = false})
      end
    end
  end
end

-- The hat goes for the one that hit the commander last, while its laser reaches that one, and else for the nearest armed enemy.
local function aim(h, tick)
  local player = Unit.player(h.unit)
  local cx, _, cz = Unit.position(h.unit)
  local x, _, z = Unit.position(h.hat)
  local range = Read.weapon(Read.slot(h.hat, 0, "weapon"), "range")
  local best, least
  h.near = false
  local allied = Read.player(player, "allied")
  -- the squares of the unit grid, 8 cells of 16 a side, that the circle touches
  local wide, long = Game.size()
  local function square(v, most) return math.max(0, math.min(most - 1, v)) >> 7 end
  for gz = square(cz - NEAR, long), square(cz + NEAR, long) do
    for gx = square(cx - NEAR, wide), square(cx + NEAR, wide) do
      local u = Read.cell(gx << 3, gz << 3, "firstUnit")
      while u do
        local kind, owner, ux, uz, building, cloaked, after = Read.unit(u, "type", "owner", "x", "z", "building", "cloaked", "nextUnit")
        if owner ~= player and not allied[owner] and not building and not cloaked and Read.unitType(kind, "weapon1") then
          if (ux - cx) ^ 2 + (uz - cz) ^ 2 <= NEAR ^ 2 then h.near = true end
          local far = (ux - x) ^ 2 + (uz - z) ^ 2
          if far <= range ^ 2 and not Unit.submerged(u) then
            if u == h.foe then far = -1 end
            if not least or far < least then best, least = u, far end
          end
        end
        u = after
      end
    end
  end
  local now = Read.slot(h.hat, 0, "target")
  if best and best ~= now then
    Mod.change("TARGETING_SET_UNIT", {unit = h.hat, weapon = 0, target = best})
  elseif now and not best then
    Mod.change("TARGETING_RESET", {unit = h.hat, weapon = 0})
  end
end

local function fly(h, tick)
  local back = h.lift > 0 and tick - h.hit >= CALM and not h.near
  h.lift = math.max(0, math.min(LIFT, h.lift + (back and -1 or 1)))
  h.turn = (h.turn + 1) % ROUND
  if h.lift == 0 then
    Mod.change("TARGETING_RESET", {unit = h.hat, weapon = 0})
    return wear(h)
  end
  local s = h.lift / LIFT
  s = s * s * (3 - 2 * s)
  local a = 2 * math.pi * h.turn / ROUND
  local x, y, z, heading = Read.unit(h.unit, "x", "y", "z", "heading")
  local low = y + h.kind.high
  local high = math.max(low + UP, Game.sea() + UP)
  local hx, hz = x + OUT * s * math.sin(a), z + OUT * s * math.cos(a)
  -- It faces what it shoots at, all the way round: a gun fires only while its unit has turned less than the weapon's tolerance
  -- since it was aimed, and a hat that turned with its round would do that in each tick. With no target it faces as he does.
  local foe, face = Read.slot(h.hat, 0, "target"), heading
  if foe and not back and Unit.type(foe) then
    local fx, _, fz = Unit.position(foe)
    if fx ~= hx or fz ~= hz then face = math.floor(math.atan(hx - fx, hz - fz) * 65536 / (2 * math.pi)) end
  end
  local off = (face - h.face + 32768) % 65536 - 32768
  h.face = (h.face + math.max(-SPIN, math.min(SPIN, off))) % 65536
  Mod.change("UNITS_SET_POSITION", {unit = h.hat, mode = 2, pos = {hx, low + (high - low) * s, hz}})
  Mod.change("UNITS_SET_ANGLES", {unit = h.hat, heading = h.face, bank = math.floor(LEAN * s), pitch = 0})
  if h.lift == LIFT and (h.turn % LOOK == 0) then aim(h, tick) end
end

Mod.on("GameFrame", function(tick, phase)
  if phase == 1 then upkeep(tick) end
  for _, h in ipairs(heads) do
    if h.hat and h.out then fly(h, tick) end
  end
end)

-- A new hat goes on the head it was asked for.
Mod.on("UnitCreated", function(unit, unitType, player)
  for _, h in ipairs(heads) do
    if h.asked and not h.hat and h.kind.hat == unitType and Unit.player(h.unit) == player then
      h.hat, h.asked = unit, nil
      return wear(h)
    end
  end
end, {subjects = hatTypes})

Mod.on("UnitDamaged", function(unit, unitType, amount, attacker)
  if amount <= 0 or attacker < 0 then return end
  local h = headOf(unit)
  if not h or not enemy(Unit.player(unit), Unit.player(attacker)) then return end
  h.hit, h.foe = Game.tick(), attacker
  if h.hat and not h.out then
    local heading = Read.unit(unit, "heading")
    h.out, h.lift, h.turn, h.near, h.face = true, 0, (heading * ROUND // 65536 + ROUND // 4) % ROUND, true, heading
    Mod.change("UNITS_ATTACH_TO_PIECE", {unit = h.hat, piece = -1, mode = 2})
  end
end, {subjects = wearerTypes})

Mod.on("UnitDestroyed", function(unit)
  for i, h in ipairs(heads) do
    if h.unit == unit then
      -- a hat that is worn dies with him by itself
      if h.hat and h.out then Mod.change("UNITS_KILL", {unit = h.hat, selfDestruct = false}) end
      table.remove(heads, i)
      return
    elseif h.hat == unit then
      h.hat, h.out, h.lift, h.due = nil, false, 0, Game.tick() + AGAIN
      return
    end
  end
end)
