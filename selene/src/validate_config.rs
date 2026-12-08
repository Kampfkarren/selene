use std::{
    collections::HashMap,
    fmt::Display,
    path::{Path, PathBuf},
};

use selene_lib::CheckerConfig;
use serde::{Deserialize, Serialize};

use crate::standard_library::StandardLibraryError;

#[derive(Debug, Serialize)]
pub struct InvalidConfigError {
    #[serde(serialize_with = "serialize_error_to_string")]
    error: ConfigError,
    source: PathBuf,
    range: Option<ErrorRange>,
}

fn serialize_error_to_string<S: serde::Serializer>(
    error: &ConfigError,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_str(&error.to_string())
}

#[derive(Debug)]
pub enum ConfigError {
    StandardLibrary(StandardLibraryError),

    UnknownLint { name: String },

    TopLevelKeyInLints { name: String, header: &'static str },
}

impl Display for ConfigError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::StandardLibrary(error) => error.fmt(formatter),

            ConfigError::UnknownLint { name } => write!(formatter, "unknown lint `{name}`"),

            ConfigError::TopLevelKeyInLints { name, header } => write!(
                formatter,
                "`{name}` is under `[{header}]`, so it's being read as a lint. move it above the `[{header}]` header",
            ),
        }
    }
}

impl From<StandardLibraryError> for ConfigError {
    fn from(error: StandardLibraryError) -> Self {
        ConfigError::StandardLibrary(error)
    }
}

// TOML puts every key written after a `[lints]` header into that table, so one of these
// showing up there was meant for the top level.
const TOP_LEVEL_KEYS: &[&str] = &["config", "exclude", "roblox-std-source", "std"];

#[derive(Deserialize)]
struct SpannedLintsTable {
    #[serde(default)]
    lints: HashMap<toml::Spanned<String>, toml::Spanned<toml::Value>>,
    #[serde(default)]
    rules: HashMap<toml::Spanned<String>, toml::Spanned<toml::Value>>,
}

/// Every key under `[lints]` (or its `[rules]` alias) that isn't a lint, in file order.
/// Reads the TOML loosely, so this also works on a config that fails to deserialize
/// into a `CheckerConfig`.
pub fn lint_table_problems(config_contents: &str) -> Vec<(ConfigError, ErrorRange)> {
    let Ok(table) = toml::from_str::<SpannedLintsTable>(config_contents) else {
        return Vec::new();
    };

    let mut problems = Vec::new();

    for (header, entries) in [("lints", table.lints), ("rules", table.rules)] {
        for (key, value) in entries {
            let range = ErrorRange {
                start: key.span().start,
                end: value.span().end,
            };

            let name = key.into_inner();

            if TOP_LEVEL_KEYS.contains(&name.as_str()) {
                problems.push((ConfigError::TopLevelKeyInLints { name, header }, range));
            } else if !lint_exists(&name) {
                problems.push((ConfigError::UnknownLint { name }, range));
            }
        }
    }

    problems.sort_by_key(|(_, range)| range.start);
    problems
}

fn lint_exists(name: &str) -> bool {
    // Builds without the Roblox feature still accept Roblox configs.
    selene_lib::lint_exists(name) || (cfg!(not(feature = "roblox")) && name.starts_with("roblox_"))
}

#[derive(Debug, Serialize)]
pub struct ErrorRange {
    start: usize,
    end: usize,
}

impl InvalidConfigError {
    pub fn write_rich_output(
        &self,
        writer: &mut impl termcolor::WriteColor,
    ) -> std::io::Result<()> {
        let codespan_files = codespan_reporting::files::SimpleFile::new(
            self.source
                .file_name()
                .unwrap()
                .to_string_lossy()
                .to_string(),
            std::fs::read_to_string(&self.source)?,
        );

        let mut diagnostic = codespan_reporting::diagnostic::Diagnostic::error()
            .with_message(self.error.to_string());

        if let Some(range) = &self.range {
            diagnostic =
                diagnostic.with_labels(vec![codespan_reporting::diagnostic::Label::primary(
                    (),
                    range.start..range.end,
                )]);
        }

        match codespan_reporting::term::emit(
            writer,
            &codespan_reporting::term::Config::default(),
            &codespan_files,
            &diagnostic,
        ) {
            Ok(_) => {}
            Err(codespan_reporting::files::Error::Io(io_error)) => return Err(io_error),
            Err(error) => unreachable!("unexpected codespan error: {error:#?}"),
        }

        Ok(())
    }
}

impl From<std::ops::Range<usize>> for ErrorRange {
    fn from(range: std::ops::Range<usize>) -> Self {
        Self {
            start: range.start,
            end: range.end,
        }
    }
}

impl From<serde_yaml::Location> for ErrorRange {
    fn from(location: serde_yaml::Location) -> Self {
        Self {
            start: location.index(),
            end: location.index(),
        }
    }
}

