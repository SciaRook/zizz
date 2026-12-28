use super::*;
use crate::cli::{CharsetChoice, ColorChoice, Format, Style};

fn vars<'a>(pairs: &'a [(&str, &str)]) -> impl Fn(&str) -> Option<String> + 'a {
    move |name| {
        pairs
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| (*value).to_string())
    }
}

#[test]
fn config_path_cases() {
    let file = |dir: &str| Some(Path::new(dir).join("zizz").join("config.toml"));
    let appdata = [("APPDATA", r"C:\Users\me\AppData\Roaming")];
    let xdg = [("XDG_CONFIG_HOME", "/xdg"), ("HOME", "/home/me")];
    let relative_xdg = [("XDG_CONFIG_HOME", "relative"), ("HOME", "/home/me")];
    let home = [("HOME", "/home/me")];

    assert_eq!(
        config_path(true, vars(&appdata)),
        file(r"C:\Users\me\AppData\Roaming")
    );
    assert_eq!(config_path(false, vars(&xdg)), file("/xdg"));
    assert_eq!(
        config_path(false, vars(&relative_xdg)),
        file("/home/me/.config")
    );
    assert_eq!(config_path(false, vars(&home)), file("/home/me/.config"));
    assert_eq!(config_path(false, vars(&[])), None);
}

#[test]
fn parse_reads_the_look() {
    let look = parse("style = \"bar\"\nformat = \"clock\"\nquiet = true\n").unwrap();

    assert_eq!(
        look,
        Look {
            style: Some(Style::Bar),
            format: Some(Format::Clock),
            quiet: Some(true),
            ..Look::default()
        }
    );
    assert_eq!(parse("").unwrap(), Look::default());
}

#[test]
fn parse_rejects_mistakes() {
    for text in ["style = \"bars\"", "colour = \"never\"", "style = "] {
        assert!(parse(text).is_err(), "{text:?}");
    }
}

#[test]
fn flags_beat_the_config_file() {
    let flags = Look {
        style: Some(Style::Spinner),
        ..Look::default()
    };
    let file = Look {
        style: Some(Style::Bar),
        format: Some(Format::Clock),
        ..Look::default()
    };

    assert_eq!(
        flags.or(file),
        Look {
            style: Some(Style::Spinner),
            format: Some(Format::Clock),
            ..Look::default()
        }
    );
}

#[test]
fn from_env_reads_every_setting() {
    let set = [
        ("ZIZZ_COLOR", "never"),
        ("ZIZZ_STYLE", "Bar"),
        ("ZIZZ_FORMAT", "SECONDS"),
        ("ZIZZ_CHARSET", "ascii"),
        ("ZIZZ_QUIET", "yes"),
    ];

    assert_eq!(
        from_env(vars(&set)).unwrap(),
        Look {
            color: Some(ColorChoice::Never),
            style: Some(Style::Bar),
            format: Some(Format::Seconds),
            charset: Some(CharsetChoice::Ascii),
            quiet: Some(true),
        }
    );
}

#[test]
fn from_env_skips_unset_and_empty() {
    let set = [("ZIZZ_STYLE", ""), ("ZIZZ_QUIET", "0")];

    assert_eq!(
        from_env(vars(&set)).unwrap(),
        Look {
            quiet: Some(false),
            ..Look::default()
        }
    );
    assert_eq!(from_env(vars(&[])).unwrap(), Look::default());
}

#[test]
fn from_env_rejects_unknown_values() {
    let bad_color = from_env(vars(&[("ZIZZ_COLOR", "sometimes")])).unwrap_err();
    let bad_quiet = from_env(vars(&[("ZIZZ_QUIET", "maybe")])).unwrap_err();

    assert_eq!(
        bad_color.to_string(),
        "ZIZZ_COLOR: invalid value 'sometimes' (expected auto, always, never)"
    );
    assert_eq!(
        bad_quiet.to_string(),
        "ZIZZ_QUIET: invalid value 'maybe' (expected 1, true, yes, 0, false, no)"
    );
}

#[test]
fn flags_beat_env_beat_file() {
    let flags = Look {
        quiet: Some(false),
        ..Look::default()
    };
    let env = Look {
        style: Some(Style::Spinner),
        quiet: Some(true),
        ..Look::default()
    };
    let file = Look {
        style: Some(Style::Bar),
        format: Some(Format::Clock),
        quiet: Some(true),
        ..Look::default()
    };

    assert_eq!(
        flags.or(env.or(file)),
        Look {
            style: Some(Style::Spinner),
            format: Some(Format::Clock),
            quiet: Some(false),
            ..Look::default()
        }
    );
}
