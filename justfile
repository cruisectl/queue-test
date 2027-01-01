# The quality gates. CI runs the same recipes.

set shell := ["bash", "-euo", "pipefail", "-c"]

rust_version := `sed -n 's/^rust-version = "\(.*\)"$/\1/p' Cargo.toml`

# To compile all tests takes more memory than GitHub's machines have. Without debug data it
# takes less, but a backtrace there lacks the line numbers. All recipes with tests share
# this, or the next one would compile everything once more.
test_build := if env("CI", "") == "" { "" } else { "--config profile.dev.debug=0" }

# Without `--workspace` the report leaves out the inner crates, and says nothing.
coverage_rules := "--workspace --fail-under-lines 90 --ignore-filename-regex 'src/main\\.rs$'"
coverage_target := "target/llvm-cov-target"
coverage_parts := "target/coverage-parts"
coverage_programs := coverage_parts / "programs.tar.zst"
unused_target := "target/unused-build"

# List the recipes
default:
    @just --list

# Run every gate that needs no GitHub
check: format lint minimum-rust test dependencies spelling secrets

# Check the format; `cargo fmt` fixes it
format:
    cargo fmt --check

# Run Clippy, with warnings as errors
lint:
    cargo clippy --locked --all-targets -- -D warnings

# Build with the oldest Rust version that Cargo.toml promises
minimum-rust: (need "rustup" "https://rustup.rs")
    cargo +{{ rust_version }} check --locked --all-targets

# Build the program as it is released
release-build:
    cargo build --release --locked

# Nextest leaves out the examples in doc comments, so Cargo runs those, with the
# first part. `slice` deals out the tests one by one, so that each of them is in
# exactly one part.

# Run the tests, or one part of them, such as `just test 2/3`
test part="1/1": (need "cargo-nextest" "cargo install --locked cargo-nextest")
    cargo nextest run {{ test_build }} --locked --no-tests=fail --partition slice:{{ part }}
    {{ if part =~ '^1/' { "just doc-tests" } else { "" } }}

# Run the examples in doc comments
doc-tests:
    cargo test {{ test_build }} --doc --locked

# Tests stop the program at some of its steps. This stops it at every one, which
# takes a few minutes.

# Let the program crash at each step of a commit, a merge and an undo
crashes: (need "cargo-nextest" "cargo install --locked cargo-nextest")
    cargo nextest run {{ test_build }} --locked --no-tests=fail --run-ignored only -E 'test(/git::tests::crashes::/)'

# With `CI` set, the tests for agents fail without a sandbox instead of being
# skipped. This says why before they run.

# Show the version of bubblewrap and run a tiny sandbox
sandbox: (need "bwrap" "the package bubblewrap")
    bwrap --version
    bwrap --unshare-user --unshare-pid --disable-userns --ro-bind / / --proc /proc --dev /dev true \
        || { echo "bubblewrap can't make a sandbox here. On Ubuntu, AppArmor may forbid it: see kernel.apparmor_restrict_unprivileged_userns."; exit 1; }

# Some tests kill the engine, which can leave a half-written profile;
# `--failure-mode all` skips it. Lost data only lowers the coverage.
# Nextest runs each test in a process of its own. In a shared one, a test that
# starts a program holds the locked files of the others for a moment.

# Run the tests and measure how many lines they reach
coverage: (need "cargo-llvm-cov" "cargo install --locked cargo-llvm-cov") (need "cargo-nextest" "cargo install --locked cargo-nextest")
    cargo llvm-cov nextest {{ test_build }} --locked --no-tests=fail --failure-mode all {{ coverage_rules }}

# CI measures the coverage in parts and joins them. With `%1m`, all processes of a
# program add their numbers to one file, in turn: a file of 7 MB for each test takes
# minutes to add up. A process that is killed while it makes the file can spoil it.
# That never raises the coverage, but tests that compare stderr then fail with an
# "LLVM Profile Error" in it. The report reads the measured programs too. They are
# the same in every part, so the first one hands them over, in an archive, because
# GitHub's artifacts forget that a file is a program. Each part starts afresh and
# deletes the others, so on one computer use `just coverage`.

