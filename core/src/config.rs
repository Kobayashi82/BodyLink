//! Lo que se ajusta en la ventana: los límites de la cinta (los pone BodyLink, no K-Fitness) y los botones.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Los juegos que se conocen: identificador, nombre, ejecutable y cómo se llama el personaje.
pub const GAMES: [(&str, &str, &str, &str); 4] = [
    ("kcd2", "Kingdom Come: Deliverance II", "KingdomCome.exe", "Henry"),
    ("rdr2", "Red Dead Redemption 2", "RDR2.exe", "Arthur"),
    ("ds", "Death Stranding", "ds.exe", "Sam"),
    ("ds2", "Death Stranding 2", "DS2.exe", "Sam"),
];

/// Cómo sigue la cinta las cuestas del juego. Los de fábrica cuidan el motor de la inclinación (decidido el 15-12-2026): como
/// mucho un cambio cada 20 segundos, de 2 puntos o más, y si la cuesta se mantiene 4.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Tilt {
    /// Qué parte de la cuesta del juego (0 a 1): las suyas son muy empinadas, a menudo del 8 al 24 %.
    pub part: f64,
    /// En cuántos de los últimos metros andados se mira la cuesta.
    pub meters: f64,
    /// Segundos entre un cambio y el siguiente.
    pub every: f64,
    /// Puntos: con menos diferencia, no se mueve.
    pub step: f64,
    /// Segundos que se tiene que mantener la cuesta.
    pub hold: f64,
}

impl Default for Tilt {
    fn default() -> Self {
        Self { part: 0.33, meters: 10.0, every: 20.0, step: 2.0, hold: 4.0 }
    }
}

impl Tilt {
    fn fixed(&mut self) {
        let d = Self::default();
        let ok = |v: f64, lo: f64, hi: f64, def: f64| if v.is_finite() { v.clamp(lo, hi) } else { def };
        self.part = ok(self.part, 0.05, 1.5, d.part);
        self.meters = ok(self.meters, 3.0, 50.0, d.meters);
        self.every = ok(self.every, 5.0, 120.0, d.every);
        self.step = ok(self.step, 1.0, 6.0, d.step);
        self.hold = ok(self.hold, 0.0, 20.0, d.hold);
    }
}

