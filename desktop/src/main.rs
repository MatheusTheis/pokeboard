//! PokeBoard Lite: Pokeidle.io em até 4 telas, com o mínimo de memória. Janela e barra são do próprio Windows; o jogo roda no
//! WebView2, o navegador que já vem com o sistema. As regras são as mesmas da área em Electron (docs/pokeidle.md): nenhuma ação
//! é enviada ao jogo, uma sessão só, vagas oficiais do Multi (/app?conta=1 a 4).
//!
//! Tudo roda numa thread. Chamar o WebView2 ou o Windows pode chamar a janela de volta no meio, então o estado (APP) nunca fica
//! emprestado durante essas chamadas: primeiro copia o que precisa, depois age. Avisos do navegador entram na fila (post).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod bar;
mod retro;
mod state;
mod ui;
mod web;

use bar::{Action, Fonts, Item, View, HEAD, GAP, TOP};
use state::*;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Environment;
use windows::core::{w, BOOL, HSTRING};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX2};
use windows::Win32::System::Threading::{CreateMutexW, GetCurrentProcessId, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT};
use windows::Win32::UI::Shell::{NIN_BALLOONUSERCLICK, NIN_SELECT};
use windows::Win32::UI::WindowsAndMessaging::*;

const WM_EVENT: u32 = WM_APP + 1;
const LOOK: usize = 1;     // situação das contas
const METRICS: usize = 2;  // memória
const NEXT: usize = 3;     // abrir a próxima conta da fila
const TICK: usize = 4;     // novas tentativas e respostas que não vieram
const LOOK_MS: u32 = 2500;
const OPEN_MAX_MS: u32 = 8000;  // uma conta por vez, como o Multi do jogo
const OPEN_GAP_MS: u32 = 700;
const RETRY: Duration = Duration::from_secs(20);
const RETRY_MAX: Duration = Duration::from_secs(300);

pub enum Event { Environment(windows::core::Result<ICoreWebView2Environment>), BrowserGone, Panel(usize, u32, PanelEvent), Do(Action), Renamed(usize, String) }
pub enum PanelEvent { Created(web::Page), Registered(u32, String), Dom, Loaded, Failed, Focus, Summary(String), Screens(String), Risk(bool) }

struct Panel {
    gen: u32,
    page: Option<web::Page>,
    summary: Option<Summary>,
    failed: bool,
    tries: u32,
    retry: Option<Instant>,
    orders: String,
    shown: Option<bool>,
    /// Versão do visual registrada na página e o id dela no navegador.
    paint: u32,
    script: String,
}
struct App {
    st: State,
    env: Option<ICoreWebView2Environment>,
    panels: [Option<Panel>; MAX_ACCOUNTS],
    gen: u32,
    queue: VecDeque<usize>,
    opening: Option<usize>,
    groups: Vec<retro::Group>,
    fit: Fit,
    fonts: Fonts,
    scale: f64,
    items: Vec<Item>,
    hover: Option<Action>,
    tip: Option<ui::Tip>,
    memory: Option<u64>,
    /// Pergunta feita à página (menu do retrô, fechar aba): se ela não responder até a hora, segue sem a resposta.
    waiting: Option<(usize, bool, Instant)>,
    noticed: Option<usize>,
    told_tray: bool,
    taskbar: u32,
    wake: u32,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    static EVENTS: RefCell<VecDeque<Event>> = const { RefCell::new(VecDeque::new()) };
    static HWND_MAIN: std::cell::Cell<isize> = const { std::cell::Cell::new(0) };
}
/// Empréstimo curto do estado. Nada de WebView2 nem de janelas aqui dentro.
fn with<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> { APP.with(|a| a.try_borrow_mut().ok()?.as_mut().map(f)) }
fn hwnd() -> HWND { HWND(HWND_MAIN.get() as _) }
pub fn post(e: Event) {
    EVENTS.with(|q| q.borrow_mut().push_back(e));
    unsafe { let _ = PostMessageW(Some(hwnd()), WM_EVENT, WPARAM(0), LPARAM(0)); }
}

// ---------- endereço e pasta ----------
/// PB_POKEIDLE_URL e PB_DATA_DIR: só para testes, com o jogo falso e uma pasta separada.
fn game_url() -> &'static str {
    static URL: OnceLock<String> = OnceLock::new();
    URL.get_or_init(|| std::env::var("PB_POKEIDLE_URL").unwrap_or_else(|_| "https://pokeidle.io/app".into()))
}
pub fn game_origin() -> String { web::origin(game_url()) }
fn data_dir() -> PathBuf {
    std::env::var_os("PB_DATA_DIR").map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("PokeBoard Lite"))
}
fn save() {
    let Some(text) = with(|a| serde_json::to_string_pretty(&a.st.to_json()).unwrap_or_default()) else { return };
    let (file, tmp) = (data_dir().join("pokeidle.json"), data_dir().join("pokeidle.json.tmp"));
    if std::fs::write(&tmp, text).is_ok() { let _ = std::fs::rename(tmp, file); }
}

