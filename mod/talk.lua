-- What Dan says in the chat, and when. This script runs alike on every player's computer, so it picks the line, and puts it in the mod's
-- store; chat.lua writes it on the screen. A btm in which mods can't write in the chat shows nothing.
--
-- He says one thing a minute at the most, however many Dans play, and no line twice in a match. What happens while he may not speak
-- is dropped, and never said late.

local TICKS = 30              -- ticks in a second at normal speed
local MINUTE = 60 * TICKS

-- The lines, by what happens. NAME is the player he means, and OTHER the one he meant before.
local LINES = {
  start = {
    "Good evening. I'll be your villain today.",
    "I've brought a hat. You've brought hope. Let's compare.",
    "Take your time. I'm just building what beats you.",
    "Rules? I skimmed them.",
  },
  twins = {
    "Two of us? One of us is wearing it wrong.",
  },
  target = {
    "Congratulations on first place, NAME. I'll take it.",
    "Nothing personal, NAME. You're just in my chair.",
    "Enjoy the view from the top, NAME. Mind the edge.",
    "I'd wish you luck, NAME, but I've seen your base.",
  },
  another = {
    "OTHER had potential. NAME has my attention.",
  },
  army = {
    "Put the kettle on, NAME. I'm bringing friends.",
    "Don't get up, NAME. We'll let ourselves in.",
    "I took the quiet road, NAME. Were you watching it?",
  },
  razed = {
    "That looked expensive.",
    "Were you still using that?",
    "Good news, NAME: your base is open plan now.",
    "Don't worry, NAME. You can keep the crater.",
  },
  hat = {
    "You've upset the hat.",
    "Careful. The hat bites.",
    "I'd raise my hat to you, but it's busy.",
  },
  hatkill = {
    "Killed by a hat. Put that on the headstone.",
    "Beaten by headwear. I'd keep that quiet.",
  },
  hattrick = {
    "That's what I call a hat trick.",
  },
  down = {
    "You'll pay for that. It was dry-clean only.",
    "Cruel. It had its whole head ahead of it.",
    "That hat was one of a kind. I have eleven more.",
  },
  newhat = {
    "New hat. Same genius.",
  },
  failed = {
    "Was that the attack, or the rehearsal?",
    "Thank you for visiting the towers. Do leave a wreck.",
    "You came all this way to be scrap. I'm touched.",
    "The towers get so few visitors. Send more.",
  },
  losses = {
    "All part of the plan. Not a good part.",
    "I was only lending you those.",
    "Fine. That one's yours. Frame it.",
  },
  tier2 = {
    "The good factory is open. You'll hate the catalogue.",
    "That was the small stuff. I've been saving up.",
  },
  knock = {
    "Goodbye, NAME. I'll look after your metal.",
    "One fewer for dinner.",
  },
  gone = {
    "I was going to do that. More slowly.",
    "NAME is gone. Let's all say it was me.",
  },
  leads = {
    "I appear to be winning. Do try to look surprised.",
    "Lovely view from up here. Can't see any of you in it.",
  },
  idle = {
    "Quiet, isn't it? Are you plotting, or did you leave?",
    "Is anyone attacking today? The towers are bored.",
    "Somebody do something. The hat's falling asleep.",
  },
  hurt = {
    "A scratch. A deep, smoking scratch.",
    "I'd like a word with whoever aimed that.",
  },
  lose = {
    "Tell them I was ahead when it happened.",
    "Well played. I hated every minute.",
    "Avenge the hat.",
  },
  win = {
    "Thank you for coming. Mind the wreckage on your way out.",
    "And that is why one wears a hat.",
  },
}

