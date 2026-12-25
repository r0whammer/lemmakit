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
}