// ---------- painéis ----------
fn open_slot(slot: usize) {
    with(|a| {
        a.gen += 1;
        a.panels[slot] = Some(Panel { gen: a.gen, page: None, summary: None, failed: false, tries: 0, retry: None, orders: String::new(), shown: None, paint: 0, script: String::new() });
        a.queue.push_back(slot);
    });
    open_next();
}
fn open_next() {
    let Some(Some((env, slot, gen))) = with(|a| {
        if a.opening.is_some() { return None; }
        let env = a.env.clone()?;
        while let Some(slot) = a.queue.pop_front() {
            if let Some(p) = a.panels[slot].as_ref().filter(|p| p.page.is_none()) { a.opening = Some(slot); return Some((env, slot, p.gen)); }
        }
        None
    }) else { return };
    unsafe { SetTimer(Some(hwnd()), NEXT, OPEN_MAX_MS, None); }
    if web::create(&env, hwnd(), slot, gen).is_err() { post(Event::Panel(slot, gen, PanelEvent::Failed)); }
}
fn slot_url(slot: usize) -> String {
    let url = game_url();
    format!("{url}{}conta={}", if url.contains('?') { '&' } else { '?' }, slot + 1)
}
fn page(slot: usize) -> Option<web::Page> { with(|a| a.panels[slot].as_ref()?.page.clone()).flatten() }

fn panel_event(slot: usize, gen: u32, e: PanelEvent) {
    if with(|a| a.panels[slot].as_ref().is_some_and(|p| p.gen == gen)) != Some(true) {
        if let PanelEvent::Created(p) = e { p.close(); }  // fechada enquanto abria
        return;
    }
    let set = |f: &mut dyn FnMut(&mut Panel)| { with(|a| if let Some(p) = a.panels[slot].as_mut() { f(p) }); };
    match e {
        PanelEvent::Created(new) => {
            let mut new = Some(new);
            set(&mut |p| p.page = new.take());
            layout();
            paint_page(slot, true);
        }
        PanelEvent::Registered(version, id) => {
            // Dois cliques rápidos: só a última versão do visual fica registrada.
            let mut old = Some(id.clone());
            set(&mut |p| if p.paint == version { old = Some(std::mem::replace(&mut p.script, id.clone())).filter(|o| !o.is_empty()); });
            if let (Some(old), Some(p)) = (old, page(slot)) { p.drop_start(&old); }
        }
        PanelEvent::Dom => {
            set(&mut |p| p.orders.clear());
            layout();
            // O script registrado às vezes não roda na página que o jogo abre sozinho logo depois da primeira.
            if let (Some(script), Some(p)) = (with(|a| script_of(a, slot)).flatten(), page(slot)) { p.run(&script); }
        }
        PanelEvent::Loaded => {
            set(&mut |p| { p.tries = 0; p.failed = false; p.retry = None; });
            if with(|a| a.opening == Some(slot)) == Some(true) { unsafe { SetTimer(Some(hwnd()), NEXT, OPEN_GAP_MS, None); } }
            refresh();
        }
        PanelEvent::Failed => {
            set(&mut |p| {
                p.failed = true;
                p.summary = None;
                // A página de erro do navegador também tenta sozinha e falha de novo: isso não pode adiar a nossa vez.
                if p.retry.is_none() {
                    p.retry = Some(Instant::now() + (RETRY * 2u32.pow(p.tries.min(6))).min(RETRY_MAX));
                    p.tries += 1;
                }
            });
            refresh();
        }
        // Clicar num painel da grade faz dele a conta principal (som e, com a economia ligada, desenho).
        PanelEvent::Focus => if with(|a| std::mem::replace(&mut a.st.main, slot) != slot) == Some(true) { save(); layout(); },
        PanelEvent::Summary(json) => summary(slot, &json),
        PanelEvent::Screens(json) => if answered(slot, false) { retro_menu(slot, &json) },
        PanelEvent::Risk(risk) => if answered(slot, true) { close_slot(slot, risk) },
    }
}

fn load(slot: usize) {
    if let Some(p) = page(slot) { p.navigate(&slot_url(slot)); }
    else if with(|a| a.opening != Some(slot) && a.panels[slot].is_some() && { a.queue.push_back(slot); true }) == Some(true) { open_next(); }
}
fn reload(slot: usize) {
    let Some(failed) = with(|a| a.panels[slot].as_mut().map(|p| { p.retry = None; p.failed })).flatten() else { return };
    match page(slot) { Some(p) if !failed => p.reload(), _ => load(slot) }
}

