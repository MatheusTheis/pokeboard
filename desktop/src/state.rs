//! Regras puras, iguais às de src/pokeidle/state.js: estado salvo, divisão da tela, encaixe do jogo, som e economia.
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// Regra do jogo: até 4 contas por pessoa e 4 conectadas por rede.
pub const MAX_ACCOUNTS: usize = 4;
const PC: [(f64, f64); 1] = [(1281.0, 860.0)];
const MOBILE: [(f64, f64); 2] = [(760.0, 380.0), (360.0, 560.0)];
const PC_FLOOR: f64 = 0.62;
const ZOOM_MIN: f64 = 0.3;
const ZOOM_MAX: f64 = 2.0;
const ZOOM_STEP: f64 = 0.05;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Visual { Auto, Pc, Mobile }

#[derive(Clone, PartialEq, Debug)]
pub struct State {
    pub slots: Vec<usize>,
    pub names: [String; MAX_ACCOUNTS],
    pub nicks: [String; MAX_ACCOUNTS],
    pub focus: bool,
    pub main: usize,
    pub zoom_adjust: f64,
    pub visual: Visual,
    pub economy: bool,
    pub sound: BTreeMap<usize, bool>,
    pub retro: bool,
    pub retro_off_slots: Vec<usize>,
    pub retro_off_screens: Vec<String>,
    /// Fechar a janela deixa o jogo rodando na bandeja.
    pub tray: bool,
    /// Posição da janela: esquerda, topo, direita, base, maximizada (1).
    pub window: Option<[i32; 5]>,
    /// Todas as contas num processo só do navegador: gasta menos memória; desligue se as contas engasgarem juntas.
    pub one_process: bool,
}

fn slots_ok(v: &Value) -> Vec<usize> {
    let mut out: Vec<usize> = v.as_array().into_iter().flatten().filter_map(Value::as_u64).map(|n| n as usize).filter(|n| *n < MAX_ACCOUNTS).collect();
    out.sort_unstable();
    out.dedup();
    out
}
fn text(v: &Value, max: usize) -> String {
    v.as_str().unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" ").chars().take(max).collect()
}

impl State {
    /// O arquivo pode ter sido editado à mão: cada campo é validado.
    pub fn from_json(s: &Value, known_screen: impl Fn(&str) -> bool) -> State {
        let mut slots = slots_ok(&s["slots"]);
        if slots.is_empty() { slots = vec![0, 1]; }
        let main = s["main"].as_u64().map(|n| n as usize).filter(|n| slots.contains(n)).unwrap_or(slots[0]);
        let mut screens: Vec<String> = Vec::new();
        for id in s["retro"]["offScreens"].as_array().into_iter().flatten().filter_map(Value::as_str) {
            if known_screen(id) && !screens.iter().any(|x| x == id) { screens.push(id.into()); }
        }
        State {
            names: std::array::from_fn(|i| text(&s["names"][i], 24)),
            nicks: std::array::from_fn(|i| text(&s["nicks"][i], 40)),
            focus: s["layout"] == "focus",
            main,
            zoom_adjust: s["zoomAdjust"].as_f64().filter(|n| *n > 0.0).unwrap_or(1.0).clamp(0.3, 3.0),
            visual: match s["visual"].as_str() { Some("pc") => Visual::Pc, Some("celular") => Visual::Mobile, _ => Visual::Auto },
            economy: s["economy"] == true,
            sound: (0..MAX_ACCOUNTS).filter_map(|i| Some((i, s["sound"][i.to_string()].as_bool()?))).collect(),
            retro: s["retro"]["on"] != false,
            retro_off_slots: slots_ok(&s["retro"]["offSlots"]),
            retro_off_screens: screens,
            tray: s["tray"] != false,
            window: serde_json::from_value::<[i32; 5]>(s["window"].clone()).ok().filter(|r| r[2] - r[0] >= 400 && r[3] - r[1] >= 300),
            one_process: s["oneProcess"] != false,
            slots,
        }
    }
    pub fn to_json(&self) -> Value {
        json!({
            "slots": self.slots, "names": self.names, "nicks": self.nicks, "layout": if self.focus { "focus" } else { "grid" }, "main": self.main,
            "zoomAdjust": self.zoom_adjust, "visual": match self.visual { Visual::Auto => "auto", Visual::Pc => "pc", Visual::Mobile => "celular" },
            "economy": self.economy, "sound": self.sound.iter().map(|(k, v)| (k.to_string(), Value::Bool(*v))).collect::<serde_json::Map<_, _>>(),
            "retro": { "on": self.retro, "offSlots": self.retro_off_slots, "offScreens": self.retro_off_screens }, "tray": self.tray,
            "window": self.window, "oneProcess": self.one_process,
        })
    }
    pub fn name(&self, slot: usize) -> String {
        [&self.names[slot], &self.nicks[slot]].into_iter().find(|n| !n.is_empty()).cloned().unwrap_or_else(|| format!("Conta {}", slot + 1))
    }
    pub fn is_retro(&self, slot: usize) -> bool { self.retro && !self.retro_off_slots.contains(&slot) }
    pub fn has_sound(&self, slot: usize) -> bool { self.sound.get(&slot).copied().unwrap_or(slot == self.main) }
    /// Quem não é a principal poupa desenho com a economia ligada; quem está escondido, sempre.
    pub fn in_economy(&self, slot: usize, window_visible: bool) -> bool {
        !window_visible || (slot != self.main && (self.economy || self.focus))
    }
}