/// Lo que cambia de un juego a otro. Lo demás (la cinta, los botones de BodyLink) es igual para todos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tuning {
    pub trot_at: f64,
    pub sprint_at: f64,
    pub stick_walk: f64,
    pub sprint: String,
    pub sprint_style: String,
    #[serde(default)]
    pub tilt: Tilt,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Config {
    /// km/h a los que el personaje va a tope: hasta aquí sube el stick, y a esta salta L3.
    pub run: f64,
    /// Nunca más rápido que esto, tampoco con los botones de la cinta.
    pub max_speed: f64,
    /// %. Si la cinta pasa de aquí, se baja.
    pub max_incline: f64,
    /// La cinta se inclina con las cuestas del juego (solo hacia arriba: no baja de cero).
    pub slope: bool,
    /// Al agotarse el personaje esprintando, la cinta baja a trotar.
    pub rest: bool,
    /// Cómo sigue las cuestas, en los juegos que no se conocen.
    pub tilt: Tilt,
    /// Hasta el 17-12-2026, la parte de la cuesta era una para todos los juegos: al leerla pasa a cada uno (`fixed`).
    #[serde(skip_serializing)]
    pub slope_part: Option<f64>,
    /// Desde esta velocidad real, el juego esprinta.
    pub sprint_at: f64,
    /// Desde esta velocidad de la cinta, el personaje trota; por debajo, anda.
    pub trot_at: f64,
    /// Lo que se inclina el stick para que el personaje ande (de 0 a 1). Para trotar, del todo. En Kingdom Come: Deliverance
    /// II solo hay esas dos marchas: de 0,35 a 0,68 anda, y desde 0,8 trota (medido).
    pub stick_walk: f64,
    /// Cuánto cambia la velocidad cada toque del stick, o de la cruceta.
    pub step: f64,
    /// Con el stick a fondo, cuánto cambia la velocidad pedida: km/h por segundo.
    pub throttle: f64,
    /// Lo que acelera la cinta y lo que frena, en km/h por segundo. Al recibir una orden marca ya la velocidad pedida, aunque
    /// tarde en llegar: la de verdad se calcula con esto, y el personaje va a ella.
    pub belt_rate: f64,
    pub brake_rate: f64,
    /// Pitar al entrar en manos libres, al salir y al agotarse el personaje: el mando de Stadia por Bluetooth no vibra.
    pub beep: bool,
    /// Empezar sin ventana, junto al reloj.
    pub start_hidden: bool,
    /// Cerrar la ventana la esconde; si no, sale (y para la cinta).
    pub close_hides: bool,
    /// Esconder la ventana al abrirse un juego.
    pub hide_in_game: bool,
    /// Llevar la cinta aunque no haya abierto un juego de los conocidos: para jugar a otros.
    pub any_game: bool,
    /// Si la cámara de la cinta (de K-Fitness) ve que no andas en ella, el personaje se para y la cinta va al mínimo.
    pub camera: bool,
    /// Los paneles táctiles del Steam Controller hacen de ratón, y a qué velocidad (1, la normal).
    pub pad_mouse: bool,
    pub pad_mouse_speed: f64,
    /// Segundos seguidos sin verte andar antes de hacerlo, además de los 2,5 que tarda K-Fitness en decirlo: a veces pierde los
    /// pasos un momento, y paraba a quien seguía andando (17-12-2026).
    pub camera_wait: f64,
    /// El panel a pantalla completa: en qué monitor (vacío, el que no sea el principal) y si se abre solo al empezar a jugar.
    pub panel_screen: String,
    pub panel_in_game: bool,
    /// Los juegos con algo cambiado. Los de arriba son para los juegos que no se conocen.
    pub games: BTreeMap<String, Tuning>,
    /// Los predeterminados que ha puesto el usuario, por juego (`""`, los que no se conocen). Si no hay, los de fábrica.
    pub defaults: BTreeMap<String, Tuning>,
    pub buttons: Buttons,
    /// Las marchas del personaje del juego abierto: no se guarda, la pone `for_game`.
    #[serde(skip)]
    pub gears: [f64; 4],
    /// El juego abierto anda más o menos rápido según lo que se incline el stick (Death Stranding): se inclina lo que da la
    /// velocidad que toca. Si no, solo dos marchas: `stick_walk` o a fondo.
    #[serde(skip)]
    pub analog: bool,
    /// Con `analog`: cuánto inclinar el stick para cada velocidad del personaje (km/h), medido en su juego.
    #[serde(skip)]
    pub stick_map: &'static [(f64, f64)],
}

/// Qué botón del mando real hace cada cosa, y qué botón del virtual es esprintar en el juego.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Buttons {
    /// Atajo: a la velocidad de correr, y otra vez para volver a la de antes (con la cinta en marcha).
    pub run: String,
    /// Un toque: el personaje se para y la cinta, al mínimo. Mantenido: la cinta se para y el mando pasa tal cual.
    pub pause: String,
    /// Manos libres, y volver: el stick mueve al personaje y la cinta va al mínimo (coger flores, andar por una casa).
    pub hands: String,
    /// La cruceta arriba y abajo cambia la velocidad.
    pub dpad_speed: bool,
    /// El botón de esprintar del juego.
    pub sprint: String,
    /// `hold`: se mantiene pulsado mientras se corre; `toggle`: una pulsación al empezar y otra al acabar; `tap`: pulsado
    /// seguido para esprintar, y mantenido para trotar (Red Dead Redemption 2).
    pub sprint_style: String,
}

impl Default for Config {
    fn default() -> Self {
        Self { run: 6.0, max_speed: 8.0, max_incline: 15.0, slope: true, rest: true, tilt: Tilt::default(), slope_part: None, sprint_at: 4.5, trot_at: 2.5, stick_walk: 0.55, step: 0.5, throttle: 1.0, belt_rate: 0.8, brake_rate: 0.8, beep: true, start_hidden: false, close_hides: true, hide_in_game: false, any_game: false, camera: true, pad_mouse: true, pad_mouse_speed: 1.0, camera_wait: 4.0, panel_screen: String::new(), panel_in_game: false, games: BTreeMap::new(), defaults: BTreeMap::new(), buttons: Buttons::default(), gears: KCD2, analog: false, stick_map: &[] }
    }
}

