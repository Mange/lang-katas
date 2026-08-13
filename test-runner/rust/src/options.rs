use std::{ffi::OsString, path::PathBuf};

#[derive(Debug, PartialEq)]
pub(crate) struct Options {
    pub(crate) binary: OsString,
    pub(crate) binary_args: Vec<OsString>,
    pub(crate) test_files: Vec<PathBuf>,
}

pub(crate) enum OptionsParsingResult {
    Success(Options),
    Help {
        program_name: OsString,
    },
    Error {
        program_name: OsString,
        message: String,
    },
}

pub(crate) fn parse(args: &[OsString]) -> OptionsParsingResult {
    enum ParseMode {
        Binary,
        BinaryArgs,
        TestFiles,
    }
    let mut mode: ParseMode = ParseMode::Binary;

    let mut binary: Option<OsString> = None;
    let mut binary_args: Vec<OsString> = vec![];
    let mut test_files: Vec<PathBuf> = vec![];

    // First argument should always be present.
    assert!(!args.is_empty());
    let program_name = args[0].clone();

    if args.len() < 2 {
        return OptionsParsingResult::Error {
            program_name,
            message: "Not enough arguments provided.".to_string(),
        };
    }

    for arg in args.iter().skip(1) {
        match mode {
            ParseMode::Binary => {
                if arg == "--help" {
                    return OptionsParsingResult::Help { program_name };
                }

                if arg == "--" {
                    return OptionsParsingResult::Error {
                        program_name,
                        message: "Binary name not specified.".to_string(),
                    };
                }
                binary.replace(arg.to_owned());
                mode = ParseMode::BinaryArgs;
            }
            ParseMode::BinaryArgs => {
                if arg == "--" {
                    mode = ParseMode::TestFiles;
                } else {
                    binary_args.push(arg.to_owned());
                }
            }
            ParseMode::TestFiles => {
                test_files.push(PathBuf::from(arg));
            }
        }
    }

    let Some(binary) = binary else {
        return OptionsParsingResult::Error {
            program_name,
            message: "No binary specified.".to_string(),
        };
    };

    if test_files.is_empty() {
        return OptionsParsingResult::Error {
            program_name,
            message: "No test files specified.".to_string(),
        };
    }

    OptionsParsingResult::Success(Options {
        binary,
        binary_args,
        test_files,
    })
}

#[test]
fn test_parse_all() {
    let args: Vec<OsString> = vec![
        "my-program".into(),
        "bin".into(),
        "--help".into(),
        "--".into(),
        "tests/one.txt".into(),
        "tests/two.txt".into(),
    ];

    let options = match parse(&args) {
        OptionsParsingResult::Success(opts) => opts,
        OptionsParsingResult::Help { .. } => panic!("Should have returned options"),
        OptionsParsingResult::Error { message, .. } => panic!("Got error: {}", message),
    };

    assert_eq!(
        options,
        Options {
            binary: "bin".into(),
            binary_args: vec!["--help".into()],
            test_files: vec!["tests/one.txt".into(), "tests/two.txt".into()],
        }
    );
}

#[test]
fn test_parse_no_args() {
    let args: Vec<OsString> = vec![
        "my-program".into(),
        "bin".into(),
        "--".into(),
        "one.txt".into(),
    ];

    let options = match parse(&args) {
        OptionsParsingResult::Success(opts) => opts,
        OptionsParsingResult::Help { .. } => panic!("Should have returned options"),
        OptionsParsingResult::Error { message, .. } => panic!("Got error: {}", message),
    };

    assert_eq!(
        options,
        Options {
            binary: "bin".into(),
            binary_args: vec![],
            test_files: vec!["one.txt".into()],
        }
    );
}

#[test]
fn test_parse_help() {
    let args: Vec<OsString> = vec!["my-program".into(), "--help".into()];

    match parse(&args) {
        OptionsParsingResult::Help { program_name } => {
            assert_eq!(program_name, OsString::from("my-program"));
        }
        OptionsParsingResult::Success(_) => panic!("Should not have returned options"),
        OptionsParsingResult::Error { message, .. } => panic!("Got error: {}", message),
    };
}

#[test]
fn test_missing_test_files() {
    let args: Vec<OsString> = vec![
        "my-program".into(),
        "bin".into(),
        "--arg".into(),
        // Note: Forgot the "--" arg.
        "test.txt".into(),
    ];

    match parse(&args) {
        OptionsParsingResult::Error {
            program_name,
            message,
        } => {
            assert_eq!(program_name, OsString::from("my-program"));
            assert_eq!(message, String::from("No test files specified."));
        }
        OptionsParsingResult::Help { .. } => panic!("Should have returned error"),
        OptionsParsingResult::Success(_) => panic!("Should not have returned options"),
    };
}