/// O visual da conta como script, ou nada se ela está no original.
fn script_of(a: &App, slot: usize) -> Option<String> {
    let css = if a.st.is_retro(slot) { retro::css(&a.groups, &a.st.retro_off_screens) } else { String::new() };
    (!css.is_empty()).then(|| retro::script(&game_origin(), &css))
}
/// Registra o visual para as próximas páginas e aplica na que está aberta. Na primeira vez, só então abre o jogo.
fn paint_page(slot: usize, first: bool) {
    let Some(Some((p, gen, version, script, old))) = with(|a| {
        let script = script_of(a, slot);
        let p = a.panels[slot].as_mut()?;
        p.paint += 1;
        Some((p.page.clone()?, p.gen, p.paint, script, std::mem::take(&mut p.script)))
    }) else { return };
    if !old.is_empty() { p.drop_start(&old); }
    if !first { p.run(script.as_deref().unwrap_or(retro::REMOVE)); }
    if let Some(script) = script { p.at_start(&script, move |id| post(Event::Panel(slot, gen, PanelEvent::Registered(version, id)))); }
    if first { load(slot); }
}
fn paint_all() { save(); for slot in 0..MAX_ACCOUNTS { paint_page(slot, false); } layout(); }

// ---------- divisão da tela ----------
fn on_screen() -> bool { unsafe { IsWindowVisible(hwnd()).as_bool() && !IsIconic(hwnd()).as_bool() } }

struct Placement { page: web::Page, r: Option<[i32; 4]>, show: bool, changed: bool, mute: bool, orders: Option<String> }
fn layout() {
    let visible = on_screen();
    let mut c = RECT::default();
    unsafe { let _ = GetClientRect(hwnd(), &mut c); }
    let usable = visible && c.right >= 100 && c.bottom >= 100;
    let Some((zoom, list)) = with(|a| {
        let px = |n: i32| (n as f64 * a.scale).round() as i32;
        let grid = cells(c.right, c.bottom, px(TOP), px(GAP), &a.st);
        // Minimizada, a janela mede 0: recalcular ali trocaria o jogo para a tela de celular.
        if usable { if let Some(s) = grid.iter().find(|c| c.visible) { a.fit = fit(s.w as f64 / a.scale, (s.h - px(HEAD)).max(1) as f64 / a.scale, a.st.visual, a.st.zoom_adjust); } }
        let mut list = Vec::new();
        for c in &grid {
            let (economy, sound) = (a.st.in_economy(c.slot, visible), a.st.has_sound(c.slot));
            let Some(p) = a.panels[c.slot].as_mut() else { continue };
            let Some(page) = p.page.clone() else { continue };
            let show = visible && c.visible;
            let changed = p.shown.replace(show) != Some(show);
            // A mesma interface que o jogo oferece ao Multi dele. O som fica com o mudo do navegador.
            let orders = serde_json::json!({ "som": true, "economia": economy, "movel": if a.fit.mobile { "1" } else { "0" }, "mini": false, "escondida": false }).to_string();
            let orders = (orders != p.orders).then(|| { p.orders = orders.clone(); orders });
            list.push(Placement { page, r: (usable && show).then_some([c.x, c.y + px(HEAD), c.x + c.w, (c.y + c.h).max(c.y + px(HEAD))]), show, changed, mute: !visible || !sound, orders });
        }
        (a.fit.zoom, list)
    }) else { return };
    for p in list {
        if let Some(r) = p.r { p.page.place(r, zoom); }
        if p.changed { p.page.show(p.show); }
        p.page.mute(p.mute);
        if let Some(o) = p.orders { p.page.run(&format!("window.vagaMulti?.ordenar?.({o}); 0")); }
    }
    refresh();
}
/// Refaz a barra e os cabeçalhos.
fn refresh() {
    if !on_screen() { return; }
    let mut c = RECT::default();
    unsafe {
        let _ = GetClientRect(hwnd(), &mut c);
        let dc = GetDC(Some(hwnd()));
        let changed = with(|a| {
            let item = |i: usize| a.panels[i].as_ref();
            let v = View {
                st: &a.st, w: c.right, h: c.bottom, scale: a.scale, fit: a.fit, memory: a.memory,
                summary: std::array::from_fn(|i| item(i).and_then(|p| p.summary.as_ref())),
                failed: std::array::from_fn(|i| item(i).is_some_and(|p| p.failed)),
            };
            let items = bar::compose(&v, &|t, f| a.fonts.measure(dc, t, f));
            (items != a.items).then(|| a.items = items).is_some()
        });
        ReleaseDC(Some(hwnd()), dc);
        if changed == Some(true) { let _ = InvalidateRect(Some(hwnd()), None, false); }
    }
}

