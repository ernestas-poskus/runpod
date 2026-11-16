# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- N/A

### Changed

- N/A

### Deprecated

- N/A

### Removed

- N/A

### Fixed

- N/A

## [0.9.0] - 2026-11-16

### Added

- The full Runpod REST API v2 surface: one service trait per API area
  (`AccountService`, `AuditLogsService`, `BillingService`, `CatalogService`,
  `ClustersService`, `CostCentersService`, `GlobalVolumesService`,
  `NetworkVolumesService`, `OrganizationService`, `PodsService`,
  `RegistriesService`, `ServerlessService`, `SignupService`,
  `TemplatesService`).
- `LogStream` for pod and serverless worker log streams (server-sent events).
- `Error::Api` carrying the v2 problem document, and `Error::UnexpectedStatus`.
- `codegen/gen.py`, which generates the models and service traits from
  `openapi.json`, and `tests/spec_examples.rs`, which checks every documented
  example against the generated types.

### Changed

- **Breaking:** the REST client targets `https://api.runpod.io/v2` instead of
  `https://rest.runpod.io/v1`, which Runpod retired on 2026-11-15. Models and
  method signatures follow the v2 schemas: lists are cursor-paginated
  (`List*Response { items, pagination }`), endpoints live under
  `ServerlessService`, registry credentials under `RegistriesService`, pod
  start/stop/restart/terminate go through `PodsService::pod_action`, and
  `create_pod` returns `CreatePodResponse::Created` or `::Accepted` (queued).
- **Breaking:** the serverless job client defaults to `https://api.runpod.ai/v2`,
  the inference host, since `api.runpod.io/v2` is now the management API.
- Enum fields accept values this SDK does not know as `Unknown` instead of
  failing the whole response.
- `serde_json` is a regular dependency.

### Removed

- **Breaking:** the v1 models and services (`EndpointsService`,
  `VolumesService`, `RegistryService`, `*Input`/`*Query` v1 types) and pod
  `reset`, which v2 does not offer.

### Fixed

- N/A

### Security

- N/A

## [0.2.2] - 2025-12-08

### Fixed

- Fixed builder module tests

### Removed

- Removed redundant `RunpodBuilder` and `RunpodBuilderError` exports from crate
  root (still accessible via `builder` module)

## [0.2.1] - 2025-12-07

### Added

- Added `client::builder` module containing `RunpodBuilder` and
  `RunpodBuilderError`

### Changed

- Improved crate description for better discoverability
- Updated module documentation for better clarity

## [0.2.0] - 2025-12-07

### Added

- Added serverless module exports to prelude for convenient imports

### Removed

- **BREAKING**: Removed GraphQL support and `graphql` feature flag
  - Removed `RunpodClient::graphql_query()` method
  - Removed `RUNPOD_GRAPHQL_URL` environment variable support
  - Removed GraphQL-related configuration from `RunpodConfig`

## [0.1.0] - 2025-11-06

### Added

- Initial implementation of Runpod Rust SDK
- Full support for Runpod REST API endpoints
- `RunpodConfig` and `RunpodBuilder` for client configuration
- Service modules for managing resources
- Comprehensive type-safe models for all API resources
- Builder pattern support for configuration via `derive_builder`
- Optional `tracing` feature for logging support

[Unreleased]: https://github.com/ernestas-poskus/runpod/compare/v0.9.0...HEAD
[0.9.0]: https://github.com/ernestas-poskus/runpod/compare/v0.8.0...v0.9.0
[0.2.2]: https://github.com/ernestas-poskus/runpod/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/ernestas-poskus/runpod/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/ernestas-poskus/runpod/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/ernestas-poskus/runpod/releases/tag/v0.1.0
