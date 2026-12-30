//! A barra e os cabeçalhos das contas, desenhados direto no Windows (GDI). Um navegador só para isto custaria dezenas de MB.
//! `compose` monta a lista do que aparece (sem Windows, dá para testar); `paint` desenha a lista.
use crate::state::*;
use windows::core::w;
use windows::Win32::Foundation::{COLORREF, HWND, RECT};
use windows::Win32::Graphics::Gdi::*;

// Tokens do design system (docs/design-system.md), tema noite.
pub const SCREEN: u32 = 0x12161E;
const SURFACE: u32 = 0x1C2230;
const RAISED: u32 = 0x283044;
const BORDER: u32 = 0x66769A;
const INK: u32 = 0xF4F0E2;
const MUTED: u32 = 0xA9B1C2;
const SHADOW: u32 = 0x05070A;
const RED: u32 = 0xD62B25;
const RED_DEEP: u32 = 0x8A1117;
const WHITE: u32 = 0xFFFFFF;
const YELLOW: u32 = 0xFFCB05;
const BLUE: u32 = 0x7FA6F5;
const ACCOUNT: [u32; MAX_ACCOUNTS] = [0x62C96F, 0x7FA6F5, 0xF0A53A, 0xC77DDB];

pub const TOP: i32 = 44;
pub const HEAD: i32 = 24;
pub const GAP: i32 = 4;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Grid, Focus, Account(usize), Main(usize), Expand(usize), Zoom(i32), Reload(usize), ReloadAll, Add, Sound(usize), Economy, Visual, Retro, RetroMenu(usize),
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Font { Body, Small, Pixel, Symbol }
#[derive(Clone, PartialEq, Debug)]
pub enum Kind {
    Fill(u32),
    Dot(u32),
    Lens,
    Text { text: String, font: Font, color: u32 },
    /// ativo: moldura amarela. vivo: botão da barra (com sombra); sem isso é o ícone plano do cabeçalho.
    Button { text: String, font: Font, active: bool, raised: bool, enabled: bool, dot: Option<u32>, warn: bool },
}
#[derive(Clone, PartialEq, Debug)]
pub struct Item { pub r: [i32; 4], pub kind: Kind, pub action: Option<Action>, pub tip: String }

pub struct View<'a> {
    pub st: &'a State,
    pub w: i32,
    pub h: i32,
    pub scale: f64,
    pub fit: Fit,
    pub summary: [Option<&'a Summary>; MAX_ACCOUNTS],
    pub failed: [bool; MAX_ACCOUNTS],
    pub memory: Option<u64>,
}

pub fn situation(s: Option<&Summary>, failed: bool) -> String {
    if failed { return "Não abriu. Tentando de novo…".into(); }
    let Some(s) = s else { return "Abrindo…".into() };
    match s.phase.as_str() {
        "jogando" => [if s.level > 0 { format!("Nv {}", s.level) } else { String::new() }, s.place.clone()].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · "),
        "login" => "Esperando o login".into(),
        "captcha" => "Confirme que você é humano".into(),
        "aviso" => "Há um aviso para você".into(),
        "tomada" => "Aberta em outro lugar".into(),
        "caiu" => "Reconectando…".into(),
        _ => "Abrindo…".into(),
    }
}

