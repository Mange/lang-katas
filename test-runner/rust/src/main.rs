mod options;
mod runner;
mod test;

use colored::Colorize;
use std::{env, ffi::OsStr};

use crate::{
    options::Options,
    options::OptionsParsingResult,
    runner::{RunResult, Runner},
    test::Suite,
};

fn format_usage(program_name: &OsStr) -> String {
    format!(
        "Usage: {} <binary> [binary args] -- <test1> [test2...]",
        program_name.to_string_lossy()
    )
}

fn main() {
    let options = match options::parse(&env::args_os().collect::<Vec<_>>()) {
        OptionsParsingResult::Success(opts) => opts,
        OptionsParsingResult::Help { program_name } => {
            println!("{}", format_usage(&program_name));
            std::process::exit(0);
        }
        OptionsParsingResult::Error {
            program_name,
            message,
        } => {
            eprintln!("{}\n{}", message, format_usage(&program_name));
            std::process::exit(1);
        }
    };

    let suite = match test::parse_files(&options.test_files) {
        Ok(suite) => suite,
        Err(error) => {
            eprintln!("Failed to parse test files: {error}");
            std::process::exit(1);
        }
    };

    let results = run_suite(&suite, &options);
    let stats = results.stats();

    println!(
        "Results: {passed}, {failed}",
        passed = format!("{} passed", stats.passed).green(),
        failed = format!("{} failed", stats.failed).red()
    );

    if stats.failed == 0 {
        std::process::exit(0);
    } else {
        std::process::exit(1);
    }
}

fn run_suite<'suite>(suite: &'suite Suite, options: &Options) -> RunResult<'suite> {
    let scenario_name_length = suite
        .tests
        .iter()
        .flat_map(|test| &test.scenarios)
        .map(|scenario| scenario.name.len())
        .max()
        .unwrap_or(10);

    let mut runner = Runner::new(suite);

    runner.on_scenario_start(move |scenario| {
        print!(
            "{name}:{alignment}",
            name = scenario.name,
            alignment = " ".repeat(scenario_name_length.saturating_sub(scenario.name.len()) + 1)
        );
    });

    runner.on_scenario_end(|_scenario, result| match &result.failure {
        Some(failure) => {
            println!("{}", " FAIL ".red().reversed());
            for step in &result.passed_steps {
                println!("  {}", step);
            }
            if let Some(step) = failure.step {
                println!("{}", format!("! {}", step).green());
            }
            println!("{}", format!("! {}", failure.message).red());
        }
        None => {
            println!("{}", " OK ".green().reversed());
        }
    });

    let mut scenario_count = 0;
    runner.on_test_start(move |test| {
        if scenario_count > 0 {
            println!();
        }
        scenario_count += 1;
        println!("{}", test.name.cyan().bold());
    });

    // runner.on_test_end(|_test, _results| {
    //     println!();
    // });

    runner.run(options)
}
