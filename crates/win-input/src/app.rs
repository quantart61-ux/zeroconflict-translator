//! The typing helper: hotkey, keyboard hook while a session runs, preview,
//! and sending the previewed sentence on Enter (see CLAUDE.md rule 7).
//!
//! Runs in its own process: the PoC binary, or the main app started with
//! `--direct-typing` when the user turns direct typing on. If this process
//! dies, Windows removes the hook, so the keyboard is never left captured.
//! Nothing is written to disk; the log never contains typed or sent text.
use crate::elevation;
use crate::hook::{self, WM_HOOK_DRAINED, WM_HOOK_EVENT};
use crate::keylogic::HookEvent;
use crate::output::{self, Mode};
use crate::preview::{self, Badge, Content};
use crate::refine::{self, WM_REFINED};
use crate::watchdog::{self, WM_WATCHDOG};
use ime_core::session::{Ai, ENTER_WAIT, Effect, Key, Refusal, Session, State, Status};
use ime_core::wire::{Caps, Request, Tier};
use std::sync::mpsc::Sender;
use crate::foreground::{self, WM_FOREGROUND};
use std::cell::RefCell;
use std::time::{Duration, Instant};
use zeroize::Zeroizing;
use windows::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HWND, LPARAM, LRESULT, WAIT_OBJECT_0, WPARAM};
use windows::Win32::System::Diagnostics::Debug::MessageBeep;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{CreateMutexW, OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject};
use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyboardLayout, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, RegisterHotKey};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetForegroundWindow, GetMessageW, GetWindowThreadProcessId, KillTimer,
    MB_ICONWARNING, MSG, PostQuitMessage, RegisterClassExW, SetTimer, TranslateMessage, WM_DESTROY, WM_HOTKEY, WM_PAINT, WM_TIMER,
    WNDCLASSEXW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::core::w;

const HK_TOGGLE: i32 = 1;
const HK_MODE1: i32 = 2;
const HK_MODE2: i32 = 3;
const HK_MODE3: i32 = 4;
const HK_QUIT: i32 = 5;
const TIMER_IDLE: usize = 1;
const TIMER_HIDE: usize = 2;
const TIMER_DRAIN: usize = 3;
/// Longest wait for the Enter key to be released before sending anyway.
const DRAIN_MS: u32 = 300;
/// Longest wait for Shift to be released after Shift+Enter.
const SHIFT_WAIT: Duration = Duration::from_secs(2);
const TIMER_PARENT: usize = 4;
const TIMER_REFINE: usize = 5;
/// Keeps the loop beating for the watchdog while the hook is installed.
const TIMER_BEAT: usize = 6;
/// Pause after the last key before asking the AI (design D4; 350 ms after the
/// 2026-12-21 review: long enough not to ask at every key, short enough that
/// the answer is usually there before Enter).
const REFINE_MS: u32 = 350;
/// "Live AI" on: the AI is asked after a shorter pause, and at every space.
const REFINE_LIVE_MS: u32 = 200;
/// Enter is waiting for the AI answer (`session::ENTER_WAIT`).
const TIMER_ENTER: usize = 7;
/// Pause before asking the machine translation (it answers in a few hundred
/// ms and costs characters, not calls): also asked at once at every space.
const TIMER_MT: usize = 8;
const MT_MS: u32 = 150;

/// How the helper was started.
#[derive(Debug, Clone, Default)]
pub struct Options {
    /// Quit when this process exits (the app that started the helper).
    pub parent: Option<u32>,
    /// Print the console log.
    pub verbose: bool,
    /// Local pipe the app reads for the AI tier (only when started by the app).
    pub pipe: Option<String>,
    /// Read keys as VNI instead of Telex.
    pub vni: bool,
}

