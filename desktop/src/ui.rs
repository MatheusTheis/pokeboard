//! Peças do Windows em volta da janela: menus, bandeja, notificação, dica e o campo de renomear.
use crate::{post, Event};
use windows::core::{w, HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::{GetStockObject, DEFAULT_GUI_FONT};
use windows::Win32::UI::Controls::*;
use windows::Win32::UI::Input::KeyboardAndMouse::{SetFocus, VK_ESCAPE, VK_RETURN};
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub const WM_TRAY: u32 = WM_APP + 2;
pub const TITLE: PCWSTR = w!("PokeBoard Lite");

pub fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
fn copy<const N: usize>(s: &str) -> [u16; N] {
    let mut out = [0; N];
    for (o, c) in out[..N - 1].iter_mut().zip(s.encode_utf16()) { *o = c; }
    out
}

pub fn icon() -> HICON {
    unsafe {
        let module = windows::Win32::System::LibraryLoader::GetModuleHandleW(None).unwrap_or_default();
        LoadIconW(Some(module.into()), PCWSTR(1 as _)).unwrap_or_default()
    }
}
/// Só endereços da web: nada de abrir arquivo ou programa a pedido de uma página.
pub fn open_in_browser(url: &str) {
    let low = url.to_ascii_lowercase();
    if low.starts_with("https://") || low.starts_with("http://") {
        unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(url), None, None, SW_SHOWNORMAL); }
    }
}
pub fn ask(hwnd: HWND, text: &str, warning: bool) -> bool {
    let kind = if warning { MB_ICONWARNING } else { MB_ICONQUESTION };
    unsafe { MessageBoxW(Some(hwnd), &HSTRING::from(text), TITLE, MB_YESNO | MB_DEFBUTTON2 | kind) == IDYES }
}
pub fn error(text: &str) {
    unsafe { MessageBoxW(None, &HSTRING::from(text), TITLE, MB_OK | MB_ICONERROR); }
}

// ---------- menus ----------
pub enum Entry<T> {
    Item { label: String, checked: bool, enabled: bool, value: T },
    Sub(String, Vec<Entry<T>>),
    Line,
}
pub fn item<T>(label: impl Into<String>, checked: bool, enabled: bool, value: T) -> Entry<T> { Entry::Item { label: label.into(), checked, enabled, value } }

/// Abre o menu no ponteiro e devolve a escolha. Enquanto está aberto, o Windows segue entregando mensagens à janela.
pub fn menu<T>(hwnd: HWND, entries: Vec<Entry<T>>) -> Option<T> {
    unsafe fn build<T>(entries: Vec<Entry<T>>, values: &mut Vec<T>) -> windows::core::Result<HMENU> {
        let m = CreatePopupMenu()?;
        for e in entries {
            match e {
                Entry::Line => AppendMenuW(m, MF_SEPARATOR, 0, None)?,
                Entry::Sub(label, list) => { let sub = build(list, values)?; AppendMenuW(m, MF_POPUP, sub.0 as usize, &HSTRING::from(label.replace('&', "&&")))?; }
                Entry::Item { label, checked, enabled, value } => {
                    values.push(value);
                    let flags = if checked { MF_CHECKED } else { MF_UNCHECKED } | if enabled { MF_ENABLED } else { MF_GRAYED };
                    AppendMenuW(m, flags, values.len(), &HSTRING::from(label.replace('&', "&&")))?;
                }
            }
        }
        Ok(m)
    }
    unsafe {
        let mut values = Vec::new();
        let m = build(entries, &mut values).ok()?;
        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        let _ = SetForegroundWindow(hwnd);  // sem isto o menu da bandeja não fecha ao clicar fora
        let chosen = TrackPopupMenuEx(m, (TPM_RETURNCMD | TPM_RIGHTBUTTON).0, p.x, p.y, hwnd, None).0 as usize;
        let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(m);
        (chosen > 0 && chosen <= values.len()).then(|| values.swap_remove(chosen - 1))
    }
}

// ---------- bandeja ----------
fn tray_data(hwnd: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: hwnd, uID: 1, ..Default::default() }
}
pub fn tray_add(hwnd: HWND) {
    let d = NOTIFYICONDATAW { uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP, uCallbackMessage: WM_TRAY, hIcon: icon(), szTip: copy("PokeBoard Lite"), ..tray_data(hwnd) };
    unsafe { let _ = Shell_NotifyIconW(NIM_ADD, &d); }
}
pub fn tray_remove(hwnd: HWND) { unsafe { let _ = Shell_NotifyIconW(NIM_DELETE, &tray_data(hwnd)); } }
pub fn notify(hwnd: HWND, title: &str, body: &str) {
    let d = NOTIFYICONDATAW { uFlags: NIF_INFO, szInfoTitle: copy(title), szInfo: copy(body), dwInfoFlags: NIIF_USER | NIIF_LARGE_ICON, hBalloonIcon: icon(), ..tray_data(hwnd) };
    unsafe { let _ = Shell_NotifyIconW(NIM_MODIFY, &d); }
}

