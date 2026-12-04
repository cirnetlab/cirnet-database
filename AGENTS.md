# CIRNET Database agent guide

Use the approved local CIRNET Rules checkout for
[shared agent guidance](https://github.com/cirnetlab/cirnet-rules/blob/master/AGENTS.md),
[repository organization](https://github.com/cirnetlab/cirnet-rules/blob/master/en/rules/repository-organization.md)
and [bilingual documentation](https://github.com/cirnetlab/cirnet-rules/blob/master/en/policies/documentation.md).
Follow the current task's repository and operation scope.

## Ownership

- Keep a single Rust crate with one native CLI. Read the
  [module map](docs/en/architecture/overview.md) before placing code.
- Database owns backend connection, transaction and lock mechanics,
  generic migration coordination and administration. Product owners
  retain schema revisions, domain SQL, policy and external data.
- Preserve the [Rust API](docs/en/api/rust-library.md), the
  [CLI contract](docs/en/api/cli-reference.md), tests and historical
  fixtures. Read [LICENSING.md](LICENSING.md) before moving or reusing code.

## Verification and documentation

- Use the pinned development toolchain. Run `cargo fmt --all --check`,
  `cargo test --locked --release` and `cargo build --locked --release`.
- Use the [verification instructions](docs/en/contributing/verification.md)
  for PostgreSQL fixture prerequisites and evidence limits. Keep build
  output and transient logs in task-owned locations.
- Update English and Vietnamese together using the
  [documentation instructions](docs/en/contributing/writing-documentation.md).
  Record user-visible changes in the shared [changelog](CHANGELOG.md).