// ---------- situação ----------
fn notice(phase: &str) -> Option<&'static str> {
    Some(match phase {
        "captcha" => "O jogo pede a confirmação de que você é humano. Até responder, as ações da conta ficam suspensas.",
        "aviso" => "Há um aviso do jogo esperando você.",
        "tomada" => "A conta foi aberta em outro lugar e saiu daqui.",
        "login" => "A conta saiu do jogo e espera o login.",
        _ => return None,
    })
}
fn look() {
    for slot in 0..MAX_ACCOUNTS {
        let Some(Some((p, gen))) = with(|a| a.panels[slot].as_ref().filter(|p| !p.failed).and_then(|p| Some((p.page.clone()?, p.gen)))) else { continue };
        p.ask("window.vagaMulti?.jogo?.resumo?.() ?? null", move |json| post(Event::Panel(slot, gen, PanelEvent::Summary(json))));
    }
}
fn summary(slot: usize, json: &str) {
    // Página carregando ou ocupada: fica a última situação.
    let Some(now) = serde_json::from_str(json).ok().and_then(|v| clean_summary(&v)) else { return };
    let phase = now.phase.clone();
    let Some((before, renamed, name)) = with(|a| {
        let renamed = now.phase == "jogando" && !now.nick.is_empty() && now.nick != a.st.nicks[slot];
        if renamed { a.st.nicks[slot] = now.nick.clone(); }
        let before = a.panels[slot].as_mut().and_then(|p| p.summary.replace(now)).map(|s| s.phase);
        (before, renamed, a.st.name(slot))
    }) else { return };
    if renamed { save(); }
    refresh();
    let left = phase == "login" && before.as_deref().is_some_and(|b| b != "abrindo");
    if before.as_deref() != Some(&phase) && (needs_you(&phase) || left) && !(on_screen() && unsafe { GetForegroundWindow() } == hwnd()) {
        with(|a| a.noticed = Some(slot));
        ui::notify(hwnd(), &format!("Pokeidle.io · {name}"), notice(&phase).unwrap_or(""));
        unsafe { let _ = FlashWindow(hwnd(), true); }
    }
}
/// Memória que só este app usa: a parte privada dele e dos processos do navegador (o número do Gerenciador de Tarefas).
fn metrics() {
    if !on_screen() { return; }
    let Some(env) = with(|a| a.env.clone()) else { return };
    let mut pids = env.map(|e| web::processes(&e)).unwrap_or_default();
    unsafe {
        pids.push(GetCurrentProcessId());
        let sum: usize = pids.into_iter().filter_map(|pid| {
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
            let mut m = PROCESS_MEMORY_COUNTERS_EX2 { cb: size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32, ..Default::default() };
            let ok = GetProcessMemoryInfo(h, &mut m as *mut _ as *mut _, m.cb).is_ok();
            let _ = CloseHandle(h);
            ok.then_some(m.PrivateWorkingSetSize)
        }).sum();
        with(|a| a.memory = (sum > 0).then_some(sum as u64 / (1 << 20)));
    }
    refresh();
}
fn tick() {
    let now = Instant::now();
    let due: Vec<usize> = with(|a| (0..MAX_ACCOUNTS).filter(|&i| a.panels[i].as_mut().is_some_and(|p| p.retry.is_some_and(|t| t <= now) && { p.retry = None; true })).collect()).unwrap_or_default();
    for slot in due { load(slot); }
    if let Some(Some((slot, closing, _))) = with(|a| a.waiting.filter(|w| w.2 <= now).inspect(|_| a.waiting = None)) {
        if closing { close_slot(slot, false) } else { retro_menu(slot, "[]") }
    }
}

// ---------- ações ----------
fn ask_page(slot: usize, closing: bool, script: String) {
    let Some(Some(gen)) = with(|a| {
        a.waiting = Some((slot, closing, Instant::now() + Duration::from_millis(if closing { 2000 } else { 800 })));
        a.panels[slot].as_ref().map(|p| p.gen)
    }) else { return };
    if let Some(p) = page(slot) {
        p.ask(&script, move |json| post(Event::Panel(slot, gen, if closing { PanelEvent::Risk(json == "true") } else { PanelEvent::Screens(json) })));
    }
}
fn answered(slot: usize, closing: bool) -> bool {
    with(|a| a.waiting.take_if(|w| w.0 == slot && w.1 == closing).is_some()) == Some(true)
}

