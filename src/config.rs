//! Settings from the environment and the config file, each read into a
//! [`Look`].

use std::path::{Path, PathBuf};
use std::{env, error, fmt, fs, io};

use clap::ValueEnum;

use crate::cli::Look;

/// Why the config file couldn't be used.
#[derive(Debug)]
pub enum ConfigError {
    /// The file exists but couldn't be read.
    Read(PathBuf, io::Error),
    /// The file isn't valid TOML, or has unknown keys or values.
    Parse(PathBuf, toml::de::Error),
    /// A `ZIZZ_*` variable has a value zizz doesn't know.
    Env {
        name: &'static str,
        value: String,
        expected: String,
    },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Read(path, error) => write!(f, "{}: {error}", path.display()),
            // toml's message ends with a newline. `eprintln!` adds its own
            ConfigError::Parse(path, error) => {
                write!(f, "{}: {}", path.display(), error.to_string().trim_end())
            }
            ConfigError::Env {
                name,
                value,
                expected,
            } => write!(f, "{name}: invalid value '{value}' (expected {expected})"),
        }
    }
}

impl error::Error for ConfigError {}

/// Reads the `ZIZZ_*` variables and the config file, with the variables
/// taking priority.
pub fn load() -> Result<Look, ConfigError> {
    let var = |name: &str| env::var(name).ok();
    let from_env = from_env(var)?;
    let from_file = match non_empty(var("ZIZZ_CONFIG")) {
        // A file the user named on purpose must exist.
        Some(path) => read(Path::new(&path), false)?,
        None => match config_path(cfg!(windows), var) {
            Some(path) => read(&path, true)?,
            None => Look::default(),
        },
    };
    Ok(from_env.or(from_file))
}

/// The settings in `ZIZZ_STYLE`, `ZIZZ_FORMAT`, `ZIZZ_COLOR`,
/// `ZIZZ_CHARSET`, and `ZIZZ_QUIET`. Unset or empty means not set.
fn from_env(var: impl Fn(&str) -> Option<String>) -> Result<Look, ConfigError> {
    Ok(Look {
        color: choice("ZIZZ_COLOR", &var)?,
        style: choice("ZIZZ_STYLE", &var)?,
        format: choice("ZIZZ_FORMAT", &var)?,
        charset: choice("ZIZZ_CHARSET", &var)?,
        quiet: switch("ZIZZ_QUIET", &var)?,
    })
}

/// Reads one variable as a value of a flag's enum, ignoring case.
fn choice<T: ValueEnum>(
    name: &'static str,
    var: impl Fn(&str) -> Option<String>,
) -> Result<Option<T>, ConfigError> {
    let Some(value) = non_empty(var(name)) else {
        return Ok(None);
    };
    T::from_str(&value, true).map(Some).map_err(|_| {
        let names: Vec<String> = T::value_variants()
            .iter()
            .filter_map(|variant| variant.to_possible_value())
            .map(|possible| possible.get_name().to_string())
            .collect();
        ConfigError::Env {
            name,
            value,
            expected: names.join(", "),
        }
    })
}

/// Reads one variable as yes or no.
fn switch(
    name: &'static str,
    var: impl Fn(&str) -> Option<String>,
) -> Result<Option<bool>, ConfigError> {
    let Some(value) = non_empty(var(name)) else {
        return Ok(None);
    };
    match value.to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" => Ok(Some(true)),
        "0" | "false" | "no" => Ok(Some(false)),
        _ => Err(ConfigError::Env {
            name,
            value,
            expected: "1, true, yes, 0, false, no".to_string(),
        }),
    }
}

fn non_empty(value: Option<String>) -> Option<String> {
    value.filter(|value| !value.is_empty())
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

fn read(path: &Path, missing_ok: bool) -> Result<Look, ConfigError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if missing_ok && error.kind() == io::ErrorKind::NotFound => {
            return Ok(Look::default());
        }
        Err(error) => return Err(ConfigError::Read(path.to_path_buf(), error)),
    };
    parse(&text).map_err(|error| ConfigError::Parse(path.to_path_buf(), error))
}

fn parse(text: &str) -> Result<Look, toml::de::Error> {
    toml::from_str(text)
}

#[cfg(test)]
mod tests;
