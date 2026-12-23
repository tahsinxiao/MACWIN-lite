# ADR-0005: iPhone-first development with Windows CI; runtime testing outstanding

Status: Accepted (2026-12-23)

## Context

The maintainer currently works entirely from an iPhone, with no Windows PC
available for building or testing.

## Decision

- Development is repository-first: code and documentation are written and
  reviewed through GitHub pull requests.
- GitHub Actions `windows-latest` runners compile and unit-test Rust code
  and produce artifacts. CI success proves compilation and unit tests only.
- Actual Windows runtime testing, VM integration testing, shell behaviour,
  driver interaction and target-hardware benchmarking remain **outstanding**
  until a Windows machine or VM is available. No runtime or performance
  claim is made before then.

## Consequences

- Stage 2+ decisions (shell owner, profile contents) wait for real test
  evidence.
- Documentation distinguishes clearly between "builds in CI", "tested in
  VM" and "tested on target hardware".
