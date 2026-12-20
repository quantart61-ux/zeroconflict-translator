//! Stand-alone runner of the direct-typing helper (`crates/win-input`), with
//! the console log on. See README.md and CLAUDE.md rule 7.

#[cfg(windows)]
fn main() {
    std::process::exit(win_input::run(win_input::Options { parent: None, verbose: true, pipe: None, vni: std::env::args().any(|a| a == win_input::VNI_FLAG) }));
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Windows only.");
}