impl Default for Buttons {
    fn default() -> Self {
        Self { run: "L3".into(), pause: "Stadia".into(), hands: "Asistente".into(), dpad_speed: false, sprint: "L3".into(), sprint_style: "hold".into() }
    }
}

/// Las marchas del personaje, en km/h: lo más despacio que se le hace ir, y a tope andando, trotando y esprintando.
/// Kingdom Come: Deliverance II, medido.
const KCD2: [f64; 4] = [2.0, 6.6, 12.0, 22.0];
/// Red Dead Redemption 2, medido con el mod (2026-12-15): con el stick a fondo anda a paso vivo (7,4; a medias, 4,8), con A
/// mantenido corre (14,5) y pulsándolo seguido esprinta (24,4).
const RDR2: [f64; 4] = [2.0, 7.4, 14.5, 24.4];

/// Death Stranding, medido con la cinta simulada (2026-12-15): por debajo de 0,27 Sam se para; de 0,27 a 0,35 anda a su
/// paso, 5,3 km/h, y no hay otro más lento (agarrado a las correas tampoco); a fondo, 13. Esprintando (L3, una pulsación),
/// 22,7. Decisión del usuario: andando en la cinta, Sam a su paso (5,3 a 6); trotando, sube hasta 13.
const DS: [f64; 4] = [5.3, 6.0, 13.0, 22.7];
/// Lo que hay que inclinar el stick en Death Stranding para cada velocidad de Sam (km/h), medido.
const DS_STICK: [(f64, f64); 6] = [(5.3, 0.3), (5.8, 0.4), (8.5, 0.6), (10.0, 0.75), (12.0, 0.9), (13.0, 1.0)];
/// Death Stranding 2, medido igual (2026-12-15), con y sin exoesqueleto (andando y trotando, lo mismo): por debajo de 0,3 se
/// para; 0,3 → 6, 0,4 → 7,2, 0,55 → 8,5, 0,75 → 11,5 y a fondo 14,5. L3 (una pulsación) esprinta a 21 sin exoesqueleto y a 32
/// con él. El modo andar del teclado (y el mod 84) no baja de 5: no se usa.
const DS2: [f64; 4] = [6.0, 6.5, 14.5, 21.0];
const DS2_STICK: [(f64, f64); 5] = [(6.0, 0.3), (7.2, 0.4), (8.5, 0.55), (11.5, 0.75), (14.5, 1.0)];

/// Las de cada juego; para los demás, las de Kingdom Come.
pub fn gears(game: &str) -> [f64; 4] {
    match game {
        "rdr2" => RDR2,
        "ds" => DS,
        "ds2" => DS2,
        _ => KCD2,
    }
}

impl Config {
    /// A cuántos km/h va el personaje con la cinta a `speed`: escalado, para que su sprint no sea correr a tope en la cinta.
    /// Sin saltos: cada marcha empieza donde acaba la anterior.
    pub fn character(&self, speed: f64) -> f64 {
        let [slow, walk, trot, sprint] = self.gears;
        let points = [(0.8, slow), (self.trot_at, walk), (self.sprint_at, trot), (self.run, sprint)];
        for w in points.windows(2) {
            let ((b0, h0), (b1, h1)) = (w[0], w[1]);
            if speed < b1 {
                return h0 + (h1 - h0) * ((speed - b0) / (b1 - b0)).max(0.0);
            }
        }
        sprint
    }

    /// Cuánto se inclina el stick para que el personaje acompañe a la cinta a estos km/h. `trotting`: ya iba trotando, y en el
    /// borde no cambia de marcha a cada momento.
    pub fn stick(&self, speed: f64, trotting: bool) -> f64 {
        if self.analog {
            let (v, m) = (self.character(speed), if self.stick_map.len() >= 2 { self.stick_map } else { &DS_STICK[..] });
            let i = m.iter().position(|p| p.0 >= v).unwrap_or(m.len() - 1).max(1);
            let ((v0, s0), (v1, s1)) = (m[i - 1], m[i]);
            return (s0 + (s1 - s0) * ((v - v0) / (v1 - v0))).clamp(self.stick_walk, 1.0);
        }
        if speed >= self.trot_at - if trotting { 0.3 } else { 0.0 } { 1.0 } else { self.stick_walk }
    }

