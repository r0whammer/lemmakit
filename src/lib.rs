#![doc = include_str!("../docs/index.md")]
#![doc(html_logo_url = "https://r0whammer.github.io/lemmakit/assets/inspector.png")]
#![doc(html_favicon_url = "https://r0whammer.github.io/lemmakit/assets/inspector.png")]
#![deny(missing_docs, rustdoc::broken_intra_doc_links)]

mod pipeline;
pub use pipeline::Project;

use anyhow::{Result, bail, ensure};
use serde::{Deserialize, Serialize};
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
        let mut out = vec![];
        for p in &self.inventory.properties {
            match head.inventory.properties.iter().find(|q| q.id == p.id) {
                None => out.push(format!("removed {}", p.id)),
                Some(q)
                    if p != q
                        || self.theorems.get(&p.id) != head.theorems.get(&p.id)
                        || self.definitions.get(&p.id) != head.definitions.get(&p.id) =>
                {
                    out.push(format!("changed guarantee {}", p.id))
                }
                _ => (),
            }
        }
        if self.inventory.assumptions != head.inventory.assumptions {
            out.push("assumption register changed".into());
        }
        if self.proof_sha256 != head.proof_sha256 {
            out.push("proof source changed".into());
        }
        if self.model_sha256 != head.model_sha256 {
            out.push("generated model changed".into());
        }
        if self.inventory != head.inventory {
            out.push("inventory changed".into());
        }
        out
    }
}
