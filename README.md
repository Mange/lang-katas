# lang-katas

I'm just trying to do some things in different languages to learn them and get
a feel for them. At the same time I'm also trying to get better at data
structures and similar.

## Implementation

Each implementation should also have a bin that can be used to test the
implementation, using the same set of test scenarios.

One of the first things implemented in this repo is a test-runner system that
can be used to run tests against a binary.

See `test-runner/README.md` for more information about how tests are written
and expected to be executed.

### No AI policy

Using LLMs to produce code is evil and unethical, but in this repo it would
also be stupid and counterproductive. I do this to learn and to get a feel
for some languages and how they deal with data structures.

Having a Plagiarism And Environmental Destruction Machine (PAEDM) produce the
code for me would rob me of that opportunity to learn.

## Running tests

You can run the tests by invoking the `./run-tests.sh` script. It should
build the `test-runner` binary for all available languages, and then run all
sub-projects tests with all available test runners.

## License

None of this code is intended to be used in any production system. It's a test
bed for me to learn and experiment, so the code will be subpar in a lot of
instances. Some of the languages I use here also have native implementations,
or well-maintained libraries you can use instead.

Use this code to learn things on your own, not to solve problems.

Since code must be published under a license, the code is licensed under
GPL-3.0.
