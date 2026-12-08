# Contributing to bevy_vello

Contributions are welcome by pull request. The [Rust code of conduct](https://www.rust-lang.org/policies/code-of-conduct) applies.

For a nontrivial change, open an issue first or discuss the proposal in [#vello on Zulip](https://xi.zulipchat.com/#narrow/channel/197075-vello). The [Linebender contributor guidelines](https://linebender.org/contributor-guidelines/) describe the review and merge process.

## Before opening a pull request

Run the checks relevant to your change. For an example change, run the affected example on its own. For example:

```sh
cargo fmt --all -- --check
cargo check --workspace
cargo run -p cube3d
```

Use a [Conventional Commits](https://www.conventionalcommits.org/) title, such as `fix(examples): capture the headless screenshot once`.

Contributors should disclose LLM-generated content ahead of time. See the [Linebender LLM contribution policy](https://linebender.org/wiki/llm-policy/) for disclosure and self-review requirements.

## Preparing a release

After a push to `main`, **Prepare bevy_vello release** uses git-cliff to calculate the next version from Conventional Commits since `.github/release-base`. It uses release-plz to update the workspace version and keeps one release PR up to date. The release PR generates changelog bullets from squash commit titles. Write the title description as a release note for users. Features go under Added, fixes under Fixed, and other release-triggering changes under Changed. Use the scope `deprecation`, `removal`, or `security` for the corresponding changelog section. The six types listed in `no_increment_regex` are omitted.

Review the generated changelog entries and the README compatibility table before merging. Publishing the crate and tagging the release remain maintainer steps.

The workflow uses GitHub’s built-in token. On a generated or refreshed release PR, a maintainer with write access can select **Approve workflows to run** to start CI. Maintainers can also run the workflow manually on `main`.
