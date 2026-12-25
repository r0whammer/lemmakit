#![doc = include_str!("../docs/index.md")]
#![doc(html_logo_url = "https://r0whammer.github.io/lemmakit/assets/inspector.png")]
#![doc(html_favicon_url = "https://r0whammer.github.io/lemmakit/assets/inspector.png")]
#![deny(missing_docs, rustdoc::broken_intra_doc_links)]

mod pipeline;
pub use pipeline::Project;

use anyhow::{Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// Consumer-authored scope and obligations. See the [configuration guide](crate#configuration).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Inventory {
    /// Package manifest relative to the configuration.
    pub manifest: String,
    /// Cargo package name, including hyphens.
    pub package: String,
    /// Lake project directory.
    pub lake: String,
    /// Lean module containing the audited theorems.
    pub module: String,
    /// Module prefix of the generated Types and Funs.
    pub model: String,
    /// Aeneas namespace for Rust functions.
    pub namespace: String,
    /// Whether explained gaps are permitted.
    pub coverage: Coverage,
    /// Stable assumption IDs and their meanings.
    pub assumptions: BTreeMap<String, String>,
    /// Individual obligations.
    pub properties: Vec<Property>,
}

/// Public function coverage in a single, flat Rust library.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Coverage {
    /// Every public function needs a theorem.
    Complete,
    /// Permit explicitly explained gaps.
    Tracked,
}

/// One stable obligation. See [audit semantics](crate#audit-semantics).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Property {
    /// Never recycle this key.
    pub id: String,
    /// Library name and free function separated by two colons.
    pub production: String,
    /// Human-readable domain of the theorem.
    pub precondition: String,
    /// Keys into the inventory assumption register.
    pub assumptions: Vec<String>,
    /// Fully qualified Lean theorem for a checked row.
    pub theorem: Option<String>,
    /// Rationale and follow-up for an unchecked function.
    pub gap: Option<String>,
}