/// Process exit codes, so the app can tell the user why the helper stopped.
pub mod exit {
    pub const OK: i32 = 0;
    pub const ALREADY_RUNNING: i32 = 2;
    pub const INIT_FAILED: i32 = 3;
    /// Ctrl+Shift+G is registered by another program.
    pub const HOTKEY_TAKEN: i32 = 4;
    /// The message loop stopped responding while the hook was installed;
    /// the watchdog ended the process so Windows gave the keyboard back.
    pub const WATCHDOG: i32 = 5;
}

struct App {
    session: Session,
    mode: Mode,
    target: HWND,
    hwnd: HWND,
    /// Frozen sentence waiting for the Enter release.
    pending: Option<Zeroizing<String>>,
    /// When the pending text was frozen (to bound the wait for Shift).
    pending_since: Option<Instant>,
    /// Link to the app for the AI tier; `None` when run alone (PoC).
    refine: Option<Sender<Request>>,
    /// The app answered that AI is turned off. Tried again next session.
    ai_off: bool,
    /// What the app can answer (warm-up reply of this session).
    caps: Caps,
}

/// Until the app says otherwise: the AI tier as before, no machine tier.
const DEFAULT_CAPS: Caps = Caps { ai: true, machine: false, live_ai: false };

/// The AI can be asked now.
fn ai_available(app: &App) -> bool {
    app.refine.is_some() && refine::connected() && !app.ai_off && app.caps.ai
}

/// A machine translation can be asked now.
fn mt_available(app: &App) -> bool {
    app.refine.is_some() && refine::connected() && app.caps.machine
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

fn with_app<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|a| a.borrow_mut().as_mut().map(f))
}

