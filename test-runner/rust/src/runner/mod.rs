mod driver;

use crate::{
    options::Options,
    test::{Scenario, Step, Suite, Test},
};

pub(crate) struct RunResult<'suite> {
    /// Results grouped by the test they belong to.
    pub(crate) results: Vec<(&'suite Test, TestResults<'suite>)>,
}

type TestResults<'suite> = Vec<ScenarioResult<'suite>>;

pub(crate) struct ScenarioResult<'suite> {
    pub(crate) passed_steps: Vec<&'suite Step>,
    pub(crate) failure: Option<Failure<'suite>>,
}

pub(crate) struct Failure<'suite> {
    pub(crate) step: Option<&'suite Step>,
    pub(crate) message: String,
}

type OnTestStartCallback<'suite> = dyn FnMut(&Test) + 'suite;
type OnScenarioStartCallback<'suite> = dyn FnMut(&Scenario) + 'suite;
type OnScenarioEndCallback<'suite> = dyn FnMut(&Scenario, &ScenarioResult) + 'suite;
type OnTestEndCallback<'suite> = dyn FnMut(&Test, &TestResults) + 'suite;

pub(crate) struct Runner<'suite> {
    suite: &'suite Suite,
    on_test_start: Option<Box<OnTestStartCallback<'suite>>>,
    on_scenario_start: Option<Box<OnScenarioStartCallback<'suite>>>,
    on_scenario_end: Option<Box<OnScenarioEndCallback<'suite>>>,
    on_test_end: Option<Box<OnTestEndCallback<'suite>>>,
}

impl<'suite> Runner<'suite> {
    pub(crate) fn new(suite: &'suite Suite) -> Self {
        Runner {
            suite,
            on_test_start: None,
            on_scenario_start: None,
            on_scenario_end: None,
            on_test_end: None,
        }
    }

    pub(crate) fn on_test_start<F>(&mut self, callback: F)
    where
        F: FnMut(&Test) + 'suite,
    {
        self.on_test_start = Some(Box::new(callback));
    }

    pub(crate) fn on_scenario_start<F>(&mut self, callback: F)
    where
        F: FnMut(&Scenario) + 'suite,
    {
        self.on_scenario_start = Some(Box::new(callback));
    }

    pub(crate) fn on_scenario_end<F>(&mut self, callback: F)
    where
        F: FnMut(&Scenario, &ScenarioResult) + 'suite,
    {
        self.on_scenario_end = Some(Box::new(callback));
    }

    #[allow(dead_code)]
    pub(crate) fn on_test_end<F>(&mut self, callback: F)
    where
        F: FnMut(&Test, &TestResults) + 'suite,
    {
        self.on_test_end = Some(Box::new(callback));
    }

    pub(crate) fn run(mut self, options: &Options) -> RunResult<'suite> {
        let mut results = vec![];

        for test in &self.suite.tests {
            if let Some(ref mut callback) = self.on_test_start {
                callback(test);
            }

            let mut scenario_results = vec![];

            for scenario in &test.scenarios {
                if let Some(ref mut callback) = self.on_scenario_start {
                    callback(scenario);
                }

                let scenario_result = driver::drive(scenario, options);

                if let Some(ref mut callback) = self.on_scenario_end {
                    callback(scenario, &scenario_result);
                }

                scenario_results.push(scenario_result);
            }

            if let Some(ref mut callback) = self.on_test_end {
                callback(test, &scenario_results);
            }

            results.push((test, scenario_results));
        }

        RunResult { results }
    }
}

impl<'suite> ScenarioResult<'suite> {
    pub(crate) fn is_success(&self) -> bool {
        self.failure.is_none()
    }
}

pub(crate) struct RunStats {
    pub(crate) passed: usize,
    pub(crate) failed: usize,
}

impl<'suite> RunResult<'suite> {
    pub(crate) fn stats(&self) -> RunStats {
        let mut passed = 0;
        let mut failed = 0;

        for (_, test_results) in &self.results {
            for scenario_result in test_results {
                if scenario_result.is_success() {
                    passed += 1;
                } else {
                    failed += 1;
                }
            }
        }

        RunStats { passed, failed }
    }
}
