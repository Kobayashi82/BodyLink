-- BodyLink para Kingdom Come: Deliverance II.
--
-- Cada cuarto de segundo escribe en kcd.log una línea con la posición del personaje y su estado, que el programa
-- BodyLink lee para poner la cuesta de la cinta según el terreno y pasar a pausa en combate, diálogos o a caballo.
-- No cambia nada del juego. Formato de cada línea:
--   [BodyLink] pos <x> <y> <z> c=<combate> d=<diálogo> m=<a caballo>      (1 sí, 0 no, -1 no se sabe)
-- Al empezar escribe también qué funciones del juego encuentra ([BodyLink] prueba ...), para saber qué se puede usar.

BodyLink = BodyLink or {}
BodyLink.ms = 250
-- Solo se escribe al moverse esto (metros) o al cambiar de estado; y, aun quieto, cada 2 segundos.
BodyLink.paso = 0.05
BodyLink.latido = 2000

local function log(s)
  System.LogAlways("[BodyLink] " .. s)
end

-- 1 o 0 si la función existe y responde; -1 si no.
local function pregunta(f)
  local ok, v = pcall(f)
  if not ok then return -1 end
  return v and 1 or 0
end

local function existe(t, k)
  local ok, v = pcall(function() return t[k] end)
  return ok and v ~= nil
end

function BodyLink.Prueba()
  local p = player
  log("prueba player=" .. tostring(p ~= nil) .. " io=" .. tostring(io ~= nil) .. " Script.SetTimer=" .. tostring(existe(Script, "SetTimer")))
  if p then
    log("prueba GetWorldPos=" .. tostring(existe(p, "GetWorldPos")) .. " GetPos=" .. tostring(existe(p, "GetPos"))
      .. " human=" .. tostring(p.human ~= nil) .. " soul=" .. tostring(p.soul ~= nil))
    BodyLink.probado = true
  end
end

function BodyLink.Posicion(p)
  local ok, pos = pcall(function() return p:GetWorldPos() end)
  if ok and pos then return pos end
  ok, pos = pcall(function() return p:GetPos() end)
  if ok and pos then return pos end
  return nil
end

function BodyLink.Vuelta()
  local p = player
  if p and not BodyLink.probado then BodyLink.Prueba() end
  if p then
    local pos = BodyLink.Posicion(p)
    if pos then
      local c = pregunta(function() return p.soul:IsInCombatDanger() end)
      local d = pregunta(function() return p.human:IsInDialog() end)
      local m = pregunta(function() return p.human:IsMounted() end)
      local estado = c .. d .. m
      local a = BodyLink.ultima
      local lejos = not a or math.abs(pos.x - a.x) + math.abs(pos.y - a.y) + math.abs(pos.z - a.z) > BodyLink.paso
      BodyLink.callado = (BodyLink.callado or 0) + BodyLink.ms
      if lejos or estado ~= BodyLink.estado or BodyLink.callado >= BodyLink.latido then
        log(string.format("pos %.2f %.2f %.2f c=%d d=%d m=%d", pos.x, pos.y, pos.z, c, d, m))
        BodyLink.ultima = { x = pos.x, y = pos.y, z = pos.z }
        BodyLink.estado = estado
        BodyLink.callado = 0
      end
    end
  end
  BodyLink.timer = Script.SetTimer(BodyLink.ms, BodyLink.Vuelta)
end

-- Para volver a empezar a mano desde la consola, si algún día se para.
System.AddCCommand("bodylink_start", "BodyLink.Empieza()", "BodyLink: vuelve a escribir la posicion en kcd.log")

function BodyLink.Empieza()
  if BodyLink.timer then pcall(function() Script.KillTimer(BodyLink.timer) end) end
  BodyLink.probado = false
  log("empieza")
  BodyLink.Vuelta()
end

BodyLink.Empieza()