thread_local! {
    static VERBOSE: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

/// Console log (reasons and counts only, never typed or sent text). Silent
/// when started by the app, which has no console for it.
fn log(line: &str) {
    if VERBOSE.with(|v| v.get()) {
        println!("[win-input] {line}");
    }
}

fn hint(mode: Mode) -> String {
    format!("Enter: gửi  ·  Shift+Enter: gửi tiếng Việt  ·  Esc: huỷ  ·  Pause: thoát khẩn  ·  {}", mode.label())
}

fn render(app: &App) {
    // Let the hook know whether Enter will send, so it stops holding keys
    // back at that Enter (keylogic invariant 4).
    hook::set_enter_sends(!app.session.source().is_empty() && app.session.status() != Status::None);
    // The game profile in use, so the player knows which word list applies.
    let game = app.session.game().map(|g| format!("{}  ·  ", g.name)).unwrap_or_default();
    let content = if app.session.source().is_empty() {
        let example = match app.session.method() {
            ime_core::telex::Method::Vni => "Gõ VNI… (vd: d9i ru7ng2 → go jungle)",
            ime_core::telex::Method::Telex => "Gõ Telex hoặc không dấu… (vd: ddi rwngf → go jungle)",
        };
        Content { main: example.into(), status: String::new(), sub: format!("{game}{}", hint(app.mode)), badge: Badge::Empty }
    } else {
        let view = app.session.view();
        let status = app.session.status();
        let ai = ai_available(app) || mt_available(app);
        // The small line is cut at the right edge: what Enter does comes first.
        let shift = "Shift+Enter: gửi tiếng Việt".to_string();
        let mut parts: Vec<String> = match (status, app.session.refusal()) {
            (Status::Ai, _) => vec!["AI".into(), "Enter: gửi".into()],
            (Status::Local, _) => vec!["Dịch sẵn".into(), "Enter: gửi".into()],
            (Status::Machine, _) => vec!["Dịch máy".into(), "Enter: gửi".into()],
            (Status::None, _) if app.session.waiting_enter() => vec!["Đang dịch… sẽ gửi khi có bản dịch".into(), "Esc: huỷ".into()],
            (Status::None, Some(Refusal::Edited)) => vec!["Câu đã đổi: Enter lại để gửi".into(), shift],
            (Status::None, Some(Refusal::TimedOut)) => vec!["Chưa gửi: quá 3 giây chưa có bản dịch".into(), "Enter: thử lại".into(), shift],
            (Status::None, Some(Refusal::Failed)) => vec!["Chưa gửi: không dịch được".into(), shift],
            (Status::None, Some(Refusal::NoAi)) => vec!["Chưa gửi: chưa có kết nối để dịch cả câu".into(), "Thêm kết nối trong Cài đặt".into(), shift],
            (Status::None, None) if ai => vec!["Nghĩa từng từ: đang dịch cả câu".into(), "Enter: gửi khi có bản dịch".into()],
            (Status::None, None) => vec!["Nghĩa từng từ, chưa phải câu dịch".into(), shift],
        };
        match app.session.ai() {
            Ai::Waiting => parts.push("đang hỏi AI…".into()),
            Ai::Failed(why) if !why.is_empty() => parts.push(format!("AI chưa trả lời: {why}")),
            _ => {}
        }
        if let Ai::Failed(why) = app.session.mt()
            && !why.is_empty()
            && status != Status::Ai
        {
            parts.push(format!("dịch máy lỗi: {why}"));
        }
        if !view.unknown.is_empty() && !ai {
            parts.push(format!("chưa có trong từ điển: {}", view.unknown.join(", ")));
        }
        if app.session.notice() {
            parts.push("phím này không dùng khi đang gõ".into());
        }
        parts.push(format!("VI: {}", view.source));
        if let Some(g) = app.session.game() {
            parts.push(g.name.clone());
        }
        parts.push(format!("Esc: huỷ  ·  {}", app.mode.label()));
        let badge = match status {
            Status::Ai => Badge::Ai,
            Status::Local => Badge::Local,
            Status::Machine => Badge::Machine,
            Status::None => Badge::None,
        };
        let status = parts.remove(0);
        // Until there is a translation of the whole sentence, the big line
        // shows the words side by side, dimmed and marked ○, so the player
        // sees the meaning at once (user request 2026-12-23). Enter never
        // sends it; the Vietnamese stays on the small line.
        let main = view.text;
        Content { main: if main.trim().is_empty() { "…".into() } else { main }, status, sub: parts.join("   ·   "), badge }
    };
    preview::show(app.hwnd, app.target, content);
}

/// After every key: (re)start the pause timers of both tiers. At a space
/// (a word just ended) the machine translation is asked at once, and the AI
/// too when "live AI" is on.
fn schedule_refine(app: &mut App, key: Key) {
    if app.refine.is_none() || app.session.state() != State::Composing {
        return;
    }
    let live = app.caps.live_ai;
    unsafe {
        SetTimer(Some(app.hwnd), TIMER_REFINE, if live { REFINE_LIVE_MS } else { REFINE_MS }, None);
        SetTimer(Some(app.hwnd), TIMER_MT, MT_MS, None);
    }
    if key == Key::Char(' ') {
        ask_mt(app);
        if live {
            ask_refine(app);
        }
    }
}

/// Ask the machine translation for the sentence as it is now.
fn ask_mt(app: &mut App) {
    unsafe {
        let _ = KillTimer(Some(app.hwnd), TIMER_MT);
    }
    if !mt_available(app) {
        return;
    }
    let (Some(tx), Some((rev, text))) = (app.refine.as_ref(), app.session.mt_request()) else { return };
    let game = app.session.game().map(|g| g.id.clone());
    if tx.send(Request { session: app.session.id(), rev, text, game, tier: Tier::Machine }).is_ok() {
        app.session.mt_sent(rev);
    }
}

/// The player paused (or pressed Enter): ask the app's AI for the whole
/// sentence, unless it is one known phrase.
fn ask_refine(app: &mut App) {
    unsafe {
        let _ = KillTimer(Some(app.hwnd), TIMER_REFINE);
    }
    if !ai_available(app) {
        return;
    }
    let (Some(tx), Some((rev, text))) = (app.refine.as_ref(), app.session.refine_request()) else { return };
    let game = app.session.game().map(|g| g.id.clone());
    if tx.send(Request { session: app.session.id(), rev, text, game, tier: Tier::Ai }).is_ok() {
        app.session.refine_sent(rev);
        render(app);
    }
}

fn on_refined(app: &mut App, reply: ime_core::wire::Reply) {
    if reply.session != app.session.id() {
        return;
    }
    if reply.rev == ime_core::wire::WARM_UP {
        if let Some(caps) = reply.caps {
            app.caps = caps;
            app.session.set_ai_available(ai_available(app));
            app.session.set_mt_available(mt_available(app));
            log(&format!("app can answer: ai={} machine={} live_ai={}", caps.ai, caps.machine, caps.live_ai));
            if app.session.state() == State::Composing {
                // Typed before the answer came: ask now.
                ask_mt(app);
                render(app);
            }
        }
        return;
    }
    let result = match (reply.text, reply.error) {
        (Some(text), _) => Some(Ok(text)),
        (None, Some(why)) => Some(Err(why)),
        (None, None) if reply.tier == Tier::Ai => {
            // AI is turned off in the app: Enter refuses at once from now on.
            app.ai_off = true;
            app.session.set_ai_available(false);
            None
        }
        (None, None) => {
            app.caps.machine = false;
            None
        }
    };
    let changed = match reply.tier {
        Tier::Ai => app.session.refine_done(reply.rev, result),
        Tier::Machine => app.session.mt_done(reply.rev, result),
    };
    if changed {
        log(&format!("session {} {:?} answer for revision {}", reply.session, reply.tier, reply.rev));
    }
    if !resolve_enter(app) && changed {
        render(app);
    }
}

/// A pending Enter got its answer, an error or its deadline: send or say
/// why not. Returns true when it handled the preview.
fn resolve_enter(app: &mut App) -> bool {
    match app.session.resolve_enter(Instant::now()) {
        Effect::Commit(text) => {
            unsafe {
                let _ = KillTimer(Some(app.hwnd), TIMER_ENTER);
            }
            log(&format!("session {} sending the AI sentence after Enter", app.session.id()));
            begin_commit(app, text);
            true
        }
        Effect::Render => {
            unsafe {
                let _ = KillTimer(Some(app.hwnd), TIMER_ENTER);
            }
            log(&format!("session {} Enter not sent: {:?}", app.session.id(), app.session.refusal()));
            render(app);
            true
        }
        _ => false,
    }
}

/// Stop everything that captures input, then forget the session.
fn end_session(app: &mut App, reason: &str) {
    let was_hooked = hook::is_installed();
    hook::uninstall();
    foreground::uninstall();
    unsafe {
        let _ = KillTimer(Some(app.hwnd), TIMER_BEAT);
        let _ = KillTimer(Some(app.hwnd), TIMER_IDLE);
        let _ = KillTimer(Some(app.hwnd), TIMER_DRAIN);
        let _ = KillTimer(Some(app.hwnd), TIMER_REFINE);
        let _ = KillTimer(Some(app.hwnd), TIMER_MT);
        let _ = KillTimer(Some(app.hwnd), TIMER_ENTER);
    }
    app.pending = None;
    let was_active = app.session.cancel();
    if was_hooked || was_active {
        log(&format!("session {} ended: {reason}", app.session.id()));
    }
    preview::hide(app.hwnd);
}

fn start_session(app: &mut App) {
    let target = unsafe { GetForegroundWindow() };
    if target.is_invalid() || target == app.hwnd {
        log("no foreground window, not starting");
        return;
    }
    if foreground::exclusive_fullscreen() {
        // A layered window cannot show over a true exclusive-fullscreen
        // game, and typing blind is worse than not starting: say so.
        log("not starting: exclusive fullscreen (switch the game to borderless)");
        unsafe {
            let _ = MessageBeep(MB_ICONWARNING);
        }
        return;
    }
    if elevation::input_blocked(target) {
        // Windows would drop every key we send to this window, and hold
        // nothing back: say so instead of letting the player type blind.
        log("not starting: the window runs as administrator (Windows drops our keys)");
        preview::show(
            app.hwnd,
            target,
            Content {
                main: "Cửa sổ này chạy quyền quản trị (admin)".into(),
                status: "Gõ thẳng không gõ vào được".into(),
                sub: "Không giữ phím nào  ·  Chạy game không cần admin, hoặc dịch bằng thanh nhập nhanh rồi tự dán (Ctrl+V)".into(),
                badge: Badge::None,
            },
        );
        unsafe {
            SetTimer(Some(app.hwnd), TIMER_HIDE, 5000, None);
        }
        return;
    }
    app.target = target;
    app.ai_off = false;
    // Until this session's warm-up reply says what the app can answer.
    app.caps = DEFAULT_CAPS;
    // Pick the game's word list from the window's exe name / title (names
    // only: the game's process is never opened).
    let game = window_identity::of_window(target.0 as isize).and_then(|id| ime_core::games::find(&id.exe, &id.title));
    if !app.session.start_for(Instant::now(), game) {
        return;
    }
    log(&format!("game profile: {}", game.map_or("none", |g| g.id.as_str())));
    // Let the app open its connection to the AI now, not at the first sentence.
    if ai_available(app)
        && let Some(tx) = app.refine.as_ref()
    {
        let _ = tx.send(Request { session: app.session.id(), rev: ime_core::wire::WARM_UP, text: String::new(), game: None, tier: Tier::Ai });
    }
    // Read characters with the target window's own keyboard layout.
    let layout = unsafe { GetKeyboardLayout(GetWindowThreadProcessId(target, None)) };
    watchdog::beat();
    unsafe {
        SetTimer(Some(app.hwnd), TIMER_BEAT, watchdog::BEAT_MS, None);
    }
    if !hook::install(app.hwnd, layout) {
        log("keyboard hook could not be installed");
        app.session.cancel();
        return;
    }
    if !foreground::install(app.hwnd) {
        log("foreground watcher could not be installed");
        end_session(app, "error");
        return;
    }
    unsafe {
        SetTimer(Some(app.hwnd), TIMER_IDLE, 1000, None);
    }
    log(&format!("session {} started ({})", app.session.id(), app.mode.label()));
    render(app);
}

/// Enter froze `text`. From here the hook captures nothing new, but the
/// Enter release may still be on its way: wait for it (at most DRAIN_MS) so
/// the game never gets a release without a press, then send.
fn begin_commit(app: &mut App, text: String) {
    hook::stop_capturing();
    preview::hide(app.hwnd);
    app.pending = Some(Zeroizing::new(text));
    app.pending_since = Some(Instant::now());
    if hook::pending_keyups() {
        unsafe {
            SetTimer(Some(app.hwnd), TIMER_DRAIN, DRAIN_MS, None);
        }
    } else {
        send_pending(app);
    }
}

fn send_pending(app: &mut App) {
    unsafe {
        let _ = KillTimer(Some(app.hwnd), TIMER_DRAIN);
    }
    // Shift+Enter: Shift may still be down. Sent now, our Enter would reach
    // the game as Shift+Enter (a new line in many chats, not "send"). Wait
    // for the release; if it never comes, send nothing rather than the wrong key.
    if app.pending.is_some() && hook::shift_down() {
        let waited = app.pending_since.map_or(Duration::ZERO, |t| t.elapsed());
        if waited < SHIFT_WAIT {
            unsafe {
                SetTimer(Some(app.hwnd), TIMER_DRAIN, 30, None);
            }
        } else {
            // Send nothing rather than the wrong key, and say so.
            end_session(app, "not sent: shift_held");
            preview::show(
                app.hwnd,
                app.target,
                Content { main: "Chưa gửi".into(), status: "Shift vẫn đang giữ sau Shift+Enter".into(), sub: "Thả Shift rồi gõ lại câu".into(), badge: Badge::None },
            );
            unsafe {
                SetTimer(Some(app.hwnd), TIMER_HIDE, 4000, None);
            }
        }
        return;
    }
    if let Some(text) = app.pending.take() {
        commit(app, text);
    }
}

fn commit(app: &mut App, text: Zeroizing<String>) {
    // Give the keyboard back first: nothing of ours sees the output.
    hook::uninstall();
    foreground::uninstall();
    unsafe {
        let _ = KillTimer(Some(app.hwnd), TIMER_BEAT);
        let _ = KillTimer(Some(app.hwnd), TIMER_IDLE);
        let _ = KillTimer(Some(app.hwnd), TIMER_REFINE);
        let _ = KillTimer(Some(app.hwnd), TIMER_MT);
        let _ = KillTimer(Some(app.hwnd), TIMER_ENTER);
    }
    preview::hide(app.hwnd);
    let id = app.session.id();
    log(&format!("session {id} committing revision {}", app.session.revision()));
    if unsafe { GetForegroundWindow() } != app.target {
        app.session.finish_commit();
        log(&format!("session {id} not sent: focus_changed"));
        return;
    }
    let outcome = output::send(app.mode, text.as_str(), app.target);
    app.session.finish_commit();
    log(&format!(
        "session {id} commit mode={:?} units={} ok={} detail={}",
        app.mode, outcome.units, outcome.ok, outcome.detail
    ));
    if !outcome.ok {
        // Say why, so the player checks the chat box instead of guessing.
        preview::show(
            app.hwnd,
            app.target,
            Content { main: "Chưa gửi xong".into(), status: send_failure(outcome.detail).into(), sub: "Kiểm tra ô chat trước khi tự gửi".into(), badge: Badge::None },
        );
        unsafe {
            SetTimer(Some(app.hwnd), TIMER_HIDE, 4000, None);
        }
    }
}

/// What a failed send means for the player (detail codes from `output`).
fn send_failure(detail: &str) -> &'static str {
    match detail {
        "clipboard_changed_before_enter" => "Clipboard vừa bị chương trình khác ghi nên không nhấn Enter",
        "clipboard_holds_non_text" => "Clipboard đang chứa ảnh hoặc tệp: đổi cách xuất (Ctrl+Shift+1)",
        "clipboard_busy" => "Clipboard đang bị chương trình khác giữ",
        _ => "Windows không nhận phím gửi tới cửa sổ này",
    }
}

