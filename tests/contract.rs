use lemmakit::{Inventory, Ledger, Project};
use serde_json::{Value, json};
use std::{collections::BTreeSet, fs, process::Command};

const BASELINE: &str = include_str!("fixtures/baseline.json");

// Cargo omits nested packages from the archive. Exercise both sample layouts
// in isolation here. The proof job replays the actual projects.
#[test]
fn layouts() -> anyhow::Result<()> {
    for (manifest, source, lib) in [
        ("Cargo.toml", "src/lib.rs", ""),
        (
            "engine/Cargo.toml",
            "engine/rule.rs",
            "[lib]\npath = 'rule.rs'",
        ),
    ] {
        let temp = tempfile::tempdir()?;
        let root = temp.path();
        let config = root.join("check.json");
        let mut inventory = serde_json::from_str::<Value>(BASELINE)?["inventory"].take();
        inventory["manifest"] = json!(manifest);
        fs::write(&config, serde_json::to_vec(&inventory)?)?;
        fs::create_dir_all(root.join(source).parent().unwrap())?;
        fs::write(root.join(source), "pub fn keep(n: u8) -> u8 { n }")?;
        fs::write(
            root.join(manifest),
            format!("[package]\nname = 'example'\n{lib}"),
        )?;
        fs::create_dir(root.join("proofs"))?;
        Project::open(&config)?;
        let validate = || {
            Command::new(env!("CARGO_BIN_EXE_lemmakit"))
                .arg("validate")
                .arg(&config)
                .env("PATH", "")
                .output()
        };
        assert!(validate()?.status.success());
        for flag in [None, Some("--json")] {
            let failed = Command::new(env!("CARGO_BIN_EXE_lemmakit"))
                .arg("compare")
                .arg(&config)
                .arg("HEAD")
                .args(flag)
                .env("PATH", "")
                .output()?;
            assert_eq!(failed.status.code(), Some(1));
            assert!(failed.stdout.is_empty());
        }
        let doctor = Command::new(env!("CARGO_BIN_EXE_lemmakit"))
            .arg("doctor")
            .arg(&config)
            .env("PATH", "")
            .output()?;
        assert_eq!(doctor.status.code(), Some(1));
        inventory["properties"][0]["assumptions"] = json!(["unknown"]);
        for expected in ["identity: unregistered assumption unknown", "example::keep"] {
            fs::write(&config, serde_json::to_vec(&inventory)?)?;
            let result = validate()?;
            assert_eq!(result.status.code(), Some(1));
            let error = String::from_utf8(result.stderr)?;
            assert!(
                error.contains(config.to_str().unwrap()) && error.contains(expected),
                "{error}"
            );
            inventory["properties"] = json!([]);
        }
    }
    Ok(())
}

#[test]
fn coverage_and_references() {
    let symbols = BTreeSet::from(["example::keep".into()]);
    let validate = |v: &Value| {
        serde_json::from_value::<Inventory>(v.clone())
            .unwrap()
            .validate(&symbols)
    };
    let mut v = serde_json::from_str::<Value>(BASELINE).unwrap()["inventory"].take();
    assert!(validate(&v).is_ok());
    v["properties"][0]["theorem"] = Value::Null;
    v["properties"][0]["gap"] = json!("Needs a specification, see issue 12");
    assert!(validate(&v).is_err());
    v["coverage"] = json!("tracked");
    assert!(validate(&v).is_ok());
    let p = v["properties"][0].clone();
    v["properties"] = json!([p, p]);
    assert!(validate(&v).is_err());
    v["properties"] = json!([p]);
    v["properties"][0]["assumptions"] = json!(["unknown"]);
    assert!(validate(&v).is_err());
    v["properties"] = json!([]);
    assert!(validate(&v).is_err());
}

#[test]
fn regression_is_directional() {
    let base: Ledger = serde_json::from_str(BASELINE).unwrap();
    assert!(base.changes(&base).is_empty());
    let mut v: Value = serde_json::from_str(BASELINE).unwrap();
    v["theorems"]["identity"]["statement"] = json!("True");
    let changes = |v: Value| base.changes(&serde_json::from_value(v).unwrap());
    assert!(changes(v.clone())[0].contains("changed guarantee"));
    v["inventory"]["properties"] = json!([]);
    assert!(changes(v)[0].contains("removed"));
}

#[test]
fn cli_codes() {
    let code = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_lemmakit"))
            .args(args)
            .env("PATH", "")
            .output()
            .unwrap()
            .status
            .code()
            .unwrap()
    };
    assert_eq!(code(&["--help"]), 0);
    assert_eq!(code(&["model", "missing", "--force"]), 2);
    assert_eq!(code(&["ledger", "missing"]), 1);
    assert_eq!(code(&["compare", "missing", "--json"]), 2);
    assert_eq!(code(&["compare", "missing", "HEAD", "--other"]), 2);
    assert_eq!(code(&["validate", "missing", "--write"]), 2);
}

#[test]
fn comparison_formats() {
    let base: Ledger = serde_json::from_str(BASELINE).unwrap();
    let mut data: Value = serde_json::from_str(BASELINE).unwrap();
    let parse = |v: &Value| serde_json::from_value::<Ledger>(v.clone()).unwrap();
    assert_eq!(json!(base.differences(&base)), json!([]));
    data["proof_sha256"] = json!("new-proof");
    let source = parse(&data);
    assert_eq!(
        json!(base.differences(&source)),
        json!([{
            "property_id": null, "old": {"proof_sha256":"synthetic-proof"}, "new":{"proof_sha256":"new-proof"}
        }])
    );
    assert!(base.changes(&source)[0].contains("new-proof"));

    data["theorems"]["identity"]["statement"] = json!("True");
    data["theorems"]["identity"]["axioms"] = json!(["propext"]);
    data["inventory"]["properties"][0]["precondition"] = json!("Zero only");
    data["inventory"]["properties"][0]["assumptions"] = json!(["unit"]);
    data["inventory"]["assumptions"]["unit"] = json!("Bytes");
    let changed = parse(&data);
    let report = json!(source.differences(&changed));
    assert_eq!(report[0]["old"]["property"]["precondition"], "All bytes");
    assert_eq!(report[0]["new"]["theorem"]["statement"], "True");
    assert_eq!(report[1]["new"]["assumptions"]["unit"], "Bytes");
    let text = source.changes(&changed).join("\n");
    for value in [
        "identity",
        "All bytes",
        "Zero only",
        "True",
        "propext",
        "unit",
        "Bytes",
    ] {
        assert!(text.contains(value), "{text}");
    }
    data["inventory"]["properties"] = json!([]);
    let empty = parse(&data);
    assert!(json!(empty.differences(&changed))[0]["old"].is_null());
    assert!(json!(changed.differences(&empty))[0]["new"].is_null());
    assert!(empty.changes(&changed)[0].starts_with("added identity"));
    assert!(changed.changes(&empty)[0].starts_with("removed identity"));
}
