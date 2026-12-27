[parallel]
format: format-biome format-just format-superhtml format-toml observability-server-format

[parallel]
format-check: format-check-biome format-check-just format-check-superhtml format-check-toml observability-server-format-check

[parallel]
typecheck: site-with-violations-typecheck exploratory-server-typecheck

[parallel]
build: observability-server-build

[parallel]
test: observability-server-test

[parallel]
check: format-check typecheck build test

clippy: observability-server-clippy

[private]
format-biome:
    biome check --write

[private]
format-check-biome:
    biome check

[private]
format-just:
    just --fmt

[private]
format-check-just:
    just --fmt --check

[private]
format-superhtml:
    superhtml fmt projects/site-with-violations/public/primary/index.html projects/site-with-violations/public/primary/tests/*.html projects/site-with-violations/public/cross-origin/*.html

[private]
format-check-superhtml:
    superhtml fmt --check projects/site-with-violations/public/primary/index.html projects/site-with-violations/public/primary/tests/*.html projects/site-with-violations/public/cross-origin/*.html

[private]
format-toml:
    tombi format .

[private]
format-check-toml:
    tombi format --check .

[private]
[working-directory('projects/observability-server')]
observability-server-format:
    cargo fmt

[private]
[working-directory('projects/observability-server')]
observability-server-format-check:
    cargo fmt --check

[private]
[working-directory('projects/observability-server')]
observability-server-build:
    cargo build --locked

[private]
[working-directory('projects/observability-server')]
observability-server-test:
    cargo test --locked

[private]
[working-directory('projects/observability-server')]
observability-server-clippy:
    cargo clippy --all-targets --locked

[working-directory('projects/observability-server')]
observability-server:
    cargo run

[parallel]
site-with-violations-and-exploratory-server: site-with-violations exploratory-server

[parallel]
site-with-violations-tunnel-and-exploratory-server: site-with-violations-tunnel exploratory-server

[parallel]
site-with-violations-and-observability-server: site-with-violations observability-server

[private]
pnpm-dependencies:
    pnpm i --frozen-lockfile

[private]
[working-directory('./projects/site-with-violations')]
site-with-violations-typecheck: pnpm-dependencies
    tsc -b --noEmit

[working-directory('./projects/site-with-violations')]
site-with-violations:
    node src/server.mts

[working-directory('./projects/site-with-violations')]
site-with-violations-tunnel:
    node src/server.mts --tunnel

[private]
[working-directory('projects/exploratory-server')]
exploratory-server-typecheck: pnpm-dependencies
    tsc

[working-directory('projects/exploratory-server')]
exploratory-server:
    node src/main.mts
