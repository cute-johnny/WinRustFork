//! Win+V without Explorer (#171): the bar listens to the clipboard and keeps the last texts and images copied; Win+V lists
//! them in a menu (the newest highlighted: arrows move, Enter pastes) and the picked one is put back on the clipboard and
//! pasted into the window that had the focus. In memory only: nothing is written to disk, and copies a password manager
//! marks as private are not kept.
use std::cell::RefCell;
use windows_sys::Win32::{
    Foundation::*,
    System::{DataExchange::*, Memory::*},
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

const MAX: usize = 25;
/// Images are big (a 4K screenshot is ~33 MB as a DIB): only the newest few are kept, and none over this size.
const MAX_IMAGES: usize = 5;
const MAX_IMAGE_BYTES: usize = 64 << 20;
const CF_UNICODETEXT: u32 = 13;
const CF_DIB: u32 = 8;

#[derive(Clone, PartialEq, Debug)]
pub enum Clip {
    Text(String),
    /// A packed DIB (BITMAPINFOHEADER, colour table, pixels): what CF_DIB holds.
    Image(Vec<u8>),
}

thread_local! {
    static HIST: RefCell<Vec<Clip>> = const { RefCell::new(Vec::new()) };
}

/// Starts listening (WM_CLIPBOARDUPDATE comes to `bar`).
pub unsafe fn init(bar: HWND) {
    AddClipboardFormatListener(bar);
}

/// The newest copy goes on top; a repeat moves up instead of appearing twice.
pub fn push(v: &mut Vec<Clip>, c: Clip) {
    match &c {
        Clip::Text(s) if s.trim().is_empty() => return,
        Clip::Image(b) if b.len() < 40 || b.len() > MAX_IMAGE_BYTES => return, // not even a BITMAPINFOHEADER, or too big
        _ => {}
    }
    v.retain(|x| *x != c);
    v.insert(0, c);
    v.truncate(MAX);
    let mut images = 0;
    v.retain(|x| !matches!(x, Clip::Image(_)) || { images += 1; images <= MAX_IMAGES });
}

fn format(name: &str) -> u32 {
    let w: Vec<u16> = name.encode_utf16().chain([0]).collect();
    unsafe { RegisterClipboardFormatW(w.as_ptr()) }
}

/// The bytes of a clipboard handle.
unsafe fn bytes(h: HANDLE) -> Option<Vec<u8>> {
    if h.is_null() {
        return None;
    }
    let p = GlobalLock(h as _) as *const u8;
    if p.is_null() {
        return None;
    }
    let v = std::slice::from_raw_parts(p, GlobalSize(h as _)).to_vec();
    GlobalUnlock(h as _);
    Some(v)
}

/// WM_CLIPBOARDUPDATE: keeps the new text (or, when there is none, the image), unless the copying app asked clipboard
/// history not to keep it.
pub unsafe fn on_update(bar: HWND) {
    let private = ["ExcludeClipboardContentFromMonitorProcessing", "CanIncludeInClipboardHistory", "Clipboard Viewer Ignore"].iter().any(|f| IsClipboardFormatAvailable(format(f)) != 0);
    let text = IsClipboardFormatAvailable(CF_UNICODETEXT) != 0;
    if private || (!text && IsClipboardFormatAvailable(CF_DIB) == 0) || OpenClipboard(bar) == 0 {
        return;
    }
    let c = if text {
        bytes(GetClipboardData(CF_UNICODETEXT)).map(|b| {
            let w: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|&c| c != 0).collect();
            Clip::Text(String::from_utf16_lossy(&w))
        })
    } else {
        bytes(GetClipboardData(CF_DIB)).map(Clip::Image)
    };
    CloseClipboard();
    if let Some(c) = c {
        HIST.with_borrow_mut(|v| push(v, c));
    }
}

/// Puts `c` on the clipboard (CF_DIB for an image: Windows makes the bitmap and other formats from it for the app).
unsafe fn set(bar: HWND, c: &Clip) -> bool {
    let (fmt, data): (u32, Vec<u8>) = match c {
        Clip::Text(s) => (CF_UNICODETEXT, s.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()),
        Clip::Image(b) => (CF_DIB, b.clone()),
    };
    let g = GlobalAlloc(GMEM_MOVEABLE, data.len());
    if g.is_null() {
        return false;
    }
    let p = GlobalLock(g) as *mut u8;
    std::ptr::copy_nonoverlapping(data.as_ptr(), p, data.len());
    GlobalUnlock(g);
    if OpenClipboard(bar) == 0 {
        GlobalFree(g);
        return false;
    }
    EmptyClipboard();
    let ok = !SetClipboardData(fmt, g as _).is_null(); // the clipboard owns the memory from here on
    CloseClipboard();
    if !ok {
        GlobalFree(g);
    }
    ok
}

