-- BodyLink para Kingdom Come: Deliverance II.
--
-- Cada cuarto de segundo escribe en kcd.log una línea con la posición del personaje y su estado, que el programa
-- BodyLink lee para poner la cuesta de la cinta según el terreno y pasar a pausa en combate, diálogos o a caballo.
-- El juego ejecuta scripts/mods/<id del mod>.lua al final, con todo montado. Lo de Scripts/Startup corre antes, y ahí ni
-- los temporizadores ni los avisos de UIAction llegan nunca (probado).
-- Y lee de BodyLink el tope de velocidad del personaje (orden.lua, en la carpeta del mod), para que vaya con la cinta. Solo
-- cambia eso (p_max_player_velocity), y lo devuelve a lo normal si BodyLink calla. Formato de cada línea:
--   [BodyLink] pos <x> <y> <z> c=<combate> d=<diálogo> m=<a caballo> h=<rumbo, en grados> s=<aguante> t=<segundos>      (1 sí, 0 no, -1 no se sabe)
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

-- Hacia dónde mira, en grados: 0 hacia +x y 90 hacia +y. nil si no se puede saber.
function BodyLink.Rumbo(p)
  local ok, v = pcall(function() return p:GetDirectionVector(1) end)
  if not ok or not v or (math.abs(v.x) + math.abs(v.y)) < 0.01 then return nil end
  return math.deg(math.atan2(v.y, v.x))
end

-- El aguante que queda. nil si no se puede saber.
function BodyLink.Aguante(p)
  local ok, v = pcall(function() return p.soul:GetState("stamina") end)
  return ok and type(v) == "number" and v or nil
end

function BodyLink.Mira()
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
      local h = BodyLink.Rumbo(p)
      local s = BodyLink.Aguante(p)
      local giro = h and BodyLink.rumbo and math.abs((h - BodyLink.rumbo + 540) % 360 - 180) > 15
      BodyLink.callado = (BodyLink.callado or 0) + BodyLink.ms
      if lejos or giro or estado ~= BodyLink.estado or BodyLink.callado >= BodyLink.latido then
        log(string.format("pos %.2f %.2f %.2f c=%d d=%d m=%d%s%s t=%.2f", pos.x, pos.y, pos.z, c, d, m, h and string.format(" h=%.0f", h) or "", s and string.format(" s=%.1f", s) or "", os.clock()))
        BodyLink.ultima = { x = pos.x, y = pos.y, z = pos.z }
        BodyLink.estado = estado
        BodyLink.rumbo = h
        BodyLink.callado = 0
      end
    end
  end
end

-- Cada vuelta programa la siguiente.
function BodyLink.Vuelta()
  BodyLink.timer = Script.SetTimerForFunction(BodyLink.ms, "BodyLink.Vuelta")
  local ok, e = pcall(BodyLink.Mira)
  if not ok and e ~= BodyLink.fallo then
    BodyLink.fallo = e
    log("error " .. tostring(e))
  end
end

-- El tope de velocidad que pide BodyLink, en m/s. `n` cambia cada medio segundo: si se para, BodyLink se ha cerrado.
BodyLink.normal = 150
function BodyLink.Escucha()
  BodyLink.oido = Script.SetTimerForFunction(100, "BodyLink.Escucha")
  local ok, f = pcall(loadfile, "Mods/bodylink/orden.lua")
  if ok and f then pcall(f) end
  if BodyLink.n ~= BodyLink.n_vista then
    BodyLink.n_vista, BodyLink.mudo = BodyLink.n, 0
  else
    BodyLink.mudo = (BodyLink.mudo or 0) + 1
  end
  local tope = BodyLink.tope or BodyLink.normal
  -- En el aire, sin tope: si no, caería flotando.
  local aire = false
  pcall(function() aire = player.actor:IsFlying() end)
  if BodyLink.mudo > 20 or (aire and aire ~= 0) then tope = BodyLink.normal end
  if tope ~= BodyLink.puesto then
    System.SetCVar("p_max_player_velocity", tope)
    BodyLink.puesto = tope
  end
end

-- Para volver a empezar a mano desde la consola, si algún día se para.
System.AddCCommand("bodylink_start", "BodyLink.Empieza()", "BodyLink: vuelve a escribir la posicion en kcd.log")

function BodyLink.Empieza(motivo)
  if BodyLink.timer then pcall(Script.KillTimer, BodyLink.timer) end
  BodyLink.probado, BodyLink.ultima, BodyLink.estado, BodyLink.fallo = false, nil, nil, nil
  log("empieza (" .. tostring(motivo or "a mano") .. ")")
  BodyLink.Vuelta()
  if BodyLink.oido then pcall(Script.KillTimer, BodyLink.oido) end
  -- Lo que quedara de otra vez no vale hasta que BodyLink lo cambie.
  BodyLink.mudo, BodyLink.puesto = 99, nil
  pcall(function() loadfile("Mods/bodylink/orden.lua")() end)
  BodyLink.n_vista = BodyLink.n
  BodyLink.Escucha()
end

-- Al cargar una partida se pierden los temporizadores: se empieza cuando el juego avisa de que ya se puede jugar.
function BodyLink:OnGameplayStarted()
  BodyLink.Empieza("partida")
end

local ok, e = pcall(function()
  UIAction.RegisterEventSystemListener(BodyLink, "System", "OnGameplayStarted", "OnGameplayStarted")
end)
log("cargado, aviso de partida=" .. tostring(ok) .. (ok and "" or " " .. tostring(e)))
