# Roadmap

## Windows preview

- Compare two raw ISDU snapshots at the same address. Show changed wire offsets and retained connection evidence, including failed or empty replies.

- Use a raw ISDU snapshot as the reply source for two-catalog comparison, including replies captured before an IODD was available.

- Decode a raw ISDU snapshot with another saved IODD profile. Keep the original read evidence visible and report the selected profile’s identity check against the recorded device.

- Save a raw ISDU reply or failure at a chosen index and subindex. Review the bytes and connection evidence offline, with typed interpretation from the embedded catalog when available.

- Check a profile’s selected port against a saved ifm master inspection. Review route, firmware, mode, connected identity, and the recorded port settings offline.

- Replay a saved Detailed Device Status reply under a revised IODD profile. Compare event interpretations by slot, retain both decodes, and check revised identity pins against the recorded reads.

- Inspect one saved CSV row by sample index after verifying the capture. Preserve recorded quality and offer a revised mapping preview on the same bytes.

- Compare a saved process readback with a revised profile. Reuse the captured input or output bytes and show mapping and value changes beside the original read context.

- Compare a parameter snapshot directly with a revised profile. The snapshot supplies the original catalog and recorded reply for the offline comparison.

- Use a saved parameter snapshot as the reply source for catalog comparison. Preserve the recorded address, bytes, host time, and connection identity checks.

- Decode one recorded ISDU reply with two saved parameter catalogs. Compare changed value interpretations and retain usable record or array members alongside any decode errors.

- Compare saved IODD parameter catalogs by ISDU index and record subindex. Review added, removed, and changed declarations, array element changes, and unresolved standard references.

- Compare saved IODD output layouts by declared length, wire encoding, field definitions, and layout selection. Optionally decode one recorded output image with both profiles.

- Decode the same recorded payload through two saved input mappings. Review value differences, wire warnings, and per-profile errors alongside the mapping comparison.

- Compare saved input mappings before applying an IODD re-import or host edit. Review effective field definitions and origins, field order, the IODD selection, and input geometry offline.

- Compare saved Device ErrorCount replies by wire equality and signed numeric difference when recorded context matches. Keep both source reviews and the unknown interval error total visible.

- Compare saved Device Access Locks reads by wire equality and XOR mask. List changed lock flags for compatible recorded identity and IODD support while retaining both source reviews.

- Compare saved process readbacks by changed wire byte and mapped field. Preserve both source reviews. Show typed changes only when direction, recorded connection context, and mappings agree.

- Read optional ProcessDataInput and ProcessDataOutput at 40:0 and 41:0. Decode the stored payload through the existing input or output mapping and preserve the one-off reply separately from cyclic acquisition.

- Compare two saved device revision snapshots. Check wire bytes per reply and compare decoded strings when the recorded connection and device context match. Keep both source reviews and any comparison limits visible.

- Read device HardwareRevision and FirmwareRevision at 22:0 and 23:0. Preserve partial replies, detect changed device or master context, and decode recorded strings offline.

- Read the optional device ErrorCount at 32:0, with saved raw replies, read errors and offline decoding. Keep the vendor count separate from pending events and source-loss accounting.

- Compare recorded Page 1 minimum cycle, SIO, M-sequence capability and payload byte widths with the saved IODD. Keep geometry comparisons conditional on the selected layout and show unavailable evidence explicitly.

- Decode recorded wired IO-Link 1.1 Direct Parameter Page 1. Show reported cycle settings, process-data lengths, capabilities and Vendor/Device IDs, with offline comparison against profile pins.

- Decode recorded Data Storage state, storage size, checksum marker, and index-list pages offline. Reject writes to reserved index 3 in AL1350 plans.

- Read and decode DeviceAccessLocks at 12:0. Compare observed flags with IODD declarations, retain raw and failed replies in optional snapshots, and reopen them offline.

- Compare saved device profile snapshots by exact reply bytes, added and removed profile IDs, and descriptor changes by starting offset. Review both source snapshots with any restrictions from missing replies or changed target context.

- Read ProfileCharacteristic and both process descriptors from one configured port, with independent acyclic access and saved per-query replies. Reopen the snapshot offline and review partial results and target changes.

- Preview and add host-only manual input fields from unoccupied, supported ranges of a recorded PDInputDescriptor reply. The CLI can save a new profile, and the GUI applies reviewed fields to the active profile.

- Review recorded input and output process data descriptors at 14:0 and 15:0. Compare each descriptor's geometry with imported IODD fields, preserving malformed replies, partially mapped ranges, and profile-specific codes.

- Decode a recorded ProfileCharacteristic reply at index 13, subindex 0 in the GUI and CLI. Compare the list with the saved IODD and retain raw bytes, malformed ordering and missing or unexpected IDs.

- IODD inspection retains declared device capabilities and profile IDs in the GUI, CLI and saved profiles. The declaration is independent of observed lock state, master configuration and device profile reads.