-- The kinds of lines, in the order they are kept in, and how long each waits after one of its own.
local KINDS = {
  {"start"}, {"twins"}, {"target", 5}, {"another", 5}, {"army", 3}, {"razed", 3}, {"hat", 5}, {"hatkill"}, {"hattrick"}, {"down", 5},
  {"newhat", 5}, {"failed", 5}, {"losses", 5}, {"tier2"}, {"knock"}, {"gone"}, {"leads", 10}, {"idle", 10}, {"hurt", 5}, {"lose"}, {"win"},
}
local IDLES = 3               -- "idle" this often in a match

local QUIET = 4 * MINUTE      -- nothing has happened when no unit was shot for this long
local WORTH = 400             -- something valuable: a building of this much metal
local STORMED, STORM = 5, 40 * TICKS     -- an attack on his towers: this many units shot by them in this time,
local OVER = 8 * TICKS                   -- and it has failed when no more came for this long
local BLED, BLEED = 8, 45 * TICKS        -- heavy losses: this many of his units in this time
local HURT = 0.35             -- his commander is badly hurt below this share of its health
local HELD = MINUTE           -- a new target, or his being ahead, counts when it has held this long
local BARE = 47 * TICKS       -- how long his head can be bare (AGAIN in hats.lua, and a little)

local SECOND_TIER = {"ARMAVP", "ARMALAB", "ARMAAP", "ARMASY", "CORAVP", "CORALAB", "CORAAP", "CORASY"}

