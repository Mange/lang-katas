use std::{
    io::{BufRead, BufReader, Write},
    process::{Command, Stdio},
};

use crate::{
    options::Options,
    runner::{Failure, ScenarioResult},
    test::{Scenario, Step},
};

pub(crate) fn drive<'suite>(
    scenario: &'suite Scenario,
    options: &Options,
) -> ScenarioResult<'suite> {
    let mut result = ScenarioResult {
        passed_steps: vec![],
        failure: None,
    };

    let mut child = match Command::new(&options.binary)
        .args(options.binary_args.iter())
        .args(scenario.args.iter())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(e) => {
            result.failure = Some(Failure {
                step: None,
                message: format!("Failed to spawn process: {}", e),
            });
            return result;
        }
    };

    let stdin = child.stdin.as_mut().unwrap();
    let mut lines = BufReader::new(child.stdout.as_mut().unwrap()).lines();

    for step in &scenario.steps {
        match step {
            Step::Input(input) => match writeln!(stdin, "{}\n", input) {
                Ok(_) => {
                    result.passed_steps.push(step);
                }
                Err(e) => {
                    result.failure = Some(Failure {
                        step: Some(step),
                        message: format!("Failed to write to stdin: {}", e),
                    });
                    break;
                }
            },

            Step::Output(expected_output) => match lines.next() {
                Some(Ok(line)) => {
                    let trimmed_line = line.trim();
                    if trimmed_line == expected_output.trim() {
                        result.passed_steps.push(step);
                    } else {
                        result.failure = Some(Failure {
                            step: Some(step),
                            message: format!("< {}", trimmed_line),
                        });
                        break;
                    }
                }
                Some(Err(e)) => {
                    result.failure = Some(Failure {
                        step: Some(step),
                        message: format!("Failed to read from stdout: {}", e),
                    });
                    break;
                }
                None => {
                    result.failure = Some(Failure {
                        step: Some(step),
                        message: "No more output".to_string(),
                    });
                    break;
                }
            },

            Step::Comment(_) => {
                // Comments are ignored in the test execution.
                result.passed_steps.push(step);
            }
        }
    }

    drop(lines);
    if let Err(error) = child.kill() {
        result.failure = Some(Failure {
            step: None,
            message: format!("Failed to kill process: {}", error),
        });
    }

    result
}
