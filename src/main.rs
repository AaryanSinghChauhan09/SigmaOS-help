#![forbid(unsafe_code)]
use sigmaos_help::*;
use std::path::Path;

fn main() {
    let (pkgs, cov) = live_inventory();
    println!("help packages: {}", pkgs.len());
    println!("locales: {}", cov.len());
    let man1 = count_man_section(Path::new("/usr/share/man/man1"));
    println!("man1 pages: {man1}");
    let missing = missing_index(&pkgs);
    println!("missing index.docbook: {}", missing.len());
    for (loc, n) in cov.iter().take(10) {
        println!("  {loc}: {n} pkgs");
    }
    for p in pkgs
        .iter()
        .filter(|p| p.locale == "en" || p.locale == "en_US")
        .take(10)
    {
        println!("  [{}] {} — {:?}", p.locale, p.name, p.title);
    }
}
