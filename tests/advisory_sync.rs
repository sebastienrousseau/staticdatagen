// Copyright © 2025-2026 Static Data Gen. All rights reserved.
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Keeps `deny.toml`, `.cargo/audit.toml`, `osv-scanner.toml`, and
//! `fuzz/osv-scanner.toml` in lockstep.
//!
//! `deny.toml` drives `cargo-deny`, `.cargo/audit.toml` drives `cargo-audit`,
//! and `osv-scanner.toml` (next to each `Cargo.lock`) drives OpenSSF
//! Scorecard's OSV-based `Vulnerabilities` check. Enforcing equality across
//! all four files ensures an advisory cannot be silently ignored in one tool
//! or left behind after its crate leaves the lockfile.

use std::collections::BTreeSet;
use std::fs;

fn read_repo_file(rel: &str) -> String {
    let path = format!("{}/{rel}", env!("CARGO_MANIFEST_DIR"));
    let Ok(contents) = fs::read_to_string(&path) else {
        panic!("cannot read {rel}");
    };
    contents
}

fn array_ignores(rel: &str) -> BTreeSet<String> {
    let stripped: String = read_repo_file(rel)
        .lines()
        .map(|l| l.split_once('#').map_or(l, |(code, _)| code))
        .collect::<Vec<_>>()
        .join("\n");
    let Some((_, rest)) = stripped.split_once("ignore = [") else {
        panic!("{rel} has no `ignore = [` array");
    };
    let Some((body, _)) = rest.split_once(']') else {
        panic!("{rel} has an unterminated `ignore = [` array");
    };
    body.lines()
        .map(str::trim)
        .filter(|line| line.starts_with('"'))
        .filter_map(|line| line.split('"').nth(1))
        .map(str::to_owned)
        .collect()
}

fn osv_ignores(rel: &str) -> BTreeSet<String> {
    read_repo_file(rel)
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with("id ="))
        .filter_map(|line| line.split('"').nth(1))
        .map(str::to_owned)
        .collect()
}

#[test]
fn all_advisory_configs_stay_in_lockstep() {
    let deny = array_ignores("deny.toml");
    let audit = array_ignores(".cargo/audit.toml");
    let root_osv = osv_ignores("osv-scanner.toml");
    let fuzz_osv = osv_ignores("fuzz/osv-scanner.toml");

    assert_eq!(deny, audit, "deny.toml and .cargo/audit.toml drifted");
    assert_eq!(
        deny, root_osv,
        "deny.toml and osv-scanner.toml drifted"
    );
    assert_eq!(
        root_osv, fuzz_osv,
        "osv-scanner.toml and fuzz/osv-scanner.toml drifted"
    );
}

#[test]
fn every_osv_ignore_states_a_reason() {
    for rel in ["osv-scanner.toml", "fuzz/osv-scanner.toml"] {
        let text = read_repo_file(rel);
        let blocks: Vec<&str> =
            text.split("[[IgnoredVulns]]").skip(1).collect();
        assert_eq!(
            blocks.len(),
            osv_ignores(rel).len(),
            "{rel}: IgnoredVulns block count mismatch"
        );
        for block in blocks {
            assert!(
                block
                    .lines()
                    .any(|l| l.trim().starts_with("reason = \"")),
                "{rel}: IgnoredVulns entry is missing a reason"
            );
        }
    }
}
