// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use kernel::{Proxying, Through};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Locality {
    Machine,

    Private,

    Public,
}

#[must_use]
pub(crate) fn locality(base_url: &str) -> Locality {
    let Some((host, _, _)) = super::split(base_url) else {
        return Locality::Public;
    };
    match host.parse::<std::net::IpAddr>() {
        Ok(address) => locality_of(address.to_canonical()),
        Err(_) => locality_of_name(&host.to_ascii_lowercase()),
    }
}

#[must_use]
pub fn is_local(base_url: &str) -> bool {
    locality(base_url) == Locality::Machine
}

fn locality_of(address: std::net::IpAddr) -> Locality {
    use std::net::IpAddr;
    let private = match address {
        _ if address.is_loopback() => return Locality::Machine,
        IpAddr::V4(v4) => v4.is_private() || v4.is_link_local(),
        IpAddr::V6(v6) => v6.is_unique_local() || v6.is_unicast_link_local(),
    };
    if private {
        Locality::Private
    } else {
        Locality::Public
    }
}

fn locality_of_name(host: &str) -> Locality {
    let under = |domain: &str| host == domain || host.ends_with(&format!(".{domain}"));
    if under("localhost") {
        Locality::Machine
    } else if under("local") || under("home.arpa") {
        Locality::Private
    } else {
        Locality::Public
    }
}

#[must_use]
pub fn through(rule: Proxying, base_url: &str) -> Through {
    let Some((host, _, tls)) = super::split(base_url) else {
        return Through::Direct;
    };
    match rule {
        Proxying::Never => Through::Disabled,
        Proxying::ExceptLocal => match locality(base_url) {
            Locality::Machine | Locality::Private => Through::LocalAddress,
            Locality::Public => named_by_environment(&host, tls),
        },
        Proxying::Always => named_by_environment(&host, tls),
    }
}

pub fn client_for(rule: Proxying, base_url: &str) -> reqwest::blocking::ClientBuilder {
    super::tls::install_provider();
    #[expect(
        clippy::disallowed_methods,
        reason = "the one place a client is built; the TLS backend is installed on the line above"
    )]
    let builder = reqwest::blocking::Client::builder()
        .user_agent(concat!("sprawling/", env!("CARGO_PKG_VERSION")));
    match through(rule, base_url) {
        Through::LocalAddress | Through::Disabled => builder.no_proxy(),
        Through::Direct | Through::Environment(_) | Through::Excluded => builder,
    }
}

fn named_by_environment(host: &str, tls: bool) -> Through {
    match exclusions(|name| std::env::var(name)) {
        Exclusions::Listed(list) if excluded_by(host, &list) => return Through::Excluded,

        Exclusions::Listed(_) | Exclusions::Unset => {}

        Exclusions::Unreadable => {}
    }
    let ordered: [&str; 6] = if tls {
        [
            "HTTPS_PROXY",
            "https_proxy",
            "ALL_PROXY",
            "all_proxy",
            "HTTP_PROXY",
            "http_proxy",
        ]
    } else {
        [
            "HTTP_PROXY",
            "http_proxy",
            "ALL_PROXY",
            "all_proxy",
            "HTTPS_PROXY",
            "https_proxy",
        ]
    };
    for name in ordered {
        if std::env::var(name).is_ok_and(|value| !value.trim().is_empty()) {
            return Through::Environment(name.to_owned());
        }
    }
    Through::Direct
}

#[derive(Debug, PartialEq, Eq)]
enum Exclusions {
    Listed(String),

    Unset,

    Unreadable,
}

fn exclusions(read: impl Fn(&str) -> Result<String, std::env::VarError>) -> Exclusions {
    ["NO_PROXY", "no_proxy"]
        .into_iter()
        .try_fold(Exclusions::Unset, |seen, name| match read(name) {
            Ok(list) => Err(Exclusions::Listed(list)),
            Err(std::env::VarError::NotPresent) => Ok(seen),
            Err(std::env::VarError::NotUnicode(_)) => Ok(Exclusions::Unreadable),
        })
        .unwrap_or_else(|listed| listed)
}

fn excluded_by(host: &str, list: &str) -> bool {
    let mut entries = list
        .split(',')
        .map(str::trim)
        .filter(|entry| !entry.is_empty());
    match host.parse::<std::net::IpAddr>() {
        Ok(address) => entries.any(|entry| network_covers(entry, address)),
        Err(_) => entries.any(|entry| domain_covers(entry, host)),
    }
}

fn domain_covers(entry: &str, host: &str) -> bool {
    let domain = entry.strip_prefix('.').unwrap_or(entry);
    entry == "*"
        || host.eq_ignore_ascii_case(domain)
        || domain
            .len()
            .checked_add(1)
            .and_then(|tail| host.len().checked_sub(tail))
            .and_then(|cut| host.get(cut..))
            .and_then(|tail| tail.strip_prefix('.'))
            .is_some_and(|parent| parent.eq_ignore_ascii_case(domain))
}

fn network_covers(entry: &str, address: std::net::IpAddr) -> bool {
    use std::net::IpAddr;
    let (network, prefix) = match entry.split_once('/') {
        Some((network, prefix)) => (network, Some(prefix)),
        None => (entry, None),
    };
    match (network.parse::<IpAddr>(), address) {
        (Ok(IpAddr::V4(network)), IpAddr::V4(address)) => same_prefix(
            u128::from(u32::from(network)),
            u128::from(u32::from(address)),
            32,
            prefix,
        ),
        (Ok(IpAddr::V6(network)), IpAddr::V6(address)) => {
            same_prefix(u128::from(network), u128::from(address), 128, prefix)
        }
        (Ok(IpAddr::V4(_)), IpAddr::V6(_)) | (Ok(IpAddr::V6(_)), IpAddr::V4(_)) | (Err(_), _) => {
            false
        }
    }
}

fn same_prefix(network: u128, address: u128, width: u32, prefix: Option<&str>) -> bool {
    let kept = match prefix.map(str::parse::<u32>) {
        None => width,
        Some(Ok(bits)) if bits <= width => bits,
        Some(Ok(_) | Err(_)) => return false,
    };
    width
        .checked_sub(kept)
        .is_some_and(|dropped| network.checked_shr(dropped) == address.checked_shr(dropped))
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code"
)]
mod tests {
    use super::*;

    #[test]
    fn always_leaves_a_local_address_on_whatever_the_machine_names() {
        let reading = through(Proxying::Always, "http://127.0.0.1:11434/v1");
        assert_ne!(reading, Through::LocalAddress);
        assert!(matches!(
            reading,
            Through::Direct | Through::Environment(_) | Through::Excluded
        ));
    }
}
