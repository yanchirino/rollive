use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::error::{Result, SetupError};
use crate::format::{decode, encode};
use crate::setup::Setup;
use crate::setup_kind::SetupKind;
use crate::setup_summary::SetupSummary;
use crate::write_atomic::write_atomic;

const EXTENSION: &str = "rollive";
const ORDER_FILE: &str = "order.json";

/// Setups live as `<name>.rollive` files in one directory.
#[derive(Debug, Clone)]
pub struct SetupStore {
    dir: PathBuf,
}

impl SetupStore {
    pub fn open(dir: impl Into<PathBuf>) -> Result<Self> {
        let dir = dir.into();
        fs::create_dir_all(&dir)?;
        Ok(Self { dir })
    }

    fn path(&self, name: &str) -> Result<PathBuf> {
        let invalid =
            name.trim().is_empty() || name.contains(['/', '\\', ':']) || name.starts_with('.');
        if invalid {
            return Err(SetupError::InvalidName);
        }
        Ok(self.dir.join(format!("{name}.{EXTENSION}")))
    }

    /// Every setup in the order the user gave them, then the ones never ordered by name.
    pub fn list(&self) -> Result<Vec<String>> {
        let mut names: Vec<String> = fs::read_dir(&self.dir)?
            .filter_map(|entry| {
                let path = entry.ok()?.path();
                (path.extension()? == EXTENSION)
                    .then(|| path.file_stem()?.to_str().map(String::from))?
            })
            .collect();
        let order = self.order();
        let place = |name: &String| order.iter().position(|n| n == name).unwrap_or(order.len());
        names.sort_by(|a, b| (place(a), a).cmp(&(place(b), b)));
        Ok(names)
    }

    pub fn reorder(&self, names: &[String]) -> Result<()> {
        write_atomic(&self.dir.join(ORDER_FILE), &serde_json::to_vec(names)?)
    }

    /// An unreadable order is no order: the setups still have to be listed.
    fn order(&self) -> Vec<String> {
        fs::read(self.dir.join(ORDER_FILE))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    /// Lets `change` edit the saved order, if there is one.
    fn update_order(&self, change: impl FnOnce(&mut Vec<String>)) -> Result<()> {
        let mut order = self.order();
        if order.is_empty() {
            return Ok(());
        }
        change(&mut order);
        self.reorder(&order)
    }

    /// Summaries of every readable setup; unreadable files are skipped.
    pub fn summaries(&self) -> Result<Vec<SetupSummary>> {
        Ok(self
            .list()?
            .iter()
            .filter_map(|name| self.load(name).ok())
            .map(|setup| SetupSummary::from(&setup))
            .collect())
    }

    pub fn load(&self, name: &str) -> Result<Setup> {
        let path = self.path(name)?;
        let bytes = fs::read(&path).map_err(not_found(name))?;
        decode(&bytes)
    }

    pub fn save(&self, setup: &Setup) -> Result<()> {
        write_atomic(&self.path(&setup.name)?, &encode(setup)?)
    }

    pub fn create(&self, name: &str, kind: SetupKind, first_scene: &str) -> Result<Setup> {
        self.insert(Setup::new(name, kind, first_scene))
    }

    /// `copy_name` is the localized base name; a numeric suffix is added if taken.
    pub fn duplicate(&self, name: &str, copy_name: &str) -> Result<Setup> {
        let mut copy = self.load(name)?;
        copy.name = self.free_name(copy_name)?;
        self.insert(copy)
    }

    pub fn rename(&self, from: &str, to: &str) -> Result<Setup> {
        let mut setup = self.load(from)?;
        setup.name = to.into();
        let setup = self.insert(setup)?;
        fs::remove_file(self.path(from)?)?;
        self.update_order(|order| {
            for name in order.iter_mut().filter(|name| *name == from) {
                *name = to.into();
            }
        })?;
        Ok(setup)
    }

    pub fn delete(&self, name: &str) -> Result<()> {
        fs::remove_file(self.path(name)?).map_err(not_found(name))?;
        self.update_order(|order| order.retain(|n| n != name))
    }

    /// Copies an external `.rollive` into the store, renaming it if the name is taken.
    pub fn import(&self, file: &Path) -> Result<Setup> {
        let mut setup = decode(&fs::read(file)?)?;
        setup.name = self.free_name(&setup.name)?;
        self.insert(setup)
    }

    pub fn export(&self, name: &str, file: &Path) -> Result<()> {
        write_atomic(file, &encode(&self.load(name)?)?)
    }

    fn insert(&self, setup: Setup) -> Result<Setup> {
        if self.path(&setup.name)?.exists() {
            return Err(SetupError::Exists(setup.name));
        }
        self.save(&setup)?;
        Ok(setup)
    }

    fn free_name(&self, base: &str) -> Result<String> {
        let taken = self.list()?;
        Ok((1..=taken.len() + 1)
            .map(|n| {
                if n == 1 {
                    base.to_string()
                } else {
                    format!("{base} ({n})")
                }
            })
            .find(|candidate| !taken.contains(candidate))
            .unwrap_or_default())
    }
}

fn not_found(name: &str) -> impl FnOnce(io::Error) -> SetupError + '_ {
    move |e| match e.kind() {
        io::ErrorKind::NotFound => SetupError::NotFound(name.into()),
        _ => e.into(),
    }
}
