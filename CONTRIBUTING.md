# Contributing to naphta

naphta is free and open-source software, and we welcome contributions. This guide explains how to propose a change, how to implement it and what we need from you before we can merge it.

## Did you find a security vulnerability?

**Please do not report security vulnerabilities through public GitHub Issues.** Instead, report them privately via [GitHub Security Advisories](https://github.com/mosaico-labs/naphta/security/advisories/new). This allows us to assess and address the Issue before it is publicly disclosed.

## Did you find a bug?

If you have found a bug, see [Proposing a change](#proposing-a-change) to decide whether to open an [Issue](https://github.com/mosaico-labs/naphta/issues/new) or a Pull Request.

## Proposing a change

For most changes, let us know what you'd like to change before you start writing code. This way we can agree on the approach early, avoid two people working on the same thing, and make sure your time is well spent. Depending on the change, you'll open a Pull Request directly or an Issue.

If no Issue exists for the change and you are fixing it now, open a Pull Request directly (see [Implementing a change](#implementing-a-change)). The same procedure applies to small changes, such as typos, broken links and dependency updates.

Open an Issue instead when you want to report a problem that you won't fix yourself, or when the work will be done later (see [Opening Issues](#opening-issues)). Anyone can then propose to work on it.

If you have a question rather than a change to propose, see [Asking questions](#asking-questions).

### Opening Issues

[Open an Issue](https://github.com/mosaico-labs/naphta/issues/new/choose) with one of the three forms: **Bug report**, **Feature request** or **Task** (see [Choose the kind of Issue](#choose-the-kind-of-issue)). The form sets the Issue type, adds the `triage` label and asks for the fields described in [Describe the real problem](#describe-the-real-problem).

Always use one of the forms. Blank Issues are meant for maintainers and for [questions](#asking-questions). If you still need to open one for anything else, start it by explaining why none of the forms fits your case, otherwise we will close it.

#### Search before opening an Issue

- Check that there isn't already an Issue (open or closed) on the same topic, even if it covers it more broadly or only in part
- If there is, add your information there instead of opening a duplicate

#### One Issue, one problem

- An Issue describes **one** bug, **one** feature or **one** task
- If an Issue involves more than one integration, such as sqlx and diesel, split it into [sub-issues](https://docs.github.com/en/issues/tracking-your-work-with-issues/using-issues/adding-sub-issues), one for each integration

#### Give it a meaningful title

The title says **what** the problem is, not how you feel about it.

- Be specific and mention the part involved (`U31`, the sqlx support, the CI, etc.)
- Describe the problem, not the solution you have in mind

Examples:

- ✅ `` `U63` fails to decode a `BIGINT[]` with sqlx ``
- ✅ `` `U15` deserializes negative numbers with serde ``
- ❌ `Decoding broken`
- ❌ `Fix the bug in sqlx`

#### Choose the kind of Issue

Every Issue is a bug, a feature or a task, the default [Issue types](https://docs.github.com/en/issues/tracking-your-work-with-issues/using-issues/managing-issue-types) of GitHub. To choose, first ask whether something in naphta doesn't work. If so, the Issue is a bug. If not, ask whether users of the crate will notice the change. If they will, the Issue is a feature, otherwise it's a task.

- **Bug:** something in naphta doesn't work, such as a compile error, a panic, a wrong value or a feature that stopped working
- **Feature:** a new feature or an improvement that users can notice and use
- **Task:** the work doesn't change the behaviour for users, such as CI, docs, refactoring, tests, dependencies and chores

Some cases that are easy to confuse:

- naphta does something different from what the docs say. If the docs are right and naphta is wrong, open a bug. If naphta is right and the docs are wrong, open a task to fix the docs
- naphta works as designed, but you think it should work differently. Open a feature, not a bug, even if the current behaviour looks wrong to you
- naphta uses a dependency that needs an update. If the current version breaks something in naphta, open a bug. Otherwise, open a task

#### Describe the real problem

The body explains the actual problem and what the Issue is going to solve. Every form guides you through it in two steps:

1. In **Components**, choose the parts of naphta the Issue involves, such as the integer types or the sqlx support
2. Fill in the other fields of the form. See below for the fields of each form

Some fields are required, so you can't create the Issue until you fill them in. The others are optional: leave them empty when they don't fit your Issue, such as **Logs** when there is no error message.

**Bug**

- **What happens:** a short description of the bug
- **How to reproduce:** steps and/or a minimal code sample (a failing test is even better)
- **What you expected:** what naphta should have done instead, such as the value or the output you expected
- **Logs:** the logs and the errors, pasted as text (optional)
- **Environment:** naphta version, Rust version, sqlx or diesel version, Postgres version, OS and anything else that matters (only if relevant)
- **Possible fix:** where you think the problem is, or how it could be solved (optional)

**Feature**

- **Use case:** how you would use the feature, and why you need it
- **Proposal:** what the feature should do (an example, such as a code sample, helps)
- **Alternatives:** other solutions you have considered (optional)

**Task**

- **What needs to be done:** the work to do, and the result you expect once it's done
- **Why:** why the work is needed, and what happens if it isn't done

> [!TIP]
> Paste logs and errors as text in a code block, not as screenshots: text can be searched and copied.
> Long logs or PoCs go in a collapsible `<details>` block.

#### How Issues are triaged

When you open an Issue with a form, the form adds the `triage` label to it. This label tells maintainers that nobody has reviewed the Issue yet. A maintainer then analyzes it:

1. Checks that it isn't a duplicate, that it describes the problem well enough to work on it and that its Issue type (Bug, Feature or Task) is right
2. Sets its [Priority field](https://docs.github.com/en/issues/tracking-your-work-with-issues/using-issues/adding-and-managing-issue-fields) to Urgent, High, Medium or Low
3. Removes the `triage` label

During these steps, the maintainer may also:

- Leave a comment on the Issue to ask you for more details, if something is missing or unclear
- Close the Issue if it's a duplicate

Only maintainers set the priority of an Issue, so please don't ask them to raise or change it.

### Asking questions

If you have a question about how to use naphta, check the [documentation](https://docs.rs/naphta) first, then check that the same question hasn't already been asked in an Issue (open or closed). If neither answers it, [open an Issue](https://github.com/mosaico-labs/naphta/issues/new/choose) with **Blank issue** and start it with your question.

A maintainer answers it and closes the Issue, so that the backlog holds only work to do. If the answer shows that there is work to do, such as a bug to fix or docs to clarify, the maintainer opens a separate Issue for it.

## Implementing a change

Once you know what to change, it's time to build it! Here you'll find everything you need to go from your first commit to a merged Pull Request: how to get assigned to an Issue, create a branch, write the change, set up your environment and run the checks, open the Pull Request and get it reviewed.

### Getting assigned to an Issue

If an Issue already exists for the change, get assigned to it before you start:

- Comment on the open, unassigned Issue to let everyone know you want to work on it. The first person to comment gets assigned, and **only** the assignee can open a Pull Request for that Issue
- If the assignee stops working on it, a maintainer unassigns them and the Issue becomes available again

If you'd like to contribute but don't know where to start, look for Issues labeled [`good first issue`](https://github.com/mosaico-labs/naphta/issues?q=is%3Aissue%20is%3Aopen%20label%3A%22good%20first%20issue%22).

### Creating a branch

1. **Fork** the repository, if you are an external contributor
2. **Create a branch** from `main`:
   - `issue/<issue-number>` when the change addresses an Issue, e.g. `issue/123` for Issue #123
   - `<github-username>/<short-description>` for a change without an Issue, e.g. `user1/fix-broken-link`
3. **Commit** your changes, with messages that follow the [PR title format](#use-conventional-pr-titles)

### Writing the change

#### Keep changes small and focused

- A PR does **one thing**
- Short PRs get reviewed faster and more carefully
- Split the work into multiple, meaningful commits to guide reviewers through the change

#### Tests are part of the change

Every PR comes with tests. They check that:

- **Normal use works:** the change does its job with typical inputs
- **Edge cases work:** inputs at the limits, such as zero, `MAX`, an empty array or a `NULL`
- **Hidden mistakes are caught:** errors that could slip by unnoticed, such as an off-by-one at the limits of the signed range or a value stored with the wrong SQL type
- **Failures are correct:** invalid input, such as a negative or out-of-range value, makes the code fail with the right error

If a part of the code has already had bugs, add tests that make sure they don't come back. Such a regression test can name the Issue of the bug in a comment, so that whoever reads it later can find the context:

```text
Regression test for #123
```

Keep the tests useful: skip very specific tests that slow down the test suite without catching a real problem.

#### Docs are part of the change

If the change affects how naphta behaves or how it is used, such as a public type, a method or a feature, update the documentation in the same PR: the doc comments, and the README when it describes what changed.

#### Keep comments few and self-contained

> [!IMPORTANT]
> Most code needs **no comments at all**. Unnecessary comments are one of the most common reasons a PR is sent back, and AI agents tend to add many of them. Before opening the PR, review every comment you added and remove the ones that only repeat what the code already says.

- Comment only when the **why** isn't obvious from the code, and keep it short
- A comment must make sense on its own: no references to Issues or PRs, and nothing that only makes sense in the context of the current PR. The only exception is a regression test, which can name the Issue of the bug it covers (see [Tests are part of the change](#tests-are-part-of-the-change))
- No TODOs: open an Issue instead
- No commented-out code: delete code you don't need instead of turning it into a comment

### Setting up your environment

Install Rust with [rustup](https://rustup.rs), then add the nightly toolchain, which builds the docs as docs.rs does:

```bash
rustup toolchain install nightly
```

The tests of the sqlx support run against a real Postgres. Any Postgres works, such as a container started with Docker or Podman:

```bash
docker run --rm -d --name naphta-postgres -e POSTGRES_PASSWORD=postgres -p 5432:5432 docker.io/library/postgres:17
```

### Checks to run locally before opening a PR

These are the checks every PR must pass. Run them from the repository root before opening a PR:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo clippy --all-targets --all-features -- -D warnings
RUSTDOCFLAGS="-D warnings --cfg docsrs" cargo +nightly doc --all-features --no-deps
cargo test --all-features
DATABASE_URL=postgres://postgres:postgres@localhost:5432/postgres cargo test --all-features -- --ignored
```

- Clippy runs twice, with no features and with all of them, so that the crate builds either way
- Fix lints at their source instead of silencing them with `#[allow]` or `#[expect]`
- `cargo doc` builds the docs as docs.rs does and fails on any warning, so every intra-doc link must resolve
- The tests that need Postgres are marked `#[ignore]`: `--ignored` runs only them, against the database in `DATABASE_URL`

### Opening Pull Requests

1. **Push** the branch, to your fork if you made one, and open a **Pull Request** against `main`. If it addresses an Issue, write `Close #<issue-number>` in its description, e.g. `Close #123`
2. Ensure all checks pass before requesting a review. See [Checks to run locally before opening a PR](#checks-to-run-locally-before-opening-a-pr) to run them locally

By submitting a Pull Request, you declare that it does not include code (or comments) copied from proprietary sources or from open-source projects with incompatible licenses.

#### Draft or ready?

A PR that is still a work in progress is opened as a draft. Mark it as ready for review when the whole change is complete.

The author owns the draft and is responsible for it:

- Point out in the PR what is keeping it blocked (open problems, pending decisions, dependencies, etc.)
- Don't leave it hanging forever: move it forward, or close it if it's no longer relevant

#### Write a clear PR description

The reviewer shouldn't have to guess the intent.

- **Title:** what changes, following the [PR title format](#use-conventional-pr-titles)
- **Body:** has these sections:
  - **Rationale for this change:** why the change is needed and what problem it solves, with a link to the related Issue, if any
  - **What changes are included in this PR?:** a short summary of the changes
  - **Are these changes tested?:** how it was tested, or why it wasn't
  - **Are there any user-facing changes?:** any change users will notice, such as in the API or the behaviour
  - **Does this PR bring documentation updates?:** the documentation added or updated

Keep the body short: a sentence or two per section, only what a reviewer needs to know. Leave out what is already visible in the diff, such as file lists or the commit messages. Under "Are these changes tested?", say what you ran and what you could not verify. Delete the sections about user-facing changes and documentation updates when they don't apply.

If an AI agent worked on the PR, state in the body what it was used for (for example: writing the implementation, writing tests, drafting docs, reviewing). One short, factual line is enough.

PRs are squash-merged with the title alone: the title becomes the commit on `main` and a line of the changelog, which release-plz writes from those commits, so don't edit `CHANGELOG.md` yourself. The body stays only in the PR. When a later push changes the substance of the PR (scope, approach, user-facing behaviour, breaking or not), update the title and the body too, so both describe what is actually merged.

#### Use conventional PR titles

The title follows the format `type(scope): description`.

**Type:** what kind of change the PR makes.

| Type       | Use it when the PR                                                                      |
| ---------- | --------------------------------------------------------------------------------------- |
| `feat`     | adds new functionality, or changes how existing functionality behaves for users         |
| `fix`      | fixes a bug                                                                             |
| `refactor` | restructures code without changing its behaviour                                        |
| `perf`     | makes the code faster or lighter without changing its behaviour                         |
| `test`     | adds, updates or removes tests, without changing the code under test                    |
| `docs`     | adds, updates or removes documentation, docstrings or comments                          |
| `build`    | changes how the crate is compiled or packaged, without changing the code                |
| `ci`       | changes the CI workflows in `.github/`                                                  |
| `chore`    | does maintenance that fits none of the types above, such as a dependency update         |

A PR that fixes a bug or adds a feature includes its tests and docs, and still uses `fix` or `feat`: `test` and `docs` are for PRs that change only tests or only docs.

**Scope:** the integration the PR touches, or `deps` for dependency updates.

| Scope    | Use it for                                     |
| -------- | ---------------------------------------------- |
| `sqlx`   | sqlx support (the `sqlx` feature)              |
| `diesel` | diesel support (the `diesel` feature)          |
| `serde`  | serde support (the `serde` feature)            |
| `deps`   | Dependency updates of the crate                |

**Optional scope:** add the scope when the change is limited to one or a few integrations. Leave it out when the change touches the integer types themselves or the whole repository. If the PR touches more than one integration, list all the scopes separated by commas, except for dependency updates.

**Dependency updates:** a PR that only updates dependencies uses:

- `chore(deps)` for the dependencies of the crate, e.g. `chore(deps): bump sqlx`
- `ci` for the GitHub Actions used by the CI, e.g. `ci: bump actions/checkout`

**Description:** starts with a lowercase letter, uses the imperative mood ("add", not "added") and doesn't end with a period. Keep it around 60 characters and put code identifiers in backticks.

**Breaking changes:** add `!` before the colon, e.g. ``feat!: remove `U15::new_signed` ``. The `!` makes the next release a major one, which is 0.x → 0.(x+1) before 1.0. What counts as breaking is defined in the [SemVer compatibility](https://doc.rust-lang.org/cargo/reference/semver.html) chapter of the Cargo book. Before each release, release-plz compares the public API with the latest version on crates.io using [cargo-semver-checks](https://github.com/obi1kenobi/cargo-semver-checks): run `cargo semver-checks` to find breaking changes before opening the PR.

Examples:

- `feat(sqlx): add MySQL support`
- `fix(serde): reject negative numbers when deserializing`
- `feat(sqlx, diesel): add SQLite support`
- `ci: check formatting and lints on PRs`
- `build: set the minimum supported Rust version`
- `chore: clean up the test helpers`
- `chore(deps): bump sqlx`

### Getting your PR reviewed

#### Keep your branch up to date

Update your branch by rebasing it on `main`, never by merging `main` into it.

#### Address the review and ask for a new one

The author, not the reviewer, resolves the comments of a review:

1. Update the PR to address each comment, or reply explaining why you disagree
2. Click **Resolve conversation** on each comment you have addressed
3. Once all comments are addressed, click **Re-request review** next to the reviewer's name to start a new review cycle

> [!IMPORTANT]
> Don't wait for the reviewer to notice your changes: a new review cycle starts **only** when you click **Re-request review**.

#### Stale Pull Requests

A Pull Request that hasn't been updated for a week is marked as stale. So that its changes don't get stuck, a maintainer can then take it over. The maintainer completes it by pushing the missing changes to its branch, if the author left **Allow edits by maintainers** checked on the Pull Request. Otherwise, or when the change is needed quickly, the maintainer supersedes it with a new Pull Request.

When the new Pull Request is merged, the maintainer closes the one it supersedes.
