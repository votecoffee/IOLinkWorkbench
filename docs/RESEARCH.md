# Research and evidence index

The maintained guides record the current workflows and design decisions. Private receipts record verification for each release. Check vendor documentation and interface or licensing requirements once the bench hardware is selected.

## Decisions and remaining inputs

| Topic | Current conclusion | Maintained detail |
|---|---|---|
| Bench hardware | Master, firmware, configured port, sensor, IODD and signal remain unselected. | [First bench](../ROADMAP.md#first-physical-bench) |
| Initial adapter | ifm AL1350 IoT Core 3.1.x HTTP(S) is a documented target and loopback fixture, with no vendor USB SDK added. It is not selected or physically qualified bench hardware. | [AL1350 reference](../README.md#al1350-bench-setup), `src/transport/ifm.rs` |
| Writes | GUI and CLI support offline review and one-shot mode, readable ISDU, SystemCommand and process image writes. Physical behavior awaits bench qualification. | [AL1350 writes](WRITES.md) |
| Freshness | The supported AL1350 path returns host snapshots. Source update loss, cadence and age remain unknown without source metadata; value changes cannot supply it. | [Operations](OPERATIONS.md#timing-loss-and-saved-evidence) |
| Architecture | Transport, pure decoding, cyclic sampling, bounded CSV writer and independent acyclic clients remain separate. | [Development](DEVELOPMENT.md#ownership-and-flow) |
| Descriptions | IODD XML/ZIP selection, local standard/language/unit resources, CRC receipts and optional local XSD checks are supported. Full IODD Checker/profile-snippet conformance remains separate. | [Description workflows](OPERATIONS.md#descriptions-identity-and-manual-mapping), [roadmap](../ROADMAP.md#follow-on-work) |
| Typed input | IODD/manual mappings retain bit layout, signedness, byte order, scaling and units. Unknown or unsupported interpretation stays visible for review. | [README](../README.md), [live view](LIVE_VIEW.md) |
| Logging and review | Equal new source updates, on-change selection, host-poll uncertainty, rotations, drain/flush and saved consistency checks have distinct meanings. | [Capture review](CAPTURE_REVIEW.md), [CLI lifecycle](CLI_LIFECYCLE.md), [GUI lifecycle](GUI_LIFECYCLE.md) |
| Acyclic evidence | Saved raw ISDU replies retain the original query and any read failure. Offline review can use a later IODD, compare two catalogs on the same bytes, or compare two replies at the same address. | [Raw ISDU workflows](OPERATIONS.md#save-a-raw-isdu-reply) |
| Integration | CLI/files, opt-in loopback HTTP, latest-state MQTT and Windows shared memory are implemented. C FFI and production MQTT TLS/authentication remain follow-on work. | [Interfaces](INTERFACES.md) |
| Licensing | Project source is MIT and portable builds contain dependency notices. No proprietary SDK license or selected hardware/API entitlement is inferred. | [License](../LICENSE), [bench preparation](OPERATIONS.md#prepare-the-first-physical-bench) |

## Saved primary material

Original vendor/standard files remain private and outside Git. The cleanup ledger records their exact local locations, lengths and SHA256 values.

- The saved ifm AL1350 manual is `ifm-al1350.pdf`; the README links its product/document reference. The small `ifm-80284128.pdf` download was HTML rather than a PDF and is retained only in the historical archive.
- The saved IODD specification and guideline are the October 2025 V1.1.5 ZIPs, `iodd-spec.zip` and `iodd-guide.zip`, with their extracted examples/resources preserved. The local schema closure remains under `.local/schema-official-2025/`.
- `.local/vendor/` retains the 2025 system specification package, Interface V1.1.5 PDF and saved time-coding notes. Older interface material and intermediate audits are available in the historical archive.
- The EIPMaster reference stays read-only at pinned commit `593292766a1d927a405d7500aeca0b6583223589`. Its local checkout and the installed Rust toolchain/dependency sources are preserved. Reference-application capabilities are not capabilities of this application.

## Evidence and recovery

- Release receipts live in `.local/release-receipts/`. Use each receipt to locate and verify its portable ZIP and to distinguish simulator, loopback and offscreen GUI checks from physical operation. Visible GUI interaction and physical timing qualification remain pending.
- The November 14 checkpoint records v0.44.0 and v0.45.0. Its historical evidence and hash index are in `.local/cleanup/2026-11-14/`. The legacy capture remains at `.local/compatibility/0.17-normal/`.
- The December 9 scratch recovery is indexed in `.local/scratch-recovery/2026-12-09/README.md`. Its manifest maps historical paths to archive members or verified durable copies. Older GUI receipt paths were relocated to the release receipt directory.

Restore only the needed files to a private destination and check their SHA-256 against the applicable manifest. Run the maintained `tools/verify_*.py` commands against explicit fixture paths. Keep compact receipts and representative fixtures under the [artifact retention policy](DEVELOPMENT.md#artifact-retention-and-cleanup).
