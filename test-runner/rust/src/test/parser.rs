use std::str::FromStr;

use crate::test::{Scenario, Step, Test};

/// A sans-io parser for test files.
#[derive(Debug, Default, Clone)]
pub(crate) struct Parser {
    state: State,
    name: Option<String>,
    scenarios: Vec<Scenario>,
    current_scenario: ScenarioBuild,
}

#[derive(Debug, Default, Clone)]
struct ScenarioBuild {
    name: Option<String>,
    args: Vec<String>,
    steps: Vec<Step>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum State {
    #[default]
    TestName,
    ScenarioStart,
    ScenarioName,
    ScenarioArgs,
    Steps,
    Dead,
}

impl Parser {
    pub(crate) fn new() -> Self {
        Parser::default()
    }

    fn die(&mut self, message: &str) -> Result<(), String> {
        self.state = State::Dead;
        Err(message.to_string())
    }

    pub(crate) fn feed_line(&mut self, line: &str) -> Result<(), String> {
        use State::*;
        let trimmed = line.trim();

        match self.state {
            Dead => Err("Parser is in dead state, cannot process further lines".to_string()),
            TestName => {
                if trimmed.is_empty() {
                    return self.die("Test name cannot be empty");
                }
                self.name.replace(trimmed.to_string());
                self.state = ScenarioStart;
                Ok(())
            }
            ScenarioStart => {
                if !trimmed.is_empty() {
                    return self.die("Expected empty line after test name");
                }
                self.state = ScenarioName;
                Ok(())
            }
            ScenarioName => {
                if !trimmed.is_empty() {
                    self.current_scenario.name.replace(trimmed.to_string());
                    self.state = ScenarioArgs;
                }
                Ok(())
            }
            ScenarioArgs => {
                if trimmed.starts_with("args:") {
                    self.state = Steps;
                    self.parse_scenario_args(trimmed)
                } else {
                    self.state = Steps;
                    self.parse_step(trimmed)
                }
            }
            Steps => {
                if trimmed.is_empty() {
                    self.state = ScenarioName;
                    self.complete_scenario()
                } else {
                    self.parse_step(trimmed)
                }
            }
        }
    }

    pub(crate) fn complete(mut self) -> Result<Test, String> {
        if self.state != State::ScenarioName {
            self.complete_scenario()?;
        }

        let Some(name) = self.name else {
            return Err("Expected at least one test to be specified".to_string());
        };

        Ok(Test {
            name,
            scenarios: self.scenarios,
        })
    }

    fn complete_scenario(&mut self) -> Result<(), String> {
        if self.current_scenario.steps.is_empty() {
            return self.die("Scenario must have at least one step");
        }

        let mut current = ScenarioBuild::default();
        std::mem::swap(&mut self.current_scenario, &mut current);

        let scenario = current.into_scenario()?;
        self.scenarios.push(scenario);
        Ok(())
    }

    fn parse_step(&mut self, line: &str) -> Result<(), String> {
        let step: Step = line.parse()?;
        self.current_scenario.steps.push(step);
        Ok(())
    }

    fn parse_scenario_args(&mut self, line: &str) -> Result<(), String> {
        let args_str = line
            .strip_prefix("args:")
            .ok_or("Expected 'args:' prefix")?;
        let args: Vec<String> = args_str.split_whitespace().map(|s| s.to_string()).collect();

        self.current_scenario.args = args;

        Ok(())
    }
}

impl FromStr for Step {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(input) = s.strip_prefix(">") {
            Ok(Step::Input(input.trim().to_string()))
        } else if let Some(output) = s.strip_prefix("<") {
            Ok(Step::Output(output.trim().to_string()))
        } else if let Some(comment) = s.strip_prefix("#") {
            Ok(Step::Comment(comment.trim().to_string()))
        } else {
            Err(format!("Invalid step line: \"{}…\"", &s[0..s.len().min(5)]))
        }
    }
}

impl ScenarioBuild {
    fn into_scenario(self) -> Result<Scenario, String> {
        let name = self.name.ok_or("Scenario name is missing")?;
        Ok(Scenario {
            name,
            args: self.args,
            steps: self.steps,
        })
    }
}

#[test]
fn test_parse_simple() {
    use std::assert_matches;

    let mut parser = Parser::new();
    assert_matches!(parser.feed_line("Name of test"), Ok(()));
    assert_matches!(parser.feed_line(""), Ok(()));
    assert_matches!(parser.feed_line("Scenario 1"), Ok(()));
    assert_matches!(parser.feed_line("> hello"), Ok(()));
    assert_matches!(parser.feed_line("< world"), Ok(()));

    let test = parser
        .complete()
        .expect("Parser should complete successfully");
    assert_eq!(test.name, "Name of test");
    assert_eq!(test.scenarios.len(), 1);

    let scenario = &test.scenarios[0];
    assert_eq!(scenario.name, "Scenario 1");
    assert_eq!(scenario.steps.len(), 2);
    assert_eq!(
        scenario.steps,
        vec![
            Step::Input("hello".to_string()),
            Step::Output("world".to_string())
        ],
    );
}

#[test]
fn test_extra_empty_lines() {
    use std::assert_matches;

    let mut parser = Parser::new();

    assert_matches!(parser.feed_line("Name of test"), Ok(()));
    assert_matches!(parser.feed_line(""), Ok(()));
    assert_matches!(parser.feed_line(""), Ok(()));
    assert_matches!(parser.feed_line("Scenario 1"), Ok(()));
    assert_matches!(parser.feed_line("> hello"), Ok(()));
    assert_matches!(parser.feed_line(""), Ok(()));
    assert_matches!(parser.feed_line(""), Ok(()));
    assert_matches!(parser.feed_line("Scenario 2"), Ok(()));
    assert_matches!(parser.feed_line(">"), Ok(()));
    assert_matches!(parser.feed_line(""), Ok(()));

    let test = parser
        .complete()
        .expect("Parser should complete successfully");
    assert_eq!(test.name, "Name of test");
    assert_eq!(test.scenarios.len(), 2);
    assert_eq!(test.scenarios[0].name, "Scenario 1");
    assert_eq!(test.scenarios[1].name, "Scenario 2");
    assert_eq!(test.scenarios[1].steps.len(), 1);
    assert_eq!(test.scenarios[1].steps[0], Step::Input("".to_string()));
}