- Cyclic typed views honor IODD `Bin`, `Hex`, and Boolean `Dec` preferences on input and output. Capture and offline re-decode retain the underlying values.

- Cyclic numeric fields can show localized IODD range names. The decoder checks inclusive, unscaled bounds and suppresses overlapping range labels. Ordinary numeric CSV values and source validity remain separate.

- Cyclic Float32 fields import localized IODD state names and match them before engineering scaling and rounding. Both signs of zero share an IODD name while retaining their raw representation. CSV continues to record the numerical value.

- Compare saved master inspections offline in the GUI or CLI. The comparison reports recorded context and separates supply, link, connected-device and configured-port changes. Both original inspections remain available.

- Save a master inspection to a new JSON file and reopen it in the GUI or CLI offline. The saved endpoint and observations preserve the original context, including incomplete second-batch results.

- Inspect master reads the configured cycle preset, validation IDs and raw validation/Data Storage mode on all ports of the four supported ifm models. The GUI groups these settings under Port configuration alongside independent connected-device observations.

- Inspect master reports temperature, supply voltage, sensor-supply current, and raw supply status for all four ifm models. Partial diagnostics preserve the available port observations.

- Read-only ifm AL1351 (four ports) and AL1353 (eight ports) extend documented IoT Core coverage. Loopback checks enumerate every port, capture host polls, read high-port diagnostics, and reject requests through a mismatched model or the AL1350 write workflow. The new templates leave cycle conversion unset pending unit confirmation.

- One-shot ifm master inspection reads master identity and metadata for every port from one saved profile. The GUI and CLI retain unavailable device fields and gateway codes, with model and firmware checks before reading ports.

- Read-only ifm AL1352 routing supports status, cyclic input capture and explicit ISDU reads on ports 1–8. Loopback verifies the high port addresses, model check and eight independent capture bundles.

- Decode recorded device application ErrorTypes in GUI and CLI. The offline lookup reads both code bytes and resolves localized vendor terms and standard references from the saved IODD catalog.

- Cyclic Boolean and integer fields show localized IODD state names in live, offline and reviewed output views. Names match exact raw values, including packed record members and array elements. Typed CSV cells retain their Boolean and engineering representation.

- GUI multi-port status reads use reviewed profiles and report master, identity and diagnostics for each port. Results stay visible when another port fails. Acyclic-only and output-only profiles support status checks before a CSV destination is selected.

- Conditional layout checks resolve the saved IODD selector offline and compare an explicit acyclic read with the declared value. Records and arrays with individual access disabled use a whole-value read and select the declared member from its reply. The operator can review matches, mismatches, and undecodable replies in Mappings or CLI. Loopback checks hold a selector read while cyclic polling continues.

- Cyclic `TimeT` and `TimeSpanT` support scalar, record, array and manual mappings. GUI and CLI show timezone-independent UTC or signed durations. CSV and offline re-decode preserve exact ticks, separate from capture timing.

- Cyclic UTF-8 and US-ASCII `StringT` values retain raw bytes and isolate encoding errors to their field. GUI, CLI, CSV, Signal review and offline re-decode distinguish valid empty text, malformed text and unavailable cells.

- Cyclic `OctetStringT` scalar, record, and array values preserve ordered bytes in the GUI and CLI. Input CSV, saved verification, and raw-capture re-decode support the same mapping. Manual fields accept byte-aligned widths up to 32 bytes.

- Imported standalone integer inputs derive standard padded wire widths. Live and offline views flag noncanonical padding, and saved verification counts affected valid CSV rows.

- Standalone Boolean inputs decode the whole byte. Live and offline views flag noncanonical true bytes, and saved verification counts affected valid CSV rows. Older and packed one-bit mappings preserve their saved interpretation.

- Compare saved diagnostic snapshots in GUI and CLI. Matching recorded context and valid replies enable Device Status comparison, counts of pending qualifier/code pairs, and a separate view of wire-slot positions.

- Save explicit Device Status and Detailed Device Status reads as a JSON snapshot with per-query bytes, errors and connection context. GUI and CLI review use the embedded IODD event catalog and retain partial results and changed-master/device observations.

- Logging → Multiple ports reviews saved profiles, runs independent port captures, and shows live port observations and individual saved results. The header controls stop and flush across pages.

- CLI capture can run independent cyclic sessions for up to four explicitly configured ports on one master. Per-port CSV, reconnect and timing reports are published alongside a batch outcome. Simulator, AL1350 loopback and isolated Windows interruption tests cover independent drains and partial failures.

- Standalone IODD integer output editing regenerates sign or zero padding in the applicable wire container. Checked and offline reads retain mismatched padding and flag it for review.

- Saved parameter snapshots compare exact bytes and retain independent decoded values, identity and diagnostics. Matching composite definitions and observed device types permit per-member comparisons.