# Measure one part of the coverage, such as `just coverage-part 2/3`
coverage-part part: (need "cargo-llvm-cov" "cargo install --locked cargo-llvm-cov") (need "cargo-nextest" "cargo install --locked cargo-nextest") (need "zstd" "the package zstd")
    rm -rf {{ coverage_parts }}
    mkdir -p {{ coverage_parts }}
    cargo llvm-cov clean --workspace
    LLVM_PROFILE_FILE_NAME='cruisectl-%1m.profraw' cargo llvm-cov nextest {{ test_build }} --locked --no-tests=fail --no-report --partition slice:{{ part }}
    find {{ coverage_target }} -name '*.profraw' > {{ coverage_target }}/profiles.txt
    "$(rustc --print target-libdir)/../bin/llvm-profdata" merge --sparse --failure-mode=all \
        --input-files={{ coverage_target }}/profiles.txt --output={{ coverage_parts }}/part-{{ replace(part, "/", "-of-") }}.profraw
    {{ if part =~ '^1/' { "find " + coverage_target + "/debug -name incremental -prune -o -type f -executable ! -name '*.so' -print0 | tar --create --zstd --file " + coverage_programs + " --null --files-from -" } else { "" } }}

# For the cache of CI: builds what coverage-part does, and chooses no test. Here,
# `--no-run` would mean that only the report is made.

# Build the tests that measure the coverage
coverage-build: (need "cargo-llvm-cov" "cargo install --locked cargo-llvm-cov") (need "cargo-nextest" "cargo install --locked cargo-nextest")
    cargo llvm-cov nextest {{ test_build }} --locked --no-tests=pass --no-report -E 'none()'

# Join the parts in target/coverage-parts and check the coverage of all tests
coverage-report: (need "cargo-llvm-cov" "cargo install --locked cargo-llvm-cov") (need "zstd" "the package zstd")
    #!/usr/bin/env bash
    set -euo pipefail
    parts=({{ coverage_parts }}/part-*-of-*.profraw)
    total="${parts[0]##*-of-}"
    total="${total%.profraw}"
    [ "${#parts[@]}" = "$total" ] || { echo "Parts of the coverage are missing. Found: ${parts[*]}"; exit 1; }
    cargo llvm-cov clean --workspace
    tar --extract --zstd --file {{ coverage_programs }}
    cp "${parts[@]}" {{ coverage_target }}/
    cargo llvm-cov report {{ coverage_rules }}

# The compiler finds unused code only where nobody outside could use it, and the
# tests need most modules to be public. So this checks a copy of the files with a
# `lib.rs` that opens nothing but `main`. The crates in `crates/` become modules of
# the copy, since a crate of its own counts all that is public as used. For Cargo the
# copy is the same package, so it has a build folder of its own: in the usual one, the
# next `cargo check` would take over the result. It is no gate: some code is there
# before its screen. What only tests use is in the list too, but no implementations of
# traits. One place can stand for several functions or fields, and the compiler doesn't
# always name them.

