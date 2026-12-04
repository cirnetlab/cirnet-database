# Development

Use the development toolchain pinned in
[rust-toolchain.toml](../../../rust-toolchain.toml). Read the
[architecture map](../architecture/overview.md) before moving a component.
Keep backend options, pool admission and transaction lifecycle in their
own modules. Put domain SQL and policy in the corresponding product
adapter.

Preserve the crate-root public types, the `admin`, `lock` and `migration`
paths, and the CLI entry point. Review the [Rust API](../api/rust-library.md)
and [CLI reference](../api/cli-reference.md) when an approved change
affects either contract. Use the [verification guide](verification.md)
to select the affected checks. Keep legal text and provenance in the
[licensing record](../../../LICENSING.md).
