# Contributing & Noncommercial Contributor Agreement

Thank you for contributing to this Spodeian project (`Copyright 2026 Liam (https://github.com/Spodeian)`).

## Branching & Pull Requests

- Target the `dev` branch for all pull requests (`main` is reserved for reviewed releases).
- Ensure formatting (`cargo fmt --check`), lints (`cargo clippy --workspace --all-targets -- -D warnings`), docs (`RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --workspace`), and tests (`cargo test --workspace`) pass before opening a PR.

## Contributor License Agreement (CLA)

This repository is licensed under **PolyForm Noncommercial 1.0.0** (`PolyForm-Noncommercial-1.0.0`). Because PolyForm Noncommercial restricts commercial use and permits the project maintainer to grant separate commercial licenses:

1. **License Grant:** By submitting a pull request, patch, or other contribution to this repository, you grant **Liam (https://github.com/Spodeian)** and recipients of software distributed by the project a perpetual, worldwide, non-exclusive, no-charge, royalty-free, irrevocable copyright and patent license to reproduce, prepare derivative works of, publicly display, publicly perform, sublicense, and distribute your contributions under **PolyForm Noncommercial 1.0.0** as well as any separate commercial or dual license offered by the maintainer.
2. **Originality & Authority (DCO):** You represent that each contribution is your original creation (or that you hold sufficient rights to grant the license above) and that you are legally entitled to submit it. Include `Signed-off-by: Name <email>` in commit messages when applicable.
3. **No Obligation:** You retain copyright in your original contributions, and neither party is obligated to accept or use any submission.

## Template placeholders

`wrangler.toml`, `android/app/build.gradle.kts`, `android/app/src/main/AndroidManifest.xml` and `ios/project.yml` hold `{{project-name}}` or `{{crate_name}}`, which cargo-generate fills in. CI in this repo fills them in before deploying (`static.yml`) and before release builds (`release.yml`). To build the Android or iOS app in this repo, replace the placeholders locally (`com.example.{{crate_name}}` is not a valid Android package name) and do not commit that change.