pub fn toggle<T: PartialEq>(list: &mut Vec<T>, item: T) {
    match list.iter().position(|x| *x == item) { Some(i) => { list.remove(i); } None => list.push(item) }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cell { pub slot: usize, pub x: i32, pub y: i32, pub w: i32, pub h: i32, pub visible: bool }

/// 1 conta: tela cheia. 2: lado a lado. 3 ou 4: 2×2. No Foco, só a principal aparece.
pub fn cells(w: i32, h: i32, top: i32, gap: i32, st: &State) -> Vec<Cell> {
    let (ax, ay, aw, ah) = (gap, top + gap, w - gap * 2, h - top - gap * 2);
    if st.focus {
        return st.slots.iter().map(|&slot| Cell { slot, x: ax, y: ay, w: aw, h: ah, visible: slot == st.main }).collect();
    }
    let cols = if st.slots.len() == 1 { 1 } else { 2 };
    let rows = if st.slots.len() <= 2 { 1 } else { 2 };
    let (cw, ch) = ((aw - gap * (cols - 1)) / cols, (ah - gap * (rows - 1)) / rows);
    st.slots.iter().enumerate().map(|(i, &slot)| {
        let i = i as i32;
        Cell { slot, x: ax + (i % cols) * (cw + gap), y: ay + (i / cols) * (ch + gap), w: cw, h: ch, visible: true }
    }).collect()
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Fit { pub mobile: bool, pub auto: f64, pub zoom: f64 }

/// Tela do jogo (computador ou celular) e zoom para um painel de w×h em px CSS.
pub fn fit(w: f64, h: f64, visual: Visual, adjust: f64) -> Fit {
    let scale = |list: &[(f64, f64)]| list.iter().map(|(sw, sh)| (w / sw).min(h / sh).min(1.0)).fold(f64::MIN, f64::max);
    let pc = visual == Visual::Pc || (visual == Visual::Auto && scale(&PC) >= PC_FLOOR);
    let auto = scale(if pc { &PC } else { &MOBILE }).max(ZOOM_MIN);
    let zoom = ((auto * adjust * 100.0 + 1e-6).floor() / 100.0).clamp(ZOOM_MIN, ZOOM_MAX);
    Fit { mobile: !pc, auto, zoom }
}
/// dir: +1 / -1 muda 5%; 0 volta ao automático.
pub fn step_adjust(f: Fit, dir: i32) -> f64 {
    if dir == 0 { return 1.0; }
    let target = (((f.zoom + dir as f64 * ZOOM_STEP) / ZOOM_STEP).round() * ZOOM_STEP).clamp(ZOOM_MIN, ZOOM_MAX);
    let adjust = target / f.auto;
    if (adjust - 1.0).abs() < 0.01 { 1.0 } else { adjust.clamp(0.3, 3.0) }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Summary { pub phase: String, pub nick: String, pub level: u64, pub place: String }

const PHASES: [&str; 7] = ["abrindo", "login", "captcha", "aviso", "tomada", "caiu", "jogando"];
/// O que o jogo entrega ao Multi dele (vagaMulti.jogo.resumo()). Vem da página: nada entra sem conferir.
pub fn clean_summary(r: &Value) -> Option<Summary> {
    let phase = r["fase"].as_str().filter(|p| PHASES.contains(p))?;
    Some(Summary { phase: phase.into(), nick: text(&r["nick"], 40), level: r["nivel"].as_f64().filter(|n| *n > 0.0).unwrap_or(0.0) as u64, place: text(&r["onde"], 60) })
}
pub fn needs_you(phase: &str) -> bool { matches!(phase, "captcha" | "aviso" | "tomada") }

/// A mesma conta em duas vagas: o jogo derruba uma das duas.
pub fn repeated(list: &[(usize, &Summary)]) -> Option<(usize, usize)> {
    for (i, (a, x)) in list.iter().enumerate() {
        for (b, y) in &list[i + 1..] {
            if x.phase != "login" && y.phase != "login" && !x.nick.is_empty() && x.nick.to_lowercase() == y.nick.to_lowercase() { return Some((*a, *b)); }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    fn load(v: Value) -> State { State::from_json(&v, |s| s == "mapa") }

    #[test]
    fn broken_file_never_breaks_the_app() {
        for bad in [Value::Null, json!(3), json!([]), json!({ "slots": "x", "names": 1, "sound": 2, "retro": [] })] { assert_eq!(load(bad).slots, [0, 1]); }
        let s = load(json!({ "slots": [3, 1, 1, 9, -1, 0, 2, 4], "main": 7, "names": ["a".repeat(50)], "sound": { "1": true, "2": "x" }, "zoomAdjust": 99, "visual": "tv" }));
        assert_eq!((s.slots.clone(), s.main, s.names[0].len(), s.zoom_adjust, s.visual), (vec![0, 1, 2, 3], 0, 24, 3.0, Visual::Auto));
        assert_eq!(s.sound, BTreeMap::from([(1, true)]));
        assert_eq!(load(json!({ "slots": [2, 3], "main": 3 })).main, 3);
    }
    #[test]
    fn saves_and_loads_the_same() {
        let mut s = load(json!({ "slots": [0, 2], "main": 2, "layout": "focus", "visual": "celular", "economy": true, "sound": { "0": true }, "retro": { "offSlots": [2], "offScreens": ["mapa", "mapa", "nada"] }, "tray": false }));
        s.zoom_adjust = 1.25;
        assert_eq!(s.retro_off_screens, ["mapa"]);
        assert_eq!(load(s.to_json()), s);
    }
    #[test]
    fn splits_like_the_electron_version() {
        let mut s = load(json!({ "slots": [0, 1] }));
        let c = cells(1920, 1000, 44, 4, &s);
        assert_eq!((c[0].x, c[0].w, c[1].x, c[1].w, c[0].h), (4, 954, 962, 954, 948));
        s.slots = vec![0, 1, 2];
        let c = cells(1920, 1000, 44, 4, &s);
        assert_eq!((c[2].x, c[2].y, c[2].h), (4, 48 + 472 + 4, 472));
        s.focus = true;
        assert_eq!(cells(1920, 1000, 44, 4, &s).iter().filter(|c| c.visible).count(), 1);
    }
    #[test]
    fn fits_pc_or_mobile() {
        assert_eq!(fit(1920.0, 1000.0, Visual::Auto, 1.0), Fit { mobile: false, auto: 1.0, zoom: 1.0 });
        assert!(fit(500.0, 450.0, Visual::Auto, 1.0).mobile);
        assert!(!fit(500.0, 450.0, Visual::Pc, 1.0).mobile);
        let f = fit(1000.0, 860.0, Visual::Auto, 1.0);
        assert_eq!(f.zoom, 0.78);
        assert!((fit(1000.0, 860.0, Visual::Auto, step_adjust(f, 1)).zoom - 0.85).abs() < 0.011);
        assert_eq!(step_adjust(f, 0), 1.0);
    }
    #[test]
    fn sound_economy_and_repeated() {
        let mut s = load(json!({ "slots": [0, 1], "main": 1 }));
        assert!(!s.has_sound(0) && s.has_sound(1));
        assert!(!s.in_economy(0, true) && s.in_economy(1, false));
        s.focus = true;
        assert!(s.in_economy(0, true) && !s.in_economy(1, true));
        assert!(clean_summary(&json!({ "fase": "hackeada" })).is_none() && clean_summary(&json!("x")).is_none());
        let a = clean_summary(&json!({ "fase": "jogando", "nick": " Ash\n", "nivel": 12.7, "onde": "x".repeat(500) })).unwrap();
        assert_eq!((a.nick.as_str(), a.level, a.place.len()), ("Ash", 12, 60));
        let b = Summary { nick: "ASH".into(), ..a.clone() };
        assert_eq!(repeated(&[(0, &a), (3, &b)]), Some((0, 3)));
        assert_eq!(repeated(&[(0, &a), (3, &Summary { phase: "login".into(), ..b })]), None);
    }
}