/// Monta tudo. `measure` devolve a largura do texto em pixels.
pub fn compose(v: &View, measure: &dyn Fn(&str, Font) -> i32) -> Vec<Item> {
    let px = |n: i32| (n as f64 * v.scale).round() as i32;
    let mut out: Vec<Item> = Vec::new();
    let add = |out: &mut Vec<Item>, r: [i32; 4], kind: Kind, action: Option<Action>, tip: &str| out.push(Item { r, kind, action, tip: tip.into() });
    add(&mut out, [0, 0, v.w, px(TOP)], Kind::Fill(RED), None, "");
    add(&mut out, [0, px(TOP - 4), v.w, px(TOP)], Kind::Fill(RED_DEEP), None, "");
    add(&mut out, [px(12), px(8), px(36), px(32)], Kind::Lens, None, "");
    let (top, bottom) = (px(8), px(32));
    let mut x = px(46);
    let brand = measure("POKEBOARD", Font::Pixel);
    add(&mut out, [x, top + px(4), x + brand, bottom], Kind::Text { text: "POKEBOARD".into(), font: Font::Pixel, color: WHITE }, None, "");
    x += brand + px(14);

    // Da direita para a esquerda primeiro: as ações nunca somem quando a janela é estreita; as contas encolhem.
    let button = |text: &str, font: Font, active: bool, enabled: bool| Kind::Button { text: text.into(), font, active, raised: true, enabled, dot: None, warn: false };
    let mut right = v.w - px(12);
    let visual = match v.st.visual { Visual::Auto => "Tela: auto", Visual::Pc => "Tela: PC", Visual::Mobile => "Tela: celular" };
    for (text, font, active, action, tip) in [
        ("↻", Font::Symbol, false, Action::ReloadAll, "Recarregar todas as contas"),
        ("Economia", Font::Body, v.st.economy, Action::Economy, if v.st.economy { "Economia ligada: só a conta em que você clicou por último desenha o mapa. Clique para desligar" } else { "Economia desligada: todas as contas na tela desenham o mapa. Clique para ligar" }),
        ("Retrô", Font::Body, v.st.retro, Action::Retro, "Visual retrô em todas as contas. Para escolher por conta ou por tela, use o ◧ no cabeçalho da conta"),
        (visual, Font::Body, false, Action::Visual, "Tela do jogo nos painéis: automática, sempre a de computador ou sempre a de celular"),
    ] {
        let w = measure(text, font) + px(20);
        add(&mut out, [right - w, top, right, bottom], button(text, font, active, true), Some(action), tip);
        right -= w + px(8);
    }
    if let Some(mb) = v.memory {
        let text = if mb >= 1000 { format!("{:.1} GB", mb as f64 / 1024.0).replace('.', ",") } else { format!("{mb} MB") };
        let w = measure(&text, Font::Small);
        add(&mut out, [right - w, top, right, bottom], Kind::Text { text, font: Font::Small, color: WHITE }, None, "Memória em uso: o app e o navegador dos painéis");
        right -= w + px(10);
    }

    let full = v.st.slots.len() >= MAX_ACCOUNTS;
    let fixed: [(&str, bool, bool, Action, &str); 3] = [
        ("+ Conta", false, !full, Action::Add, if full { "O jogo permite até 4 contas por pessoa" } else { "Abrir outra conta sua (até 4)" }),
        ("Grade", !v.st.focus, true, Action::Grid, "Tela dividida (Ctrl+0)"),
        ("Foco", v.st.focus, true, Action::Focus, "Uma conta grande (Ctrl+1, Ctrl+2…). As outras seguem caçando no Modo Economia do jogo"),
    ];
    let fixed_w: i32 = fixed.iter().map(|b| measure(b.0, Font::Body) + px(28)).sum();
    let n = v.st.slots.len() as i32;
    let room = ((right - x - fixed_w) / n - px(8)).max(px(46));
    for &slot in &v.st.slots {
        let name = v.st.name(slot);
        let warn = v.summary[slot].is_some_and(|s| needs_you(&s.phase));
        let w = (measure(&name, Font::Body) + px(38)).min(room);
        let kind = Kind::Button { text: name.clone(), font: Font::Body, active: v.st.focus && v.st.main == slot, raised: true, enabled: true, dot: Some(ACCOUNT[slot]), warn };
        add(&mut out, [x, top, x + w, bottom], kind, Some(Action::Account(slot)), &format!("{name}: ampliar (Ctrl+{}) · duplo clique renomeia · botão direito abre o menu", slot + 1));
        x += w + px(8);
    }
    for (text, active, enabled, action, tip) in fixed {
        let w = measure(text, Font::Body) + px(20);
        if x + w > right { break; }
        add(&mut out, [x, top, x + w, bottom], button(text, Font::Body, active, enabled), enabled.then_some(action), tip);
        x += w + px(8);
    }
    // Aviso: sobra o meio da barra.
    let list: Vec<(usize, &Summary)> = v.st.slots.iter().filter_map(|&s| Some((s, v.summary[s]?))).collect();
    let alert = match repeated(&list) {
        Some((a, b)) => format!("A mesma conta está em {} e {}: uma derruba a outra", a + 1, b + 1),
        None => list.iter().find(|(_, s)| needs_you(&s.phase)).map(|(n, s)| format!("{}: {}", v.st.name(*n), situation(Some(s), false))).unwrap_or_default(),
    };
    if !alert.is_empty() && right - x > px(60) {
        add(&mut out, [x + px(4), top, right, bottom], Kind::Text { text: alert.clone(), font: Font::Small, color: YELLOW }, None, &alert);
    }

    // Cabeçalho de cada painel.
    let grid = cells(v.w, v.h, px(TOP), px(GAP), v.st);
    let many = grid.iter().filter(|c| c.visible).count() > 1;
    for c in grid.iter().filter(|c| c.visible) {
        let (slot, y, b) = (c.slot, c.y, c.y + px(HEAD));
        add(&mut out, [c.x, y, c.x + c.w, b], Kind::Fill(if many && slot == v.st.main { RAISED } else { SURFACE }), Some(Action::Main(slot)), "");
        let sound = v.st.has_sound(slot);
        let zoom = format!("{}%", (v.fit.zoom * 100.0).round());
        let icons: [(&str, bool, Action, &str); 8] = [
            ("↻", false, Action::Reload(slot), "Recarregar esta conta"),
            if v.st.focus { ("▦", false, Action::Grid, "Voltar à tela dividida (Ctrl+0)") } else { ("⤢", false, Action::Expand(slot), "Ampliar esta conta") },
            ("♪", sound, Action::Sound(slot), if sound { "Desligar o som desta conta" } else { "Ligar o som desta conta" }),
            ("◧", v.st.is_retro(slot), Action::RetroMenu(slot), "Visual retrô: escolher por conta e por tela"),
            ("+", false, Action::Zoom(1), "Aumentar zoom (Ctrl+=)"),
            (&zoom, v.st.zoom_adjust != 1.0, Action::Zoom(0), "Zoom, igual em todas as contas. Clique para voltar ao automático"),
            ("−", false, Action::Zoom(-1), "Diminuir zoom (Ctrl+-)"),
            ("", false, Action::Main(slot), ""),
        ];
        let mut r = c.x + c.w - px(4);
        for (text, active, action, tip) in icons.into_iter().take(7) {
            let is_zoom = text.ends_with('%');
            let w = if is_zoom { px(44) } else { px(24) };
            let kind = Kind::Button { text: text.into(), font: if is_zoom { Font::Small } else { Font::Symbol }, active, raised: false, enabled: true, dot: None, warn: false };
            if r - w > c.x + px(90) { add(&mut out, [r - w, y, r, b], kind, Some(action), tip); r -= w; }
        }
        add(&mut out, [c.x + px(8), y + px(7), c.x + px(18), y + px(17)], Kind::Dot(ACCOUNT[slot]), None, "");
        let name = v.st.name(slot);
        let nx = c.x + px(24);
        let nw = measure(&name, Font::Body).min((r - nx) / 2);
        add(&mut out, [nx, y, nx + nw, b], Kind::Text { text: name, font: Font::Body, color: INK }, None, "");
        let warn = v.summary[slot].is_some_and(|s| needs_you(&s.phase));
        add(&mut out, [nx + nw + px(8), y, r - px(4), b], Kind::Text { text: situation(v.summary[slot], v.failed[slot]), font: Font::Small, color: if warn { YELLOW } else { MUTED } }, None, "");
    }
    out
}

