//! Try the fast tier from the command line, one sentence per argument:
//! `cargo run --example try -- "ddi rwngf ddi" "mauf thaaps"`
fn main() {
    for arg in std::env::args().skip(1) {
        let t = ime_core::translate::translate(&arg);
        let unknown = if t.unknown.is_empty() { String::new() } else { format!("   (unknown: {})", t.unknown.join(", ")) };
        let mark = if t.complete { '●' } else { '○' };
        println!("{mark} {arg:<36} | {:<32} | {}{unknown}", t.source, t.text);
    }
}