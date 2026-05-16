# Security

> Security guidelines, threat model, and compliance requirements for bobotyping.

## Threat Model

- **What are we protecting?**: User desktop environment (from crashes) and local configuration files.
- **From whom?**: Malicious assets (if external themes are supported).

## Authentication & Authorization

- No authentication required for this local desktop application.

## Data Protection

- **Local Config**: Stored in standard user data directories. No sensitive PII.
- **Keystroke Logging**: **CRITICAL**: The application detects keystrokes to trigger animations BUT MUST NOT store, log, or transmit keystrokes.

## Dependencies

- Regular audits of cross-platform framework (e.g., Tauri/Electron) and UI libraries.
- Pin dependencies to specific versions to prevent supply-chain attacks.
