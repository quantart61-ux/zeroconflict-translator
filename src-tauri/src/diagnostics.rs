//! "Copy diagnostics" for support: what is configured and which error codes are
//! active, as plain text. Never chat text, translations, keys, connection names
//! or full endpoints (only the host, or "local").

use crate::app_state::{AppState, LockExt};
use crate::core::health::HealthStatus;
use crate::core::settings::{Connection, ProviderKind, is_loopback_http};
use std::fmt::Write;
use std::sync::atomic::Ordering;
use tauri::{AppHandle, Manager};

fn status_text(s: &HealthStatus) -> String {
    match (&s.code, &s.detail) {
        (None, _) => "ok".into(),
        (Some(c), Some(d)) if d.bytes().all(|b| b.is_ascii_digit() || b == b'.') => format!("{c} ({d})"),
        (Some(c), _) => c.clone(),
    }
}

/// Where a connection goes, without path or anything user-typed beyond the host.
fn target(c: &Connection) -> String {
    match c.kind {
        ProviderKind::OpenaiCompatible if is_loopback_http(&c.endpoint) => "local".into(),
        ProviderKind::OpenaiCompatible => reqwest::Url::parse(&c.endpoint)
            .ok()
            .and_then(|u| u.host_str().map(str::to_string))
            .unwrap_or_else(|| "invalid".into()),
        _ => "official".into(),
    }
}

pub fn report(app: &AppHandle) -> String {
    let state = app.state::<AppState>();
    let s = state.settings_snapshot();
    let present = state.secrets.present_ids();
    let mut out = String::new();
    let _ = writeln!(out, "ZeroConflict Translator {} ({} {})", app.package_info().version, std::env::consts::OS, std::env::consts::ARCH);
    let _ = writeln!(out, "status: {}", status_text(&crate::health::status(app)));
    let _ = writeln!(
        out,
        "paused: {} | ui: {:?} | native: {} | target: {} | trigger: {:?} | auto-paste: {}",
        state.paused.load(Ordering::SeqCst),
        s.ui_lang,
        s.native_lang.code(),
        s.target_lang.code(),
        s.trigger_mode,
        s.auto_paste_enabled
    );
    let hk = state.hotkey_report.guard().clone();
    let _ = writeln!(
        out,
        "hotkeys: quick-input {} = {} | pause {} = {}",
        s.hotkey_quick_input,
        hk.quick_input.as_deref().unwrap_or("ok"),
        if s.hotkey_toggle_pause.is_empty() { "-" } else { &s.hotkey_toggle_pause },
        hk.toggle_pause.as_deref().unwrap_or("ok")
    );
    {
        let h = state.health.guard();
        let issues: Vec<&str> = h.issues().collect();
        let _ = writeln!(out, "issues: {}", if issues.is_empty() { "none".into() } else { issues.join(", ") });
        let _ = writeln!(
            out,
            "avg latency: {}",
            h.average_latency_ms().map_or_else(|| "n/a (fewer than 3 translations)".into(), |ms| format!("{ms} ms"))
        );
    }
    let _ = writeln!(out, "key store: {}", if present.is_ok() { "readable" } else { "unreadable" });
    let present = present.unwrap_or_default();
    for (i, c) in s.connections.iter().enumerate() {
        let has_key = present.contains(&c.id);
        let st = crate::health::connection_status(app, c, c.needs_key() && !has_key);
        let u = crate::usage::view(app, c);
        let used = if u.limit > 0 { format!("{}/{}", u.used, u.limit) } else { u.used.to_string() };
        let _ = writeln!(
            out,
            "#{} {} [{}] {} model={} key={} status={} today={}",
            i + 1,
            c.kind.id(),
            target(c),
            if c.enabled { "on" } else { "off" },
            if c.model.is_empty() { "-" } else { &c.model },
            if has_key { "yes" } else if c.needs_key() { "missing" } else { "optional" },
            status_text(&st),
            used
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoints_are_reduced_to_host_or_local() {
        let mut c = Connection::new("o", ProviderKind::OpenaiCompatible);
        c.endpoint = "https://openrouter.ai/api/v1".into();
        assert_eq!(target(&c), "openrouter.ai");
        c.endpoint = "http://localhost:20128/v1".into();
        assert_eq!(target(&c), "local");
        assert_eq!(target(&Connection::new("g", ProviderKind::Gemini)), "official");
        let s = HealthStatus::new(crate::core::health::Level::Warning, "connection_down", Some("My key name".into()));
        assert_eq!(status_text(&s), "connection_down", "user-typed names are left out");
        let s = HealthStatus::new(crate::core::health::Level::Warning, "rate_limited", Some("42".into()));
        assert_eq!(status_text(&s), "rate_limited (42)");
    }
}
