## M1. Foundation

- [ ] Lexer with source spans, comments, literals
- [ ] Lexer errors and tests
- [ ] AST with source positions
- [ ] Parser for `enum`, `contract`, `task`, `use`
- [ ] Parser errors and tests
- [ ] Name resolution, duplicate and unknown names
- [ ] Primitive and enum type checks
- [ ] Required field check
- [ ] Diagnostics with highlighted source (E001–E003, E012)
- [ ] `kettle check` with exit codes

**Done when:**
- A valid example passes `check`
- A missing field is reported as E012 with its line
- Invalid input never causes a panic

## M2. Decisions

- [ ] Enum variants with nested fields
- [ ] Require fields of the active variant only
- [ ] Reject fields of inactive variants (E009)
- [ ] Default values and their type checks
- [ ] `list<T>` and optional fields
- [ ] `delegate` and `critical` (E007)
- [ ] Typed IR that records where each value came from
- [ ] Tests for nested decisions

**Done when:**
- `Password` requires `recovery`; `OAuth` does not
- A critical field cannot be delegated

## M3. Rules

- [ ] `capability` declarations and `requires`
- [ ] Transitive resolution and cycle detection (E008)
- [ ] Variants that require capabilities
- [ ] `ruleset` with `require` and `forbid`
- [ ] `task ... extends`, merging several rulesets
- [ ] Conflict detection (E004)
- [ ] Show the full cause chain and a suggestion
- [ ] Tests for direct and transitive conflicts

**Done when:**
- `recovery: Email` conflicts with `forbid external_services`
- Unknown information is never reported as a conflict

## M4. Prompt

- [ ] `goal` and textual `check`
- [ ] Markdown generation from the IR only
- [ ] Fixed section order
- [ ] Include defaults and mark delegated decisions
- [ ] `kettle build`
- [ ] Snapshot tests

**Done when:**
- Same input gives same output
- Errors block the build

## M5. Reuse

- [ ] Local and `std` imports
- [ ] Missing and circular import errors
- [ ] Diagnostics across several files
- [ ] `std.auth` with valid and invalid examples

**Done when:**
- A task uses the imported contract

## M6. Fill

- [ ] Generate questions from unresolved fields
- [ ] Enum selection, nested questions, defaults, `delegate`
- [ ] Validate each answer
- [ ] Write a new `.kettle` file

**Done when:**
- The generated file passes `kettle check`

## M7. Evaluation

- [ ] Collect tasks from outside the team (start early)
- [ ] Fix expected decisions and metrics before running
- [ ] Run three groups: plain prompt, plain prompt plus "what did I miss?", Kettle prompt
- [ ] Measure missed requirements, false positives, follow-ups, preparation time
- [ ] Write up results and limitations

**Done when:**
- Results can be reproduced

## Release

- [ ] Fix blocking bugs, no new features
- [ ] README: installation, example, commands
- [ ] Sync the spec with the implementation
- [ ] Prepare and rehearse the offline demo
- [ ] Tag `v0.1.0`

**Done when:**
- A new user gets a prompt using only the README