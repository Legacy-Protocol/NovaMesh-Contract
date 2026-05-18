# NovaMesh Contract

**Smart Contract Repository for NovaMesh**

This repository contains the Soroban smart contract implementation for NovaMesh, a unified AI agent marketplace on Stellar. The smart contract serves as the core infrastructure for the NovaMesh platform, enabling secure marketplace operations, agent registration, and stablecoin-based payments.

## Repository Context

NovaMesh is a crypto-native agent discovery and monetization platform built on Stellar. This repository specifically contains the smart contract layer that powers:
- Agent marketplace operations and discovery
- Trust and reputation management on-chain
- Fast stablecoin payments and settlement
- Secure monetization of AI services

## Repository Structure

```
NovaMesh-Contract/
├── README.md                 — Project overview and setup instructions
├── CONTRIBUTING.md           — Contribution guidelines and process
├── CODE_OF_CONDUCT.md        — Expected behavior for contributors
├── LICENSE                   — Open source license
├── .github/                  — GitHub configuration
│   ├── ISSUE_TEMPLATE/       — Issue templates for bug reports and features
│   ├── PULL_REQUEST_TEMPLATE/ — PR template for submissions
│   └── workflows/            — GitHub Actions automation (linting, validation)
└── contract/                 — Soroban smart contract implementation
    ├── Cargo.toml           — Rust project manifest and dependencies
    ├── README.md            — Contract-specific documentation
    └── src/
        └── lib.rs           — Main contract implementation
```

## Repository Contents

- `README.md` — Project overview and repository guidance
- `CONTRIBUTING.md` — How to contribute to the project
- `CODE_OF_CONDUCT.md` — Expected behavior for contributors
- `contract/` — Soroban smart contract implementation written in Rust
- `.github/` — GitHub issue templates, PR templates, and workflows
- `LICENSE` — Open source license

## Project Overview

NovaMesh is designed to be a marketplace where developers monetize AI agents and users discover, test, and pay for services using instant stablecoin settlement.

Key themes:
- Frictionless onboarding with social login and embedded wallets
- Trust-first verification and reputation layers
- Fast stablecoin payments on Stellar
- Marketplace discovery, agent analytics, and monetization tooling

## Getting Started

1. Read the product requirements and roadmap in this repository.
2. Open an issue if you have a bug, improvement, or question.
3. Submit a pull request following the PR template.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for contribution guidelines and process.

## Issues and Pull Requests

Use the issue templates under `.github/ISSUE_TEMPLATE/` for bug reports and feature requests.
Use the pull request template at `.github/PULL_REQUEST_TEMPLATE.md` when submitting changes.

## GitHub Workflows

A GitHub Actions workflow is configured in `.github/workflows/lint.yml` to validate markdown, YAML, and JSON files on push and pull requests.

## License

This repository is licensed under the terms of the existing `LICENSE` file.
