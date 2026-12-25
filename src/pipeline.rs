use crate::{Difference, Fact, Inventory, Ledger};
use anyhow::{Context, Result, bail, ensure};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

/// A validated consumer rooted beside its JSON configuration.
/// Start with the [quickstart](crate#quickstart).
pub struct Project {
    root: PathBuf,
    package: PathBuf,
    lake: PathBuf,
    inventory: Inventory,
}

fn run(cmd: &mut Command) -> Result<String> {
    let out = cmd
        .output()
        .with_context(|| format!("cannot run {cmd:?}, check PATH and the proof shell"))?;
    ensure!(
        out.status.success(),
        "{cmd:?} failed ({})\n{}{}",
        out.status,
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn read(path: &Path) -> Result<String> {
    fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))
}

fn regular(path: &Path) -> Result<()> {
    ensure!(
        path.symlink_metadata()?.is_file(),
        "expected regular file {}",
        path.display()
    );
    Ok(())
}

fn outputs(dir: &Path) -> Result<BTreeSet<String>> {
    ensure!(
        dir.symlink_metadata()?.is_dir(),
        "expected directory {}",
        dir.display()
    );
    fs::read_dir(dir)?
        .map(|e| {
            let e = e?;
            regular(&e.path())?;
            e.file_name()
                .into_string()
                .map_err(|_| anyhow::anyhow!("invalid filename"))
        })
        .collect()
}

fn public_symbols(src: &str, lib: &str) -> Result<BTreeSet<String>> {
    let file = syn::parse_file(src)?;
    let mut set = BTreeSet::new();
    for item in file.items {
        match item {
            syn::Item::Fn(f) => {
                ensure!(
                    f.attrs
                        .iter()
                        .all(|a| a.path().is_ident("doc") || a.path().is_ident("inline")),
                    "unsupported attribute on {}",
                    f.sig.ident
                );
                if matches!(f.vis, syn::Visibility::Public(_)) {
                    set.insert(format!("{lib}::{}", f.sig.ident));
                }
            }
            _ => bail!("only top-level functions are supported in the rule library"),
        }
    }
    Ok(set)
}