fn retro_menu(slot: usize, open: &str) {
    use ui::{item, Entry};
    #[derive(Clone)]
    enum Pick { Account, Screen(String), All }
    let open: Vec<String> = serde_json::from_str(open).unwrap_or_default();
    let Some(entries) = with(|a| {
        let here = a.st.is_retro(slot);
        let entry = |s: &retro::Screen, prefix: &str| item(format!("{prefix}{}", s.label), !a.st.retro_off_screens.contains(&s.id), here, Pick::Screen(s.id.clone()));
        let mut list = vec![item(format!("Retrô em {}", a.st.name(slot)), here, true, Pick::Account), Entry::Line];
        let now: Vec<_> = a.groups.iter().skip(1).flat_map(|g| &g.screens).filter(|s| open.contains(&s.id)).map(|s| entry(s, "Tela aberta: ")).collect();
        if !now.is_empty() { list.extend(now); list.push(Entry::Line); }
        for g in &a.groups { list.push(Entry::Sub(g.label.into(), g.screens.iter().map(|s| entry(s, "")).collect())); }
        list.push(Entry::Line);
        list.push(item("Retrô em todas as telas", false, here && !a.st.retro_off_screens.is_empty(), Pick::All));
        list
    }) else { return };
    let Some(pick) = ui::menu(hwnd(), entries) else { return };
    with(|a| match pick {
        Pick::Account if !a.st.retro => { a.st.retro = true; a.st.retro_off_slots = a.st.slots.iter().copied().filter(|s| *s != slot).collect(); }
        Pick::Account => toggle(&mut a.st.retro_off_slots, slot),
        Pick::Screen(id) => toggle(&mut a.st.retro_off_screens, id),
        Pick::All => a.st.retro_off_screens.clear(),
    });
    paint_all();
}
/// Janelas do jogo abertas agora, para desligar a que você está vendo sem procurar na lista.
fn screens_script() -> String {
    let list = with(|a| serde_json::json!(a.groups.iter().skip(1).flat_map(|g| &g.screens).map(|s| [&s.id, &s.selector]).collect::<Vec<_>>()).to_string()).unwrap_or_default();
    format!("({list}).filter(([, s]) => [...document.querySelectorAll(s)].some(e => e.checkVisibility())).map(([id]) => id)")
}

fn account_menu(slot: usize) {
    use ui::{item, Entry};
    let many = with(|a| a.st.slots.len() > 1) == Some(true);
    match ui::menu(hwnd(), vec![item("Recarregar", false, true, 0), item("Renomear…", false, true, 1), item("Vincular contas (página do jogo)", false, true, 2), Entry::Line, item("Fechar aba…", false, many, 3)]) {
        Some(0) => reload(slot),
        Some(1) => rename(slot),
        Some(2) => if let Some(p) = page(slot) { p.run(&format!("window.open('/vincular?conta={}', '_blank'); 0", slot + 1)); },
        // O jogo sabe se há uma entrada paga em curso (boss, Arena Mística, Safari) que se perde ao sair.
        Some(3) => if page(slot).is_some() { ask_page(slot, true, "!!window.vagaMulti?.jogo?.emRisco?.()".into()) } else { close_slot(slot, false) },
        _ => {}
    }
}
fn close_slot(slot: usize, risk: bool) {
    let Some(name) = with(|a| a.st.name(slot)) else { return };
    let text = format!("Fechar a aba {name}?\n\n{}Com a aba fechada a conta para de caçar. O login fica guardado para quando você a abrir de novo.",
        if risk { "Esta conta está na arena de um boss, na Arena Mística ou no Safari: se não voltar a tempo, a entrada paga se perde.\n\n" } else { "" });
    if !ui::ask(hwnd(), &text, risk) { return; }
    let gone = with(|a| {
        if a.st.slots.len() <= 1 { return None; }
        a.st.slots.retain(|s| *s != slot);
        if a.st.main == slot { a.st.main = a.st.slots[0]; }
        a.panels[slot].take()
    }).flatten();
    if let Some(p) = gone.and_then(|p| p.page) { p.close(); }
    save();
    layout();
}
fn rename(slot: usize) {
    let found = with(|a| a.items.iter().find(|i| i.action == Some(Action::Account(slot))).map(|i| (i.r, a.st.name(slot)))).flatten();
    if let Some((r, name)) = found { ui::rename_box(hwnd(), r, &name, slot); }
}
fn set_main(slot: usize, focus: bool) {
    if with(|a| a.panels[slot].is_some() && { a.st.main = slot; a.st.focus |= focus; true }) != Some(true) { return; }
    save();
    layout();
    if let Some(p) = page(slot) { p.focus(); }
}

