use serenityos_kernel::*;
use std::path::Path;
use std::process::Command;

fn main() {
    let uname_out = Command::new("uname")
        .arg("-a")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default();
    if let Some(u) = parse_uname(&uname_out) {
        println!(
            "kernel: {} {} on {} ({})",
            u.sysname, u.release, u.nodename, u.machine
        );
        println!("version: {}", u.version);
    }
    let rows = audit(Path::new("/"));
    println!("syscall ABI coverage ({} required):", REQUIRED.len());
    for (abi, have, total, missing) in &rows {
        println!("  {abi}: {have}/{total} ({} missing)", missing.len());
        for m in missing.iter().take(6) {
            println!("    - {m}");
        }
    }
}
