//! The project's security rules (CLAUDE.md, SPEC.md) written as tests over the
//! source tree and the Tauri config, so breaking one fails `cargo test`
//! instead of waiting for a reviewer to notice.

use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

fn manifest_dir() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn repo_root() -> PathBuf {
    manifest_dir().parent().unwrap().to_path_buf()
}

fn read(p: impl AsRef<Path>) -> String {
    std::fs::read_to_string(p.as_ref()).unwrap_or_else(|e| panic!("read {}: {e}", p.as_ref().display()))
}

fn json(p: impl AsRef<Path>) -> Value {
    serde_json::from_str(&read(p)).unwrap()
}

/// Every file under `dir` with one of `exts`, skipping build output.
fn files(dir: &Path, exts: &[&str]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else { return out };
    for e in rd.flatten() {
        let p = e.path();
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if p.is_dir() {
            if !matches!(name, "target" | "node_modules" | "dist" | "gen" | ".git" | "review-bundle") {
                out.extend(files(&p, exts));
            }
        } else if p.extension().and_then(|x| x.to_str()).is_some_and(|x| exts.contains(&x)) {
            out.push(p);
        }
    }
    out
}

fn capabilities() -> Vec<Value> {
    files(&manifest_dir().join("capabilities"), &["json"]).into_iter().map(json).collect()
}

// ---------------------------------------------------------------- CSP

/// Strict CSP: scripts only from the app itself, no eval, no inline script or
/// style in the shipped build, no network except Tauri IPC, no plugins/frames.
#[test]
fn production_csp_is_strict() {
    let conf = json(manifest_dir().join("tauri.conf.json"));
    let sec = &conf["app"]["security"];
    assert_eq!(sec["freezePrototype"], true);
    assert_eq!(sec["dangerousDisableAssetCspModification"], false);
    assert_eq!(conf["app"]["withGlobalTauri"], false, "the Tauri API must not be a global for any script");
    let csp = sec["csp"].as_object().expect("csp object");
    let get = |k: &str| csp.get(k).and_then(Value::as_str).unwrap_or_else(|| panic!("csp {k} missing"));
    assert_eq!(get("default-src"), "'self'");
    assert_eq!(get("script-src"), "'self'");
    assert_eq!(get("style-src"), "'self'");
    assert_eq!(get("connect-src"), "ipc: http://ipc.localhost");
    for k in ["object-src", "frame-src", "worker-src", "base-uri", "form-action"] {
        assert_eq!(get(k), "'none'", "{k}");
    }
    for (k, v) in csp {
        let v = v.as_str().unwrap();
        for bad in ["unsafe-eval", "unsafe-inline", "wasm-unsafe-eval", "https:", "http:*", "*", "blob:"] {
            assert!(!v.split_whitespace().any(|t| t.trim_matches('\'') == bad.trim_matches('\'')), "csp {k} allows {bad}");
        }
    }
}

// ------------------------------------------------------- capabilities

/// The commands the app declares (build.rs), registers (lib.rs) and defines
/// (commands.rs) are the same set: nothing callable is left undeclared.
#[test]
fn commands_are_declared_registered_and_defined_once() {
    let build = read(manifest_dir().join("build.rs"));
    let declared: BTreeSet<String> = build
        .lines()
        .filter_map(|l| l.trim().strip_prefix('"').and_then(|l| l.strip_suffix("\",")))
        .map(str::to_string)
        .collect();
    let lib = read(manifest_dir().join("src/lib.rs"));
    let registered: BTreeSet<String> = lib
        .lines()
        .filter_map(|l| l.trim().strip_prefix("commands::").and_then(|l| l.strip_suffix(',')))
        .map(str::to_string)
        .collect();
    let defined: BTreeSet<String> = command_bodies().into_keys().collect();
    assert!(!declared.is_empty());
    assert_eq!(declared, registered, "build.rs vs lib.rs");
    assert_eq!(declared, defined, "build.rs vs commands.rs");
}

/// `name -> body` for every `#[tauri::command]` in commands.rs.
fn command_bodies() -> BTreeMap<String, String> {
    let src = read(manifest_dir().join("src/commands.rs"));
    let mut out = BTreeMap::new();
    for chunk in src.split("#[tauri::command]").skip(1) {
        let sig = chunk.split_once("fn ").expect("fn after attribute").1;
        let name = sig.split(['(', '<']).next().unwrap().trim().to_string();
        out.insert(name, chunk.to_string());
    }
    out
}

