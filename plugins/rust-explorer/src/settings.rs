//! The Settings tab: a tab whose path is `SETTINGS` shows this painted page in place of the file list.
//! One setting so far: what Enter does with a file's path typed or pasted into the address bar.
#![allow(unsafe_op_in_unsafe_fn)]
use super::*;
use std::cell::Cell;
use winrust_common::t;
use windows_sys::Win32::{Graphics::Gdi::*, UI::Input::KeyboardAndMouse::{TRACKMOUSEEVENT, TME_LEAVE, TrackMouseEvent}};

/// The tab's path. Not a folder anyone can have: `:` is not allowed in a name.
pub const SETTINGS: &str = "winrust:settings";

pub fn is_settings(p: &Path) -> bool { p.as_os_str() == SETTINGS }

pub fn title() -> &'static str { t!("Параметры", "Settings", ja: "設定", pt: "Configurações", zh: "设置") }

thread_local! {
    static WND: Cell<isize> = const { Cell::new(0) };
    static HOT: Cell<i32> = const { Cell::new(-1) };
}

fn options() -> [(TypedFile, &'static str); 3] {
    [
        (TypedFile::Open, t!("Открыть в приложении по умолчанию", "Open it with its default app", ja: "既定のアプリで開く", pt: "Abrir com o aplicativo padrão", zh: "使用默认应用打开")),
        (TypedFile::Show, t!("Только перейти в папку файла (без открытия)", "Only go to its folder, without opening it", ja: "開かずにフォルダーへ移動する", pt: "Só ir para a pasta, sem abrir", zh: "仅转到所在文件夹，不打开")),
        (TypedFile::OpenWith, t!("Спросить, в каком приложении открыть", "Ask which app to open it with", ja: "開くアプリを選ぶ", pt: "Perguntar com qual aplicativo abrir", zh: "询问用哪个应用打开")),
    ]
}

const PAD: i32 = 28;
const ROW_H: i32 = 38;
const ROWS_TOP: i32 = 140;

pub fn init(h: HWND) { WND.set(h as isize); }

fn wnd() -> HWND { WND.get() as HWND }

/// Puts the page where the list is.
pub unsafe fn place(x: i32, y: i32, cw: i32, ch: i32) {
    if !wnd().is_null() { MoveWindow(wnd(), x, y, cw, ch, 1); }
}

/// The page instead of the list (`on`), or the list back.
pub unsafe fn show(on: bool) {
    if wnd().is_null() { return; }
    let list = ST.with_borrow(|st| st.list);
    ShowWindow(wnd(), if on { SW_SHOW } else { SW_HIDE });
    ShowWindow(list, if on { SW_HIDE } else { SW_SHOW });
    if on { InvalidateRect(wnd(), ptr::null(), 0); }
}

fn row_at(y: i32) -> Option<usize> {
    let top = ui::sc(ROWS_TOP);
    (y >= top).then(|| ((y - top) / ui::sc(ROW_H)) as usize).filter(|&i| i < options().len())
}

unsafe fn paint(h: HWND) {
    let mut ps: PAINTSTRUCT = std::mem::zeroed();
    let dc = BeginPaint(h, &mut ps);
    let mut cr: RECT = std::mem::zeroed();
    GetClientRect(h, &mut cr);
    let p = ui::pal();
    let bg = ui::listbg();
    ui::fill(dc, cr, bg, 0);
    SetBkMode(dc, TRANSPARENT as i32);
    let rc = |l: i32, t: i32, r: i32, b: i32| RECT { left: l, top: t, right: r, bottom: b };
    let (x, right) = (ui::sc(PAD), cr.right - ui::sc(PAD));
    let (f_title, f_head, f_body) = (ui::font(24, 600, ui::ui_face()), ui::font(15, 600, ui::ui_face()), ui::font(14, 400, ui::ui_face()));
    let old = SelectObject(dc, f_title as _);
    ui::text(dc, title(), rc(x, ui::sc(18), right, ui::sc(56)), p.text, 0);
    SelectObject(dc, f_head as _);
    ui::text(dc, t!("Путь к файлу в адресной строке", "A file's path in the address bar", ja: "アドレス バーのファイル パス", pt: "Caminho de arquivo na barra de endereços", zh: "地址栏中的文件路径"), rc(x, ui::sc(76), right, ui::sc(100)), p.text, 0);
    SelectObject(dc, f_body as _);
    ui::text(dc, t!("Что делает Enter, когда вы вводите или вставляете путь к файлу", "What Enter does when you type or paste a file's path", ja: "ファイルのパスを入力または貼り付けて Enter を押したときの動作", pt: "O que o Enter faz quando você digita ou cola o caminho de um arquivo", zh: "输入或粘贴文件路径后按 Enter 时的操作"), rc(x, ui::sc(100), right, ui::sc(124)), p.dim, 0);
    let cur = typed_file_action();
    for (i, (opt, label)) in options().into_iter().enumerate() {
        let top = ui::sc(ROWS_TOP) + i as i32 * ui::sc(ROW_H);
        let row = rc(x - ui::sc(8), top + ui::sc(3), right, top + ui::sc(ROW_H) - ui::sc(3));
        if HOT.get() == i as i32 { ui::fill(dc, row, winrust_common::style::mix(bg, p.text, 0.06), ui::sc(6)); }
        // a radio button: a ring, filled with the accent when chosen
        let (d, cy) = (ui::sc(18), (row.top + row.bottom) / 2);
        let dot = rc(x, cy - d / 2, x + d, cy + d / 2);
        let on = opt == cur;
        ui::fill(dc, dot, if on { p.accent } else { p.dim }, d / 2);
        let inner = ui::sc(if on { 5 } else { 2 });
        ui::fill(dc, rc(dot.left + inner, dot.top + inner, dot.right - inner, dot.bottom - inner), bg, (d - 2 * inner) / 2);
        ui::text(dc, label, rc(x + d + ui::sc(12), row.top, right, row.bottom), p.text, 0);
    }
    SelectObject(dc, old);
    for f in [f_title, f_head, f_body] { DeleteObject(f as _); }
    EndPaint(h, &ps);
}

pub unsafe extern "system" fn proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let y = ((lp >> 16) & 0xFFFF) as i16 as i32;
    match m {
        WM_PAINT => paint(h),
        WM_ERASEBKGND => return 1,
        WM_MOUSEMOVE => {
            let k = row_at(y).map_or(-1, |i| i as i32);
            let mut tme = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
            TrackMouseEvent(&mut tme);
            if HOT.replace(k) != k { InvalidateRect(h, ptr::null(), 0); }
        }
        WM_MOUSELEAVE => { HOT.set(-1); InvalidateRect(h, ptr::null(), 0); }
        WM_LBUTTONDOWN => {
            if let Some(i) = row_at(y) {
                set_typed_file_action(options()[i].0);
                InvalidateRect(h, ptr::null(), 0);
            }
        }
        _ => return DefWindowProcW(h, m, wp, lp),
    }
    0
}
