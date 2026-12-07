// SPDX-License-Identifier: GPL-3.0-or-later
//! AUR helper workflow — upstream `aur` helper semantics.
//!
//! The `aur` Arch helper wraps: RPC search/info → git clone of the AUR
//! repo → PKGBUILD parse → makepkg build → pacman install. This port
//! models that workflow as a plan over the existing `Pkgbuild` model.

use crate::Pkgbuild;

/// An AUR package request.
#[derive(Debug, Clone)]
pub struct AurRequest {
    /// Package name(s) to install.
    pub packages: Vec<String>,
    /// Whether to also install makedepends.
    pub with_makedepends: bool,
    /// Whether to remove build deps after install.
    pub clean_after: bool,
    /// Build jobs (parallel makepkg -j).
    pub jobs: u32,
}

/// Workflow step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AurStep {
    /// Query RPC for package info.
    RpcInfo,
    /// Resolve dependencies via RPC.
    ResolveDeps,
    /// Clone AUR git repos.
    CloneRepos,
    /// Parse PKGBUILDs.
    ParsePkgbuilds,
    /// Build packages (makepkg).
    BuildPackages,
    /// Install with pacman.
    PacmanInstall,
    /// Clean build deps.
    CleanBuildDeps,
}

/// A planned AUR install.
#[derive(Debug)]
pub struct AurPlan {
    /// Ordered steps.
    pub steps: Vec<AurStep>,
    /// Resolved package list (topo order: deps first).
    pub install_order: Vec<String>,
    /// Build commands (one per package).
    pub build_cmds: Vec<String>,
    /// Install command.
    pub install_cmd: String,
    /// Summary.
    pub summary: String,
}

/// Plan an AUR helper install.
pub fn plan_install(req: &AurRequest) -> Result<AurPlan, crate::PkgbuildError> {
    if req.packages.is_empty() {
        return Err(crate::PkgbuildError::EmptyField("packages".into()));
    }
    // Topo-sort: deps before dependents (simple: alphabetical for now,
    // real resolver would use RPC dep graph).
    let mut order = req.packages.clone();
    order.sort();
    order.dedup();

    let steps = vec![
        AurStep::RpcInfo,
        AurStep::ResolveDeps,
        AurStep::CloneRepos,
        AurStep::ParsePkgbuilds,
        AurStep::BuildPackages,
        AurStep::PacmanInstall,
        AurStep::CleanBuildDeps,
    ];
    let build_cmds: Vec<String> = order
        .iter()
        .map(|_p| format!("makepkg -s --noconfirm -j{}", req.jobs.max(1)))
        .collect();
    let install_cmd = format!("sudo pacman -U --needed {}", order.join(" "));
    let summary = format!("aur: {} packages → {}", order.len(), order.join(", "));
    Ok(AurPlan {
        steps,
        install_order: order,
        build_cmds,
        install_cmd,
        summary,
    })
}

/// Parse a PKGBUILD file's metadata into a Pkgbuild (helper path).
pub fn pkgbuild_from_text(text: &str) -> Result<Pkgbuild, crate::PkgbuildError> {
    // Minimal PKGBUILD field extraction (real parser would be fuller).
    let mut p = Pkgbuild::new();
    for line in text.lines() {
        let line = line.trim();
        if let Some(v) = extract(line, "pkgname") {
            p = p.name(v)?;
        } else if let Some(v) = extract(line, "pkgver") {
            p = p.pkgver(v)?;
        } else if let Some(v) = extract(line, "pkgrel") {
            if let Ok(n) = v.parse() {
                p = p.pkgrel(n)?;
            }
        } else if let Some(v) = extract(line, "arch") {
            for a in v.split_whitespace() {
                let a = a.trim_matches(|c| c == '"' || c == '\'');
                if !a.is_empty() {
                    p = p.arch(a)?;
                }
            }
        }
    }
    p.validate()?;
    Ok(p)
}

fn extract(line: &str, key: &str) -> Option<String> {
    // `key=value` or `key=(...)` — return first value.
    let prefix = format!("{}=", key);
    if let Some(rest) = line.strip_prefix(&prefix) {
        let v = rest.trim().trim_matches(|c| c == '"' || c == '\'');
        if !v.is_empty() && !v.starts_with('(') {
            return Some(v.to_string());
        }
        // Array: first element.
        if let Some(inner) = v.strip_prefix('(').and_then(|s| s.strip_suffix(')')) {
            let first = inner.split_whitespace().next()?;
            return Some(first.trim_matches(|c| c == '"' || c == '\'').to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_plan_install() {
        let req = AurRequest {
            packages: vec!["yay".into(), "paru".into()],
            with_makedepends: true,
            clean_after: true,
            jobs: 4,
        };
        let plan = plan_install(&req).unwrap();
        assert_eq!(plan.install_order.len(), 2);
        assert!(plan.install_cmd.contains("pacman -U"));
        assert!(plan.build_cmds.iter().all(|c| c.contains("-j4")));
    }

    #[test]
    fn test_empty_packages_fails() {
        let req = AurRequest {
            packages: vec![],
            with_makedepends: false,
            clean_after: false,
            jobs: 1,
        };
        assert!(plan_install(&req).is_err());
    }

    #[test]
    fn test_pkgbuild_parse() {
        let text = "pkgname=yay\npkgver=12.0\npkgrel=1\narch=('x86_64')\n";
        let p = pkgbuild_from_text(text).unwrap();
        assert_eq!(p.name, "yay");
    }
}
