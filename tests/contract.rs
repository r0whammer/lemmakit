use lemmakit::{Inventory, Ledger, Project};
use serde_json::{Value, json};
use std::{collections::BTreeSet, process::Command};

const CONFIG: &str = include_str!("../sample/lemma.json");
const LOCK: &str = include_str!("../sample/ledger.json");

#[test]
fn layouts() {
    for path in ["sample/lemma.json", "sample/alternate/check.json"] {
        Project::open(path).unwrap();
    }
}

#[test]
fn coverage_and_references() {
    let symbols = BTreeSet::from(["tiny_limit::cap".into()]);
    let validate = |v: &Value| {
        serde_json::from_value::<Inventory>(v.clone())
            .unwrap()
            .validate(&symbols)
    };
    let mut v: Value = serde_json::from_str(CONFIG).unwrap();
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
    let base: Ledger = serde_json::from_str(LOCK).unwrap();
    assert!(base.changes(&base).is_empty());
    let mut v: Value = serde_json::from_str(LOCK).unwrap();
    v["theorems"]["counter.upper-limit"]["statement"] = json!("True");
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
    assert_eq!(code(&["model", "sample/lemma.json", "--force"]), 2);
    assert_eq!(code(&["ledger", "missing"]), 1);
    assert_eq!(code(&["doctor", "sample/lemma.json"]), 1);
}