pub fn shortcut(key: u32) -> Option<Action> {
    Some(match key {
        0x31..=0x34 => Action::Account((key - 0x31) as usize),
        0x61..=0x64 => Action::Account((key - 0x61) as usize),
        0x30 | 0x60 => Action::Grid,
        0xBB | 0x6B => Action::Zoom(1),
        0xBD | 0x6D => Action::Zoom(-1),
        _ => return None,
    })
}
fn act(action: Action) {
    let change = |f: fn(&mut State)| { with(|a| f(&mut a.st)); save(); layout(); };
    match action {
        Action::Grid => change(|s| s.focus = false),
        Action::Focus => change(|s| s.focus = true),
        Action::Account(slot) | Action::Expand(slot) => set_main(slot, true),
        Action::Main(slot) => set_main(slot, false),
        Action::Zoom(dir) => { with(|a| a.st.zoom_adjust = step_adjust(a.fit, dir)); save(); layout(); }
        Action::Reload(slot) => reload(slot),
        Action::ReloadAll => for slot in 0..MAX_ACCOUNTS { reload(slot); },
        Action::Add => {
            let new = with(|a| {
                let slot = (0..MAX_ACCOUNTS).find(|s| !a.st.slots.contains(s))?;
                a.st.slots.push(slot);
                a.st.slots.sort_unstable();
                (a.st.main, a.st.focus) = (slot, false);
                Some(slot)
            }).flatten();
            if let Some(slot) = new { save(); open_slot(slot); layout(); }
        }
        Action::Sound(slot) => {
            with(|a| { let on = !a.st.has_sound(slot); if on == (slot == a.st.main) { a.st.sound.remove(&slot); } else { a.st.sound.insert(slot, on); } });
            save();
            layout();
        }
        Action::Economy => change(|s| s.economy = !s.economy),
        Action::Visual => change(|s| { s.visual = match s.visual { Visual::Auto => Visual::Pc, Visual::Pc => Visual::Mobile, Visual::Mobile => Visual::Auto }; s.zoom_adjust = 1.0; }),
        Action::Retro => { with(|a| { a.st.retro = !a.st.retro; if a.st.retro { a.st.retro_off_slots.clear(); } }); paint_all(); }
        Action::RetroMenu(slot) => if page(slot).is_some() { ask_page(slot, false, screens_script()) } else { retro_menu(slot, "[]") },
    }
}

// ---------- janela ----------
fn show_window() {
    unsafe {
        let _ = ShowWindow(hwnd(), if IsIconic(hwnd()).as_bool() { SW_RESTORE } else { SW_SHOW });
        let _ = SetForegroundWindow(hwnd());
    }
    layout();
    if let Some(p) = with(|a| a.st.main).and_then(page) { p.focus(); }
}
fn tray_menu() {
    use ui::{item, Entry};
    let (tray, one) = with(|a| (a.st.tray, a.st.one_process)).unwrap_or_default();
    match ui::menu(hwnd(), vec![item("Abrir o PokeBoard Lite", false, true, 0), item("Recarregar todas as contas", false, true, 1), Entry::Line, item("Continuar na bandeja ao fechar", tray, true, 2),
        item("Juntar as contas num processo só (menos memória; vale ao reabrir)", one, true, 4), Entry::Line, item("Sair", false, true, 3)]) {
        Some(0) => show_window(),
        Some(1) => act(Action::ReloadAll),
        Some(2) => { with(|a| a.st.tray = !tray); save(); }
        Some(3) => unsafe { let _ = DestroyWindow(hwnd()); },
        Some(4) => { with(|a| a.st.one_process = !one); save(); }
        _ => {}
    }
}
/// Guarda onde a janela está, para abrir igual da próxima vez.
fn remember_place() {
    unsafe {
        let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
        if GetWindowPlacement(hwnd(), &mut p).is_ok() {
            let r = p.rcNormalPosition;
            let max = p.showCmd == SW_SHOWMAXIMIZED.0 as u32 || p.flags == WPF_RESTORETOMAXIMIZED;
            with(|a| a.st.window = Some([r.left, r.top, r.right, r.bottom, max as i32]));
        }
    }
    save();
}
fn hover(at: Option<(i32, i32)>) {
    let Some(Some((text, r, tip))) = with(|a| {
        let found = at.and_then(|(x, y)| bar::hit(&a.items, x, y));
        let new = found.and_then(|i| i.action);
        if new == a.hover { return None; }
        let (text, r) = found.map(|i| (i.tip.clone(), i.r)).unwrap_or_default();
        a.hover = new;
        Some((text, r, a.tip.take()))
    }) else { return };
    // A dica conversa com a janela enquanto muda: fora do empréstimo.
    if let Some(t) = tip { t.set(&text, r); with(|a| a.tip = Some(t)); }
    unsafe { let _ = InvalidateRect(Some(hwnd()), None, false); }
}
fn hit(lp: LPARAM) -> Option<Action> { with(|a| bar::hit(&a.items, lp.0 as i16 as i32, (lp.0 >> 16) as i16 as i32).and_then(|i| i.action)).flatten() }

