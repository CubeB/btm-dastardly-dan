-- Dan in the chat, on this player's screen: the lines that talk.lua picks, and his answers to what people write to everyone. Every
-- player's computer runs this with the same store and the same chat, so everyone reads the same.
if not Client.message then return end   -- a btm in which mods can't write in the chat

local TICKS = 30
local MINUTE = 60 * TICKS
local PAUSE = 2 * TICKS       -- he thinks for this long before he answers
local LATE = 3 * TICKS        -- a line older than this, as in a loaded game, isn't shown

-- What he answers, by what somebody writes to him.
local REPLIES = {}

-- What is about him, whatever else is in the line; and what he answers also without his name, when it is all that was written.
local HIM = {"dan", "dastardly", "hat"}
local SHORT = 4               -- the most words of such a line

-- The kinds of answers, the first that fits. A line fits one that has any of its words.
local KINDS = {
  {"peace", "peace", "truce", "ally", "allies", "mercy", "friends"},
  {"threat", "kill", "attack", "attacking", "coming", "destroy", "crush", "revenge", "dead", "die"},
  {"insult", "noob", "bad", "stupid", "suck", "sucks", "trash", "rubbish", "idiot", "ugly", "loser", "useless", "boring", "easy"},
  {"turtle", "turtle", "turtling", "camping", "camper", "coward", "scared", "hiding", "chicken", "towers"},
  {"bye", "bye", "leaving", "quit", "goodnight", "gtg"},
  {"praise", "nice", "wow", "impressive", "wp", "thanks", "ty", "love", "good", "great"},
  {"gg", "gg", "ggs"},
  {"greeting", "hi", "hello", "hey", "evening", "morning", "hiya", "yo", "glhf", "gl", "hf", "luck"},
  {"hat", "hat"},
}
local ALONE = {gg = true, greeting = true}   -- the kinds he answers without his name

-- Where talk.lua keeps what is said (`TALK` and `HEAD` there).
local TALK, HEAD = 184320, "<I4I4BBBs1"

local seen, spoke             -- the last line shown, and the tick of the last line or answer
local waiting                 -- an answer: `due`, `player`, `text`
local used = {}               -- how many answers of each kind he has given

local function kindOf(text)
  local words, n = {}, 0
  for word in text:lower():gmatch("%a+") do words[word], n = true, n + 1 end
  local him = false
  for _, word in ipairs(HIM) do him = him or words[word] end
  if not him and n > SHORT then return end
  for _, kind in ipairs(KINDS) do
    if him or ALONE[kind[1]] then
      for i = 2, #kind do
        if words[kind[i]] then return kind[1] end
      end
    end
  end
  return him and (text:find("?", 1, true) and "question" or "called") or nil
end

Client.on("chat", function(line)
  local tick = Client.tick()
  if waiting or spoke and tick - spoke < MINUTE then return end
  local _, _, _, speaker, seed = string.unpack(HEAD, Store.read(TALK, 80))
  if speaker > 9 or line.player == speaker then return end
  local kind = kindOf(line.text)
  local answers = kind and REPLIES[kind] or {}
  local n = used[kind] or 0
  if n >= #answers then return end
  used[kind] = n + 1
  waiting = {due = tick + PAUSE, player = speaker, text = answers[(seed + n) % #answers + 1]}
end)

Client.on("frame", function()
  Colour()                    -- colour.lua's part of the frame
  local tick = Client.tick()
  local count, at, player, _, _, text = string.unpack(HEAD, Store.read(TALK, 80))
  if count ~= seen then
    seen = count
    if count > 0 and tick - at <= LATE and not waiting and (not spoke or tick - spoke >= MINUTE) then
      spoke = tick
      Client.message("<Dan> " .. text, player)
    end
  end
  if waiting and tick >= waiting.due then
    spoke = tick
    Client.message("<Dan> " .. waiting.text, waiting.player)
    waiting = nil
  end
end)
