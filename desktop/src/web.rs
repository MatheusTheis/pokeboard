//! O navegador do Windows (WebView2): um ambiente e um perfil para todas as contas, um painel por conta.
use crate::{post, Event, PanelEvent};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::*;
use windows::core::{Interface, Result, BOOL, HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_CONTROL, VK_MENU};

fn take(s: PWSTR) -> String { CoTaskMemPWSTR::from(s).to_string() }
/// "https://pokeidle.io/app?x" → "https://pokeidle.io"
pub fn origin(url: &str) -> String {
    let host = url.find("://").map_or(0, |i| i + 3);
    url[..url[host..].find(['/', '?', '#']).map_or(url.len(), |i| i + host)].to_ascii_lowercase()
}

/// Cria o ambiente. As opções valem para o navegador inteiro e só mudam reabrindo o app.
pub fn start(folder: &std::path::Path, one_process: bool) -> Result<()> {
    unsafe {
        let options = CoreWebView2EnvironmentOptions::default();
        let mut args = String::from("--disable-features=msWebOOUI,msPdfOOUI,SpareRendererForSitePerProcess --disable-extensions --disable-component-update --js-flags=--optimize-for-size");
        if one_process { args += " --process-per-site"; }
        options.set_additional_browser_arguments(args);
        options.set_language("pt-BR".into());
        let options: ICoreWebView2EnvironmentOptions = options.into();
        CreateCoreWebView2EnvironmentWithOptions(PCWSTR::null(), &HSTRING::from(folder), &options, &CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(|code, env| {
            post(Event::Environment(code.and_then(|_| env.ok_or_else(windows::core::Error::empty))));
            Ok(())
        })))
    }
}
pub fn processes(env: &ICoreWebView2Environment) -> Vec<u32> {
    let read = || -> Result<Vec<u32>> { unsafe {
        let list = env.cast::<ICoreWebView2Environment8>()?.GetProcessInfos()?;
        let mut n = 0;
        list.Count(&mut n)?;
        (0..n).map(|i| { let mut pid = 0; list.GetValueAtIndex(i)?.ProcessId(&mut pid)?; Ok(pid as u32) }).collect()
    } };
    read().unwrap_or_default()
}

/// Um painel. Os avisos dele levam (vaga, geração): se a conta foi fechada e reaberta, os antigos são ignorados.
#[derive(Clone)]
pub struct Page { controller: ICoreWebView2Controller, view: ICoreWebView2 }

pub fn create(env: &ICoreWebView2Environment, hwnd: HWND, slot: usize, gen: u32) -> Result<()> {
    unsafe {
        env.CreateCoreWebView2Controller(hwnd, &CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |code, c| {
            let page = code.and_then(|_| c.ok_or_else(windows::core::Error::empty)).and_then(|c| Page::new(c, slot, gen));
            post(Event::Panel(slot, gen, match page { Ok(p) => PanelEvent::Created(p), Err(_) => PanelEvent::Failed }));
            Ok(())
        })))
    }
}

