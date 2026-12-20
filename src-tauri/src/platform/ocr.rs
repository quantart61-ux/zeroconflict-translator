//! Windows' built-in OCR (Windows.Media.Ocr): local, offline, no extra download
//! beyond the Windows language's own OCR pack. Text never leaves the PC here.

use super::screen_capture::Pixels;
use crate::core::lang::Lang;
use crate::core::region::{clean_ocr_line, ocr_score};
use windows::Globalization::Language;
use windows::Graphics::Imaging::{BitmapAlphaMode, BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine;
use windows::Storage::Streams::DataWriter;
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};

/// Engines refuse larger images.
pub fn max_dimension() -> u32 {
    OcrEngine::MaxImageDimension().unwrap_or(2600)
}

fn lang_of_tag(tag: &str) -> Option<Lang> {
    let t = tag.to_ascii_lowercase();
    if t.starts_with("zh-hant") || t == "zh-tw" || t == "zh-hk" || t == "zh-mo" {
        Some(Lang::ZhTw)
    } else if t.starts_with("zh") {
        Some(Lang::ZhCn)
    } else if t.starts_with("ko") {
        Some(Lang::Ko)
    } else if t.starts_with("vi") {
        Some(Lang::Vi)
    } else if t.starts_with("en") {
        Some(Lang::En)
    } else {
        None
    }
}

/// WinRT on a worker thread needs the thread in the multithreaded apartment.
fn init_thread() {
    // S_FALSE / RPC_E_CHANGED_MODE are fine: the thread is usable either way.
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
}

/// OCR languages installed in Windows that the app supports (one per language).
pub fn installed() -> Vec<(Lang, Language)> {
    init_thread();
    let mut out: Vec<(Lang, Language)> = Vec::new();
    let Ok(list) = OcrEngine::AvailableRecognizerLanguages() else { return out };
    for language in list {
        let Ok(tag) = language.LanguageTag() else { continue };
        if let Some(l) = lang_of_tag(&tag.to_string_lossy())
            && !out.iter().any(|(x, _)| *x == l)
        {
            out.push((l, language));
        }
    }
    out
}

pub fn installed_langs() -> Vec<Lang> {
    installed().into_iter().map(|(l, _)| l).collect()
}

fn recognize(bitmap: &SoftwareBitmap, language: &Language) -> windows::core::Result<Vec<String>> {
    let engine = OcrEngine::TryCreateFromLanguage(language)?;
    let result = engine.RecognizeAsync(bitmap)?.join()?;
    let mut lines = Vec::new();
    for line in result.Lines()? {
        let text = clean_ocr_line(&line.Text()?.to_string_lossy());
        if !text.is_empty() {
            lines.push(text);
        }
    }
    Ok(lines)
}

/// Read `pixels` with each candidate language and keep the best reading.
pub fn read(pixels: &Pixels, candidates: &[Lang]) -> Result<Vec<String>, &'static str> {
    init_thread();
    let engines: Vec<(Lang, Language)> = installed().into_iter().filter(|(l, _)| candidates.contains(l)).collect();
    if engines.is_empty() {
        return Err("ocr_unavailable");
    }
    let writer = DataWriter::new().map_err(|_| "ocr_failed")?;
    writer.WriteBytes(&pixels.bgra).map_err(|_| "ocr_failed")?;
    let buffer = writer.DetachBuffer().map_err(|_| "ocr_failed")?;
    let bitmap = SoftwareBitmap::CreateCopyWithAlphaFromBuffer(
        &buffer,
        BitmapPixelFormat::Bgra8,
        pixels.width as i32,
        pixels.height as i32,
        BitmapAlphaMode::Premultiplied,
    )
    .map_err(|_| "ocr_failed")?;
    let mut best: Option<(usize, Vec<String>)> = None;
    for (lang, language) in &engines {
        let Ok(lines) = recognize(&bitmap, language) else { continue };
        let score = ocr_score(&lines.join("\n"), *lang);
        if best.as_ref().is_none_or(|(s, _)| score > *s) {
            best = Some((score, lines));
        }
    }
    let _ = bitmap.Close();
    match best {
        Some((_, lines)) if !lines.is_empty() => Ok(lines),
        _ => Err("ocr_no_text"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_tags() {
        assert_eq!(lang_of_tag("zh-Hans-CN"), Some(Lang::ZhCn));
        assert_eq!(lang_of_tag("zh-CN"), Some(Lang::ZhCn));
        assert_eq!(lang_of_tag("zh-Hant-TW"), Some(Lang::ZhTw));
        assert_eq!(lang_of_tag("zh-TW"), Some(Lang::ZhTw));
        assert_eq!(lang_of_tag("ko-KR"), Some(Lang::Ko));
        assert_eq!(lang_of_tag("en-US"), Some(Lang::En));
        assert_eq!(lang_of_tag("vi"), Some(Lang::Vi));
        assert_eq!(lang_of_tag("ja"), None);
    }
}