/// Width and height of a packed DIB (the height is negative for a top-down one).
fn dib_size(b: &[u8]) -> (i32, i32) {
    let at = |o: usize| b.get(o..o + 4).map_or(0, |s| i32::from_le_bytes([s[0], s[1], s[2], s[3]]));
    (at(4), at(8).abs())
}

/// One line of the menu: the text on one line, cut to a readable length; an image by its size.
fn label(c: &Clip) -> String {
    match c {
        Clip::Text(s) => {
            let one: String = s.split_whitespace().collect::<Vec<_>>().join(" ");
            if one.chars().count() > 60 { format!("{}…", one.chars().take(60).collect::<String>()) } else { one }
        }
        Clip::Image(b) => {
            let (w, h) = dib_size(b);
            format!("{} {w} × {h}", winrust_common::t!("Изображение", "Image", ja: "画像", pt: "Imagem", zh: "图片"))
        }
    }
}

/// Win+V: the history as a menu at the middle of the bar; the pick is pasted into the window that was in front.
pub unsafe fn show(bar: HWND, cx: i32) {
    let target = GetForegroundWindow();
    let v = HIST.with_borrow(|v| v.clone());
    if v.is_empty() {
        let items = vec![crate::fly::MItem::new(winrust_common::t!("Буфер обмена пуст: скопируйте текст или изображение", "The clipboard history is empty: copy some text or an image", ja: "クリップボードの履歴は空です。テキストか画像をコピーしてください", pt: "O histórico da área de transferência está vazio: copie um texto ou uma imagem", zh: "剪贴板历史为空：请复制一些文本或图片", es: "El historial del portapapeles está vacío: copia un texto o una imagen"))];
        return crate::fly::menu(cx, None, items, |_| {});
    }
    let mut items: Vec<crate::fly::MItem> = v.iter().map(|c| crate::fly::MItem::new(label(c))).collect();
    items.push(crate::fly::MItem::new(winrust_common::t!("Очистить всё", "Clear all", ja: "すべてクリア", pt: "Limpar tudo", zh: "全部清除", es: "Borrar todo")).sep());
    let bar = bar as usize;
    crate::fly::menu(cx, None, items, move |i| {
        let Some(c) = v.get(i) else {
            return HIST.with_borrow_mut(|h| h.clear());
        };
        if set(bar as HWND, c) && !target.is_null() {
            crate::force_fg(target);
            crate::keys(&[VK_CONTROL, b'V' as u16]);
        }
    });
    crate::fly::menu_select(0); // the newest copy: Enter pastes it, the arrows reach the older ones
}

#[cfg(test)]
mod tests {
    use super::Clip::{Image, Text};

    #[test]
    fn history_keeps_newest_first_without_repeats() {
        let mut v = vec![];
        for s in ["a", "b", "a", " ", "c"] {
            super::push(&mut v, Text(s.to_string()));
        }
        assert_eq!(v, [Text("c".into()), Text("a".into()), Text("b".into())]);
        for i in 0..40 {
            super::push(&mut v, Text(i.to_string()));
        }
        assert_eq!((v.len(), &v[0]), (25, &Text("39".into())));
        assert_eq!(super::label(&Text("x\n  y\tz".into())), "x y z");
        assert!(super::label(&Text("й".repeat(100))).ends_with('…'));
    }

    #[test]
    fn keeps_a_few_images_among_the_texts() {
        let dib = |n: u8| {
            let mut b = vec![n; 48];
            b[4..8].copy_from_slice(&640i32.to_le_bytes());
            b[8..12].copy_from_slice(&(-480i32).to_le_bytes()); // top-down
            b
        };
        let mut v = vec![];
        super::push(&mut v, Image(vec![0; 10])); // too short for a DIB
        assert!(v.is_empty());
        super::push(&mut v, Text("t".into()));
        for n in 0..8 {
            super::push(&mut v, Image(dib(n)));
        }
        super::push(&mut v, Image(dib(7))); // a repeat
        assert_eq!(v.iter().filter(|c| matches!(c, Image(_))).count(), super::MAX_IMAGES);
        assert_eq!((&v[0], v.last()), (&Image(dib(7)), Some(&Text("t".into()))));
        assert!(super::label(&v[0]).ends_with("640 × 480"));
    }
}