// ---------- dica ----------
pub struct Tip { hwnd: HWND, owner: HWND }
impl Tip {
    pub fn new(owner: HWND) -> Option<Tip> {
        unsafe {
            let hwnd = CreateWindowExW(WS_EX_TOPMOST, TOOLTIPS_CLASSW, None, WS_POPUP | WINDOW_STYLE(TTS_NOPREFIX | TTS_ALWAYSTIP), 0, 0, 0, 0, Some(owner), None, None, None).ok()?;
            let t = Tip { hwnd, owner };
            t.send(TTM_ADDTOOLW, "", [0; 4]);
            SendMessageW(hwnd, TTM_SETMAXTIPWIDTH, None, Some(LPARAM(420)));
            Some(t)
        }
    }
    unsafe fn send(&self, msg: u32, text: &str, r: [i32; 4]) {
        let mut t = wide(text);
        // Tamanho sem o último campo: o comctl32 recusa o maior quando o manifesto não carregou a versão 6.
        let info = TTTOOLINFOW { cbSize: std::mem::offset_of!(TTTOOLINFOW, lpReserved) as u32, uFlags: TTF_SUBCLASS, hwnd: self.owner, uId: 1,
            rect: RECT { left: r[0], top: r[1], right: r[2], bottom: r[3] }, lpszText: PWSTR(t.as_mut_ptr()), ..Default::default() };
        SendMessageW(self.hwnd, msg, None, Some(LPARAM(&info as *const _ as isize)));
    }
    pub fn set(&self, text: &str, r: [i32; 4]) {
        unsafe {
            SendMessageW(self.hwnd, TTM_POP, None, None);
            self.send(TTM_NEWTOOLRECTW, "", if text.is_empty() { [0; 4] } else { r });
            self.send(TTM_UPDATETIPTEXTW, text, r);
        }
    }
}

// ---------- renomear ----------
/// Campo por cima do botão da conta. Enter ou clicar fora salva; Esc desiste.
pub fn rename_box(owner: HWND, r: [i32; 4], text: &str, slot: usize) {
    unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM, _id: usize, slot: usize) -> LRESULT {
        match msg {
            WM_KEYDOWN if wp.0 == VK_RETURN.0 as usize => { let _ = SetFocus(GetParent(hwnd).ok()); return LRESULT(0); }
            WM_KEYDOWN if wp.0 == VK_ESCAPE.0 as usize => {
                let _ = SetWindowSubclass(hwnd, Some(proc), 1, usize::MAX);
                let _ = SetFocus(GetParent(hwnd).ok());
                return LRESULT(0);
            }
            WM_CHAR if wp.0 == 13 || wp.0 == 27 => return LRESULT(0),  // sem o bipe do Windows
            WM_KILLFOCUS => {
                if slot != usize::MAX {
                    let mut buf = [0u16; 128];
                    let n = GetWindowTextW(hwnd, &mut buf) as usize;
                    post(Event::Renamed(slot, String::from_utf16_lossy(&buf[..n])));
                }
                let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
            WM_NCDESTROY => { let _ = RemoveWindowSubclass(hwnd, Some(proc), 1); }
            _ => {}
        }
        DefSubclassProc(hwnd, msg, wp, lp)
    }
    unsafe {
        let Ok(h) = CreateWindowExW(WINDOW_EX_STYLE(0), w!("EDIT"), &HSTRING::from(text), WS_CHILD | WS_VISIBLE | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
            r[0], r[1], (r[2] - r[0]).max(140), r[3] - r[1], Some(owner), None, None, None) else { return };
        SendMessageW(h, WM_SETFONT, Some(WPARAM(GetStockObject(DEFAULT_GUI_FONT).0 as usize)), None);
        SendMessageW(h, EM_LIMITTEXT, Some(WPARAM(24)), None);
        SendMessageW(h, EM_SETSEL, Some(WPARAM(0)), Some(LPARAM(-1)));
        let _ = SetWindowSubclass(h, Some(proc), 1, slot);
        let _ = SetFocus(Some(h));
    }
}