fn on_hook_events(app: &mut App) {
    let ai = ai_available(app);
    app.session.set_ai_available(ai);
    let mt = mt_available(app);
    app.session.set_mt_available(mt);
    while let Some(ev) = hook::next_event() {
        match ev {
            HookEvent::Panic => return end_session(app, "panic"),
            HookEvent::SystemKey => return end_session(app, "system_key"),
            HookEvent::Key(k) => match app.session.on_key(k, Instant::now()) {
                Effect::None => {}
                Effect::Render => {
                    if matches!(k, Key::Enter | Key::EnterOriginal) {
                        // Refused: the hook may have stopped at this Enter
                        // on a stale view. Hold keys back again.
                        hook::resume_capturing();
                    }
                    if k == Key::Enter && app.session.waiting_enter() {
                        // Ask now, not after the pause, and wait at most ENTER_WAIT.
                        ask_mt(app);
                        ask_refine(app);
                        unsafe {
                            SetTimer(Some(app.hwnd), TIMER_ENTER, ENTER_WAIT.as_millis() as u32 + 20, None);
                        }
                        render(app);
                    } else {
                        render(app);
                        schedule_refine(app, k);
                    }
                }
                Effect::Cancel => return end_session(app, "escape_or_empty"),
                Effect::Commit(text) => return begin_commit(app, text),
            },
        }
    }
}