- CLI status reports read up to four explicitly profiled ports of one master concurrently, retaining each result and identity check when another port fails. Verified on simulator and AL1350 loopback.

- Standalone IODD Boolean outputs use 00 and FF for reviewed writes. Checked reads and offline decoding retain noncanonical bytes with an interpretation warning. Preflight and readback compare the exact image.

- An explicit empty IODD process data layout can be imported for status, ISDU, parameter snapshots and diagnostics. Acyclic-only profiles block cyclic input and output paths and keep the applicable device workflows available.

- Import an output-only IODD layout into a profile for offline output inspection, status, ISDU reads and reviewed outputs. Workbench rejects input monitoring and capture before opening a cyclic session. Manual input mappings are retained for later review.

- Checked process-output reads retain the raw gateway image and show the paired IODD field values when the image width and recorded layout confirmation permit interpretation. The GUI and CLI can also decode pasted output images offline under the selected layout.

- Process output drafts can replace one IODD field in the exact expected image. The GUI and CLI show the entire proposed image for the same width, padding, approval and preflight checks as a raw draft. Supported values include packed Boolean, signed and unsigned integers, and finite Float32.

- The selected IODD input layout retains its paired process output declaration. Offline full-image output previews show typed expected and proposed values and changes to unmapped bits. The preview checks byte width, padding and recorded layout confirmation. IODD inspection lists output-only layouts separately.

- A typed member edit can build a complete record or array write at subindex 0, including for IODDs with direct subindex access disabled. The proposed image keeps every bit outside the selected member.

- ISDU previews show expected and proposed IODD values together, with before-and-after member bytes for whole records and arrays. The comparison appears in CLI preview and receipt JSON.

- The CLI accepts an exact imported IODD parameter ID for checked ISDU reads and reviewed writes. The resolved index and subindex are the addresses used for review and approval.

- Checked ISDU current-value reads show the matching IODD interpretation, including engineering displays and decoding issues. The exact returned hex remains available for the expected-value check.

- Device → Writes can search imported IODD names, IDs and indexes for eligible ISDU parameters and subindexes. An explicit selection fills the numeric address, and changing the address clears the draft values.

- Reviewed single `StringT` writes distinguish exact readback from the same IODD text returned with different zero padding. Expected bytes still require an exact match before dispatch. Receipts retain the returned bytes.

- The GUI and CLI encode typed Boolean, 2- to 64-bit integer, Float32, time, duration, text and octet string ISDU drafts from the imported IODD. Integer drafts use standard wire containers, and a standalone Boolean true encodes as `FF`. Temporal entry uses millisecond precision and shows exact fixed-point ticks at review.

- ISDU write previews show the IODD interpretation of proposed bytes, including whole records and packed arrays. They reject supported datatype and value-domain failures offline and require bits outside declared writable members to match the expected image. Unsupported or ambiguous value definitions remain flagged for manual review. Bench qualification remains open.

- Inputs can copy the displayed raw bytes into the offline decoder together with receipt quality and the original mapping. The copied sample and pasted draft have separate views.

- Logging can check a proposed output folder and show its resolved path before recording. Start checks it again and rejects an unavailable destination before dispatch.

- Drop a finalized capture's capture.toml or a re-decoded bundle's receipt.toml in the saved capture workspace to select its folder for explicit verification.

- Verified captures supply the Signal picker with saved fields and units in CSV order. A verified capture with no typed columns links to re-decode options.

- Connection review and Logging show enabled feed destinations and catch configuration errors before startup. Fix links select the affected Integration page.

- Connection review and Logging check the selected read route locally before starting. Endpoint and conditional IODD issues link to their settings. Reachability, device identity and port status are observed during the read.

- Named reads, raw ISDU reads, Product ID checks and device diagnostics keep individual results labeled with their original queries. Event definitions expand below the diagnostic result.

- Named IODD parameters are searchable by name, ID and index in live and offline views. Read and decode controls stay above expandable IODD details. Saving a parameter snapshot has its own expandable controls.

- Offline saved captures have focused Verify, Signal, Exports and Compare pages. Navigation stays visible above scrollable results. Verify, Signal and Exports share the folder and retain their results when switching pages.

- Logging shows the active output folder and links the latest finalized recording to Offline review. A later monitor session leaves the recording available, and generated names keep the selected parent folder. The cross-tab simulator test stops, flushes and verifies using the same shortcut as the operator.

- File drops select one profile or IODD path for explicit review/load/inspection, with owner/draft fences and no automatic file reads or connection. Open and Save destinations are separate, so selecting a file does not redirect saving. A new IODD path clears stale preview/ZIP selection. Synthetic event tests and hidden native preview painting are verified separately from visible Explorer/OS drop delivery.

- Device opens a short setup overview with direct links to connection, IODD/manual mappings, identity expectations and CSV values. Profiles separates explicit bundled starting points from file load/save. Starter replacement clears the old save path; replacements respect active owners and pending drafts. Missing endpoint and IODD review notes remain host setup observations, not physical readiness.

