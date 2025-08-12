# Rust Test Repository

This repository contains Rust code examples for testing component detection.

## Structure

### Workspace Pattern (Monorepo) - `workspace/`
- Workspace `Cargo.toml` with shared dependencies:
  - `web-api/` - HTTP web service using Axum
  - `cli-tool/` - Command-line application using Clap
  - `worker-service/` - Background worker service using Tokio
  - `shared-models/` - Shared data models library
  - `utils/` - Utility functions library

### Standalone Pattern - `standalone/`
- `actix-web-service/` - Independent web service with its own Cargo.toml
- `lambda-function/` - AWS Lambda function with its own Cargo.toml

## Detected Component Types

- **Web Applications**: `workspace/web-api/` (Axum), `standalone/actix-web-service/` (Actix Web)
- **CLI Applications**: `workspace/cli-tool/` (Clap)
- **Services**: `workspace/worker-service/` (Tokio), `standalone/actix-web-service/` (Actix Web)
- **Libraries**: `workspace/shared-models/`, `workspace/utils/`
- **Serverless Functions**: `standalone/lambda-function/` (AWS Lambda Runtime)