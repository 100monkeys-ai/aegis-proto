# aegis-orchestrator-proto

Canonical Protocol Buffer definitions for the AEGIS platform. This is the single source of truth for all gRPC contracts shared across AEGIS repositories.

## Versioning

This repository is the Rust crate `aegis-orchestrator-proto`. Rust consumers depend on that crate. They do not vendor this repository as a git submodule.

A semver tag drives the GitHub Release and the crates.io publish. Day-to-day builds do not download the crate from crates.io. They compile a sibling checkout of this repository, named in the consumer's `Cargo.toml` as a path dependency:

```toml
aegis_orchestrator_proto = { path = "../aegis-proto", package = "aegis-orchestrator-proto", version = "1.2.0-beta" }
```

CI checks this repository out beside the consumer at that path and pins the commit. `cargo package` rewrites the path dependency into a registry dependency, so a consumer's own crates.io release waits until this crate's matching tag has published.

The Node and Docker consumers below still pin a git submodule.

**Updating the proto:**

1. Change the `.proto` files in this repository, then commit and push.
2. In each Rust consumer, move the pinned checkout to that commit and open a pull request. Bump the `version` in the path dependency only when this crate's version changes.
3. Tag a release only when a release was asked for: `git tag 0.x.y && git push --tags`. That tag publishes the crate.
4. In each submodule consumer, move the submodule onto the commit or tag:

   ```bash
   cd aegis-proto
   git fetch
   git checkout <commit-or-tag>
   cd ..
   git add aegis-proto
   git commit -m "chore: bump aegis-proto"
   ```

5. Regenerate consumer bindings where that consumer checks them in.
6. Open the consumer pull requests together.

## Consumers

### Rust crate, sibling checkout

These depend on package `aegis-orchestrator-proto` by path. CI checks out `100monkeys-ai/aegis-proto` beside the consumer. None of them has an `aegis-proto` submodule.

- `aegis-orchestrator` — `orchestrator/core/Cargo.toml`, path `../../../aegis-proto`.
- `aegis-seal-gateway` — `Cargo.toml`, path `../aegis-proto`. `build.rs` compiles that checkout.
- `aegis-cortex` — `Cargo.toml`, path `../aegis-proto`. `build.rs` compiles that checkout.

### Git submodule

```bash
git submodule add https://github.com/100monkeys-ai/aegis-proto.git aegis-proto
```

- `aegis-temporal-worker` — submodule at `aegis-proto/`, copied in the image and loaded at runtime with `@grpc/proto-loader`.
- `aegis-embedding-service` — submodule at `aegis-proto/`, present for the Docker build context.

## Publishing

- GitHub Releases are created from semver tag pushes via [release.yml](.github/workflows/release.yml).
- crates.io publishing runs from the same tag pattern via [crates-publish.yml](.github/workflows/crates-publish.yml).
- The publish workflow expects a `CRATES_TOKEN` GitHub Actions secret.

## License

AGPL-3.0 — see [LICENSE](LICENSE).
