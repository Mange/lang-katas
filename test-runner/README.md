# test-runner

Test runner for tests in this repo. It works by starting a binary (with
optional additional arguments) and then writes to stdin or reads from stdout
according to a scenario. If a response from the binary does not match what the
expected response should be, then the test fails.

Test cases are defined in very simple text files in this style:

```
Name of test case

Scenario 1 name
args: optional arguments to binary
> text to be sent to binary stdin
< expected response from binary stdout
> next text
< next response

Scenario 2 name (which has no optional args)
< command should output something without any input
< multiple lines, even
# This is a comment and is ignored
# by the runner
> wow
< bye!
```

> [!NOTE]
> The output lines from commands should be be trimmed of whitespace before
> comparison so trailing whitespace is not significant in these files.

Each scenario will run against its own instance of the binary. Run order
between scenarios and test cases is not defined, and neither is any
parallelism. Each scenario must be fully independent of the others.

## Invocation

Test runners should be executed like this:

```
test-runner <binary> [binary args] -- <test1.txt> [test2.txt...]
```

Example:

```
test-runner ./bin/my-program --verbose -- tests/test1.txt
```

This would run `./bin/my-program --verbose` and feed it the commands in
`tests/test1.txt`. If a scenario has extra args like `args: --foo --bar 1` then
it will run `./bin/my-program --verbose --foo --bar 1` for that scenario.

## Results

If all scenarios in all test cases pass, then the runner must exit with a 0
exit code. If a scenario fails, then exit with the status code 2. Status code 1
is for pure errors, like an invalid test case file, not finding the binary,
etc.

Runners are expected to run all scenarios and all test cases, even if some
fail. The exit message should indicate how many scenarios failed, and which
test cases they were in. This is not a requirement, however.