/// Window label each command checks with `ensure(&window, LABEL)`.
fn guarded_label(body: &str) -> Option<&'static str> {
    let after = body.split_once("ensure(&window, ")?.1;
    let constant = after.split(')').next()?.trim();
    Some(match constant {
        "TOAST" => "toast",
        "QUICK_INPUT" => "quick-input",
        "SETTINGS" => "settings",
        "crate::region::REGION" | "REGION" => "region",
        other => panic!("unknown window constant {other}"),
    })
}

/// Least privilege, enforced twice: every command is granted to exactly one
/// window's capability, and the command itself refuses any other window.
#[test]
fn every_command_is_granted_to_one_window_and_checks_it() {
    let mut granted: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for cap in capabilities() {
        let windows: Vec<&str> = cap["windows"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
        assert_eq!(windows.len(), 1, "capability {} must target one window", cap["identifier"]);
        assert_eq!(cap["identifier"], windows[0], "capability id should be its window label");
        for p in cap["permissions"].as_array().unwrap() {
            let p = p.as_str().expect("permission ids only, no scoped objects");
            if let Some(cmd) = p.strip_prefix("allow-") {
                granted.entry(cmd.replace('-', "_")).or_default().push(windows[0].to_string());
            }
        }
    }
    for (name, body) in command_bodies() {
        let label = guarded_label(&body).unwrap_or_else(|| panic!("command {name} has no ensure(&window, ..) guard"));
        let to = granted.get(&name).unwrap_or_else(|| panic!("command {name} is granted to no window"));
        assert_eq!(to, &vec![label.to_string()], "command {name}: capability and guard disagree");
    }
    for name in granted.keys() {
        assert!(command_bodies().contains_key(name), "capability grants unknown command {name}");
    }
}

/// Windows may only use event listening from Tauri core; no filesystem,
/// shell, http, opener or window-control permissions.
#[test]
fn capabilities_grant_nothing_but_events_and_own_commands() {
    for cap in capabilities() {
        for p in cap["permissions"].as_array().unwrap() {
            let p = p.as_str().unwrap();
            let ok = p.starts_with("allow-") || matches!(p, "core:event:allow-listen" | "core:event:allow-unlisten");
            assert!(ok, "capability {} grants {p}", cap["identifier"]);
        }
    }
}

/// The toast is read-only: it may report idle/layout and nothing else.
#[test]
fn toast_permissions_are_exactly_read_only() {
    let toast = capabilities().into_iter().find(|c| c["identifier"] == "toast").unwrap();
    let got: BTreeSet<&str> = toast["permissions"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    let want: BTreeSet<&str> =
        ["core:event:allow-listen", "core:event:allow-unlisten", "allow-toast-idle", "allow-toast-layout"].into();
    assert_eq!(got, want);
}

// ------------------------------------------------------------ frontend

/// Dynamic text is rendered only as React text nodes: no raw HTML sinks and
/// no string evaluation anywhere in the frontend.
#[test]
fn frontend_never_renders_html_or_evaluates_strings() {
    let sinks = [
        "dangerouslySetInnerHTML",
        ".innerHTML",
        ".outerHTML",
        "insertAdjacentHTML",
        "document.write",
        "eval(",
        "new Function",
        "setTimeout(\"",
        "setInterval(\"",
        "createContextualFragment",
        "srcdoc",
    ];
    let src = files(&repo_root().join("src"), &["ts", "tsx", "js", "jsx"]);
    assert!(src.len() > 10, "frontend sources not found");
    for f in src {
        if f.to_string_lossy().contains(".test.") {
            continue;
        }
        let text = read(&f);
        for s in sinks {
            assert!(!text.contains(s), "{} uses {s}", f.display());
        }
    }
}

/// No script or style is loaded from the network by any page.
#[test]
fn html_pages_load_nothing_remote() {
    for f in files(&repo_root(), &["html"]) {
        if f.to_string_lossy().contains("tools") || f.to_string_lossy().contains("poc") {
            continue;
        }
        let text = read(&f).to_lowercase();
        assert!(!text.contains("src=\"http"), "{} loads a remote script", f.display());
        assert!(!text.contains("href=\"http"), "{} loads a remote resource", f.display());
        assert!(!text.contains("<script>"), "{} has an inline script (blocked by CSP anyway)", f.display());
    }
}

// --------------------------------------------------------------- secrets

/// No real-looking provider key is committed anywhere in source, config or docs.
#[test]
fn no_real_api_keys_in_the_repository() {
    let re = regex::Regex::new(concat!(
        r"AIza[0-9A-Za-z_\-]{35}",                 // Google API key
        r"|AQ\.[0-9A-Za-z_\-]{30,}",               // Google AI Studio token
        r"|sk-(?:proj-|ant-)?[A-Za-z0-9]{40,}",    // OpenAI / Anthropic
        r"|gh[pousr]_[A-Za-z0-9]{36}",             // GitHub
        r"|[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}:fx" // DeepL free
    ))
    .unwrap();
    let mut scanned = 0;
    for f in files(&repo_root(), &["rs", "ts", "tsx", "json", "md", "toml", "ps1", "html", "yml", "txt"]) {
        let path = f.to_string_lossy();
        if path.contains("package-lock") || path.contains("Cargo.lock") {
            continue;
        }
        let text = read(&f);
        scanned += 1;
        // Test fixtures use obvious dummy keys (digits or letters in sequence).
        let dummy = |k: &str| ["1234567890", "0123456789", "abcdefghij", "ABCDEFGHIJ"].iter().any(|d| k.contains(d));
        if let Some(m) = re.find_iter(&text).find(|m| !dummy(m.as_str())) {
            panic!("{} contains what looks like a real key ({}...)", f.display(), &m.as_str()[..6]);
        }
    }
    assert!(scanned > 100, "scanned only {scanned} files");
}

// ---------------------------------------------------------------- disk

/// Only the settings/usage store, the DPAPI key store and the helper's pipe
/// touch the file system: translated or copied text has no path to disk.
#[test]
fn only_known_modules_write_to_disk() {
    let allowed = ["storage.rs", "secret_store.rs", "refine_link.rs", "policy_tests.rs"];
    let writes = ["fs::write", "File::create", "OpenOptions", "fs::rename", "fs::copy", "create_dir"];
    for root in [manifest_dir().join("src"), repo_root().join("crates")] {
        for f in files(&root, &["rs"]) {
            let name = f.file_name().unwrap().to_str().unwrap();
            if allowed.contains(&name) {
                continue;
            }
            // Test modules may write temp files.
            let text = read(&f);
            let code = text.split("#[cfg(test)]").next().unwrap();
            for w in writes {
                assert!(!code.contains(w), "{} writes to disk with {w}", f.display());
            }
        }
    }
}

/// The error log takes only a code and a provider name, and never runs in the
/// shipped build.
#[test]
fn error_log_cannot_carry_text() {
    let src = read(manifest_dir().join("src/app_state.rs"));
    assert!(src.contains("pub fn log_error(code: &str, provider: &str)"));
    let body = src.split("pub fn log_error").nth(1).unwrap();
    let body = &body[..body.find("\n}").unwrap()];
    assert!(body.contains("#[cfg(debug_assertions)]") && body.contains("#[cfg(not(debug_assertions))]"));
}

// ------------------------------------------------------------- process

/// The app never asks for administrator rights.
#[test]
fn never_requests_elevation() {
    for f in files(&repo_root(), &["manifest", "xml", "rc", "json", "toml"]) {
        let text = read(&f);
        for bad in ["requireAdministrator", "highestAvailable", "uiAccess=\"true\""] {
            assert!(!text.contains(bad), "{} contains {bad}", f.display());
        }
    }
}

/// Simulated paste (SendInput) is opt-in: the default settings keep it off,
/// as they keep direct typing off.
#[test]
fn risky_features_are_off_by_default() {
    let s = crate::core::settings::Settings::default();
    let v = serde_json::to_value(&s).unwrap();
    for key in ["auto_paste_enabled", "direct_typing"] {
        assert_eq!(v.get(key), Some(&Value::Bool(false)), "{key} must default to false");
    }
}

// ------------------------------------------------------------ IPC contract

/// `ipc.ts`: wrapper name -> (command, argument keys as sent).
fn ipc_wrappers() -> BTreeMap<String, (String, BTreeSet<String>)> {
    let src = read(repo_root().join("src/lib/ipc.ts"));
    let re = regex::Regex::new(r#"(?s)(\w+):\s*\([^)]*\)\s*=>\s*invoke<[^>]*(?:<[^>]*>)?[^>]*>\(\s*"(\w+)"\s*(?:,\s*\{([^}]*)\})?\s*\)"#).unwrap();
    let mut out = BTreeMap::new();
    for c in re.captures_iter(&src) {
        let keys = c.get(3).map_or(String::new(), |m| m.as_str().to_string());
        let keys = keys.split(',').map(|k| k.trim().split(':').next().unwrap().trim().to_string()).filter(|k| !k.is_empty()).collect();
        out.insert(c[1].to_string(), (c[2].to_string(), keys));
    }
    out
}

/// Parameters of a Rust command that come from the page (not injected by Tauri).
fn command_params(body: &str) -> BTreeSet<String> {
    let sig = body.split_once("fn ").unwrap().1;
    let open = sig.find('(').unwrap();
    let mut depth = 0;
    let mut end = open;
    for (i, c) in sig[open..].char_indices() {
        match c {
            '(' | '<' => depth += 1,
            ')' | '>' => {
                depth -= 1;
                if depth == 0 && c == ')' {
                    end = open + i;
                    break;
                }
            }
            _ => {}
        }
    }
    let params = &sig[open + 1..end];
    let mut out = BTreeSet::new();
    let mut depth = 0;
    let mut cur = String::new();
    for c in params.chars().chain([',']) {
        match c {
            '<' | '(' => depth += 1,
            '>' | ')' => depth -= 1,
            ',' if depth == 0 => {
                if let Some((name, ty)) = cur.split_once(':') {
                    let injected = ["AppHandle", "WebviewWindow", "State<", "Window"].iter().any(|t| ty.contains(t));
                    if !injected {
                        out.insert(name.trim().to_string());
                    }
                }
                cur.clear();
                continue;
            }
            _ => {}
        }
        cur.push(c);
    }
    out
}

fn snake(camel: &str) -> String {
    let mut s = String::new();
    for c in camel.chars() {
        if c.is_ascii_uppercase() {
            s.push('_');
            s.push(c.to_ascii_lowercase());
        } else {
            s.push(c);
        }
    }
    s
}

/// Every frontend wrapper calls a real command with exactly the argument
/// names that command takes (Tauri maps camelCase to snake_case). A wrong
/// name fails only at run time, in the window, with no visible error.
#[test]
fn frontend_calls_match_backend_signatures() {
    let wrappers = ipc_wrappers();
    let bodies = command_bodies();
    assert_eq!(wrappers.len(), bodies.len(), "one wrapper per command: {:?}", wrappers.keys());
    for (wrapper, (cmd, keys)) in &wrappers {
        let body = bodies.get(cmd).unwrap_or_else(|| panic!("ipc.{wrapper} calls unknown command {cmd}"));
        let sent: BTreeSet<String> = keys.iter().map(|k| snake(k)).collect();
        assert_eq!(sent, command_params(body), "ipc.{wrapper} -> {cmd}: argument names differ");
    }
}

/// Each window's code only calls commands its own capability grants, so a
/// call can never be silently refused at run time (the region picker bug).
#[test]
fn each_window_only_calls_what_it_is_granted() {
    let wrappers = ipc_wrappers();
    let mut granted: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for cap in capabilities() {
        let label = cap["windows"][0].as_str().unwrap().to_string();
        for p in cap["permissions"].as_array().unwrap() {
            if let Some(cmd) = p.as_str().unwrap().strip_prefix("allow-") {
                granted.entry(label.clone()).or_default().insert(cmd.replace('-', "_"));
            }
        }
    }
    let call = regex::Regex::new(r"\bipc\s*\.\s*(\w+)\s*\(").unwrap();
    let mut seen = 0;
    for dir in ["toast", "quick-input", "region", "settings"] {
        for f in files(&repo_root().join("src/windows").join(dir), &["ts", "tsx"]) {
            if f.to_string_lossy().contains(".test.") {
                continue;
            }
            for c in call.captures_iter(&read(&f)) {
                let (cmd, _) = wrappers.get(&c[1]).unwrap_or_else(|| panic!("{} calls unknown ipc.{}", f.display(), &c[1]));
                assert!(
                    granted.get(dir).is_some_and(|g| g.contains(cmd)),
                    "{} (window {dir}) calls {cmd}, which its capability does not grant",
                    f.display()
                );
                seen += 1;
            }
        }
    }
    assert!(seen > 20, "found only {seen} calls");
    // Shared code must not call the backend: it would run in every window.
    for f in files(&repo_root().join("src/components"), &["ts", "tsx"]) {
        assert!(!call.is_match(&read(&f)), "{} calls the backend from shared code", f.display());
    }
}