pub fn hit(items: &[Item], x: i32, y: i32) -> Option<&Item> {
    items.iter().rev().find(|i| i.action.is_some() && x >= i.r[0] && x < i.r[2] && y >= i.r[1] && y < i.r[3])
}

// ---------- desenho ----------
pub struct Fonts { body: HFONT, small: HFONT, pixel: HFONT, symbol: HFONT }
impl Fonts {
    pub fn new(scale: f64) -> Fonts {
        let make = |size: f64, weight: i32, face: windows::core::PCWSTR| unsafe {
            CreateFontW(-(size * scale).round() as i32, 0, 0, 0, weight, 0, 0, 0, DEFAULT_CHARSET, OUT_TT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, 0, face)
        };
        Fonts { body: make(15.0, 400, w!("Pixelify Sans")), small: make(13.0, 600, w!("Segoe UI")), pixel: make(8.0, 400, w!("Press Start 2P")), symbol: make(14.0, 400, w!("Segoe UI Symbol")) }
    }
    fn get(&self, f: Font) -> HFONT { match f { Font::Body => self.body, Font::Small => self.small, Font::Pixel => self.pixel, Font::Symbol => self.symbol } }
    pub fn measure(&self, dc: HDC, text: &str, font: Font) -> i32 {
        let t: Vec<u16> = text.encode_utf16().collect();
        let mut size = Default::default();
        unsafe { SelectObject(dc, self.get(font).into()); let _ = GetTextExtentPoint32W(dc, &t, &mut size); }
        size.cx + 1
    }
}
impl Drop for Fonts {
    fn drop(&mut self) { for f in [self.body, self.small, self.pixel, self.symbol] { unsafe { let _ = DeleteObject(f.into()); } } }
}