- The GUI follows EthernetIP Workbench's persistent action bar and focused workflow tabs. Device setup, live Inputs, Logging, Mappings, Parameters, Integration, Diagnostics and Offline no longer share three long screens. Profiles and connection review use separate windows; advanced settings expand on demand. In-process tests cover normal/minimum-size toolbar bounds, navigation, hidden drafts and cross-tab simulator Stop-and-flush. See the [GUI workflow](docs/GUI_WORKFLOW.md); native visible/DPI acceptance remains separate.

- GUI acquisition admission now shares the button predicate and enforces one owned cyclic session through completion consumption. Closing, pending drafts and IODD inspection reject starts before preparation; independent acyclic/review jobs remain separate. Fresh stop/display state is installed only after worker launch succeeds, preserving prior evidence on launch failure. Tests reproduce the original early stop reset, deny pending/unread ownership replacement, and verify consecutive GUI-controlled simulator CSV captures with unrelated completion channels held, exclusive destinations and unchanged prior files. Stored formats and transport behavior are unchanged.

- Final-run and saved review expose recorded terminal host receive age, separate from source freshness, receive spacing and writer drain. Common verification checks acquisition/row bounds and known zero-receive contradictions; exact CSV agreement requires complete received coverage and allows one microsecond of truncation. Filtered/dropped/missing populations do not reconstruct the last receive. Comparison requires equal acquisition duration. Tests cover legacy absence, snapshot uncertainty, safe arithmetic, failed publication and rehashed local-export contradictions. Acquisition/profile/CSV/export formats remain unchanged; saved review adds an optional timing field and a comparison metric.

- Live GUI observation ages now advance from monotonic host instants while receipt quality and gateway age remain explicit historical observations. Held/stopped/disconnected/unusable input retains raw bytes and hides typed values. The display-age budget includes the existing 80 ms publication/repaint handoff so ordinary GUI delay does not become source staleness. Five deterministic tests and six additional synthetic native-offscreen cases cover recent, held, stopped, invalid, old-update and snapshot-unknown views. Capture/CSV/interface behavior and physical acceptance are unchanged.

- Native Windows CLI interruption checks now cover Ctrl+C with CSV rotation, repeated Ctrl+Break under bounded-queue backpressure, an unanswered loopback poll through its timeout, and writer failure during interrupted drain. Clean captures verify with exit 130; writer failure retains unconfirmed rows and exits 1. The helper uses an isolated hidden console, exact process membership checks and job containment. A maintained lifecycle guide separates these process-level results from terminal keyboard routing, console close/OS shutdown, GUI and physical acceptance. Application acquisition/storage behavior is unchanged.

- GUI close now waits for cyclic drain/flush and all pending acyclic/inspection/review/export workers, including hidden-tab parameter results. New work is disabled during closing; a capture completion failure cancels exit and remains visible. In-process tests cover six worker domains, worker failure/disconnection, new-session refusal and an actual GUI-controlled simulator capture with verified rotated CSV. An operator checklist separates these modeled results and native offscreen startup from still-pending visible/DPI/window-manager/hardware acceptance.

- Saved-quality validation checks available validity/staleness/source-classification populations, source-profile stale thresholds, and selected-row age/flag consistency. Streamed category counts use subset bounds unless recorded complete receive coverage supports equality. Validity and staleness remain independent overlapping domains; missing older metrics stay unknown. Tests cover unknown flags, invalid/stale overlap, filtered/dropped rows, bounds, rehashed export corruption and source-policy preservation during re-decoding. Review/capture/CSV formats are unchanged.

- Shared saved-capture accounting now checks available reconnect/end-state, poll/receive and eligible/selected/unchanged populations. Complete, unfiltered counter CSVs crosscheck recorded within-generation source gaps; filtered/dropped/legacy populations do not imply complete coverage. Tests include counter wrap, equal payloads, empty generations, snapshot uncertainty, header-only contradictions, safe arithmetic, non-published failed outputs and rehashed export corruption. Existing valid formats and review output shapes are unchanged.

- Saved identity review retains configured pins, accepted/rejected master/device observations, producer check text and a separate offline recheck in GUI/CLI. Common verification rejects known accepted-pin contradictions and out-of-range accepted device IDs. Comparison includes observed master/firmware/port and device fields, suppressing deltas on differences or unavailable required observations. Missing legacy fields stay unknown; no per-generation identity history, authentication or live query is inferred.

- Shared saved-timing validation now applies to verification, interface/field review, comparison, re-decoding and local export verification. Quantile/frequency consistency, available observation counts, host acquisition bounds and snapshot/source distinctions share one contract. Missing legacy data remains unavailable; gateway clocks are independent of host elapsed duration. Tests cover corrupted aggregates across all entry points, non-published failed outputs, rehashed exports, old captures, extreme values, and snapshot/clock boundaries.

