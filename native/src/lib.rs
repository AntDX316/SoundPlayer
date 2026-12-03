//! Library file access for the native desktop host.
use std::{
    collections::HashSet,
    fs::File,
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

use tempfile::NamedTempFile;

#[derive(Default)]
pub struct FileAccess {
    readable: HashSet<PathBuf>,
    writable: HashSet<PathBuf>,
}

pub enum Access {
    Read,
    Write,
}

impl FileAccess {
    /// Called with the path returned by the native file dialog.
    pub fn grant(&mut self, path: &Path, access: Access) -> io::Result<()> {
        if !path.is_absolute()
            || !path
                .extension()
                .is_some_and(|s| s.eq_ignore_ascii_case("zip"))
        {
            return Err(io::Error::other("Choose a ZIP library"));
        }
        match access {
            Access::Read => &mut self.readable,
            Access::Write => &mut self.writable,
        }
        .insert(path.to_owned());
        Ok(())
    }

    pub fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        if !self.readable.contains(path) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Choose this library through the Open dialog first",
            ));
        }
        const LIMIT: u64 = 2 << 30;
        let file = File::open(path)?;
        let too_large = || io::Error::other("Library archive exceeds 2 GB");
        if file.metadata()?.len() > LIMIT {
            return Err(too_large());
        }
        let mut bytes = Vec::new();
        file.take(LIMIT + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > LIMIT {
            return Err(too_large());
        }
        Ok(bytes)
    }

    pub fn write(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        if !self.writable.contains(path) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Choose this destination through the Save dialog first",
            ));
        }
        let mut temporary = NamedTempFile::new_in(
            path.parent()
                .ok_or_else(|| io::Error::other("Missing parent directory"))?,
        )?;
        temporary.write_all(bytes)?;
        temporary.persist(path)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_grants_and_atomic_replacement() -> io::Result<()> {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("library.ZIP");
        let mut gate = FileAccess::default();
        assert!(gate
            .grant(&path.with_extension("exe"), Access::Write)
            .is_err());
        assert!(gate.write(&path, b"denied").is_err());
        gate.grant(&path, Access::Write)?;
        gate.write(&path, b"original")?;
        gate.write(&path, b"replacement")?;
        assert!(gate.read(&path).is_err());
        gate.grant(&path, Access::Read)?;
        assert_eq!(gate.read(&path)?, b"replacement");
        let entries = std::fs::read_dir(directory.path())?
            .map(|entry| entry.map(|file| file.file_name()))
            .collect::<io::Result<Vec<_>>>()?;
        assert_eq!(entries, [path.file_name().unwrap()]);
        File::options()
            .write(true)
            .open(&path)?
            .set_len((2 << 30) + 1)?;
        assert!(gate.read(&path).unwrap_err().to_string().contains("2 GB"));
        Ok(())
    }
}