fn rgb(c: u32) -> COLORREF { COLORREF((c & 0xFF) << 16 | (c & 0xFF00) | c >> 16) }
fn rect(r: [i32; 4]) -> RECT { RECT { left: r[0], top: r[1], right: r[2], bottom: r[3] } }
unsafe fn fill(dc: HDC, r: [i32; 4], c: u32) {
    SetDCBrushColor(dc, rgb(c));
    FillRect(dc, &rect(r), HBRUSH(GetStockObject(DC_BRUSH).0));
}
/// Moldura de pixel: quatro lados sem os cantos, como no CSS (--pb-frame-*).
unsafe fn frame(dc: HDC, r: [i32; 4], t: i32, c: u32) {
    let [l, tp, rt, b] = r;
    for side in [[l, tp - t, rt, tp], [l, b, rt, b + t], [l - t, tp, l, b], [rt, tp, rt + t, b]] { fill(dc, side, c); }
}
unsafe fn text(dc: HDC, fonts: &Fonts, r: [i32; 4], s: &str, font: Font, color: u32, center: bool) {
    if r[2] <= r[0] { return; }
    let mut t: Vec<u16> = s.encode_utf16().collect();
    SelectObject(dc, fonts.get(font).into());
    SetTextColor(dc, rgb(color));
    let align = if center { DT_CENTER } else { DT_LEFT };
    DrawTextW(dc, &mut t, &mut rect(r), align | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS);
}