- Offline two-capture comparison in CLI and GUI verifies both bundles and retains their complete reviews, hashes, timing and separate loss domains. It lists acquisition, mapping, logging and exporter setting differences. Available timing deltas require matching recorded context; count deltas also require equal acquisition duration. Missing context, invalid spacing and capture/worker failures cannot produce misleading deltas. No clock alignment, inferred physical provenance, normalized loss score or automatic performance verdict is added.

- Offline saved-interface review in CLI and GUI, using the same single-pass CSV/metadata verification as existing archive operations. It retains exact HTTP/MQTT/shared-memory counters, original metadata hashes and acquisition/logger timing, including raw-only captures. Findings distinguish intentional selection, retention, interface loss, worker failures and unconfirmed delivery; absent data stays unrecorded. Event-offer totals are crosschecked against available acquisition counters without rejecting older missing fields. Tests cover original-byte preservation, corrupt CSV, exact summaries, worker/zero/legacy distinctions, unreachable recorded endpoints and absent mappings, plus balanced-but-wrong counts. No physical/consumer-delivery acceptance is implied.

- Opt-in Windows shared-memory latest snapshots in GUI/CLI, with a fixed little-endian header, bounded JSON, current-user/SYSTEM DACL and a named mutex. A dedicated queue/worker never waits for readers; reports distinguish queue drops, coalescing, busy skips, commits/replacements and final inactive state. Read-only native/Python readers validate bounds, consistency, QPC age and PID creation time. Tests cover ACLs/read-only views, abandonment, collisions and retained objects, slow readers, blocked shutdown, exit/crash, source quality, API/CSV independence and old-reader capture compatibility. Physical timing and visible GUI acceptance remain pending.

- Optional MQTT 3.1.1 TCP QoS 0 latest-state publishing in GUI/CLI with no retained data or subscriptions. Its preallocated queue and dedicated worker keep broker backpressure separate from sampling, API history and CSV. Payloads preserve raw/typed quality, source generations/clocks, configured mappings, host age and distinct sequence/loss meanings. Final reports verify handoff/coalescing/publish accounting. Tests cover framing, fragmented/refused handshakes, keepalive, reset/stalled/non-reading peers, stale/invalid data, snapshots, independent API/CSV operation and shutdown. This uses an original loopback peer; production-broker, physical timing and visible GUI acceptance remain pending.

- Opt-in read-only loopback HTTP API in GUI/CLI with independent preallocated handoff and bounded history. Schema/status/history preserve raw/typed inputs, response classifications, identity generations, session clocks/cursors and separate API/CSV/source accounting. Request/response size and time limits isolate slow clients; finalized reports retain verified queue/history counts. Rust and synthetic loopback checks cover queue saturation, size pagination, stale/invalid/duplicate/equal values, reconnects, on-change filtering, CSV backpressure, malformed requests and shutdown. Physical timing and visible GUI interaction remain pending.

- Saved logging edits and offline capture plans share validated candidates across GUI/CLI. Plans expose configured freshness meaning, ordered typed mappings/origins and exact CSV headers without transport access. Headless checks cover scalar/selection preservation, row/time rotation, source/destination preservation, unreachable endpoints and clearing selections before manual-field removal. Operator/developer guides, repository instructions and a discoverable Codex skill accompany the portable package.

