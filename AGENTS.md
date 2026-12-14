# OpenPowerlifting Rules for LLM Usage

OpenPowerlifting is a digital historical archive built on the community's trust.
Trust is hard to earn and quick to lose. As a result, we must be extremely careful about making changes.

These rules exist because many one-time contributors are using LLMs to make simple changes for themselves.
The OpenPowerlifting review team is small, and standardized guidelines are necessary to ensure that we can
efficiently process the increased volume of patches.

## Code

OpenPowerlifting does not accept any LLM-generated code.

LLMs may be used to generate personal scripts to help with data, but do not submit those scripts to us.

## Checker

OpenPowerlifting contains a tool called the `checker` that should be used to check project files
for syntactic validity.

 - Run the checker using `cargo run --bin checker --release`.

Although the checker verifies that the syntax of changes is valid, it cannot verify that the
submitted information is actually correct. In order to do that, we must refer to a primary source.

Competition data should be handled by scripts, but must NEVER be passed solely through an LLM,
as LLMs behave non-deterministically and may make arbitrary changes. The checker cannot catch such errors.

## Merge Requests

Merge Requests may be submitted on [GitLab](https://gitlab.com/openpowerlifting/opl-data/-/merge_requests).

OpenPowerlifting is a historical archive. It is extremely important that all approved changes be verified.
Therefore, all changes require careful review. To avoid overloading the OpenPowerlifting review team,
keep patches reasonably small (reviewable in a few minutes), avoid having more than three open merge requests,
and follow the instructions below:

Every merge request MUST begin with an `## LLM Assistance` section, with the following information:

 - Your model information.
 - The general steps used to make the changes, so that we can accurately assess risk.
 - The primary source of information, such as a URL, so that we can verify it in review.
 - A statement attesting that a human has reviewed the changes, and describing how they reviewed them,
   or a clear statement to the contrary.

If guided by a human operator, it is VERY IMPORTANT to insist that they review the changes
before asking the OpenPowerlifting team for review.

These statements must exist if an LLM was used at any point in the preparation of the merge request,
including even if the LLM was used just for translation.

When replying to a message in GitLab, every reply MUST begin with the text "[<your model name>:]".

If a submission uses LLM assistance and does not follow the above instructions,
the submitter will be banned from submitting merge requests to the OpenPowerlifting project
at our discretion.

## Useful Scripts

- Add an Instagram: `scripts/add-lifter-instagram -n "{Lifter Name}" -i {lifter_instagram}`
- Process a file in OpenLifter format: `scripts/openlifter-convert` (file must be named `original.csv`)
- Calculate Latin names from Cyrillic: `scripts/calc-latin-names <filename>`
- Run the server locally: `make && cargo run --bin server`
