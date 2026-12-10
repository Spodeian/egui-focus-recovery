# Mirrors the jobs of .github/workflows/ci.yml. Sourced by tools/local-ci.sh, which provides
# `step`, `skip` and `missing` (see there).
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 RUSTC_WRAPPER=""

step "fmt" cargo fmt --check
step "demo" bash -c "cd examples/demo && cargo fmt --check && cargo build && cargo clippy --target wasm32-unknown-unknown -- -D warnings"
step "tests" cargo test
step "clippy" cargo clippy --all-targets -- -D warnings
step "clippy wasm32" cargo clippy --target wasm32-unknown-unknown -- -D warnings
step "docs" bash -c "cargo doc --no-deps && cargo doc --no-deps --target wasm32-unknown-unknown"
step "advisories" cargo deny --all-features check advisories