- GUI cyclic-field editing and offline CLI set-field/remove-field share complete-profile validation. Controls expose bit layout, type, byte order, engineering conversion and decimal precision, with a full-payload offline preview. Imported fields remain intact beneath overrides; removal restores them and rejects dangling CSV selections. New profiles preserve source bytes and all other settings. Tests cover bounds/invalid types, exact wide values, endian/sign/scaling, order/selection preservation, snapshots and CSV capture. Native offscreen Setup cases include the active field editor. No transport or device configuration path is added.
- A standalone GUI self-test creates a hidden native Windows OpenGL context and paints 30 built-in profile/tab and synthetic observation views offscreen in 60 passes. Native visibility, framebuffer, geometry, GL errors, applied-profile preservation and background-worker denial have explicit checks and a new non-overwriting JSON receipt. The developer verifier refuses older binaries without the capability marker. Cargo tests cover view construction and safety guards without native windows. No input injection, screenshots, pixel readback or gateway access is used. Visible-window interaction, DPI behavior and physical bench acceptance remain pending.
- GUI expected-device identity fields and offline CLI set-identity support decimal/hex IDs, exact text pins, explicit clears, and separate unset/empty states. Pending drafts share the acquisition guard; IODD Product ID conflicts remain visible without changing the mapping. New profiles preserve all other settings and source bytes, with no overwrite or gateway access. Tests cover ID bounds, incomplete drafts, full/partial/unavailable matches, mismatch rejection, old storage, saved snapshots and cyclic capture. These are configured expectations; observed and physical identity acceptance remain separate.
- GUI host connection settings and offline CLI set-connection share candidate validation and the transport's origin check. Pending form/TOML drafts block acquisition and mapping replacement until applied or discarded. New CLI profile publication refuses overwrites and preserves source bytes, mappings, identity pins, preferences, IODD metadata and logging settings. Tests cover invalid/partial edits, interval bounds, incomplete templates, inactive settings, destination preservation, legacy storage, snapshots and continued simulator/HTTP loopback acquisition. These controls edit host profiles only; physical configuration and visible GUI interaction acceptance remain separate.
- Shared one-port capture engine, portable GUI and CLI, saved profiles, manual mapping, and offline IODD inspection and decoding.
- Wired IODD communication declarations retain revision/compatibility, COM rate, minimum cycle in microseconds, SIO and M-sequence metadata. GUI/CLI cycle comparisons keep the target, requested host poll and last reported port cycle separate from measured spacing and source freshness. Zero/missing declarations remain unknown; below-minimum reports require review. Captures preserve declaration metadata, and verification rejects contradictory report/profile declarations or requested poll intervals. Tests cover quantized ranges, unknown metadata, snapshots, simulator/HTTP loopback captures, legacy data, and re-decode exports. All 22 official examples retained COM2 / 2300 µs declarations; physical timing qualification remains pending.
- Headless checks for equal consecutive updates, change-only recording, snapshot labeling, invalid and stale inputs, reconnects, queue backpressure, and CSV rotation.
- Saved logger telemetry measures observed queue high water, dequeued rows, queue wait, row service, CSV flush/file-sync attempts, and final stop/drain. GUI and CLI signal review retain the recorded measurements separately from source and receive cadence. Tests cover empty writers, backpressure, rotation failures, corrupt timing/count claims, and older reports without metrics. Measurements include p50/p95/p99/longest/mean; physical disk and 1 ms qualification remain separate.
- Capture reliability checks cover frozen counters with zero reported age, retrying dropped changes, and reporting unconfirmed rows after a CSV rotation failure.
- GUI CSV selection supports mapped-value checkboxes, IODD/manual/override labels, explicit column ordering, all-values reset, and raw-only logging with retained mappings. CLI capture accepts ordered repeated field overrides, raw-only, and all-fields options. Saved profiles persist the effective choice. Tests cover atomic selection failures, legacy defaults, mapping preservation, raw-only rotation/verification/re-decoding, Unicode field names, and snapshot freshness labels.
- IODD checks cover display scaling, explicit no-unit metadata, ambiguous variant and datatype IDs, and overlapping supported input fields.
- Offline capture verification checks rotated CSV parts against the saved profile and report, with optional combined CSV output. Rejected reconnects retain the accepted capture identity and record the rejected candidate separately.
- Offline signal review verifies every field and CSV part while streaming one logged field into bounded time bins. The GUI adds independent min/max range marks, last-value points, gap/reconnect review cues, and recorded acquisition timing. CLI review exposes finite/blank/non-finite counts, approximate numeric statistics, exact first/last nonblank cells, and saved transport/simulation context. Synthetic and loopback checks cover rotated and change-only runs, invalid/stale values, reconnects, logger overruns, wide integers, non-finite values, empty captures, and corruption in unselected fields.
- Offline re-decode exports verify the original run while applying another saved mapping to raw payloads. New CSV bundles preserve metadata cells, source profiles/reports, acquisition error/loss meaning, and stream-derived SHA256 receipts. GUI export uses the applied Setup profile. Synthetic and loopback checks cover changed mappings and field order, byte order, Unicode CSV headers, invalid/stale rows, reconnects, overruns, wide integers, source corruption, input-width errors, failed final flush, and destination collisions.
- Re-decoded bundle verification checks fixed local files, hashes, derived CSV values, metadata order, mapping claims, and row accounting. Optional explicit original-source verification rechecks every source field/part and compares source hashes and copied cells in the same stream. GUI and CLI distinguish local consistency from source comparison and preserve acquisition errors. Tests cover portable/relocated bundles, rehashed semantic corruption, edited payloads, byte changes, malformed inventories, bounded metadata, wide values, and empty captures.
- Explicit IODD variable catalogs persist names, indexes, access rights, defaults, choices, and ranges. Named scalar and text parameter reads use the acyclic client, with raw payloads retained on decoding errors.
- Temporal declared defaults accept the strict IODD calendar and signed-seconds forms with checked dates, millisecond precision, explicit local tick conversion and default-era limits. Scalar, record-member, array and snapshot views preserve declarations separately from observations and device clock validity. Tests cover all millisecond fractions, both signs, range/era boundaries, malformed forms, source preservation, independent capture, and simulator/HTTP loopback reads. The repeated 22-catalog / 21-profile offline audit decodes all 287 declared defaults, with 490 absent and none needing review or unsupported. No device writes or saved-format changes are added.
- Offline declared-default inspection shares the parameter decoder, exact numeric choice/range assessment, and engineering displays. GUI/CLI retain declarations, local singular bytes, missing/unsupported states, member bit offsets, and array repeat semantics without transport access or writes. Snapshot review shows declared defaults separately from acquired payloads without changing saved formats. Tests cover signed/wide values, text/octet widths, invalid constraints, write-only metadata, inconsistent arrays, records, saved snapshots and continued cyclic capture. The 22 official catalogs imported; 21 first-listed variant/layout profiles yielded 285 decoded defaults, 490 absent defaults and two unsupported temporal declarations. Physical factory-default verification remains pending.
- Standard-reference value overrides reject vendor ranges covering reserved standard SingleValues, including unselected values and record members. Typed validation also rejects invalid bounds/domain values, duplicate aliases, overlapping allowed values and unknown IODD-namespace directives. Optional localized range names survive catalogs/profiles/snapshots and appear in raw-value assessments without changing engineering scaling or enabling commands. Synthetic and loopback tests cover named reads, offline decoding, write-only denial and failed-import preservation. The 22 official examples still import, retaining 102 ranges including 44 named ranges.
- Numeric/Boolean parameter values use typed choice matching and a separate assessment against declared SingleValue/ValueRange definitions. Equivalent Boolean, signed/unsigned decimal and binary32 float spellings resolve localized labels. Inclusive ranges, exact 64-bit boundaries, duplicate choices, overlaps, invalid bounds, and NaNs have explicit outcomes. Simulator/HTTP loopback checks cover whole/member scalar/record/array views, snapshots, offline decoding, and unchanged cyclic capture. Assessments remain separate from wire decoding, master validity, diagnostics and approval for any write.
- Optional local IODD standard definitions resolve referenced parameters into saved profiles. Numeric menu displays retain separate scaling, units, formatting, and raw values. Standard references are resolved from the supplied local definitions; menu formats and mappings are retained in saved profiles.
- Acyclic displays support integer Bin/Hex, plain Dec, decimal precision, and Boolean Dec (0/1), with raw values retained. Signed radix values extend to 8/16/32/64 bits and preserve exact 64-bit values. Scalar, record, array, and member reads share the offline formatter. Invalid datatype/scaling/unit combinations remain visible for review. Synthetic and loopback tests exercise the new formats; all 22 official examples still import, retaining 63 supported decimal parameter displays in the current offline audit.
- Saved parameter display preferences can be selected and cleared in the GUI and offline CLI. Scalar and record-member choices retain raw values and every available view; array choices apply to every element. Candidate validation rejects stale IDs and preserves the original profile on failure. Synthetic and loopback checks cover persistence, whole/member reads, clearing, malformed responses, and rejection before transport access.
- Explicit named parameter reads can save an atomic, non-overwriting JSON snapshot with raw bytes, query, profile, observed master/port/identity, and host timing. GUI and CLI reopen it offline using the embedded mapping. Tests cover whole/member scalar/record/array responses, display preferences, exact 64-bit values, Unicode, malformed responses, bounded/strict JSON, corrupt context, no-network reopening, destination preservation, and continued cyclic sampling during a held snapshot read. Local consistency remains separate from acquisition-origin and physical bench acceptance.
- Acyclic StringT/OctetStringT scalar, record, and array values share default views across named reads, offline decoding, and saved snapshots. Octet strings keep byte order and zeros with exact declared widths; text supports condensed replies, Unicode byte limits, and strict NUL-only padding. Explicit default numeric/Boolean menu formats follow their distinct semantics. Tests cover malformed member isolation, encoding/length errors, max-size octets, whole/member views, snapshots, and simulator/HTTP loopback responses.
- Acyclic TimeT/TimeSpanT scalar, record, and array values use exact 64-bit fixed-point decoding with explicit endian/signedness metadata, the IO-Link era rule, and declared millisecond truncation. Raw bytes/ticks remain available, including signed extremes and sub-millisecond negatives. Saved snapshot review distinguishes producer and decoder versions. Tests cover boundary epochs, malformed widths, implicit legacy widths, menu restrictions, whole/member reads, offline reopening, and simulator/HTTP loopback responses. Device clock validity and cyclic freshness/cadence remain separate.
- Parameter records preserve member layouts, defaults, access restrictions, standard record references, and menu display metadata. Whole-record and named subindex reads share the offline ISDU decoder. An offline import of the 22 official XML examples retained 46 records and 406 members. Synthetic and loopback checks cover member reads, whole-record decoding, malformed members, read restrictions, and 232-byte payloads.
- Top-level cyclic arrays expand into named typed/CSV fields. Acyclic arrays preserve element metadata and support whole-array and permitted subindex reads, with per-element display scaling and standard count restrictions. The 22 official examples imported with 24 array definitions and 139 elements after standard restrictions. Synthetic and loopback checks cover packed ordering, octet boundaries, raw sign padding, array CSV fields, malformed responses, and read restrictions.
- Optional local XSD 1.0 validation checks the selected main XML against a supplied schema closure using Windows System.Xml. Imports can require a pass and persist XML/schema hashes. GUI inspection uses a background worker. All 22 official example IODDs passed against the supplied 2025 schema set. Tests cover failed-import preservation, local includes, blocked external resolution, DTDs, schema hints, receipts, and helper timeouts.
- Main XML and selected external-language stamp checks use original bytes, CRC-32 and the documented main-CRC language binding. GUI/CLI imports reject present mismatches or malformed stamps; an optional strict mode also requires stamps. Saved profiles/snapshots carry SHA256, encoding, declared/calculated CRC and checker metadata receipts without reopening source paths. Tests cover BOMs, UTF-16/non-BMP text, CRLF, comment decoys, corrupted receipts, ZIP members, failed-import preservation, and older profiles. All 22 official example main stamps and both supplied external-language stamps matched in the offline audit; full Checker execution and hardware acceptance remain separate.
- Standard-definition localization follows the selected device language with embedded/adjacent translations and an explicit local override. Saved provenance and fallback IDs distinguish primary from translated labels. Tests cover scalar/record choices, events, profile/snapshot persistence, CLI argument requirements, missing resources, conflicts, unknown/duplicate IDs, and revision mismatches. Offline audits accepted eight supplied standard translations, 22 main examples, and four German/Chinese example selections; the supplied Korean file is rejected for a release-date mismatch. Vendor resources remain outside the repo/package.
- Selected-language imports support embedded text and bounded XML/ZIP companions, primary-text fallbacks, and Direct Parameter Page 2 text redefinitions. Optional unit definitions extend the built-in abbreviations and persist their source/version. The full 688-entry official unit table imported with all 22 examples; German and Chinese imports passed for both official internal/external language examples. Synthetic checks cover Unicode CSV fields, ambiguous companions, mismatches, fallbacks, and new unit codes.
- IODD event catalogs retain localized names and descriptions, types, and supplied standard references. Explicit Device Status and Detailed Device Status reads use independent acyclic clients and retain partial successes, per-query timing, raw payloads, and observed identity changes. The GUI and CLI share the offline qualifier/code decoder. An offline audit of the 22 official examples retained 136 event definitions, resolving 90 standard references with none unresolved. Synthetic and loopback checks cover malformed slots, empty entries, source namespaces, identity changes, partial failures, and continued cyclic polling while a diagnostic read is held.
- Documented ifm AL1350 IoT Core adapter with an isolated JSON loopback fixture. Physical acceptance begins once the master and sensor are selected.

