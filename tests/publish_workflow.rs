// SPDX-License-Identifier: AGPL-3.0-only
// Copyright 2026 100monkeys.ai
//! The shape of the crates.io publishing workflow (zaru ITEM-1937).
//!
//! `.github/workflows/crates-publish.yml` gives the registry token to one
//! step, in that step's environment and never on a command line. That step
//! uploads the crate and compiles nothing (`cargo publish --no-verify`). The
//! packaged crate is built in `verify`, a job that is given no secret. A job
//! that is given the token restores no cache, and no checkout leaves
//! credentials in the repository's git configuration.

use serde_norway::Value;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const WORKFLOW: &str = ".github/workflows/crates-publish.yml";
const TOKEN: &str = "secrets.CRATES_TOKEN";

/// Every job of the workflow, by id.
fn jobs() -> Vec<(String, Value)> {
    let text = std::fs::read_to_string(format!("{ROOT}/{WORKFLOW}"))
        .unwrap_or_else(|e| panic!("{WORKFLOW} is not readable: {e}"));
    let workflow: Value =
        serde_norway::from_str(&text).unwrap_or_else(|e| panic!("{WORKFLOW} is not YAML: {e}"));
    workflow["jobs"]
        .as_mapping()
        .unwrap_or_else(|| panic!("{WORKFLOW} has jobs"))
        .iter()
        .map(|(id, job)| (id.as_str().unwrap().to_string(), job.clone()))
        .collect()
}

fn steps(job: &Value) -> Vec<Value> {
    job["steps"].as_sequence().cloned().unwrap_or_default()
}

fn text(step: &Value, key: &str) -> String {
    step[key].as_str().unwrap_or_default().to_string()
}

/// Whether any string under `v` contains `needle`.
fn mentions(v: &Value, needle: &str) -> bool {
    match v {
        Value::String(s) => s.contains(needle),
        Value::Mapping(m) => m.values().any(|v| mentions(v, needle)),
        Value::Sequence(s) => s.iter().any(|v| mentions(v, needle)),
        _ => false,
    }
}

#[test]
fn the_registry_token_is_given_to_the_upload_step_alone() {
    let mut holders = Vec::new();
    let mut refused = Vec::new();
    for (job, body) in jobs() {
        if mentions(&body["env"], "secrets.") {
            refused.push(format!("{job}: the job's environment names a secret"));
        }
        for step in steps(&body) {
            let name = text(&step, "name");
            let run = text(&step, "run");
            if run.contains("secrets.") || run.contains("--token") {
                refused.push(format!("{job} / {name}: its command line names a secret"));
            }
            if !mentions(&step, TOKEN) {
                continue;
            }
            holders.push(format!("{job} / {name}"));
            let uploads = run.trim() == "cargo publish --locked --no-verify";
            if !(uploads && mentions(&step["env"], TOKEN)) {
                refused.push(format!(
                    "{job} / {name}: holds the token and runs `{}`",
                    run.trim()
                ));
            }
        }
    }
    assert!(refused.is_empty(), "{WORKFLOW}: {refused:#?}");
    assert_eq!(
        holders,
        ["publish / Publish crate"],
        "the steps that hold the registry token"
    );
}

#[test]
fn a_job_that_holds_the_token_compiles_nothing_and_restores_no_cache() {
    let mut refused = Vec::new();
    for (job, body) in jobs() {
        if !mentions(&body, TOKEN) {
            continue;
        }
        for step in steps(&body) {
            let name = text(&step, "name");
            let uses = text(&step, "uses");
            if uses.contains("rust-cache") || uses.starts_with("actions/cache") {
                refused.push(format!("{job} / {name}: restores a cache ({uses})"));
            }
            for line in text(&step, "run").lines().map(str::trim) {
                let uploads = line.starts_with("cargo publish ") && line.contains("--no-verify");
                if line.starts_with("cargo ") && !uploads {
                    refused.push(format!(
                        "{job} / {name}: `{line}` compiles in the token's job"
                    ));
                }
            }
        }
    }
    assert!(refused.is_empty(), "{WORKFLOW}: {refused:#?}");
}

#[test]
fn the_packaged_crate_is_built_where_no_secret_is() {
    let verify = jobs()
        .into_iter()
        .find(|(id, _)| id == "verify")
        .expect("the workflow has a verify job")
        .1;
    assert!(!mentions(&verify, "secrets."), "verify is given no secret");
    let packages = steps(&verify).iter().any(|step| {
        text(step, "run")
            .lines()
            .any(|line| line.trim() == "cargo package --locked")
    });
    assert!(
        packages,
        "verify runs `cargo package --locked`, which builds the packaged crate"
    );
}

#[test]
fn no_checkout_keeps_credentials() {
    let mut refused = Vec::new();
    for (job, body) in jobs() {
        for step in steps(&body) {
            if !text(&step, "uses").starts_with("actions/checkout@") {
                continue;
            }
            if step["with"]["persist-credentials"].as_bool() != Some(false) {
                refused.push(job.clone());
            }
        }
    }
    assert!(
        refused.is_empty(),
        "{WORKFLOW}: checkouts that keep credentials, in jobs {refused:?}"
    );
}