unsafe extern "system" fn wndproc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_EVENT => {
            match EVENTS.with(|q| q.borrow_mut().pop_front()) {
                Some(Event::Environment(Ok(env))) => { with(|a| a.env = Some(env)); open_next(); }
                Some(Event::Environment(Err(e))) => {
                    ui::error(&format!("O navegador do Windows (WebView2) não abriu: {}\n\nEle vem com o Windows 11. Se faltar, instale o \"WebView2 Runtime\" pelo site da Microsoft.", e.message()));
                    let _ = DestroyWindow(h);
                }
                Some(Event::BrowserGone) => browser_gone(),
                Some(Event::Panel(slot, gen, e)) => panel_event(slot, gen, e),
                Some(Event::Do(a)) => act(a),
                Some(Event::Renamed(slot, name)) => {
                    let name: String = name.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(24).collect();
                    // Sair sem mudar não troca o nick (que acompanha o jogo) por um nome fixo.
                    if with(|a| name != a.st.name(slot) && { a.st.names[slot] = name; true }) == Some(true) { save(); refresh(); }
                }
                None => {}
            }
        }
        WM_TIMER => match wp.0 {
            LOOK => look(),
            METRICS => metrics(),
            TICK => tick(),
            NEXT => { let _ = KillTimer(Some(h), NEXT); with(|a| a.opening = None); open_next(); }
            _ => {}
        },
        WM_PAINT => { APP.with(|a| match a.try_borrow() {
            Ok(a) => if let Some(a) = a.as_ref() { bar::paint(h, &a.items, &a.fonts, a.hover, a.scale) },
            Err(_) => { let _ = ValidateRect(Some(h), None); }
        }); }
        WM_ERASEBKGND => return LRESULT(1),
        WM_SIZE => layout(),
        WM_SHOWWINDOW => post_layout(h),
        WM_MOVE => for slot in 0..MAX_ACCOUNTS { if let Some(p) = page(slot) { p.moved(); } },
        WM_EXITSIZEMOVE => remember_place(),
        WM_GETMINMAXINFO => { let m = &mut *(lp.0 as *mut MINMAXINFO); m.ptMinTrackSize = POINT { x: 720, y: 480 }; }
        WM_DPICHANGED => {
            let r = &*(lp.0 as *const RECT);
            let scale = (wp.0 & 0xFFFF) as f64 / 96.0;
            let fonts = Fonts::new(scale);
            with(|a| { a.scale = scale; a.fonts = fonts; });
            let _ = SetWindowPos(h, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
            layout();
        }
        WM_MOUSEMOVE => {
            let _ = TrackMouseEvent(&mut TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 });
            hover(Some((lp.0 as i16 as i32, (lp.0 >> 16) as i16 as i32)));
        }
        WM_MOUSELEAVE => hover(None),
        WM_LBUTTONUP => if let Some(a) = hit(lp) { act(a) },
        WM_LBUTTONDBLCLK => match hit(lp) { Some(Action::Account(slot)) => rename(slot), Some(a) => act(a), None => {} },
        WM_RBUTTONUP => match hit(lp) { Some(Action::Account(slot) | Action::Main(slot)) => account_menu(slot), Some(Action::RetroMenu(slot)) => act(Action::RetroMenu(slot)), _ => {} },
        WM_KEYDOWN if web::ctrl() => if let Some(a) = shortcut(wp.0 as u32) { act(a) },
        // Voltar para o app devolve o teclado ao jogo.
        WM_SETFOCUS => if let Some(p) = with(|a| a.st.main).and_then(page) { p.focus(); },
        ui::WM_TRAY => match lp.0 as u32 {
            WM_LBUTTONUP | NIN_SELECT => show_window(),
            WM_RBUTTONUP => tray_menu(),
            NIN_BALLOONUSERCLICK => { show_window(); if let Some(slot) = with(|a| a.noticed.take()).flatten() { set_main(slot, false); } }
            _ => {}
        },
        WM_CLOSE => {
            remember_place();
            if with(|a| a.st.tray) != Some(true) { let _ = DestroyWindow(h); return LRESULT(0); }
            let _ = ShowWindow(h, SW_HIDE);
            if with(|a| !std::mem::replace(&mut a.told_tray, true)) == Some(true) { ui::notify(h, "O PokeBoard Lite continua aberto", "As contas seguem caçando. Para sair, clique com o botão direito no ícone da bandeja."); }
        }
        WM_ENDSESSION if wp.0 != 0 => remember_place(),
        WM_DESTROY => {
            remember_place();
            ui::tray_remove(h);
            for slot in 0..MAX_ACCOUNTS { if let Some(p) = page(slot) { p.close(); } }
            PostQuitMessage(0);
        }
        _ => {
            let (taskbar, wake) = with(|a| (a.taskbar, a.wake)).unwrap_or_default();
            if msg == taskbar && msg != 0 { ui::tray_add(h) }  // o Explorer reiniciou
            else if msg == wake && msg != 0 { show_window() }
            else { return DefWindowProcW(h, msg, wp, lp); }
        }
    }
    LRESULT(0)
}
/// WM_SHOWWINDOW chega antes de a janela mudar.
fn post_layout(h: HWND) { unsafe { let _ = PostMessageW(Some(h), WM_SIZE, WPARAM(0), LPARAM(0)); } }

