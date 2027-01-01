# aegis-orchestrator-proto

Canonical Protocol Buffer definitions for the AEGIS platform. This is the single source of truth for all gRPC contracts shared across AEGIS repositories.

## Versioning

This tree is the Rust crate `aegis-orchestrator-proto`. Every consumer holds it as a Carbon submodule tree at `vendor/aegis-proto`: an entry that names this tree at a cut. A git checkout of a consumer sees that entry as a gitlink to the commit of this tree's mirror that the cut rendered.

A semver tag drives the GitHub Release and the crates.io publish. Day-to-day builds do not download the crate from crates.io. A Rust consumer compiles the linked tree, named in its `Cargo.toml` as a path dependency:

```toml
aegis_orchestrator_proto = { path = "vendor/aegis-proto", package = "aegis-orchestrator-proto", version = "1.2.0-beta" }
```

`cargo package` rewrites the path dependency into a registry dependency, so a consumer's own crates.io release waits until this crate's matching tag has published.

A consumer moves its pin of this tree in the same change that first uses something newer than the pin holds, and every consumer moves its pin together when a change here removes or alters what exists; a change that only adds leaves an older pin working.

**Updating the proto:**

1. Change the `.proto` files in this tree and land the change. A cut of this tree is then taken.
2. In each consumer that moves its pin, point `vendor/aegis-proto` at that cut: an upsert of the entry with mode `160000` and the reference `tree:aegis-architecture/repos/aegis-proto@<cut>`. Mend in the same change what the consumer's code builds or matches of a changed message or service. Bump the `version` in the path dependency only when this crate's version changes.
3. Regenerate consumer bindings where that consumer checks them in.
4. Tag a release only when a release was asked for. That tag publishes the crate.

## Consumers

Each links this tree at `vendor/aegis-proto`, at a named cut.

### Rust crate, by path

These depend on package `aegis-orchestrator-proto` by path.

- `aegis-orchestrator` — `orchestrator/core/Cargo.toml`, path `../../vendor/aegis-proto`.
- `aegis-seal-gateway` — `Cargo.toml`, path `vendor/aegis-proto`. `build.rs` compiles `proto/seal_gateway.proto` of the link.
- `aegis-cortex` — `Cargo.toml`, path `vendor/aegis-proto`. `build.rs` compiles `proto/aegis_cortex.proto` of the link.

### Proto files alone

- `aegis-temporal-worker` — the link is copied into the image, and `proto/aegis_runtime.proto` is loaded at runtime with `@grpc/proto-loader`.
- `aegis-embedding-service` — the Docker build copies `proto/embedding.proto` of the link and generates Python stubs from it.

## Publishing

- GitHub Releases are created from semver tag pushes via [release.yml](.github/workflows/release.yml).
- crates.io publishing runs from the same tag pattern via [crates-publish.yml](.github/workflows/crates-publish.yml).
- The publish workflow expects a `CRATES_TOKEN` GitHub Actions secret.

## License

AGPL-3.0 — see [LICENSE](LICENSE).