    /// Los ajustes de un juego: los que se hayan cambiado o, si no, sus predeterminados. `""`, los de los juegos que no se
    /// conocen.
    pub fn tuning(&self, game: &str) -> Tuning {
        if game.is_empty() {
            return Tuning { trot_at: self.trot_at, sprint_at: self.sprint_at, stick_walk: self.stick_walk, sprint: self.buttons.sprint.clone(), sprint_style: self.buttons.sprint_style.clone(), tilt: self.tilt.clone() };
        }
        self.games.get(game).cloned().unwrap_or_else(|| self.base(game))
    }

    /// Los predeterminados de un juego: los que haya puesto el usuario o, si no, los de fábrica.
    pub fn base(&self, game: &str) -> Tuning {
        self.defaults.get(game).cloned().unwrap_or_else(|| self.factory(game))
    }

    /// Los que trae BodyLink. Trotar y esprintar, en proporción a la velocidad a tope: a 6 km/h, 2,5 y 4,5.
    pub fn factory(&self, game: &str) -> Tuning {
        let at = |v: f64| ((0.8 + (v - 0.8) * (self.run - 0.8) / 5.2) * 100.0).round() / 100.0;
        let (stick, sprint, style) = match game {
            // Red Dead Redemption 2, medido (2026-12-15): el stick siempre a fondo, A mantenido para correr y seguido para esprintar.
            "rdr2" => (1.0, "A", "tap"),
            // Death Stranding (los dos), medido: el stick progresivo desde 0,3, y L3 una pulsación para esprintar.
            "ds" | "ds2" => (0.3, "L3", "toggle"),
            _ => (0.55, "L3", "hold"),
        };
        Tuning { trot_at: at(2.5), sprint_at: at(4.5), stick_walk: stick, sprint: sprint.into(), sprint_style: style.into(), tilt: Tilt::default() }
    }

    /// Los ajustes de este juego no son sus predeterminados.
    pub fn changed(&self, game: &str) -> bool {
        let (a, b) = (self.tuning(game), self.base(game));
        // Los redondeos al cambiar la velocidad a tope no cuentan.
        let far = |x: f64, y: f64| (x - y).abs() > 0.025;
        far(a.trot_at, b.trot_at) || far(a.sprint_at, b.sprint_at) || far(a.stick_walk, b.stick_walk) || a.sprint != b.sprint || a.sprint_style != b.sprint_style || a.tilt != b.tilt
    }

    /// La configuración con lo de este juego puesto.
    pub fn for_game(&self, game: Option<&str>) -> Config {
        let mut c = self.clone();
        if let Some(g) = game {
            let t = self.tuning(g);
            (c.trot_at, c.sprint_at, c.stick_walk) = (t.trot_at, t.sprint_at, t.stick_walk);
            (c.buttons.sprint, c.buttons.sprint_style, c.tilt) = (t.sprint, t.sprint_style, t.tilt);
            (c.gears, c.analog) = (gears(g), matches!(g, "ds" | "ds2"));
            c.stick_map = match g {
                "ds" => &DS_STICK,
                "ds2" => &DS2_STICK,
                _ => &[],
            };
        }
        c
    }

