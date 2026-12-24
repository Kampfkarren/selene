use std::{
    fmt::Display,
    fs,
    path::{Path, PathBuf},
};

use selene_lib::{
    standard_library::{v1, StandardLibrary},
    CheckerConfig,
};

#[derive(Debug)]
pub enum StandardLibraryError {
    BaseStd {
        name: String,
    },

    CircularBase {
        chain: Vec<String>,
    },

    Io {
        source: std::io::Error,
        path: PathBuf,
    },

    NotFound {
        name: String,
    },

    Roblox(color_eyre::eyre::Report),

    Toml {
        source: Box<toml::de::Error>,
        path: PathBuf,
    },

    Yml {
        source: serde_yaml::Error,
        path: PathBuf,
    },
}

impl Display for StandardLibraryError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StandardLibraryError::BaseStd { name } => {
                write!(
                    formatter,
                    "failed to collect base standard library `{name}`",
                )
            }

            StandardLibraryError::CircularBase { chain } => {
                write!(
                    formatter,
                    "standard library has a circular `base`: {}",
                    chain
                        .iter()
                        .map(|name| format!("`{name}`"))
                        .collect::<Vec<_>>()
                        .join(" -> "),
                )
            }

            StandardLibraryError::Io { source, path } => {
                write!(
                    formatter,
                    "failed to read file `{}`: {source}",
                    path.display(),
                )
            }

            StandardLibraryError::NotFound { name } => {
                write!(formatter, "failed to find standard library: {name}")
            }

            StandardLibraryError::Roblox(report) => {
                write!(
                    formatter,
                    "failed to collect roblox standard library: {report}",
                )
            }

            StandardLibraryError::Toml { source, path } => {
                write!(
                    formatter,
                    "failed to parse toml file `{}`: {}",
                    path.display(),
                    source.message(),
                )
            }

            StandardLibraryError::Yml { source, path } => {
                write!(
                    formatter,
                    "failed to parse yml file `{}`: {source}",
                    path.display(),
                )
            }
        }
    }
}

pub fn collect_standard_library<V>(
    config: &CheckerConfig<V>,
    standard_library_name: &str,
    directory: &Path,
    config_directory: &Option<PathBuf>,
) -> Result<Option<StandardLibrary>, StandardLibraryError> {
    collect_with_base_chain(
        config,
        standard_library_name,
        directory,
        config_directory,
        &mut Vec::new(),
    )
}

// `base_chain` holds the libraries whose `base` is currently being resolved.
// It is a stack rather than a set of everything seen, since it is valid for
// several libraries to share the same base.
fn collect_with_base_chain<V>(
    config: &CheckerConfig<V>,
    standard_library_name: &str,
    directory: &Path,
    config_directory: &Option<PathBuf>,
    base_chain: &mut Vec<String>,
) -> Result<Option<StandardLibrary>, StandardLibraryError> {
    let mut standard_library: Option<StandardLibrary> = None;

    for segment in standard_library_name.split('+') {
        let segment_library =
            match from_name(config, segment, directory, config_directory, base_chain)? {
                Some(segment_library) => segment_library,
                None => {
                    if cfg!(feature = "roblox") && segment == "roblox" {
                        collect_roblox_standard_library(config, directory)
                            .map_err(StandardLibraryError::Roblox)?
                    } else {
                        return Err(StandardLibraryError::NotFound {
                            name: segment.to_owned(),
                        });
                    }
                }
            };

        match standard_library.as_mut() {
            Some(standard_library) => {
                standard_library.extend(segment_library);
            }

            None => {
                standard_library = Some(segment_library);
            }
        }
    }

    Ok(standard_library)
}

#[cfg(feature = "roblox")]
fn collect_roblox_standard_library<V>(
    config: &CheckerConfig<V>,
    directory: &Path,
) -> color_eyre::Result<StandardLibrary> {
    crate::roblox::collect_roblox_standard_library(config, directory)
}

