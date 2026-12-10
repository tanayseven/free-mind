//! Distraction blocking: which hosts to block, and whether the feature is on.
//! The hosts file itself is only written by the daemon (see `daemon`).

#[cfg(desktop)]
use crate::db::websites;
use crate::db::{settings, Db};
#[cfg(desktop)]
use crate::{hosts, install};

pub const ENABLED: &str = "blocking_enabled";

/// Blocking is opt-in. Until the user decides, it counts as on only where the
/// daemon is already installed, so people who used blocking before keep it.
pub fn is_enabled(db: &Db) -> Result<bool, String> {
    Ok(db
        .with(|c| settings::get::<bool>(c, ENABLED))?
        .unwrap_or_else(daemon_installed))
}

#[cfg(desktop)]
fn daemon_installed() -> bool {
    install::is_installed()
}

/// There's no hosts-file blocking on Android or iOS.
#[cfg(mobile)]
fn daemon_installed() -> bool {
    false
}

/// Enabled sites from the stored list, with their `www.` variants.
#[cfg(desktop)]
pub fn enabled_domains(db: &Db) -> Result<Vec<String>, String> {
    let list = db.with(|c| websites::list(c))?;
    Ok(with_www(
        list.into_iter().filter(|w| w.enabled).map(|w| w.domain),
    ))
}

/// Adds a `www.` variant for every domain, since the hosts file matches exact
/// hostnames and the website list keeps one row per site. Keeps order, drops
/// duplicates and anything that isn't a plain hostname.
#[cfg(desktop)]
fn with_www(domains: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for domain in domains {
        let domain = domain.trim().to_lowercase();
        let www = (!domain.starts_with("www.")).then(|| format!("www.{domain}"));
        for host in std::iter::once(domain).chain(www) {
            if hosts::is_valid_domain(&host) && !out.contains(&host) {
                out.push(host);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_www_adds_variants_once() {
        let domains = ["x.com", "www.y.com", "X.com", "bbc.co.uk", "bad domain"].map(String::from);
        assert_eq!(
            with_www(domains),
            [
                "x.com",
                "www.x.com",
                "www.y.com",
                "bbc.co.uk",
                "www.bbc.co.uk"
            ]
        );
    }

    #[test]
    fn enabled_domains_skips_disabled_sites() {
        let db = Db::open_in_memory().unwrap();
        db.with(|c| {
            let tx = c.transaction()?;
            websites::replace_all(
                &tx,
                &[
                    websites::WebsiteEntry {
                        id: "a".into(),
                        domain: "a.com".into(),
                        category: "Other".into(),
                        enabled: true,
                    },
                    websites::WebsiteEntry {
                        id: "b".into(),
                        domain: "b.com".into(),
                        category: "Other".into(),
                        enabled: false,
                    },
                ],
                "dev",
                "t",
            )?;
            tx.commit()
        })
        .unwrap();
        assert_eq!(enabled_domains(&db).unwrap(), ["a.com", "www.a.com"]);
    }

    #[test]
    fn saved_choice_overrides_the_default() {
        let db = Db::open_in_memory().unwrap();
        for enabled in [true, false] {
            db.with(|c| settings::set(c, ENABLED, &enabled, "t"))
                .unwrap();
            assert_eq!(is_enabled(&db).unwrap(), enabled);
        }
    }
}