    /// Lo que no tiene sentido, a algo que sí: velocidades dentro de lo que da la cinta y en orden.
    pub fn fixed(mut self) -> Self {
        if let Some(part) = self.slope_part.take() {
            self.tilt.part = part;
            if (part - Tilt::default().part).abs() > 0.001 {
                for (id, ..) in GAMES {
                    let mut t = self.tuning(id);
                    t.tilt.part = part;
                    self.games.insert(id.into(), t);
                }
            }
        }
        self.tilt.fixed();
        let d = Self::default();
        let ok = |v: f64, lo: f64, hi: f64, def: f64| if v.is_finite() { v.clamp(lo, hi) } else { def };
        self.max_speed = ok(self.max_speed, 1.5, 12.0, d.max_speed);
        self.run = ok(self.run, 0.8, self.max_speed, d.run);
        // En orden: andar, trotar, esprintar y a tope.
        self.run = self.run.max(1.4);
        self.sprint_at = ok(self.sprint_at, 1.2, self.run - 0.1, d.sprint_at.min(self.run - 0.1));
        self.max_incline = ok(self.max_incline, 0.0, 15.0, d.max_incline);
        self.trot_at = ok(self.trot_at, 1.0, self.sprint_at - 0.1, d.trot_at.min(self.sprint_at - 0.1));
        self.stick_walk = ok(self.stick_walk, 0.1, 1.0, d.stick_walk);
        self.step = ok(self.step, 0.1, 2.0, d.step);
        self.throttle = ok(self.throttle, 0.2, 3.0, d.throttle);
        self.games.retain(|id, _| GAMES.iter().any(|g| g.0 == id));
        self.defaults.retain(|id, _| id.is_empty() || GAMES.iter().any(|g| g.0 == id));
        let run = self.run;
        for t in self.games.values_mut().chain(self.defaults.values_mut()) {
            t.sprint_at = ok(t.sprint_at, 1.2, run - 0.1, self.sprint_at);
            t.trot_at = ok(t.trot_at, 1.0, t.sprint_at - 0.1, self.trot_at.min(t.sprint_at - 0.1));
            t.stick_walk = ok(t.stick_walk, 0.1, 1.0, d.stick_walk);
            t.tilt.fixed();
        }
        self.pad_mouse_speed = ok(self.pad_mouse_speed, 0.2, 4.0, d.pad_mouse_speed);
        self.camera_wait = ok(self.camera_wait, 0.0, 20.0, d.camera_wait);
        self.brake_rate = ok(self.brake_rate, 0.05, 5.0, d.brake_rate);
        self.belt_rate = ok(self.belt_rate, 0.05, 5.0, d.belt_rate);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_game_has_its_own() {
        let mut c = Config { stick_walk: 0.6, ..Config::default() };
        assert_eq!(c.for_game(None), c);
        assert_eq!(c.for_game(Some("kcd2")).stick_walk, 0.55, "cada juego, por su cuenta");
        assert_eq!(c.for_game(Some("rdr2")).buttons.sprint, "A");
        c.games.insert("rdr2".into(), Tuning { stick_walk: 0.3, sprint_at: 99.0, ..c.tuning("rdr2") });
        c.games.insert("otro".into(), c.tuning("ds"));
        let c = c.fixed();
        let g = c.for_game(Some("rdr2"));
        assert_eq!((g.stick_walk, g.sprint_at, c.stick_walk), (0.3, c.run - 0.1, 0.6));
        assert_eq!(c.games.len(), 1, "los que no se conocen, fuera");
        // A 8 km/h, los de fábrica son los de siempre, en proporción.
        let mut c = Config { run: 8.0, trot_at: 3.15, sprint_at: 5.92, ..Config::default() }.fixed();
        assert_eq!((c.factory("kcd2").trot_at, c.factory("").sprint_at), (3.15, 5.92));
        assert!(!c.changed("") && !c.changed("ds2"));
        // Cambiar algo, hacerlo predeterminado, y volver a lo de fábrica.
        let mine = Tuning { trot_at: 4.0, ..c.tuning("ds2") };
        c.games.insert("ds2".into(), mine.clone());
        assert!(c.changed("ds2") && !c.changed("ds"));
        c.defaults.insert("ds2".into(), mine.clone());
        c.games.remove("ds2");
        assert!(!c.changed("ds2") && c.tuning("ds2") == mine && c.for_game(Some("ds2")).trot_at == 4.0);
        c.defaults.remove("ds2");
        assert_eq!(c.tuning("ds2").trot_at, 3.15);
        // La parte de la cuesta, cuando era una para todos: la conserva cada juego, y no se guarda más.
        let old: Config = serde_json::from_str(r#"{"run":8,"trotAt":3.15,"sprintAt":5.92,"slopePart":1.0}"#).unwrap();
        let c = old.fixed();
        assert_eq!((c.tilt.part, c.for_game(Some("kcd2")).tilt.part, c.tuning("rdr2").sprint.as_str()), (1.0, 1.0, "A"));
        assert!(c.changed("kcd2") && c.base("kcd2").tilt.part == 0.33);
        let text = serde_json::to_string(&c).unwrap();
        assert!(!text.contains("slopePart") && serde_json::from_str::<Config>(&text).unwrap().fixed() == c);
        // Una configuración guardada antes de los perfiles sigue valiendo.
        let old: Config = serde_json::from_str(r#"{"run":8,"stickWalk":0.5}"#).unwrap();
        assert_eq!((old.run, old.stick_walk, old.games.len()), (8.0, 0.5, 0));
    }
}
