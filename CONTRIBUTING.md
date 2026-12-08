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

Every pull request must add a bullet under `## [Unreleased]` in [CHANGELOG.md](CHANGELOG.md). Use the appropriate category (Added, Changed, Deprecated, Removed, Fixed, or Security). For documentation or maintenance work, describe what changed for readers or contributors.

Use a [Conventional Commits](https://www.conventionalcommits.org/) title, such as `fix(examples): capture the headless screenshot once`.

Contributors should disclose LLM-generated content ahead of time. See the [Linebender LLM contribution policy](https://linebender.org/wiki/llm-policy/) for disclosure and self-review requirements.
