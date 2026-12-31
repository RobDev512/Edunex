# Windows Installation Security

## Status

Implemented and validated as a laboratory foundation.
Production authorization remains disabled.

## Administrative provisioning

The laboratory provisioning script is located at:

scripts/deployment/Initialize-EdunexLab.ps1

The script requires administrative authorization and creates
an independent installation under:

C:\ProgramData\Edunex-Lab

The installation configuration contains:

- Configuration schema version.
- Persistent UUID v4 installation identity.
- Installation role: teacher or student.

Existing configurations are not overwritten.

## Filesystem permissions

The laboratory directory uses protected NTFS permissions.

- SYSTEM: full control.
- Built-in Administrators: full control.
- Built-in Users: read and execute.

Windows security identifiers are used instead of localized
account or group names.

## Native Rust implementation

The Windows security module is located at:

crates/edunex-core/src/installation/windows_security.rs

The implementation uses windows-sys and native Windows APIs.

Implemented capabilities:

- Security descriptor inspection.
- Owner SID validation.
- Discretionary ACL inspection.
- Individual access control entry validation.
- Rejection of excessive permissions for untrusted principals.
- Rejection of unsupported ACL entry types.
- Handle-based configuration reading.
- Bounded configuration size.
- Configuration schema and identity validation.
- Structural installation path validation.
- Reparse point rejection.
- Ancestor directory handle retention.
- Fixed-drive and NTFS validation.
- Persistent ACL capability validation.

## Installation location

The current laboratory uses ProgramData.

Production installations are intended to support
administrator-selected locations on compatible fixed NTFS drives.

The laboratory path is not the final production installation path.

## Validation results

Windows laboratory validation:

- 32 automated Windows security tests passed.
- 5 explicitly executed laboratory tests passed.
- 90 workspace tests passed in debug mode.
- 87 core and security tests passed in release mode.
- Debug and release Clippy checks passed.
- React and TypeScript production build passed.
- Rust formatting checks passed.

Laboratory tests are ignored by default because they require
an administrator-provisioned installation.

## Remaining security requirements

The current implementation is not a complete production
authorization boundary.

Remaining requirements include:

- Administrator-controlled installation location discovery.
- Authorization of ancestor directories and deletion rights.
- Verification of actual filesystem identity through handles.
- Stronger protection against path replacement and aliasing.
- Secure production database ownership and access.
- Privileged service or appropriately isolated storage design.
- Backend integration with Tauri.
- Testing with a dedicated non-administrator Windows account.
- Installation and migration testing on secondary drives.
- Fail-closed behavior for invalid production installations.

The desktop application must not require permanent
administrative elevation for ordinary operation.

Development profiles remain independent of the protected
production installation.