fn set_mode(app: &mut App, mode: Mode) {
    app.mode = mode;
    log(&format!("output mode: {}", mode.label()));
    if app.session.state() == State::Off {
        let anchor = unsafe { GetForegroundWindow() };
        preview::show(
            app.hwnd,
            anchor,
            Content { main: format!("Cách xuất: {}", mode.label()), status: String::new(), sub: "Ctrl+Shift+G để bắt đầu gõ".into(), badge: Badge::Empty },
        );
        unsafe {
            SetTimer(Some(app.hwnd), TIMER_HIDE, 1500, None);
        }
    } else {
        render(app);
    }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            preview::paint(hwnd);
            LRESULT(0)
        }
        WM_HOOK_EVENT => {
            with_app(|app| {
                if hook::take_overflow() {
                    end_session(app, "queue_full");
                } else {
                    on_hook_events(app);
                }
            });
            LRESULT(0)
        }
        WM_WATCHDOG => {
            with_app(|app| end_session(app, "watchdog_stall"));
            watchdog::stall_handled();
            LRESULT(0)
        }
        WM_HOOK_DRAINED => {
            with_app(send_pending);
            LRESULT(0)
        }
        WM_REFINED => {
            // SAFETY: WM_REFINED is only posted by `refine`, with a boxed Reply.
            let reply = unsafe { refine::take(lparam) };
            with_app(|app| on_refined(app, reply));
            LRESULT(0)
        }
        WM_FOREGROUND => {
            let fg = HWND(lparam.0 as *mut _);
            with_app(|app| {
                if app.session.state() != State::Off && fg != app.target && fg != app.hwnd {
                    end_session(app, "focus_changed");
                }
            });
            LRESULT(0)
        }
        WM_TIMER => {
            if wparam.0 == TIMER_PARENT && parent_gone() {
                log("parent exited, quitting");
                with_app(|app| end_session(app, "parent_exited"));
                unsafe {
                    let _ = DestroyWindow(hwnd);
                }
                return LRESULT(0);
            }
            with_app(|app| match wparam.0 {
                TIMER_DRAIN => send_pending(app),
                TIMER_REFINE => ask_refine(app),
                TIMER_MT => {
                    ask_mt(app);
                    render(app);
                }
                TIMER_ENTER => {
                    unsafe {
                        let _ = KillTimer(Some(app.hwnd), TIMER_ENTER);
                    }
                    resolve_enter(app);
                }
                TIMER_IDLE if app.session.idle_expired(Instant::now()) => end_session(app, "idle"),
                TIMER_IDLE if !hook::is_installed() && app.session.state() == State::Composing => {
                    end_session(app, "hook_lost")
                }
                TIMER_HIDE => {
                    unsafe {
                        let _ = KillTimer(Some(app.hwnd), TIMER_HIDE);
                    }
                    if app.session.state() == State::Off {
                        preview::hide(app.hwnd);
                    }
                }
                _ => {}
            });
            LRESULT(0)
        }
        WM_HOTKEY => {
            let quit = with_app(|app| match wparam.0 as i32 {
                HK_TOGGLE => {
                    if app.session.state() == State::Off {
                        start_session(app);
                    } else {
                        end_session(app, "toggled_off");
                    }
                    false
                }
                HK_MODE1 => {
                    set_mode(app, Mode::Unicode);
                    false
                }
                HK_MODE2 => {
                    set_mode(app, Mode::Clipboard);
                    false
                }
                HK_MODE3 => {
                    set_mode(app, Mode::WmChar);
                    false
                }
                HK_QUIT => {
                    end_session(app, "quit");
                    true
                }
                _ => false,
            })
            .unwrap_or(false);
            if quit {
                unsafe {
                    let _ = DestroyWindow(hwnd);
                }
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            hook::uninstall();
            foreground::uninstall();
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

thread_local! {
    static PARENT: std::cell::Cell<Option<HANDLE>> = const { std::cell::Cell::new(None) };
}

fn parent_gone() -> bool {
    PARENT.with(|p| p.get()).is_some_and(|h| unsafe { WaitForSingleObject(h, 0) } == WAIT_OBJECT_0)
}

/// Run the helper until Ctrl+Shift+Q, the parent exiting, or an error.
/// Returns a process exit code (see `exit`).
pub fn run(opts: Options) -> i32 {
    VERBOSE.with(|v| v.set(opts.verbose));
    unsafe {
        let _mutex = CreateMutexW(None, false, w!("Local\\ZeroConflictWinInput"));
        if GetLastError() == ERROR_ALREADY_EXISTS {
            log("already running");
            return exit::ALREADY_RUNNING;
        }
        if let Some(pid) = opts.parent {
            match OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
                Ok(h) => PARENT.with(|p| p.set(Some(h))),
                Err(_) => return exit::INIT_FAILED,
            }
        }
        // Per-monitor DPI aware: the preview is sized and placed in real
        // pixels on every monitor instead of being bitmap-stretched.
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let Ok(hinstance) = GetModuleHandleW(None) else {
            return exit::INIT_FAILED;
        };
        let class = w!("ZeroConflictWinInputPreview");
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinstance.into(),
            lpszClassName: class,
            ..Default::default()
        };
        RegisterClassExW(&wc);
        let Ok(hwnd) = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            class,
            w!("ZeroConflict direct typing"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(hinstance.into()),
            None,
        ) else {
            return exit::INIT_FAILED;
        };
        preview::init(hwnd);
        watchdog::start(hwnd, hook::is_installed, hook::force_unhook, exit::WATCHDOG);
        ime_core::lexicon::warm();
        ime_core::games::warm();
        APP.with(|a| {
            let mut session = Session::new();
        if opts.vni {
            session.set_method(ime_core::telex::Method::Vni);
        }
        *a.borrow_mut() = Some(App { session, mode: Mode::Unicode, target: HWND::default(), hwnd, pending: None, pending_since: None, refine: None, ai_off: false, caps: DEFAULT_CAPS })
        });
        // AI tier: only when the app started us and gave a pipe name.
        if let (Some(name), Some(pid)) = (opts.pipe.clone(), opts.parent) {
            let tx = refine::start(name, pid, hwnd);
            with_app(|app| app.refine = Some(tx));
        }

        // Ctrl+Shift, not Ctrl+Alt: Ctrl+Alt is AltGr on German, Polish... layouts.
        let mods = MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT;
        let keys = [
            (HK_TOGGLE, u32::from(b'G'), "Ctrl+Shift+G"),
            (HK_MODE1, u32::from(b'1'), "Ctrl+Shift+1"),
            (HK_MODE2, u32::from(b'2'), "Ctrl+Shift+2"),
            (HK_MODE3, u32::from(b'3'), "Ctrl+Shift+3"),
            (HK_QUIT, u32::from(b'Q'), "Ctrl+Shift+Q"),
        ];
        for (id, vk, name) in keys {
            if RegisterHotKey(Some(hwnd), id, mods, vk).is_err() {
                log(&format!("hotkey {name} is taken by another app"));
                if id == HK_TOGGLE {
                    let _ = DestroyWindow(hwnd);
                    return exit::HOTKEY_TAKEN;
                }
            }
        }
        if opts.parent.is_some() {
            SetTimer(Some(hwnd), TIMER_PARENT, 1000, None);
        }
        log("ready. Ctrl+Shift+G: start typing in the front window. Ctrl+Shift+1/2/3: output mode. Ctrl+Shift+Q: quit.");
        log(if opts.vni { "type VNI: the preview shows English, Enter sends it." } else { "type Telex or without diacritics: the preview shows English, Enter sends it." });
        log("fixed samples for output tests: ;vi ;ko ;zh ;zhx ;long");

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
            watchdog::beat();
        }
        hook::uninstall();
        foreground::uninstall();
        if let Some(h) = PARENT.with(|p| p.take()) {
            let _ = CloseHandle(h);
        }
        exit::OK
    }
}