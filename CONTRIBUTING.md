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

Write PR titles as release notes for users. The release workflow uses squash commit titles to update the version and changelog in a release PR. Use the scope `deprecation`, `removal`, or `security` when applicable.

On the release PR, select **Approve workflows to run** to start CI. Review the changelog and README compatibility table, then merge, publish the crate, and tag the release.
