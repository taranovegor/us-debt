use std::cell::Cell;
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use anyhow::{Context, Result};

/// Last published debt amount, in whole dollars, kept in a file between restarts.
pub struct LastAmount {
    file: PathBuf,
    /// `None` if nothing was published yet.
    value: Cell<Option<u64>>,
}

impl LastAmount {
    /// Creates the parent directory of the file. A missing file means no published amount.
    pub fn load(file: PathBuf) -> Result<Self> {
        if let Some(directory) = file.parent() {
            fs::create_dir_all(directory)
                .with_context(|| format!("cannot create {}", directory.display()))?;
        }
        let value = match fs::read_to_string(&file) {
            Ok(text) => Some(
                text.trim()
                    .parse()
                    .with_context(|| format!("invalid amount in {}", file.display()))?,
            ),
            Err(error) if error.kind() == ErrorKind::NotFound => None,
            Err(error) => {
                return Err(error).with_context(|| format!("cannot read {}", file.display()));
            }
        };
        Ok(Self {
            file,
            value: Cell::new(value),
        })
    }

    pub fn get(&self) -> Option<u64> {
        self.value.get()
    }

    /// The new amount stays in memory even if the file cannot be written.
    pub fn set(&self, amount: u64) -> Result<()> {
        self.value.set(Some(amount));
        fs::write(&self.file, amount.to_string())
            .with_context(|| format!("cannot write {}", self.file.display()))
    }
}

#[cfg(test)]
mod tests {
    use std::env;
    use std::process;

    use super::*;

    #[test]
    fn keeps_amount_between_restarts() {
        let directory = env::temp_dir().join(format!("us-debt-test-{}", process::id()));
        let file = directory.join("last-amount");

        let first = LastAmount::load(file.clone()).unwrap();
        assert_eq!(first.get(), None);
        first.set(42).unwrap();
        let restored = LastAmount::load(file).unwrap().get();
        fs::remove_dir_all(directory).unwrap();

        assert_eq!(restored, Some(42));
    }
}
