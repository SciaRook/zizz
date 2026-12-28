//! The config file: where it lives, and reading it into a [`Look`].

use std::path::{Path, PathBuf};
use std::{env, error, fmt, fs, io};

use crate::cli::Look;

/// Why the config file couldn't be used.
#[derive(Debug)]
pub enum ConfigError {
    /// The file exists but couldn't be read.
    Read(PathBuf, io::Error),
    /// The file isn't valid TOML, or has unknown keys or values.
    Parse(PathBuf, toml::de::Error),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Read(path, error) => write!(f, "{}: {error}", path.display()),
            // toml's message ends with a newline. `eprintln!` adds its own
            ConfigError::Parse(path, error) => {
                write!(f, "{}: {}", path.display(), error.to_string().trim_end())
            }
        }
    }
}

impl error::Error for ConfigError {}

/// Reads the config file. A missing file, or no known config folder, gives
/// an empty [`Look`]
pub fn load() -> Result<Look, ConfigError> {
    match config_path(cfg!(windows), |name| env::var(name).ok()) {
        Some(path) => read(&path),
        None => Ok(Look::default()),
    }
}

/// Where the config file is: `%APPDATA%\zizz\config.toml` on Windows,
/// `$XDG_CONFIG_HOME/zizz/config.toml` or `~/.config/zizz/config.toml`
/// elsewhere.
fn config_path(windows: bool, var: impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let folder = if windows {
        var("APPDATA").map(PathBuf::from)
    } else {
        // The XDG spec says to ignore relative paths here.
        var("XDG_CONFIG_HOME")
            .filter(|dir| dir.starts_with('/'))
            .map(PathBuf::from)
            .or_else(|| var("HOME").map(|home| Path::new(&home).join(".config")))
    };
    folder.map(|dir| dir.join("zizz").join("config.toml"))
}

fn read(path: &Path) -> Result<Look, ConfigError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Look::default()),
        Err(error) => return Err(ConfigError::Read(path.to_path_buf(), error)),
    };
    parse(&text).map_err(|error| ConfigError::Parse(path.to_path_buf(), error))
}

fn parse(text: &str) -> Result<Look, toml::de::Error> {
    toml::from_str(text)
}

#[cfg(test)]
mod tests;
