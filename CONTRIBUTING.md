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

For a `feat`, `fix`, or `revert` PR, add a bullet under `## [Unreleased]` in [CHANGELOG.md](CHANGELOG.md) describing the change for users. Use the appropriate category (Added, Changed, Deprecated, Removed, Fixed, or Security). Any title marked as breaking with `!`, such as `refactor(api)!: simplify scene creation`, also requires an entry.

Release PRs use a title such as `chore: release bevy_vello 0.15.0` and move the accumulated entries into the new version section. They can leave `Unreleased` empty.

Contributors should disclose LLM-generated content ahead of time. See the [Linebender LLM contribution policy](https://linebender.org/wiki/llm-policy/) for disclosure and self-review requirements.
