# Testing

Each layer tests what only it can see, and the fast layers carry the edge cases. A failure should point at one layer: if an end-to-end test is the only one that catches a bug, add a faster test for it too.

| Layer | What it proves | Where | Run |
|---|---|---|---|
| Unit and property | Models, export formats, validation rules and their invariants (`proptest` generates the inputs) | `crates/shared/tests` | `cargo test -p shared` |
| App logic | Undo/redo, the command palette, imports, exports and shared links, driven through `TemplateApp` without a window | `crates/app/tests` | `cargo test -p app` |
| API (HTTP) | Every route: status, headers, typed body, RFC 9457 errors, body and item limits. Requests go through the real `axum` router in-process, no network | `crates/api/tests` | `cargo test -p api` |
| Browser (wasm) | DOM and storage behaviour in real headless browsers | `crates/web/tests` | `cargo test -p web --test wasm_tests --target wasm32-unknown-unknown` |
| End-to-end | The release build served the way production serves it (`wrangler dev`): the app starts without errors, its widgets are reachable through the accessibility tree, an item can be added through it, navigation works, axe finds no WCAG 2 A/AA violations, and the API answers through the Workers runtime | `e2e/tests` | see below |
| Benchmarks | Export speed (Criterion), so regressions are measured, not guessed | `crates/shared/benches` | `cargo bench -p shared` |

All native tests at once (what CI runs, with retries for flaky tests):

```bash
cargo nextest run --workspace --exclude desktop
```

## End-to-end tests

```bash
trunk build --release --public-url /   # build crates/web/dist first
cd e2e
npm ci
npx playwright install chromium
npx playwright test                    # starts wrangler dev itself on port 8788
```

`playwright test --ui` opens the interactive runner, and a failed run in CI uploads the HTML report with traces (`playwright-report`).

egui paints to a `<canvas>`, so there is no DOM to test directly. `egui-web-accesskit` mirrors the widgets into an invisible ARIA tree for screen readers, and the tests drive the app through it: they find widgets by role and name, activate buttons with a DOM click event and fill text fields, which is what assistive technology does. A widget the tests cannot find by role and name is one a screen-reader user cannot use either.

Rules the suite follows, worth keeping as it grows:

- **Wait for state, never for time.** Tests wait for the accessibility tree to appear instead of sleeping.
- **Find elements the way people do**: by role, label and visible text.
- **Any console error fails the test.** A wasm panic surfaces there first: this is how the suite found that `spodeian-ui`'s frame pacer crashed every web build on startup.
- **Keep edge cases in the fast layers.** `e2e/tests/api.spec.ts` only proves the deployed wiring; the input-validation cases live in `crates/api/tests`.

## Coverage

```bash
cargo llvm-cov nextest --workspace --exclude desktop --html
```

CI uploads the HTML report as the `coverage-report` artifact. Coverage shows what no test runs; it does not show what is tested well, so there is no threshold to chase.