impl Project {
    /// Read configuration and validate it against the Rust source, without proof tools.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path
            .as_ref()
            .canonicalize()
            .with_context(|| format!("opening {}", path.as_ref().display()))?;
        let root = path
            .parent()
            .context("configuration needs a parent")?
            .to_owned();
        let inventory: Inventory = serde_json::from_str(&read(&path)?)?;
        let manifest = root.join(&inventory.manifest);
        let cargo: toml::Value = toml::from_str(&read(&manifest)?)?;
        ensure!(
            cargo
                .get("package")
                .and_then(|p| p.get("name"))
                .and_then(|n| n.as_str())
                == Some(&inventory.package),
            "package does not match manifest"
        );
        let package = manifest.parent().context("invalid manifest")?.to_owned();
        let field = |k: &str| {
            cargo
                .get("lib")
                .and_then(|v| v.get(k))
                .and_then(|v| v.as_str())
        };
        let lib = field("name")
            .map(str::to_owned)
            .unwrap_or_else(|| inventory.package.replace('-', "_"));
        let source = read(&package.join(field("path").unwrap_or("src/lib.rs")))?;
        inventory.validate(&public_symbols(&source, &lib)?)?;
        let lake = root.join(&inventory.lake);
        Ok(Self {
            root,
            package,
            lake,
            inventory,
        })
    }

    /// Probe executables and the selected Lean toolchain.
    pub fn doctor(&self) -> Result<()> {
        for (tool, flag) in [
            ("cargo", "--version"),
            ("git", "--version"),
            ("charon", "toolchain-version"),
            ("aeneas", "-help"),
            ("lake", "--version"),
            ("lean", "--version"),
        ] {
            let output = run(Command::new(tool).arg(flag).current_dir(&self.lake))?;
            eprintln!("{tool} available {}", output.lines().next().unwrap_or(""));
        }
        Ok(())
    }

    fn model_dir(&self) -> PathBuf {
        self.lake.join(self.inventory.model.replace('.', "/"))
    }

    /// Extract into a temporary tree. With explicit write permission install only
    /// Types.lean and Funs.lean. Reject extra files even when writing.
    pub fn model(&self, write: bool) -> Result<()> {
        let i = &self.inventory;
        let temp = tempfile::tempdir()?;
        let llbc = temp
            .path()
            .join(format!("{}.llbc", i.package.replace('-', "_")));
        run(Command::new("charon")
            .current_dir(&self.package)
            .args(["cargo", "--preset=aeneas"])
            .arg(format!("--dest-file={}", llbc.display()))
            .args(["--", "-p", &i.package, "--locked", "--quiet"]))?;
        let sub = i.model.replace('.', "/");
        run(Command::new("aeneas")
            .current_dir(&self.package)
            .args(["-backend", "lean"])
            .arg(llbc)
            .arg("-dest")
            .arg(temp.path())
            .args([
                "-subdir",
                &format!("/{sub}"),
                "-split-files",
                "-namespace",
                &i.namespace,
            ]))?;
        let fresh = temp.path().join(sub);
        let dest = self.model_dir();
        let expected = BTreeSet::from(["Types.lean".to_string(), "Funs.lean".to_string()]);
        ensure!(
            outputs(&fresh)? == expected,
            "unsupported generated files or external templates"
        );
        if write {
            fs::create_dir_all(&dest)?;
        }
        let present =
            outputs(&dest).context("inspect generated directory or run model CONFIG --write")?;
        ensure!(
            present.is_subset(&expected),
            "unexpected files in {}",
            dest.display()
        );
        for name in expected {
            let data = fs::read(fresh.join(&name))?;
            let path = dest.join(name);
            if write {
                fs::write(path, data)?;
            } else {
                ensure!(
                    fs::read(&path).ok().as_ref() == Some(&data),
                    "stale {}, review and run model CONFIG --write",
                    path.display()
                );
            }
        }
        Ok(())
    }

    fn proof(&self) -> Result<String> {
        let src = read(
            &self
                .lake
                .join(self.inventory.module.replace('.', "/") + ".lean"),
        )?;
        for token in src.split(|c: char| !c.is_alphanumeric() && c != '_') {
            ensure!(
                !matches!(
                    token,
                    "sorry" | "admit" | "axiom" | "native_decide" | "extern" | "implemented_by"
                ),
                "forbidden proof token {token}"
            );
        }
        Ok(src)
    }

    /// Recheck extraction and placeholders before invoking Lake.
    pub fn build(&self) -> Result<()> {
        self.model(false)?;
        self.proof()?;
        run(Command::new("lake")
            .current_dir(&self.lake)
            .args(["build", &self.inventory.module]))?;
        Ok(())
    }

    /// Build and validate theorem statements, generated references and axiom dependencies.
    pub fn audit(&self) -> Result<Ledger> {
        self.build()?;
        let i = &self.inventory;
        let temp = tempfile::tempdir()?;
        let script = temp.path().join("Audit.lean");
        let output = temp.path().join("facts.json");
        fs::write(
            &script,
            include_str!("Audit.lean")
                .replace("PROOF_MODULE", &i.module)
                .replace("MODEL_MODULE", &i.model),
        )?;
        run(Command::new("lake")
            .current_dir(&self.lake)
            .args(["env", "lean"])
            .arg(script)
            .env("LEMMAKIT_OUT", &output))?;
        let facts: Vec<Fact> = serde_json::from_str(&read(&output)?)?;
        let mut theorems = std::collections::BTreeMap::new();
        let mut definitions = std::collections::BTreeMap::new();
        let funs = read(&self.model_dir().join("Funs.lean"))?;
        let types = read(&self.model_dir().join("Types.lean"))?;
        for p in &i.properties {
            let (_, name) = p.production.split_once("::").context("invalid symbol")?;
            let def = format!("{}.{name}", i.namespace);
            let block = funs
                .split("/-- ")
                .find(|b| b.starts_with(&format!("[{}]:", p.production)));
            ensure!(
                block.is_some_and(|b| b.lines().any(|l| l
                    .strip_prefix("def ")
                    .and_then(|s| s.split_whitespace().next())
                    == Some(name))),
                "{}: missing generated definition {def}",
                p.id
            );
            definitions.insert(p.id.clone(), def.clone());
            if let Some(t) = &p.theorem {
                let fact = facts
                    .iter()
                    .find(|f| &f.name == t)
                    .with_context(|| format!("missing compiled theorem {t}"))?;
                ensure!(
                    fact.generated.contains(&def),
                    "{t} must directly mention {def}"
                );
                let mut copy = fact.clone();
                copy.axioms.sort();
                copy.generated.sort();
                theorems.insert(p.id.clone(), copy);
            }
        }
        Ok(Ledger {
            inventory: i.clone(),
            proof_sha256: format!("{:x}", Sha256::digest(self.proof()?)),
            model_sha256: format!("{:x}", Sha256::digest(format!("{types}\0{funs}"))),
            definitions,
            theorems,
        })
    }

    /// Audit, then compare or explicitly refresh ledger.json beside the configuration.
    pub fn ledger(&self, write: bool) -> Result<Ledger> {
        let head = self.audit()?;
        let path = self.root.join("ledger.json");
        let data = head.render()?;
        if write {
            if path.try_exists()? {
                regular(&path)?;
            }
            fs::write(path, data)?;
        } else {
            ensure!(
                read(&path)? == data,
                "stale ledger.json, inspect audit then run ledger CONFIG --write"
            );
        }
        Ok(head)
    }

    /// Recheck the current ledger and compare to the same path at a Git revision.
    pub fn compare(&self, base: &str) -> Result<Vec<String>> {
        Ok(self
            .compare_report(base)?
            .iter()
            .map(ToString::to_string)
            .collect())
    }

    /// Check the current ledger and return structured differences against a Git baseline.
    pub fn compare_report(&self, base: &str) -> Result<Vec<Difference>> {
        let git = |args: &[&str]| run(Command::new("git").current_dir(&self.root).args(args));
        let sha = git(&[
            "rev-parse",
            "--verify",
            "--end-of-options",
            &format!("{base}^{{commit}}"),
        ])?;
        let data = git(&["show", &format!("{}:./ledger.json", sha.trim())])?;
        let old: Ledger = serde_json::from_str(&data)?;
        Ok(old.differences(&self.ledger(false)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flat_scope() {
        assert_eq!(
            public_symbols("fn internal() {} pub fn go() {}", "a").unwrap(),
            BTreeSet::from(["a::go".to_string()])
        );
        assert!(public_symbols("pub mod hidden;", "a").is_err());
    }
}
