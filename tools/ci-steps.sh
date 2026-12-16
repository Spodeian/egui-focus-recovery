# This repo's checks. Sourced by tools/local-ci.sh, which explains `step`, `fresh`, `slow`,
# `skip`, `gap` and `missing`. GitHub Actions repeats them on `main` (.github/workflows).

step "fmt" cargo fmt --check
step "demo" bash -c "cd examples/demo && cargo fmt --check && cargo build && cargo clippy --target wasm32-unknown-unknown -- -D warnings"
step "tests" run_tests
step "doc tests" cargo test --doc
step "clippy" cargo clippy --all-targets -- -D warnings
step "clippy wasm32" cargo clippy --target wasm32-unknown-unknown -- -D warnings
slow step "docs" bash -c "cargo doc --no-deps && cargo doc --no-deps --target wasm32-unknown-unknown"
fresh "advisories" cargo deny --all-features check advisories
