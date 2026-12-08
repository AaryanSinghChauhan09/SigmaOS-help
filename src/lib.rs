#![forbid(unsafe_code)]
//! SigmaOS-help — system help-content index.
//!
//! Inventories /usr/share/help/<locale>/<pkg>/ (GNOME/yelp docbook
//! help), man pages, and info files; reports coverage per locale
//! and per package.

use std::collections::BTreeMap;
use std::path::Path;

/// One help package entry.
#[derive(Debug, Clone, PartialEq)]
pub struct HelpPkg {
    pub name: String,
    pub locale: String,
    pub has_index: bool,
    pub title: Option<String>,
    pub files: usize,
}

/// Extract <title>...</title> text from docbook-ish XML (first match).
pub fn extract_title(xml: &str) -> Option<String> {
    let start = xml.find("<title>")? + 7;
    let end = xml[start..].find("</title>")? + start;
    let t = xml[start..end].trim();
    if t.is_empty() {
        None
    } else {
        Some(t.to_string())
    }
}

/// Scan a locale dir for help packages.
pub fn scan_locale(dir: &Path, locale: &str) -> Vec<HelpPkg> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else {
        return out;
    };
    for e in rd.flatten() {
        let p = e.path();
        if !p.is_dir() {
            continue;
        }
        let name = e.file_name().to_string_lossy().to_string();
        let index = p.join("index.docbook");
        let mut files = 0usize;
        if let Ok(inner) = std::fs::read_dir(&p) {
            files = inner.flatten().count();
        }
        let title = std::fs::read_to_string(&index)
            .ok()
            .and_then(|t| extract_title(&t));
        out.push(HelpPkg {
            name,
            locale: locale.to_string(),
            has_index: index.is_file(),
            title,
            files,
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// Scan all locale dirs under a help root.
pub fn scan_help_root(root: &Path) -> Vec<HelpPkg> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(root) else {
        return out;
    };
    for e in rd.flatten() {
        let p = e.path();
        if !p.is_dir() {
            continue;
        }
        let loc = e.file_name().to_string_lossy().to_string();
        out.extend(scan_locale(&p, &loc));
    }
    out
}

/// Per-locale package counts.
pub fn locale_coverage(pkgs: &[HelpPkg]) -> BTreeMap<String, usize> {
    let mut m = BTreeMap::new();
    for p in pkgs {
        *m.entry(p.locale.clone()).or_insert(0) += 1;
    }
    m
}

/// Packages missing index.docbook.
pub fn missing_index(pkgs: &[HelpPkg]) -> Vec<&HelpPkg> {
    pkgs.iter().filter(|p| !p.has_index).collect()
}

/// Count man pages in a section dir (e.g. man1).
pub fn count_man_section(dir: &Path) -> usize {
    std::fs::read_dir(dir)
        .map(|rd| rd.flatten().count())
        .unwrap_or(0)
}

/// Live full inventory.
pub fn live_inventory() -> (Vec<HelpPkg>, BTreeMap<String, usize>) {
    let pkgs = scan_help_root(Path::new("/usr/share/help"));
    let cov = locale_coverage(&pkgs);
    (pkgs, cov)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn extract_title_works() {
        let x = "<?xml version=\"1.0\"?>\n<article>\n<title>Disk Usage Analyzer</title>\n<sect1>...</sect1>\n";
        assert_eq!(extract_title(x), Some("Disk Usage Analyzer".into()));
    }

    #[test]
    fn scan_fixture() {
        let d = std::env::temp_dir().join(format!("help-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let pkg = d.join("mypkg");
        fs::create_dir_all(&pkg).unwrap();
        fs::write(
            pkg.join("index.docbook"),
            "<article><title>My Help</title></article>",
        )
        .unwrap();
        fs::write(pkg.join("legal.xml"), "<simplesect/>").unwrap();
        let v = scan_locale(&d, "en");
        assert_eq!(v.len(), 1);
        assert!(v[0].has_index);
        assert_eq!(v[0].title.as_deref(), Some("My Help"));
        assert_eq!(v[0].files, 2);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn coverage_map() {
        let pkgs = vec![
            HelpPkg {
                name: "a".into(),
                locale: "en".into(),
                has_index: true,
                title: None,
                files: 1,
            },
            HelpPkg {
                name: "b".into(),
                locale: "en".into(),
                has_index: false,
                title: None,
                files: 1,
            },
            HelpPkg {
                name: "c".into(),
                locale: "fr".into(),
                has_index: true,
                title: None,
                files: 1,
            },
        ];
        let cov = locale_coverage(&pkgs);
        assert_eq!(cov.get("en"), Some(&2));
        assert_eq!(cov.get("fr"), Some(&1));
        assert_eq!(missing_index(&pkgs).len(), 1);
    }
}
