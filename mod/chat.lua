-- Dan in the chat, on this player's screen: the lines that talk.lua picks, and his answers to what people write to everyone. Every
-- player's computer runs this with the same store and the same chat, so everyone reads the same, but for what a colour is called: that
-- goes by what this screen shows.
if not Client.message then return end   -- a btm in which mods can't write in the chat

local TICKS = 30
local MINUTE = 60 * TICKS
local PAUSE = 2 * TICKS       -- he thinks for this long before he answers
local LATE = 3 * TICKS        -- a line older than this, as in a loaded game, isn't shown

-- What he answers, by what somebody writes to him.
local REPLIES = {
  greeting = {
    "Hello. Nice base. Shame about it.",
    "Evening. Don't get up, this won't take long.",
    "Good luck. One of us will need it.",
  },
  gg = {
    "Good game? I'm not finished with it yet.",
    "Speak for yourself. I'm having a great game.",
  },
  insult = {
    "Harsh. The hat heard that.",
    "I've been called worse by better.",
    "Say that again, but with an army.",
  },
  threat = {
    "Please do. The towers need the exercise.",
    "Bring a map. People get lost in the towers.",
    "Lovely. Shall I leave the light on?",
  },
  peace = {
    "Peace? In this hat?",
    "I'd love a truce. Straight after this.",
  },
  turtle = {
    "I'm not hiding. I'm marinating.",
    "It isn't camping if you own the place.",
  },
  praise = {
    "Flattery noted. Attack unchanged.",
    "I know. But do go on.",
  },
  hat = {
    "Eyes off the hat.",
    "It's vintage. So are your tactics.",
    "You couldn't pull it off.",
  },
  question = {
    "Ask the hat. It does the thinking.",
    "I could tell you, but then I'd have to flatten you.",
    "Yes. No. Look behind you.",
  },
  bye = {
    "Leaving already? You haven't met the good guns.",
  },
  called = {
    "You called?",
    "I'm busy winning. Make it quick.",
    "Noted, and ignored.",
  },
}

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

-- What colours are called: the game's ten, and more that a player can have in their place. No name is longer than the lines have room for.
local COLOURS = {
  {"Blue", 23, 71, 231}, {"Red", 211, 43, 0}, {"White", 255, 255, 255}, {"Green", 27, 159, 19}, {"Dark Blue", 7, 31, 123},
  {"Purple", 155, 119, 191}, {"Yellow", 255, 255, 0}, {"Black", 0, 0, 0}, {"Light Blue", 131, 183, 207}, {"Tan", 171, 171, 131},
  {"Purple", 74, 20, 112}, {"Purple", 150, 40, 220}, {"Orange", 255, 128, 0}, {"Pink", 255, 110, 190}, {"Brown", 115, 65, 20},
  {"Grey", 128, 128, 128}, {"Dark Red", 110, 0, 0}, {"Dark Green", 0, 80, 15}, {"Lime", 170, 255, 40}, {"Turquoise", 0, 205, 195},
}

-- What a computer player is called: the colour it is shown in here.
local function colour(player)
  local r, g, b = Draw.rgb(Draw.color(tonumber(player)))
  local best, least
  for _, c in ipairs(COLOURS) do
    local x, y, z = 255 * r - c[2], 255 * g - c[3], 255 * b - c[4]
    local far = 2 * x * x + 4 * y * y + 3 * z * z   -- the eye tells greens apart best, and reds least
    if not least or far < least then best, least = c[1], far end
  end
  return best
end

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
      Client.message("<Dan> " .. text:gsub("\1(%d)", colour), player)
    end
  end
  if waiting and tick >= waiting.due then
    spoke = tick
    Client.message("<Dan> " .. waiting.text, waiting.player)
    waiting = nil
  end
end)