#[cfg(not(feature = "roblox"))]
fn collect_roblox_standard_library<V>(
    _config: &CheckerConfig<V>,
    _directory: &Path,
) -> color_eyre::Result<StandardLibrary> {
    unreachable!()
}

fn from_name<V>(
    config: &CheckerConfig<V>,
    standard_library_name: &str,
    directory: &Path,
    config_directory: &Option<PathBuf>,
    base_chain: &mut Vec<String>,
) -> Result<Option<StandardLibrary>, StandardLibraryError> {
    if let Some(start) = base_chain
        .iter()
        .position(|name| name == standard_library_name)
    {
        let mut chain = base_chain[start..].to_vec();
        chain.push(standard_library_name.to_owned());
        return Err(StandardLibraryError::CircularBase { chain });
    }

    let mut library: Option<StandardLibrary> = None;

    let mut directories = vec![directory];
    if let Some(directory) = config_directory {
        directories.push(directory);
    };

    for directory in directories {
        let toml_file = directory.join(format!("{standard_library_name}.toml"));
        if toml_file.exists() {
            let content =
                fs::read_to_string(&toml_file).map_err(|error| StandardLibraryError::Io {
                    source: error,
                    path: toml_file.clone(),
                })?;

            let v1_library: v1::StandardLibrary =
                toml::from_str(&content).map_err(|error| StandardLibraryError::Toml {
                    source: Box::new(error),
                    path: toml_file.clone(),
                })?;

            library = Some(v1_library.into());
            break;
        } else {
            let mut yaml_file = directory.join(format!("{standard_library_name}.yml"));
            if !yaml_file.exists() {
                yaml_file = directory.join(format!("{standard_library_name}.yaml"));
            }

            if yaml_file.exists() {
                let content =
                    fs::read_to_string(&yaml_file).map_err(|error| StandardLibraryError::Io {
                        source: error,
                        path: yaml_file.clone(),
                    })?;

                library = Some(serde_yaml::from_str(&content).map_err(|error| {
                    StandardLibraryError::Yml {
                        source: error,
                        path: yaml_file.clone(),
                    }
                })?);

                break;
            }
        }
    }

    match library {
        Some(mut library) => {
            if let Some(base_name) = &library.base {
                base_chain.push(standard_library_name.to_owned());

                let base = collect_with_base_chain(
                    config,
                    base_name,
                    directory,
                    config_directory,
                    base_chain,
                )
                .map_err(|error| match error {
                    StandardLibraryError::CircularBase { .. } => error,
                    _ => StandardLibraryError::BaseStd {
                        name: base_name.clone(),
                    },
                })?;

                base_chain.pop();

                if let Some(base) = base {
                    library.extend(base);
                }
            }

            Ok(Some(library))
        }
        None => Ok(StandardLibrary::from_name(standard_library_name)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn collect(name: &str) -> Result<Option<StandardLibrary>, StandardLibraryError> {
        collect_standard_library(
            &CheckerConfig::<toml::Value>::default(),
            name,
            Path::new("./tests/standard_library_base"),
            &None,
        )
    }

    fn circular_chain(name: &str) -> Vec<String> {
        match collect(name) {
            Err(StandardLibraryError::CircularBase { chain }) => chain,
            other => panic!("expected a circular base error, got {other:?}"),
        }
    }

    #[test]
    fn circular_base_is_an_error() {
        assert_eq!(circular_chain("itself"), ["itself", "itself"]);
        assert_eq!(
            circular_chain("mutual_a"),
            ["mutual_a", "mutual_b", "mutual_a"]
        );
        assert_eq!(
            circular_chain("enters_cycle"),
            ["mutual_a", "mutual_b", "mutual_a"]
        );
        // A local file shadows the built in library of the same name
        assert_eq!(circular_chain("lua52"), ["lua52", "lua52"]);
    }

    #[test]
    fn shared_base_is_not_circular() {
        let library = collect("shared_a+shared_b").unwrap().unwrap();

        for global in ["from_a", "from_b", "print"] {
            assert!(library.globals.contains_key(global), "missing {global}");
        }
    }
}