/// Desenha numa imagem na memória e copia de uma vez, para não piscar.
pub fn paint(hwnd: HWND, items: &[Item], fonts: &Fonts, hover: Option<Action>, scale: f64) {
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let screen = BeginPaint(hwnd, &mut ps);
        let area = ps.rcPaint;
        let (w, h) = (area.right - area.left, area.bottom - area.top);
        if w > 0 && h > 0 {
            let dc = CreateCompatibleDC(Some(screen));
            let bmp = CreateCompatibleBitmap(screen, w, h);
            let old = SelectObject(dc, bmp.into());
            let _ = SetViewportOrgEx(dc, -area.left, -area.top, None);
            SetBkMode(dc, TRANSPARENT);
            fill(dc, [area.left, area.top, area.right, area.bottom], SCREEN);
            let px = |n: i32| (n as f64 * scale).round() as i32;
            for it in items {
                if it.r[2] + px(6) < area.left || it.r[0] - px(6) > area.right || it.r[3] + px(6) < area.top || it.r[1] - px(6) > area.bottom { continue; }
                match &it.kind {
                    Kind::Fill(c) => fill(dc, it.r, *c),
                    Kind::Dot(c) => { frame(dc, it.r, px(2), SHADOW); fill(dc, it.r, *c); }
                    Kind::Lens => {
                        SelectObject(dc, GetStockObject(DC_PEN));
                        SelectObject(dc, GetStockObject(DC_BRUSH));
                        for (inset, c) in [(0, SHADOW), (2, WHITE), (5, BLUE)] {
                            SetDCPenColor(dc, rgb(c)); SetDCBrushColor(dc, rgb(c));
                            let _ = Ellipse(dc, it.r[0] + px(inset), it.r[1] + px(inset), it.r[2] - px(inset), it.r[3] - px(inset));
                        }
                    }
                    Kind::Text { text: s, font, color } => text(dc, fonts, it.r, s, *font, *color, false),
                    Kind::Button { text: s, font, active, raised, enabled, dot, warn } => {
                        let over = *enabled && it.action.is_some() && it.action == hover;
                        let mut r = it.r;
                        if *raised {
                            fill(dc, [r[0] + px(3), r[1] + px(3), r[2] + px(3), r[3] + px(3)], SHADOW);
                            frame(dc, r, px(2), if *active || *warn { YELLOW } else { SHADOW });
                            fill(dc, r, if over { BORDER } else { RAISED });
                        } else if over { fill(dc, r, BORDER); }
                        let color = if !*enabled { BORDER } else if *raised { INK } else if *active { YELLOW } else if over { INK } else { MUTED };
                        if let Some(c) = dot {
                            let y = (r[1] + r[3]) / 2;
                            fill(dc, [r[0] + px(8), y - px(5), r[0] + px(18), y + px(5)], *c);
                            r[0] += px(24); r[2] -= px(6);
                        }
                        text(dc, fonts, r, s, *font, color, dot.is_none());
                    }
                }
            }
            let _ = SetViewportOrgEx(dc, 0, 0, None);
            let _ = BitBlt(screen, area.left, area.top, w, h, Some(dc), 0, 0, SRCCOPY);
            SelectObject(dc, old);
            let _ = DeleteObject(bmp.into());
            let _ = DeleteDC(dc);
        }
        let _ = EndPaint(hwnd, &ps);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn view(w: i32, slots: &str, f: impl Fn(Vec<Item>)) {
        let st = State::from_json(&serde_json::from_str(slots).unwrap(), |_| true);
        let v = View { st: &st, w, h: 900, scale: 1.0, fit: fit(700.0, 800.0, Visual::Auto, 1.0), summary: [None; 4], failed: [false; 4], memory: Some(1536) };
        f(compose(&v, &|t, _| t.chars().count() as i32 * 8));
    }
    #[test]
    fn nothing_overlaps_in_the_bar() {
        for w in [900, 1280, 1920] { for slots in [r#"{"slots":[0]}"#, r#"{"slots":[0,1,2,3],"names":["Um nome bem comprido","b","c","d"]}"#] {
            view(w, slots, |items| {
                let mut b: Vec<_> = items.iter().filter(|i| matches!(i.kind, Kind::Button { raised: true, .. })).map(|i| (i.r[0], i.r[2])).collect();
                b.sort();
                assert!(b.windows(2).all(|p| p[0].1 <= p[1].0), "{w} {slots} {b:?}");
                assert!(b.last().unwrap().1 <= w);
            });
        } }
    }
    #[test]
    fn clicks_find_the_button_on_top() {
        view(1920, r#"{"slots":[0,1]}"#, |items| {
            let find = |a| items.iter().find(|i| i.action == Some(a)).unwrap().r;
            for a in [Action::RetroMenu(1), Action::Reload(0), Action::Retro, Action::Account(1), Action::Add] {
                let r = find(a);
                assert_eq!(hit(&items, (r[0] + r[2]) / 2, (r[1] + r[3]) / 2).unwrap().action, Some(a));
            }
            assert_eq!(hit(&items, 200, 60).unwrap().action, Some(Action::Main(0)));
            assert!(hit(&items, 5, 5).is_none());
        });
    }
    #[test]
    fn four_accounts_lock_the_add_button() {
        view(1920, r#"{"slots":[0,1,2,3]}"#, |items| assert!(!items.iter().any(|i| i.action == Some(Action::Add))));
    }
}