pub fn validate_config(
    config_path: &Path,
    config_contents: &str,
    directory: &Path,
) -> Result<(), Box<InvalidConfigError>> {
    let config_path_absolute = match config_path.canonicalize() {
        Ok(path) => path,
        Err(_) => config_path.to_path_buf(),
    };

    let mut lint_table_problems = lint_table_problems(config_contents);

    // A top-level key under `[lints]` usually also fails to deserialize, with an error
    // like "wanted string or table" that doesn't point at the real mistake.
    if let Some(index) = lint_table_problems
        .iter()
        .position(|(error, _)| matches!(error, ConfigError::TopLevelKeyInLints { .. }))
    {
        let (error, range) = lint_table_problems.swap_remove(index);

        return Err(Box::new(InvalidConfigError {
            error,
            source: config_path.to_path_buf(),
            range: Some(range),
        }));
    }

    let config = match toml::from_str::<CheckerConfig<toml::Value>>(config_contents) {
        Ok(config) => config,
        Err(error) => {
            return Err(Box::new(InvalidConfigError {
                source: config_path.to_path_buf(),
                range: error.span().map(Into::into),
                error: StandardLibraryError::Toml {
                    source: Box::new(error),
                    path: config_path.to_path_buf(),
                }
                .into(),
            }));
        }
    };

    if !lint_table_problems.is_empty() {
        let (error, range) = lint_table_problems.remove(0);

        return Err(Box::new(InvalidConfigError {
            error,
            source: config_path.to_path_buf(),
            range: Some(range),
        }));
    }

    let spanned_config = toml::from_str::<HashMap<toml::Spanned<String>, toml::Spanned<toml::Value>>>(config_contents).expect("we should always be able to deserialize into a table if we can deserialize into a CheckerConfig");

    let std_range = spanned_config.get_key_value("std").map(|(key, value)| {
        let start = key.span().start;
        let end = value.span().end;

        ErrorRange { start, end }
    });

    let Err(error) =
        crate::standard_library::collect_standard_library(&config, config.std(), directory, &None)
    else {
        return Ok(());
    };

    match error {
        StandardLibraryError::BaseStd { .. } => Err(Box::new(InvalidConfigError {
            error: error.into(),
            source: config_path_absolute,
            range: std_range,
        })),

        StandardLibraryError::NotFound { .. } => Err(Box::new(InvalidConfigError {
            source: config_path_absolute,
            range: std_range,
            error: error.into(),
        })),

        StandardLibraryError::Io { ref path, .. } => Err(Box::new(InvalidConfigError {
            source: path.clone(),
            range: None,
            error: error.into(),
        })),

        StandardLibraryError::Roblox(..) => Err(Box::new(InvalidConfigError {
            source: config_path_absolute,
            range: std_range,
            error: error.into(),
        })),

        StandardLibraryError::Toml {
            ref source,
            ref path,
        } => Err(Box::new(InvalidConfigError {
            source: path.clone(),
            range: source.span().map(Into::into),
            error: error.into(),
        })),

        StandardLibraryError::Yml {
            ref source,
            ref path,
        } => Err(Box::new(InvalidConfigError {
            source: path.clone(),
            range: source.location().map(Into::into),
            error: error.into(),
        })),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_config_tests() {
        let mut tests_pass = true;

        for validate_config_test in std::fs::read_dir("./tests/validate_config").unwrap() {
            let validate_config_test = validate_config_test.unwrap();

            let config_path = validate_config_test.path().join("selene.toml");
            let config_contents = std::fs::read_to_string(&config_path).unwrap();

            let Err(validate_result) =
                validate_config(&config_path, &config_contents, &validate_config_test.path())
            else {
                tests_pass = false;

                eprintln!(
                    "{} did not error",
                    validate_config_test.file_name().to_string_lossy()
                );

                continue;
            };

            let mut rich_output_buffer = termcolor::NoColor::new(Vec::new());
            validate_result
                .write_rich_output(&mut rich_output_buffer)
                .unwrap();
            let rich_output = String::from_utf8(rich_output_buffer.into_inner()).unwrap();

            let expected_rich_output =
                std::fs::read_to_string(validate_config_test.path().join("rich_output.txt"));

            if let Ok(expected_rich_output) = expected_rich_output {
                if rich_output != expected_rich_output {
                    tests_pass = false;

                    eprintln!(
                        "validate_config test failed: {}\n{}",
                        validate_config_test.file_name().to_string_lossy(),
                        pretty_assertions::StrComparison::new(&rich_output, &expected_rich_output)
                    );
                }
            } else {
                std::fs::write(
                    validate_config_test.path().join("rich_output.txt"),
                    rich_output,
                )
                .unwrap();
            }
        }

        assert!(
            tests_pass,
            "validate_config tests failed: rerun with --nocapture to see output"
        );
    }
}