fn lean_name(s: &str) -> bool {
    s.split('.').all(|part| {
        part.starts_with(|c: char| c.is_ascii_alphabetic())
            && part.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

impl Inventory {
    /// Check IDs, references, policy and exact public function coverage.
    pub fn validate(&self, symbols: &BTreeSet<String>) -> Result<()> {
        for s in [&self.module, &self.namespace, &self.model] {
            ensure!(lean_name(s), "invalid Lean name {s:?}");
        }
        ensure!(!symbols.is_empty(), "no public functions found");
        for (k, v) in &self.assumptions {
            ensure!(
                !k.trim().is_empty() && !v.trim().is_empty(),
                "empty assumption {k}"
            );
        }
        let mut ids = BTreeSet::new();
        let mut remaining = symbols.clone();
        for p in &self.properties {
            ensure!(
                !p.id.trim().is_empty() && ids.insert(&p.id),
                "duplicate or empty ID {:?}",
                p.id
            );
            ensure!(
                symbols.contains(&p.production),
                "{}: unknown function {}",
                p.id,
                p.production
            );
            remaining.remove(&p.production);
            ensure!(
                !p.precondition.trim().is_empty(),
                "{}: missing precondition",
                p.id
            );
            for key in &p.assumptions {
                ensure!(
                    self.assumptions.contains_key(key),
                    "{}: unregistered assumption {key}",
                    p.id
                );
            }
            match (&p.theorem, &p.gap) {
                (Some(t), None) if lean_name(t) => (),
                (None, Some(g)) if self.coverage == Coverage::Tracked && !g.trim().is_empty() => (),
                _ => bail!(
                    "{}: supply a theorem or an explained gap under tracked coverage",
                    p.id
                ),
            }
        }
        ensure!(remaining.is_empty(), "missing coverage for {remaining:?}");
        Ok(())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Fact {
    name: String,
    statement: String,
    axioms: Vec<String>,
    generated: Vec<String>,
}

/// Evidence produced by [Project::audit]. A file alone conveys no authority.
/// See [regression review](crate#regression-review).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Ledger {
    inventory: Inventory,
    proof_sha256: String,
    model_sha256: String,
    definitions: BTreeMap<String, String>,
    theorems: BTreeMap<String, Fact>,
}

impl Ledger {
    /// Render deterministic, reviewable JSON.
    pub fn render(&self) -> Result<String> {
        Ok(serde_json::to_string_pretty(self)? + "\n")
    }

    /// Report conservative differences against this baseline, without granting consent.
    pub fn changes(&self, head: &Self) -> Vec<String> {
        self.differences(head)
            .iter()
            .map(ToString::to_string)
            .collect()
    }

    fn evidence(&self, p: &Property) -> Value {
        json!({
            "property": p,
            "definition": self.definitions.get(&p.id),
            "theorem": self.theorems.get(&p.id),
        })
    }

    /// Compare this baseline to a new ledger, retaining both sides for review.
    pub fn differences(&self, head: &Self) -> Vec<Difference> {
        let mut out = Vec::new();
        let mut current: BTreeMap<_, _> = head
            .inventory
            .properties
            .iter()
            .map(|p| (&p.id, p))
            .collect();
        for p in &self.inventory.properties {
            let old = self.evidence(p);
            let new = current
                .remove(&p.id)
                .map_or(Value::Null, |q| head.evidence(q));
            if old != new {
                out.push(Difference {
                    property_id: Some(p.id.clone()),
                    old,
                    new,
                });
            }
        }
        for (id, p) in current {
            out.push(Difference {
                property_id: Some(id.clone()),
                old: Value::Null,
                new: head.evidence(p),
            });
        }

        let mut old = self.metadata();
        let mut new = head.metadata();
        old.retain(|key, value| new.get(key) != Some(value));
        new.retain(|key, _| old.contains_key(key));
        if old != new {
            out.push(Difference {
                property_id: None,
                old: Value::Object(old),
                new: Value::Object(new),
            });
        }
        out
    }

    fn metadata(&self) -> serde_json::Map<String, Value> {
        let Value::Object(mut data) = json!(self.inventory) else {
            unreachable!("inventory serializes as an object")
        };
        // Keep reordering visible without repeating every property in the report.
        let ids: Vec<_> = self.inventory.properties.iter().map(|p| &p.id).collect();
        data.insert("properties".into(), json!(ids));
        data.insert("proof_sha256".into(), json!(self.proof_sha256));
        data.insert("model_sha256".into(), json!(self.model_sha256));
        data
    }
}

/// A property snapshot on each side, or the changed project fields for a global edit.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Difference {
    /// Stable obligation ID, absent for project metadata and source digests.
    pub property_id: Option<String>,
    /// Baseline evidence, null for an addition.
    pub old: Value,
    /// Current evidence, null for a removal.
    pub new: Value,
}

impl std::fmt::Display for Difference {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.property_id {
            Some(id) if self.old.is_null() => write!(f, "added {id}")?,
            Some(id) if self.new.is_null() => write!(f, "removed {id}")?,
            Some(id) => write!(f, "changed guarantee {id}")?,
            None => write!(f, "project changed")?,
        }
        fn fields(
            f: &mut std::fmt::Formatter<'_>,
            path: &str,
            old: &Value,
            new: &Value,
        ) -> std::fmt::Result {
            if old == new {
                return Ok(());
            }
            if let (Value::Object(a), Value::Object(b)) = (old, new) {
                for key in a.keys().chain(b.keys().filter(|k| !a.contains_key(*k))) {
                    fields(f, &format!("{path}/{key}"), &old[key], &new[key])?;
                }
                Ok(())
            } else {
                write!(f, "\n  {path}\n    old: {old}\n    new: {new}")
            }
        }
        fields(f, "", &self.old, &self.new)
    }
}