impl Page {
    fn new(controller: ICoreWebView2Controller, slot: usize, gen: u32) -> Result<Page> {
        let game = crate::game_origin();
        let tell = move |e| post(Event::Panel(slot, gen, e));
        let mut token = 0;
        unsafe {
            let view = controller.CoreWebView2()?;
            controller.cast::<ICoreWebView2Controller2>()?.SetDefaultBackgroundColor(COREWEBVIEW2_COLOR { A: 255, R: 0x12, G: 0x16, B: 0x1E })?;
            let set = view.Settings()?;
            let debug = std::env::var_os("PB_DEBUG").is_some();
            set.SetAreDevToolsEnabled(debug)?;
            set.SetAreDefaultContextMenusEnabled(debug)?;
            set.SetIsStatusBarEnabled(false)?;
            set.SetIsZoomControlEnabled(false)?;  // o zoom é o da nossa barra, igual em todas as contas
            if let Ok(s) = set.cast::<ICoreWebView2Settings3>() { s.SetAreBrowserAcceleratorKeysEnabled(debug)?; }

            view.cast::<ICoreWebView2_2>()?.add_DOMContentLoaded(&DOMContentLoadedEventHandler::create(Box::new(move |_, _| { tell(PanelEvent::Dom); Ok(()) })), &mut token)?;
            view.add_NavigationCompleted(&NavigationCompletedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let (mut ok, mut why) = (BOOL(0), COREWEBVIEW2_WEB_ERROR_STATUS_UNKNOWN);
                args.IsSuccess(&mut ok)?;
                args.WebErrorStatus(&mut why)?;
                // Cancelada: uma navegação foi trocada por outra.
                if ok.as_bool() { tell(PanelEvent::Loaded) } else if why != COREWEBVIEW2_WEB_ERROR_STATUS_OPERATION_CANCELED { tell(PanelEvent::Failed) }
                Ok(())
            })), &mut token)?;
            view.add_ProcessFailed(&ProcessFailedEventHandler::create(Box::new(move |_, args| {
                let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND_UNKNOWN_PROCESS_EXITED;
                if let Some(a) = args { a.ProcessFailedKind(&mut kind)?; }
                match kind {
                    COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED => post(Event::BrowserGone),
                    COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED => tell(PanelEvent::Failed),
                    _ => {}  // GPU e serviços voltam sozinhos
                }
                Ok(())
            })), &mut token)?;
            // O jogo fica no painel; o resto vai para o navegador de verdade, e só quando foi você que clicou.
            let mine = game.clone();
            view.add_NavigationStarting(&NavigationStartingEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let (mut uri, mut user) = (PWSTR::null(), BOOL(0));
                args.Uri(&mut uri)?;
                args.IsUserInitiated(&mut user)?;
                let uri = take(uri);
                if origin(&uri) != mine {
                    args.SetCancel(true)?;
                    if user.as_bool() { crate::ui::open_in_browser(&uri); }
                }
                Ok(())
            })), &mut token)?;
            // Login com Google/Discord e vincular contas: o WebView2 abre a janela dele, com o endereço à mostra e na mesma sessão.
            view.add_NewWindowRequested(&NewWindowRequestedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let (mut uri, mut user) = (PWSTR::null(), BOOL(0));
                args.Uri(&mut uri)?;
                args.IsUserInitiated(&mut user)?;
                let uri = take(uri);
                if origin(&uri) != game && uri != "about:blank" {
                    args.SetHandled(true)?;
                    if user.as_bool() { crate::ui::open_in_browser(&uri); }
                }
                Ok(())
            })), &mut token)?;
            // Câmera e microfone (verificação de identidade do jogo): o WebView2 pergunta a você. O resto, não.
            view.add_PermissionRequested(&PermissionRequestedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let mut kind = COREWEBVIEW2_PERMISSION_KIND_UNKNOWN_PERMISSION;
                args.PermissionKind(&mut kind)?;
                if kind != COREWEBVIEW2_PERMISSION_KIND_CAMERA && kind != COREWEBVIEW2_PERMISSION_KIND_MICROPHONE { args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY)?; }
                Ok(())
            })), &mut token)?;
            controller.add_GotFocus(&FocusChangedEventHandler::create(Box::new(move |_, _| { tell(PanelEvent::Focus); Ok(()) })), &mut token)?;
            controller.add_AcceleratorKeyPressed(&AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let (mut kind, mut key) = (COREWEBVIEW2_KEY_EVENT_KIND_KEY_UP, 0);
                args.KeyEventKind(&mut kind)?;
                args.VirtualKey(&mut key)?;
                if kind == COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN && ctrl() { if let Some(a) = crate::shortcut(key) { args.SetHandled(true)?; post(Event::Do(a)); } }
                Ok(())
            })), &mut token)?;
            Ok(Page { controller, view })
        }
    }
    pub fn navigate(&self, url: &str) { unsafe { let _ = self.view.Navigate(&HSTRING::from(url)); } }
    pub fn reload(&self) { unsafe { let _ = self.view.Reload(); } }
    pub fn focus(&self) { unsafe { let _ = self.controller.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC); } }
    pub fn moved(&self) { unsafe { let _ = self.controller.NotifyParentWindowPositionChanged(); } }
    pub fn close(&self) { unsafe { let _ = self.controller.Close(); } }
    pub fn place(&self, r: [i32; 4], zoom: f64) {
        unsafe {
            let _ = self.controller.SetBounds(RECT { left: r[0], top: r[1], right: r[2], bottom: r[3] });
            let mut now = 0.0;
            if self.controller.ZoomFactor(&mut now).is_err() || (now - zoom).abs() > 0.001 { let _ = self.controller.SetZoomFactor(zoom); }
        }
    }
    /// Escondido, o painel segue jogando; o navegador só devolve ao Windows a memória que não está usando.
    pub fn show(&self, on: bool) {
        unsafe {
            let _ = self.controller.SetIsVisible(on);
            if let Ok(v) = self.view.cast::<ICoreWebView2_19>() {
                let _ = v.SetMemoryUsageTargetLevel(if on { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL } else { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW });
            }
        }
    }
    pub fn mute(&self, on: bool) { unsafe { if let Ok(v) = self.view.cast::<ICoreWebView2_8>() { let _ = v.SetIsMuted(on); } } }
    pub fn run(&self, script: &str) { self.ask(script, |_| {}); }
    /// Roda o script e entrega o resultado em JSON ("null" se falhar).
    pub fn ask(&self, script: &str, done: impl FnOnce(String) + 'static) {
        unsafe {
            let _ = self.view.ExecuteScript(&HSTRING::from(script), &ExecuteScriptCompletedHandler::create(Box::new(move |code, json| {
                done(if code.is_ok() { json } else { "null".into() });
                Ok(())
            })));
        }
    }
    /// Script que roda em cada página nova, antes do jogo. Devolve o id para tirar depois.
    pub fn at_start(&self, script: &str, done: impl FnOnce(String) + 'static) {
        unsafe {
            let _ = self.view.AddScriptToExecuteOnDocumentCreated(&HSTRING::from(script), &AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(move |_, id| { done(id); Ok(()) })));
        }
    }
    pub fn drop_start(&self, id: &str) { unsafe { let _ = self.view.RemoveScriptToExecuteOnDocumentCreated(&HSTRING::from(id)); } }
}

pub fn ctrl() -> bool { unsafe { GetKeyState(VK_CONTROL.0 as i32) < 0 && GetKeyState(VK_MENU.0 as i32) >= 0 } }  // AltGr chega como Ctrl+Alt

#[cfg(test)]
mod tests {
    #[test]
    fn origin_is_exact() {
        for (url, o) in [("https://pokeidle.io/app?conta=1", "https://pokeidle.io"), ("https://pokeidle.io.mal.com/app", "https://pokeidle.io.mal.com"), ("https://pokeidle.io?x", "https://pokeidle.io"), ("about:blank", "about:blank"), ("http://127.0.0.1:5299/app", "http://127.0.0.1:5299")] {
            assert_eq!(super::origin(url), o);
        }
    }
}