# List code that the program can't reach
unused:
    #!/usr/bin/env bash
    set -euo pipefail
    copy=target/unused
    rm -rf "$copy"
    mkdir -p "$copy"
    find "$PWD" -mindepth 1 -maxdepth 1 ! -name target ! -name src ! -name .git -exec ln -s -t "$copy" {} +
    cp -r src "$copy/src"
    # All of the code is one crate there, so that needs the libraries of all crates.
    rm "$copy/Cargo.toml" "$copy/Cargo.lock"
    cp Cargo.lock "$copy"
    # Some libraries are only for one system.
    system=linux
    [ "$(uname)" != Darwin ] || system=macos
    here="^\[target\.'cfg(target_os = \"$system\")'\.dependencies\]$"
    libraries() { sed -n -e '/^\[dependencies\]$/,/^\[/p' -e "/$here/,/^\[/p" | grep '^[a-z]' | grep -v ' path = '; }
    {
        sed '/^\[dependencies\]$/,$d' Cargo.toml
        echo '[dependencies]'
        cat Cargo.toml crates/*/Cargo.toml | libraries | sort -u -t ' ' -k 1,1
        sed '1,/^\[dependencies\]$/d' Cargo.toml | sed -n '/^\[/,$p'
    } > "$copy/Cargo.toml"
    mkdir "$copy/src/crates"
    modules=() places=()
    for manifest in crates/*/Cargo.toml; do
        folder=$(dirname "$manifest")
        name=$(sed -n 's/^name = "\(.*\)"$/\1/p' "$manifest" | head -n 1 | tr - _)
        inner=$copy/src/crates/$name
        cp -r "$folder/src" "$inner"
        find "$inner" -name '*.rs' -exec sed -i -E "s/\bcrate::/crate::crates::$name::/g" {} +
        mv "$inner/lib.rs" "$inner/mod.rs"
        modules+=("$name")
        places+=(-e "s|^src/crates/$name/mod\.rs|$folder/src/lib.rs|" -e "s|^src/crates/$name/|$folder/src/|")
    done
    for name in "${modules[@]}"; do
        find "$copy/src" -name '*.rs' -exec sed -i -E "s/(^|[^:[:alnum:]_])(::)?$name\b/\1crate::crates::$name/g" {} +
    done
    {
        echo '#![allow(unused, unexpected_cfgs)]'
        echo '#![warn(dead_code)]'
        echo 'extern crate self as cruisectl;'
        echo 'pub mod program { include!("main.rs"); pub fn start() { main(); } }'
        echo "mod crates { $(printf 'pub mod %s; ' "${modules[@]}")}"
        # What is `pub` here would count as used.
        sed -E 's/^pub //' "$copy/src/lib.rs"
    } > "$copy/src/whole.rs"
    mv "$copy/src/whole.rs" "$copy/src/lib.rs"
    log=$copy/log.txt
    echo "Checking all of the code. This takes a few minutes the first time."
    cargo check --lib --message-format short --manifest-path "$copy/Cargo.toml" \
        --target-dir "{{ unused_target }}" 2> "$log" || { cat "$log"; exit 1; }
    sed -nE 's/^(src\/[^ ]+): warning: (.*)$/\1 \2/p' "$log" | sed "${places[@]}" | sort -V | tee "$copy/list.txt"
    echo
    echo "$(wc -l < "$copy/list.txt") places that the program can't reach, by folder:"
    sed -E 's/^((src|crates\/[^/]+\/src)\/[^/:.]+).*/\1/' "$copy/list.txt" | sort | uniq -c | sort -rn

# If cargo-machete cannot read a manifest, it only prints that and is content.

# Look for security holes, unsuitable licenses and unused dependencies
dependencies: (need "cargo-deny" "cargo install --locked cargo-deny") (need "cargo-machete" "cargo install --locked cargo-machete")
    cargo deny --locked check
    cargo machete 2>&1 | tee -a /dev/stderr | { ! grep "error when handling" >/dev/null; }
    targets=$(sed -n '/^targets = \[/,/\]/p' deny.toml | grep -o '"[^"]*"' | tr -d '"') || { echo "deny.toml names no targets"; exit 1; }; \
    for target in $targets; do scripts/licenses.sh "$target" >/dev/null; done

# Print the licenses of all libraries in the program for one system, such as `aarch64-apple-darwin`
licenses target:
    @scripts/licenses.sh {{ target }}

# Check the spelling; `typos --write-changes` fixes it
spelling: (need "typos" "cargo install --locked typos-cli")
    typos

# Gitleaks is content with an empty or shortened history, so both are checked.

# Look for secrets in the whole Git history
secrets: (need "gitleaks" "https://github.com/gitleaks/gitleaks#installing")
    @[ "$(git rev-parse --is-shallow-repository)" = false ] || { echo "This clone lacks older commits. Get them with: git fetch --unshallow"; exit 1; }
    gitleaks git --no-banner --no-color --redact --verbose 2>&1 | tee -a /dev/stderr | grep -E '\b[1-9][0-9]* commits scanned' >/dev/null

# Open the pull request of a release, such as `just release 0.2.0`
release *version: (need "gh" "https://cli.github.com")
    @scripts/release.sh {{ version }}

[private]
need tool install:
    @command -v {{ tool }} >/dev/null || { echo "{{ tool }} is missing. To install it: {{ install }}"; exit 1; }
