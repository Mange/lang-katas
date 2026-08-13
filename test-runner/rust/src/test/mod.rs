use std::{
    fmt::Display,
    fs::File,
    io::{BufRead, BufReader},
    path::Path,
};

use crate::test::parser::Parser;

mod parser;

#[derive(Debug, PartialEq, Eq, Clone)]
pub(crate) enum Step {
    /// A "> input string" command for text that should be sent to the command.
    Input(String),
    /// A "< output string" command for text that we expect the binary to print.
    Output(String),
    /// A comment. Preserved to make test output look better.
    Comment(String),
}

#[derive(Debug, PartialEq, Clone)]
pub(crate) struct Scenario {
    pub(crate) name: String,
    pub(crate) args: Vec<String>,
    pub(crate) steps: Vec<Step>,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Test {
    pub(crate) name: String,
    pub(crate) scenarios: Vec<Scenario>,
}

#[derive(Debug, PartialEq, Default)]
pub(crate) struct Suite {
    pub(crate) tests: Vec<Test>,
}

pub(crate) fn parse_files<P>(files: &[P]) -> Result<Suite, String>
where
    P: AsRef<Path>,
{
    let mut suite = Suite::default();

    for path in files {
        let path = path.as_ref();
        let file = File::open(path)
            .map_err(|e| format!("Failed to open file {}: {}", path.display(), e))?;

        let reader = BufReader::new(file);

        let mut parser = Parser::new();
        for line in reader.lines() {
            let line =
                line.map_err(|e| format!("Failed to read line in {}: {}", path.display(), e))?;

            parser.feed_line(&line)?;
        }
        let test = parser.complete()?;
        suite.tests.push(test);
    }

    Ok(suite)
}

impl Display for Step {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Step::Input(input) => write!(f, "> {}", input),
            Step::Output(output) => write!(f, "< {}", output),
            Step::Comment(comment) => write!(f, "# {}", comment),
        }
    }
}
