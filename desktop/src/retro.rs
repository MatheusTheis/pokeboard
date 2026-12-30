//! Visual retrô: o mesmo retro.css e a mesma lista de telas do PokeBoard em Electron (src/pokeidle).
use serde_json::Value;

const CSS: &str = include_str!("../../src/pokeidle/retro.css");
const SCREENS: &str = include_str!("../../src/pokeidle/telas.json");
const FONTS: [(&str, &[u8], &str, bool); 4] = [
    ("PB Pixelify", include_bytes!("../../src/pokeidle/fonts/PixelifySans-latin.woff2"), "400 700", false),
    ("PB Pixelify", include_bytes!("../../src/pokeidle/fonts/PixelifySans-latin-ext.woff2"), "400 700", true),
    ("PB Press Start", include_bytes!("../../src/pokeidle/fonts/PressStart2P-latin.woff2"), "400", false),
    ("PB Press Start", include_bytes!("../../src/pokeidle/fonts/PressStart2P-latin-ext.woff2"), "400", true),
];
// Na Pixelify o 5 parece S e o 6 parece 8: os algarismos ficam com a fonte seguinte da lista. Igual em src/pokeidle/retro.js.
const NO_DIGITS: &str = "U+0000-002F, U+003A-00FF";
const LATIN: &str = ", U+0131, U+0152-0153, U+02C6, U+02DA, U+02DC, U+2000-206F, U+20AC, U+2122, U+2191, U+2193, U+2212";
const EXT: &str = "U+0100-02BA, U+02BD-02C5, U+02C7-02CC, U+02CE-02D7, U+02DD-02FF, U+1E00-1E9F, U+20A0-20C0, U+2C60-2C7F, U+A720-A7FF";

pub struct Screen { pub id: String, pub label: String, pub selector: String }
pub struct Group { pub label: &'static str, pub screens: Vec<Screen> }

/// Mesma ordem do menu do Electron.
pub fn groups() -> Vec<Group> {
    let all: Value = serde_json::from_str(SCREENS).expect("telas.json");
    ["Partes da tela", "Janelas do menu", "Outras janelas"].into_iter().map(|label| Group {
        label,
        screens: all[label].as_array().expect("grupo de telas.json").iter()
            .map(|s| Screen { id: s[0].as_str().unwrap().into(), label: s[1].as_str().unwrap().into(), selector: s[2].as_str().unwrap().into() }).collect(),
    }).collect()
}

/// Ver buildCss em src/pokeidle/retro.js: RETRO = telas ligadas, RETRO(id) = só essa tela.
pub fn css(groups: &[Group], off: &[String]) -> String {
    let screens = || groups.iter().flat_map(|g| &g.screens);
    let on = |id: &str| !off.iter().any(|x| x == id);
    if !screens().any(|s| on(&s.id)) { return String::new(); }
    let scope = |sel: &str| format!(":is({sel}, #pb-retro)");
    let list = screens().filter(|s| s.id != "fundo" && on(&s.id)).map(|s| s.selector.as_str()).collect::<Vec<_>>().join(", ");
    let all = scope(if list.is_empty() { ":not(*)" } else { &list });
    let mut out = String::with_capacity(CSS.len() * 3);
    let mut rest = CSS;
    while let Some(i) = rest.find("RETRO") {
        out.push_str(&rest[..i]);
        rest = &rest[i + 5..];
        let id = rest.strip_prefix('(').and_then(|r| r.split_once(')')).map(|(id, _)| id).filter(|id| id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'));
        match id {
            Some(id) => {
                let s = screens().find(|s| s.id == id).unwrap_or_else(|| panic!("retro.css cita uma tela que não existe: {id}"));
                out.push_str(&if on(id) { scope(&s.selector) } else { ":not(*)".into() });
                rest = &rest[id.len() + 2..];
            }
            None => out.push_str(&all),
        }
    }
    out.push_str(rest);
    out
}

pub const REMOVE: &str = "document.adoptedStyleSheets = [...document.adoptedStyleSheets].filter(s => !s.pbRetro); 0";
/// Aplica numa página já aberta ou, registrado antes, numa que vai abrir. O CSS entra por
/// adoptedStyleSheets: nada muda no HTML do jogo. Só vale na página do jogo, não nas janelas de login de terceiros.
pub fn script(origin: &str, css: &str) -> String {
    let q = |s: &str| Value::String(s.into()).to_string();
    let fonts = FONTS.iter().map(|(name, data, weight, ext)| format!("[{},{},{},{}]", q(name), q(&base64(data)), q(weight), q(&if *ext { EXT.into() } else { format!("{}{LATIN}", if *name == "PB Pixelify" { NO_DIGITS } else { "U+0000-00FF" }) }))).collect::<Vec<_>>().join(",");
    format!(
        "(() => {{ if (location.origin !== {} || top !== self) return;
        let sheet = [...document.adoptedStyleSheets].find(s => s.pbRetro);
        if (!sheet) {{ sheet = new CSSStyleSheet(); sheet.pbRetro = true; document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet]; }}
        sheet.replaceSync({});
        if (![...document.fonts].some(f => f.family === 'PB Pixelify')) for (const [family, data, weight, unicodeRange] of [{fonts}]) {{
          const face = new FontFace(family, Uint8Array.from(atob(data), c => c.charCodeAt(0)), {{ weight, unicodeRange }});
          document.fonts.add(face); face.load().catch(() => {{}});
        }} }})(); 0", q(origin), q(css))
}

fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 { out.push(if i <= c.len() { T[(n >> (18 - 6 * i)) as usize & 63] as char } else { '=' }); }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn base64_pads() { assert_eq!([base64(b"M"), base64(b"Ma"), base64(b"Man"), base64(b"")], ["TQ==", "TWE=", "TWFu", ""]); }
    #[test]
    fn turns_each_screen_off() {
        let g = groups();
        assert!(!css(&g, &[]).lines().any(|l| l.starts_with("RETRO")));
        let map = r#"#modal .modal-caixa[data-modal="mapa"], "#;
        assert!(css(&g, &[]).contains(map) && !css(&g, &["mapa".into()]).contains(map));
        let ids: Vec<String> = g.iter().flat_map(|g| &g.screens).map(|s| s.id.clone()).collect();
        assert_eq!(css(&g, &ids), "");
    }
    /// scripts/test-desktop.js compara este arquivo com o CSS do Electron.
    #[test]
    fn writes_css_to_compare() {
        if let Ok(p) = std::env::var("PB_CSS_OUT") { std::fs::write(p, css(&groups(), &["mapa".into(), "fundo".into()])).unwrap(); }
    }
}
