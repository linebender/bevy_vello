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

Add a bullet under `## [Unreleased]` in [CHANGELOG.md](CHANGELOG.md) describing the change for users. Use the appropriate category (Added, Changed, Deprecated, Removed, Fixed, or Security). Entries are optional for the types matched by `no_increment_regex` in [.config/cliff.toml](.config/cliff.toml): `chore`, `ci`, `docs`, `test`, `style`, and `build`. Scopes and breaking-change markers do not change the type. A `perf` or `refactor` PR requires an entry.

Release PRs use a title such as `chore: release bevy_vello 0.15.0` and move the accumulated entries into the new version section. They can leave `Unreleased` empty.

Contributors should disclose LLM-generated content ahead of time. See the [Linebender LLM contribution policy](https://linebender.org/wiki/llm-policy/) for disclosure and self-review requirements.

## Preparing a release

After a push to `main`, **Prepare bevy_vello release** uses git-cliff to calculate the next version from Conventional Commits since `.github/release-base`. It uses release-plz to update the workspace version and keeps one release PR up to date. Review the collected changelog entries and the README compatibility table before merging. Publishing the crate and tagging the release remain maintainer steps.

The workflow needs a repository secret named `RELEASE_PR_TOKEN` with contents and pull request write access so the generated PR triggers normal CI. Maintainers can also run the workflow manually on `main`.
