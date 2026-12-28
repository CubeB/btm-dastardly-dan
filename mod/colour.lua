-- Dastardly Dan is dark purple, whatever colour his place in the match has: for everyone who looks at him.

local PLACE = 184320 - 64     -- where hats.lua writes who he is
local KNOWN = 1 << 31
local PURPLE = {74, 20, 112}  -- red, green and blue

local done = false

-- Once a frame. A mod has one callback for that: chat.lua, which comes after this, puts its own there and calls this one from it.
function Colour()
  if done then return end
  local bits = string.unpack("<I4", Store.read(PLACE, 4))
  if bits & KNOWN == 0 then return end
  for player = 0, 9 do
    if bits & 1 << player ~= 0 then Draw.playerColor(player, table.unpack(PURPLE)) end
  end
  done = true
end

Client.on("frame", Colour)