/// O navegador inteiro caiu: recomeça com um novo.
fn browser_gone() {
    let slots = with(|a| {
        if a.env.take().is_none() { return Vec::new(); }  // cada painel avisa; basta o primeiro
        a.panels = Default::default();
        a.queue.clear();
        a.opening = None;
        a.st.slots.clone()
    }).unwrap_or_default();
    if slots.is_empty() { return; }
    for slot in slots { open_slot(slot); }
    start_browser();
    refresh();
}
fn start_browser() {
    let one = with(|a| a.st.one_process).unwrap_or(true);
    if let Err(e) = web::start(&data_dir().join("navegador"), one) { post(Event::Environment(Err(e))); }
}

fn main() -> windows::core::Result<()> {
    unsafe {
        let dir = data_dir();
        // Uma cópia por pasta: abrir de novo traz a janela que já está aberta.
        let key: String = dir.to_string_lossy().to_lowercase().chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).collect();
        let wake = RegisterWindowMessageW(&HSTRING::from(format!("PokeBoardLite:{key}")));
        let _one = CreateMutexW(None, true, &HSTRING::from(format!("Local\\PokeBoardLite:{key}")))?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let _ = AllowSetForegroundWindow(ASFW_ANY);
            return PostMessageW(Some(HWND_BROADCAST), wake, WPARAM(0), LPARAM(0));
        }
        if let Err(e) = std::fs::create_dir_all(&dir) { ui::error(&format!("Não consegui criar a pasta {}: {e}", dir.display())); return Ok(()); }
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        for font in [&include_bytes!("../res/PixelifySans.ttf")[..], &include_bytes!("../res/PressStart2P.ttf")[..]] {
            let n = 0u32;
            AddFontMemResourceEx(font.as_ptr() as _, font.len() as u32, None, &n);
        }
        let groups = retro::groups();
        let known = |id: &str| groups.iter().flat_map(|g| &g.screens).any(|s| s.id == id);
        let saved = std::fs::read_to_string(dir.join("pokeidle.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(serde_json::Value::Null);
        let st = State::from_json(&saved, known);

        let module: HINSTANCE = GetModuleHandleW(None)?.into();
        let class = WNDCLASSW { style: CS_DBLCLKS, lpfnWndProc: Some(wndproc), hInstance: module, hIcon: ui::icon(), hCursor: LoadCursorW(None, IDC_ARROW)?, lpszClassName: w!("PokeBoardLite"), ..Default::default() };
        RegisterClassW(&class);
        // Se o monitor de antes sumiu, abre no lugar padrão.
        let place = st.window.filter(|r| !MonitorFromRect(&RECT { left: r[0], top: r[1], right: r[2], bottom: r[3] }, MONITOR_DEFAULTTONULL).is_invalid());
        let [x, y, right, bottom, max] = place.unwrap_or([CW_USEDEFAULT, 0, 0, 0, 1]);
        let (cx, cy) = if place.is_some() { (right - x, bottom - y) } else { (CW_USEDEFAULT, 0) };
        let h = CreateWindowExW(WINDOW_EX_STYLE(0), class.lpszClassName, ui::TITLE, WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN, x, y, cx, cy, None, None, Some(module), None)?;
        HWND_MAIN.set(h.0 as isize);
        let dark = BOOL::from(true);
        let _ = DwmSetWindowAttribute(h, DWMWA_USE_IMMERSIVE_DARK_MODE, &dark as *const _ as _, size_of::<BOOL>() as u32);
        let scale = GetDpiForWindow(h) as f64 / 96.0;
        let app = App {
            fit: Fit { mobile: false, auto: 1.0, zoom: 1.0 }, env: None, panels: Default::default(), gen: 0, queue: VecDeque::new(), opening: None, groups,
            fonts: Fonts::new(scale), scale, items: Vec::new(), hover: None, tip: ui::Tip::new(h), memory: None, waiting: None, noticed: None, told_tray: false,
            taskbar: RegisterWindowMessageW(w!("TaskbarCreated")), wake, st,
        };
        APP.set(Some(app));
        ui::tray_add(h);
        // A principal primeiro, como no Multi do jogo.
        let (mut slots, first) = with(|a| (a.st.slots.clone(), a.st.main)).unwrap_or_default();
        slots.sort_by_key(|s| *s != first);
        for slot in slots { open_slot(slot); }
        let _ = ShowWindow(h, if max != 0 { SW_SHOWMAXIMIZED } else { SW_SHOW });
        start_browser();
        for (id, ms) in [(LOOK, LOOK_MS), (METRICS, 3000), (TICK, 500)] { SetTimer(Some(h), id, ms, None); }

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        let last = APP.take();
        drop(last);
        Ok(())
    }
}