## First physical bench

1. Record the master model, hardware and firmware revision, IoT endpoint, actual configured port mode, sensor model, and IODD revision. Record the intended signal and unit.
2. Verify the device IDs and selected variant, active process-data layout, width, validity behavior, and a known value against the vendor's viewer or another independent read. Record the negotiated IO-Link cycle and the source that confirms its unit.
3. Capture a timed trace at the requested 1 ms host interval and at a sustainable interval. Compare host poll and receive distributions, invalid data, terminal silence, retries, and writer overruns. For AL1350 snapshots, report the gateway update rate and source loss as unknown. For an adapter with per-update metadata, compare source counters and timestamps independently of the host.
4. Record a separate capture with an explicit ISDU read on its own worker and measure any gateway-side effect on host timing. Keep real bench results separate from simulator and loopback results.

## Follow-on work

- Qualify MQTT against selected production brokers and add TLS/authentication only with explicit endpoint/credential handling, bounded reconnect behavior and tests. QoS 1/2, durable replay and subscriber receipt confirmation are outside the current latest-state contract.

- Evaluate optional C-compatible FFI for C# embedding, including whether the C# host must own the hardware connection. Define ABI lifetime/thread/error/cancellation/panic boundaries before implementation. FFI is discussed future work, not implemented here or in the EthernetIPWorkbench reference when this item was added.
- Maintain operational/developer documentation, AGENTS.md and the Codex skill as public workflows evolve. See [interface design and acceptance criteria](docs/INTERFACES.md); C FFI remains future work.

- Add one documented source-counter or timestamp transport once selected hardware exposes it. Qualify timestamp clock, counter wrap, update semantics and firmware-specific behavior.
- Expand IODD handling for profile snippets and remaining IODD Checker semantic rules. Checksum consistency is implemented; official Checker execution and vendor authenticity remain separate. Add representative sanitized fixtures for supported device families.
- Add event-history acquisition only when a selected transport documents event delivery, ordering, and loss semantics. Current explicit diagnostics are snapshots with unknown source event loss.
- Expand remaining datatype-specific displays and profile-specific decoding. IODD RecordT/ArrayT elements are simple datatypes; unsupported complex elements stay on the raw/manual path.
- Qualify the GUI and CLI's reviewed, one-shot AL1350 writes on an approved bench. Keep cyclic output ownership and Data Storage as separate follow-on work.