local function types(names)
  local list, set = {}, {}
  for _, name in ipairs(names) do
    local kind = Unit.findType(name)
    if kind then list[#list + 1], set[kind] = kind, true end
  end
  return list, set
end

local commanders = types {"ARMCOM", "CORCOM"}
local hatTypes, isHat = types {"ARMDNHAT", "CORDNHAT"}
local factories = types(SECOND_TIER)

-- Who is Dan, and what the AI tells of him: hats.lua and src/keep.rs.
local PLACE = 184320 - 64

local function isDan(player)
  return player and string.unpack("<I4", Store.read(Mod.index, PLACE, 4)) & 1 << player ~= 0
end

-- Whom he goes for, how many waves he has sent out, and whether he does best himself.
local function told(player)
  local prey, waves, leads = string.unpack("BBB", Store.read(Mod.index, PLACE + 4 + 3 * player, 3))
  return prey > 0 and prey - 1 or nil, waves, leads == 1
end

-- What lasts, also in a saved game, lies behind what the AI keeps. First what chat.lua reads: the number of the line said last, its
-- tick, who says it, the player who answers the chat (255 for none), a number that is another one in each match, and the line.
local TALK = 184320
local HEAD, REST = "<I4I4BBBs1", "<c16" .. ("I4"):rep(#KINDS) .. "BBI2"
local REST_AT = TALK + 80

local s

local function load()
  if s then return s end
  s = {last = {}, said = {}}
  s.count, s.tick, s.player, s.speaker, s.seed, s.text = string.unpack(HEAD, Store.read(Mod.index, TALK, 80))
  local rest = {string.unpack(REST, Store.read(Mod.index, REST_AT, string.packsize(REST)))}
  for i = 0, 127 do s.said[i + 1] = rest[1]:byte(i // 8 + 1) & 1 << i % 8 ~= 0 end
  for i = 1, #KINDS do s.last[i] = rest[1 + i] end
  s.kills, s.idles, s.gone = rest[#KINDS + 2], rest[#KINDS + 3], rest[#KINDS + 4]
  return s
end

local function save()
  local bits = {}
  for i = 1, 16 do
    bits[i] = 0
    for b = 0, 7 do if s.said[8 * i - 7 + b] then bits[i] = bits[i] | 1 << b end end
  end
  Store.write(TALK, string.pack(HEAD, s.count, s.tick, s.player, s.speaker, s.seed, s.text))
  local rest = {string.char(table.unpack(bits)), table.unpack(s.last)}
  rest[#rest + 1], rest[#rest + 2], rest[#rest + 3] = s.kills, s.idles, s.gone
  Store.write(REST_AT, string.pack(REST, table.unpack(rest)))
end

-- The room of a line of the chat, behind "<Dan> ".
local ROOM = 63 - 6

local function named(line, name, other)
  local function put(what, with)
    if not line:find(what, 1, true) then return end
    local room = ROOM - (#line - #what)
    line = line:gsub(what, function() return with and with:sub(1, math.max(room, 1)) or "" end, 1)
  end
  put("OTHER", other)
  put("NAME", name)
  return line
end

local number, first = {}, {}
do
  local at = 1
  for i, kind in ipairs(KINDS) do
    number[kind[1]], first[i] = i, at
    at = at + #(LINES[kind[1]] or {})
  end
  assert(at <= 129, "too many lines")
end

-- What he calls a player: a person by the name they play under. A computer player goes by its colour: chat.lua puts that in the place of
-- this mark, as a player's screen can show it in a colour of its own.
local function called(player)
  if not player then return end
  local name = Read.player(player, "name")
  if Read.player(player, "controller") == 2 or not name or name == "" or name == "Arm" or name == "Core" then return "\1" .. player end
  return name
end

-- Dan, as `player`, says something of a kind, if he may and has a line left. Gives whether he did.
local function say(player, kind, target, before)
  local i, tick = number[kind], Game.tick()
  load()
  if s.tick > 0 and tick - s.tick < MINUTE then return false end
  -- a new target counts as one kind, whether he named one before or not
  local since = (kind == "target" or kind == "another") and math.max(s.last[number.target], s.last[number.another]) or s.last[i]
  if since > 0 and tick - since < (KINDS[i][2] or 0) * MINUTE then return false end
  if before and called(before) == called(target) then return false end
  local left = {}
  for n, line in ipairs(LINES[kind] or {}) do
    if not s.said[first[i] + n - 1] and (target or not line:find("NAME", 1, true)) then left[#left + 1] = n end
  end
  if #left == 0 then return false end
  local n = left[math.random(#left)]
  s.said[first[i] + n - 1], s.last[i] = true, tick
  s.count, s.tick, s.player, s.text = s.count + 1, tick, player, named(LINES[kind][n], called(target), called(before))
  save()
  return true
end

local function enemy(player, other)
  return other and other ~= player and not Read.player(player, "allied")[other]
end

-- What is counted for a while only, for each player that Dan plays.
local now = {}
local function of(player)
  now[player] = now[player] or {shot = {}, lost = {}}
  return now[player]
end

-- Adds a tick to a list, and gives how many of the list are no older than `long`.
local function count(list, tick, long)
  while list[1] and tick - list[1] > long do table.remove(list, 1) end
  list[#list + 1] = tick
  return #list
end

local lastShot = 0
local began                   -- the tick this script started at: later than the match in a loaded game
local killer = {}             -- who shot the last unit of each player

local function second(tick)
  load()
  began = began or tick
  local dans = {}
  for p = 0, 9 do
    if isDan(p) and s.gone & 1 << p == 0 then dans[#dans + 1] = p end
  end
  if s.seed == 0 then s.seed = math.random(255) end
  local speaker = dans[1] or 255
  if speaker ~= s.speaker then
    s.speaker = speaker
    save()
  end
  if #dans == 0 then return end
  if tick >= 8 * TICKS and tick < 9 * TICKS then
    say(dans[1], #dans > 1 and math.random(2) == 1 and "twins" or "start")
  end
  for _, p in ipairs(dans) do
    local d = of(p)
    local prey, waves, leads = told(p)
    if prey ~= d.prey then d.prey, d.preySince = prey, tick end
    -- in a loaded game he has named him before
    if tick == began and tick > MINUTE then d.named = prey end
    if prey and prey ~= d.named and tick - d.preySince >= HELD then
      local before = d.named
      d.named = prey
      if before and s.gone & 1 << before == 0 then say(p, "another", prey, before) else say(p, "target", prey) end
    end
    if d.waves and waves ~= d.waves and prey then say(p, "army", prey) end
    d.waves = waves
    if not leads then d.leadSince = nil elseif not d.leadSince then d.leadSince = tick end
    if d.leadSince and tick - d.leadSince >= HELD and tick > 5 * MINUTE then say(p, "leads") end
    if d.storm and tick - d.shot[#d.shot] > OVER then
      d.storm = false
      say(p, "failed")
    end
  end
  if tick - math.max(lastShot, s.tick) > QUIET and tick > 6 * MINUTE and s.idles < IDLES and say(dans[1], "idle") then
    s.idles = s.idles + 1
    save()
  end
end

Mod.on("GameFrame", function(tick) second(tick) end, {subjects = {15}})

Mod.on("UnitDamaged", function(unit, _, amount, attacker)
  local player = Unit.player(unit)
  if amount <= 0 or attacker < 0 or not isDan(player) or not enemy(player, Unit.player(attacker)) then return end
  local health, most = Unit.health(unit)
  local bare = of(player).bare
  if health - amount < HURT * most then
    say(player, "hurt")
  elseif not bare or Game.tick() - bare > BARE then
    say(player, "hat")
  end
end, {subjects = commanders})

Mod.on("UnitDestroyed", function(unit, kind, player, attacker, why)
  if why ~= 1 then return end
  local tick = Game.tick()
  lastShot = tick
  local by = attacker >= 0 and Unit.player(attacker) or nil
  if not enemy(player, by) then return end
  killer[player] = by
  local mobile, metal, armed = Read.unitType(kind, "mobile", "metal", "weapon1")
  if isDan(player) then
    if isHat[kind] then
      of(player).bare = tick
      of(player).mourned = say(player, "down")
    elseif mobile and armed and count(of(player).lost, tick, BLEED) >= BLED and say(player, "losses") then
      of(player).lost = {}
    end
  end
  if not isDan(by) then return end
  local gun = Unit.type(attacker)
  if isHat[gun] then
    load()
    s.kills = math.min(s.kills + 1, 255)
    save()
    if s.kills == 1 then say(by, "hatkill") elseif s.kills == 3 then say(by, "hattrick") end
  end
  if mobile and not Read.unitType(gun, "mobile") then
    if count(of(by).shot, tick, STORM) >= STORMED then of(by).storm = true end
  elseif not mobile and metal >= WORTH and of(by).razed ~= of(by).waves and say(by, "razed", player) then
    of(by).razed = of(by).waves
  end
end)

Mod.on("UnitCreated", function(_, _, player)
  if isDan(player) and of(player).mourned then
    of(player).mourned = false
    say(player, "newhat")
  end
end, {subjects = hatTypes})

Mod.on("UnitFinished", function(_, _, player)
  if isDan(player) then say(player, "tier2") end
end, {subjects = factories})

-- Whether nobody is left whom Dan, as `player`, fights: he has won, and that is worth more than a word on the last one.
local function won(player)
  for other = 0, 9 do
    local plays = Read.player(other, "controller")
    if plays and plays > 0 and s.gone & 1 << other == 0 and enemy(player, other) then return false end
  end
  return true
end

Mod.on("PlayerDefeated", function(player)
  load()
  if s.gone & 1 << player ~= 0 then return end
  s.gone = s.gone | 1 << player
  save()
  if isDan(player) then return say(player, "lose") end
  local by = killer[player]
  if isDan(by) then return say(by, won(by) and "win" or "knock", player) end
  for p = 0, 9 do
    if isDan(p) and s.gone & 1 << p == 0 and enemy(p, player) then return say(p, won(p) and "win" or "gone", player) end
  end
end)

-- In a match of one person this comes for that person alone.
Mod.on("MatchEnded", function(player, result)
  load()
  for p = 0, 9 do
    if isDan(p) and (p == player or s.gone & 1 << p == 0 and enemy(p, player)) then
      return say(p, (result == 1) == (p == player) and "win" or "lose")
    end
  end
end)
