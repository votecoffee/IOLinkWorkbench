use super::super::{
    App, Tab, configure_context,
    observation::{Observation, State},
};
use anyhow::{Context as _, Result, ensure};
use eframe::egui::{self, Context};
use iolink_workbench::{
    capture::{Live, Report},
    iodd,
    profile::{Gateway, Profile},
    transport::{Freshness, Input, Payload, Status, Validity},
};
use serde::Serialize;
use std::{
    sync::mpsc,
    time::{Duration, Instant},
};

pub(super) const SIZE: [u32; 2] = [1130, 790];
const MASTER_INSPECTION_FIXTURE: &str = concat!(
    "Master temperature 33 °C · Supply voltage 24050 mV · Sensor current 105 mA\n",
    "Supply status (raw) 0\n\n",
    "Port 8 · mode Disabled · Device identity unavailable",
);

#[derive(Serialize)]
pub(super) struct Case {
    pub profile: &'static str,
    pub tab: &'static str,
    pub width: u32,
    pub height: u32,
    pub passes: u8,
    pub shapes: usize,
    pub meshes: usize,
    pub triangles: usize,
}

fn profiles() -> Result<Vec<(&'static str, Profile)>> {
    let mut profiles = vec![(
        "bundled-simulator",
        Profile::parse(include_str!("../../../samples/simulator.toml"))?,
    )];
    for (name, xml) in [
        (
            "formats",
            include_str!("../../../samples/sensor-formats.xml"),
        ),
        (
            "records",
            include_str!("../../../samples/sensor-record.xml"),
        ),
        ("arrays", include_str!("../../../samples/sensor-array.xml")),
        (
            "strings",
            include_str!("../../../samples/sensor-strings.xml"),
        ),
        ("time", include_str!("../../../samples/sensor-time.xml")),
        ("values", include_str!("../../../samples/sensor-values.xml")),
        (
            "defaults",
            include_str!("../../../samples/sensor-defaults.xml"),
        ),
    ] {
        let catalog = iodd::parse(xml, format!("built-in synthetic GUI self-test {name}"))?;
        let (expected_identity, imported) = catalog.select(None, None)?;
        profiles.push((
            name,
            Profile {
                input_bytes: imported.input_bytes,
                expected_identity,
                iodd: Some(imported),
                ..Default::default()
            },
        ));
    }
    Ok(profiles)
}

fn observation_fixture(
    state: State,
    snapshots: bool,
) -> Result<(App, Option<mpsc::Sender<Result<Report>>>)> {
    let mut app = App::new();
    app.tab = Tab::Inputs;
    app.profile.connection.stale_us = 60_000_000;
    app.setup.sync(&app.profile);
    let now = Instant::now();
    let received = match state {
        State::HostSilence => now - Duration::from_secs(120),
        State::UpdateOld => now - Duration::from_secs(2),
        _ => now,
    };
    let last_new = if state == State::UpdateOld {
        // At receipt the update was 59 s old, under stale_us=60 s.
        now - Duration::from_secs(61)
    } else {
        received
    };
    app.live = Live {
        connected: true,
        generation: 1,
        status: Some(Status {
            route: "Synthetic GUI observation",
            model: "Synthetic GUI master".into(),
            firmware: "offline fixture".into(),
            master_serial: None,
            port: 1,
            port_mode: "IO-Link (modeled)".into(),
            device_status: None,
            port_event: None,
            device_event: None,
            port_cycle_raw: None,
            port_cycle_us: None,
            identity: app.profile.expected_identity.clone(),
            freshness: if snapshots {
                Freshness::Snapshots
            } else {
                Freshness::Counter32
            },
        }),
        input: Some(Input {
            received,
            payload: Payload::new(&[0x03, 0xe9])?,
            validity: if state == State::InvalidAtReceipt {
                Validity::Invalid
            } else {
                Validity::Valid
            },
            counter: (!snapshots).then_some(1),
            source_time_us: (!snapshots).then_some(1000),
            source_age_us: (!snapshots).then_some(0),
            diagnostic_code: None,
        }),
        last_new_at: (!snapshots).then_some(last_new),
        stale: (!snapshots).then_some(false),
        ..Default::default()
    };
    let gate = if state == State::Stopped {
        None
    } else {
        // A held completion channel models session state without dispatching a
        // thread, transport, listener or sampler. Keep its sender for both frames.
        let (sender, receiver) = mpsc::channel();
        app.worker = Some(receiver);
        Some(sender)
    };
    Ok((app, gate))
}

fn text_shapes<'a>(shape: &'a egui::Shape, texts: &mut Vec<&'a str>) {
    match shape {
        egui::Shape::Text(text) => texts.push(&text.galley.job.text),
        egui::Shape::Vec(shapes) => {
            for shape in shapes {
                text_shapes(shape, texts);
            }
        }
        _ => {}
    }
}

fn apply_output_fixture(profile: &mut Profile) -> Result<()> {
    use iolink_workbench::decode::{Field, Kind};
    profile
        .iodd
        .as_mut()
        .context("missing IODD fixture")?
        .output = Some(iodd::ProcessDataLayout {
        id: "OUT".into(),
        bit_length: 13,
        packed: true,
        standalone_boolean: false,
        padded_integer: false,
        condition: None,
        fields: vec![Field {
            name: "Enable".into(),
            kind: Kind::Bool,
            bits: 1,
            ..Field::default()
        }],
        needs_input: Vec::new(),
    });
    Ok(())
}

pub(super) fn render(
    ctx: &Context,
    mut paint: impl FnMut([u32; 2], &egui::FullOutput, &[egui::ClippedPrimitive]) -> Result<()>,
) -> Result<Vec<Case>> {
    configure_context(ctx);
    // Exercise collapsed parameter/diagnostic/review controls without input events.
    ctx.memory_mut(|memory| memory.set_everything_is_visible(true));
    let mut views = Vec::new();
    for (name, profile) in profiles()? {
        ensure!(
            profile.connection.gateway == Gateway::Simulator,
            "GUI self-test profile must stay offline"
        );
        for tab in Tab::ALL {
            let mut app = App::new();
            app.profile = profile.clone();
            app.setup.sync(&app.profile);
            app.tab = tab;
            app.api_enabled = tab == Tab::Integration;
            app.mqtt_enabled = tab == Tab::Integration;
            app.shared_memory_enabled = tab == Tab::Integration;
            views.push((name, tab.label(), app, None, None));
        }
        if name == "formats" {
            for label in [
                "device-connection",
                "device-identity",
                "device-iodd",
                "writes-form",
                "writes-review",
                "writes-text-review",
                "writes-output-review",
                "writes-boolean-output",
                "device-advanced",
                "mapping-editor",
                "mapping-iodd-features",
                "layout-condition",
                "layout-condition-whole",
                "parameters-raw",
                "parameters-selected-record",
                "integration-mqtt",
                "integration-shared-memory",
                "diagnostics-timing",
                "master-inspection",
                "diagnostics-events",
                "diagnostics-error-count",
                "diagnostics-device-profile",
                "diagnostics-device-revisions",
                "offline-device-profile-comparison",
                "offline-compare",
                "offline-signal",
                "offline-raw-signal",
                "offline-exports",
                "offline-process",
                "offline-process-output",
                "offline-padded-input",
                "offline-boolean-input",
                "offline-float-state-name",
                "offline-hex-format",
                "offline-named-range",
                "offline-octet-input",
                "offline-text-input",
                "offline-temporal-input",
                "acyclic-profile",
                "offline-parameter",
                "offline-access-locks",
                "offline-data-storage",
                "offline-direct-page",
                "offline-direct-page-comparison",
                "offline-device-revision",
                "offline-profile-ids",
                "offline-process-descriptor",
                "offline-descriptor-plan",
                "offline-snapshot",
                "offline-raw-isdu-snapshot",
                "offline-raw-isdu-profile",
                "offline-raw-isdu-comparison",
                "offline-events",
                "offline-error-count",
                "offline-master-snapshot",
                "offline-master-comparison",
                "offline-master-port-check",
                "offline-diagnostic-snapshot",
                "offline-diagnostic-comparison",
                "offline-diagnostic-profile-preview",
                "profiles-dialog",
                "profiles-files",
                "drop-preview",
                "drop-saved-preview",
                "latest-recording",
                "port-capture-review",
                "port-capture-results",
                "port-status-results",
                "connection-dialog",
                "connection-needs-endpoint",
                "al1351-connection",
                "al1352-connection",
                "al1353-connection",
                "connection-feed-settings",
            ] {
                let mut app = App::new();
                app.profile = profile.clone();
                app.setup.sync(&app.profile);
                use super::super::{
                    acyclic::{Output, Query},
                    setup::Page,
                    workspace::{
                        DiagnosticsPage, IntegrationPage, LoggingPage, OfflinePage, ParameterPage,
                    },
                };
                match label {
                    "device-connection" => app.setup.page = Page::Connection,
                    "device-identity" => app.setup.page = Page::Identity,
                    "device-iodd" => app.setup.page = Page::Iodd,
                    "device-advanced" => app.setup.page = Page::Advanced,
                    "mapping-iodd-features" | "offline-profile-ids" | "offline-access-locks" => {
                        let xml = include_str!("../../../samples/sensor.xml").replace(
                            "<DeviceFunction>",
                            r#"<DeviceFunction><Features blockParameter="true" dataStorage="false" profileCharacteristic="16384 32768"><SupportedAccessLocks parameter="false" dataStorage="false" localParameterization="true" localUserInterface="true"/></Features>"#,
                        );
                        let catalog = iodd::parse(&xml, "synthetic IODD capability view".into())?;
                        let (identity, imported) = catalog.select(Some("SIM-SENSOR"), None)?;
                        app.profile.apply_iodd(identity, imported);
                        app.setup.sync(&app.profile);
                        match label {
                            "offline-profile-ids" => {
                                app.tab = Tab::Offline;
                                app.workspace.offline = OfflinePage::Parameter;
                                app.offline_parameter.profile_characteristic_payload =
                                    "40008000".into();
                            }
                            "offline-access-locks" => {
                                app.tab = Tab::Offline;
                                app.workspace.offline = OfflinePage::Parameter;
                                app.offline_parameter.access_locks_payload = "000C".into();
                            }
                            _ => app.tab = Tab::Mappings,
                        }
                    }
                    "offline-device-revision" => {
                        app.tab = Tab::Offline;
                        app.workspace.offline = OfflinePage::Parameter;
                        app.offline_parameter.revision_payloads[0] = "48572D410000".into();
                    }
                    "offline-direct-page-comparison" => {
                        let catalog = iodd::parse(
                            include_str!("../../../samples/sensor-communication.xml"),
                            "synthetic IODD communication view".into(),
                        )?;
                        let (identity, imported) = catalog.select(Some("SIM-SENSOR"), None)?;
                        app.profile.apply_iodd(identity, imported);
                        app.setup.sync(&app.profile);
                        app.tab = Tab::Offline;
                        app.workspace.offline = OfflinePage::Parameter;
                        app.offline_parameter.direct_page_payload =
                            "0018171B115000FFFF00000100000000".into();
                    }
                    "offline-direct-page" => {
                        app.tab = Tab::Offline;
                        app.workspace.offline = OfflinePage::Parameter;
                        app.profile.expected_identity.vendor_id = None;
                        app.profile.expected_identity.device_id = None;
                        app.offline_parameter.direct_page_payload =
                            "000A041B115082FFFF00000100000000".into();
                    }
                    "offline-data-storage" => {
                        app.tab = Tab::Offline;
                        app.workspace.offline = OfflinePage::Parameter;
                        app.offline_parameter.data_storage_payload = "82".into();
                    }
                    "mapping-editor" => {
                        app.tab = Tab::Mappings;
                        if let Some((field, origin)) = app.profile.effective_fields().first() {
                            app.setup.edit_field((*field).clone(), *origin != "IODD");
                        }
                    }
                    "layout-condition" | "layout-condition-whole" => {
                        use iolink_workbench::transport::layout_condition::Plan;
                        let whole = label == "layout-condition-whole";
                        let (source, condition) = if whole {
                            (
                                include_str!("../../../samples/sensor-record.xml").replace(
                                    r#"subindexAccessSupported="true""#,
                                    r#"subindexAccessSupported="false""#,
                                ),
                                r#"<ProcessData id="PD"><Condition variableId="V_SIM_Record" subindex="2" value="1"/>"#,
                            )
                        } else {
                            (
                                include_str!("../../../samples/sensor.xml").to_owned(),
                                r#"<ProcessData id="PD"><Condition variableId="V_SIM_Threshold" value="1"/>"#,
                            )
                        };
                        let xml = source.replace(r#"<ProcessData id="PD">"#, condition);
                        let catalog = iodd::parse(&xml, "synthetic condition view".into())?;
                        let (identity, imported) =
                            catalog.select(Some("SIM-SENSOR"), Some("IN"))?;
                        app.profile.apply_iodd(identity, imported);
                        app.setup.sync(&app.profile);
                        app.tab = Tab::Mappings;
                        app.acyclic.store_result(
                            Query::LayoutCondition(Plan::from_profile(&app.profile)?),
                            Ok("Condition matched · expected 1 · observed 1".into()),
                        );
                    }
                    "parameters-raw" => {
                        app.tab = Tab::Parameters;
                        app.workspace.parameter = ParameterPage::Raw;
                        app.acyclic.store_result(
                            Query::Raw(19, 0),
                            Ok("Synthetic raw reply · 53494D".into()),
                        );
                        app.acyclic.store_result(
                            Query::ProductId("SIM-SENSOR".into()),
                            Ok("Matched Product ID SIM-SENSOR".into()),
                        );
                    }
                    "parameters-selected-record" => {
                        app.tab = Tab::Parameters;
                        app.parameter_picker.selected = Some("V_SIM_Record".into());
                        app.parameter_picker.subindex = 1;
                        app.acyclic.store_result(
                            Query::Named {
                                id: "V_SIM_Record".into(),
                                index: 66,
                                subindex: 2,
                            },
                            Ok("Synthetic member reply · 01".into()),
                        );
                    }
                    "integration-mqtt" => {
                        app.tab = Tab::Integration;
                        app.workspace.integration = IntegrationPage::Mqtt;
                        app.mqtt_enabled = true;
                    }
                    "integration-shared-memory" => {
                        app.tab = Tab::Integration;
                        app.workspace.integration = IntegrationPage::SharedMemory;
                        app.shared_memory_enabled = true;
                    }
                    "diagnostics-timing" => {
                        app.tab = Tab::Diagnostics;
                        app.workspace.diagnostics = DiagnosticsPage::Timing;
                    }
                    "master-inspection" => {
                        app.profile =
                            Profile::parse(include_str!("../../../samples/ifm-al1352.toml"))?;
                        app.setup.sync(&app.profile);
                        app.tab = Tab::Diagnostics;
                        app.workspace.diagnostics = DiagnosticsPage::Connection;
                        app.acyclic.store_result(
                            Query::MasterInspection,
                            Ok(Output {
                                text: MASTER_INSPECTION_FIXTURE.into(),
                                details: Some(("Port configuration", "Port 8 · Cycle preset automatic · Validation / Data Storage (raw) 0\nConfigured Vendor ID 0 · Configured Device ID 0".into())),
                                comparison_sources: None,
                            }),
                        );
                    }
                    "diagnostics-error-count" => {
                        app.tab = Tab::Diagnostics;
                        app.workspace.diagnostics = DiagnosticsPage::Events;
                        let review = iolink_workbench::diagnostics::decode_error_count("0005")?;
                        app.acyclic
                            .store_result(Query::ErrorCount, Ok(Output::from(review.text())));
                    }
                    "diagnostics-events" => {
                        app.tab = Tab::Diagnostics;
                        app.workspace.diagnostics = DiagnosticsPage::Events;
                        app.acyclic.store_result(
                            Query::Events,
                            Err(anyhow::anyhow!("Synthetic diagnostics error")),
                        );
                    }
                    "offline-compare" | "offline-signal" | "offline-raw-signal"
                    | "offline-exports" => {
                        app.tab = Tab::Offline;
                        use super::super::saved_capture::Page;
                        app.saved_capture.page = match label {
                            "offline-compare" => {
                                ensure!(app.saved_capture.stage_comparison_drop(
                                    std::path::Path::new(
                                        ".local/synthetic-recordings/Archived baseline 録画"
                                    )
                                ));
                                Page::Compare
                            }
                            "offline-signal" => {
                                app.saved_capture.set_logged_fields(
                                    app.profile.log_fields().into_iter().cloned().collect(),
                                );
                                Page::Signal
                            }
                            "offline-raw-signal" => {
                                app.saved_capture.set_logged_fields(Vec::new());
                                Page::Signal
                            }
                            _ => Page::Exports,
                        };
                    }
                    "writes-form"
                    | "writes-review"
                    | "writes-text-review"
                    | "writes-output-review"
                    | "writes-boolean-output" => {
                        use iolink_workbench::transport::write::{Operation, Plan};
                        app.profile.connection.gateway = Gateway::IfmAl1350;
                        app.profile.connection.endpoint = "https://127.0.0.1:9".into();
                        app.profile.connection.ifm_firmware = "3.1.42".into();
                        app.setup.sync(&app.profile);
                        app.setup.page = Page::Writes;
                        let operation = match label {
                            "writes-review" => Some(Operation::isdu_member(
                                &app.profile,
                                66,
                                2,
                                "FFEC010A41000000".into(),
                                "false",
                            )?),
                            "writes-text-review" => Some(Operation::isdu_typed(
                                &app.profile,
                                66,
                                4,
                                "41424344".into(),
                                "OK",
                            )?),
                            "writes-output-review" => {
                                apply_output_fixture(&mut app.profile)?;
                                app.setup.sync(&app.profile);
                                Some(Operation::process_output_field(
                                    &app.profile,
                                    "0001".into(),
                                    "Enable",
                                    "false",
                                )?)
                            }
                            "writes-boolean-output" => {
                                apply_output_fixture(&mut app.profile)?;
                                let output = app
                                    .profile
                                    .iodd
                                    .as_mut()
                                    .and_then(|import| import.output.as_mut())
                                    .context("missing output fixture")?;
                                output.packed = false;
                                output.bit_length = 1;
                                output.standalone_boolean = true;
                                app.setup.sync(&app.profile);
                                Some(Operation::process_output_field(
                                    &app.profile,
                                    "02".into(),
                                    "Enable",
                                    "false",
                                )?)
                            }
                            _ => None,
                        };
                        if let Some(operation) = operation {
                            app.writes.stage(Plan::new(
                                &app.profile,
                                "SYNTHETIC-MASTER",
                                operation,
                            )?);
                        }
                    }
                    "offline-process" => {
                        app.tab = Tab::Offline;
                        app.workspace.offline = OfflinePage::Process;
                    }
                    "offline-process-output" => {
                        apply_output_fixture(&mut app.profile)?;
                        let imported = app
                            .profile
                            .iodd
                            .as_mut()
                            .context("missing output fixture")?;
                        imported.layout = "OUT".into();
                        imported.input_bytes = 0;
                        imported.fields.clear();
                        app.profile.input_bytes = 0;
                        app.profile.validate()?;
                        app.setup.sync(&app.profile);
                        app.tab = Tab::Offline;
                        app.workspace.offline = OfflinePage::Process;
                        app.payload_inspector.output_pasted = "0001".into();
                    }
                    "offline-padded-input"
                    | "offline-boolean-input"
                    | "offline-float-state-name"
                    | "offline-hex-format"
                    | "offline-named-range"
                    | "offline-octet-input"
                    | "offline-text-input"
                    | "offline-temporal-input" => {
                        let input = match label {
                            "offline-boolean-input" => {
                                app.payload_inspector.pasted = "02".into();
                                r#"<ProcessDataIn id="IN" bitLength="1"><Datatype xsi:type="BooleanT"><SingleValue value="true"><Name textId="nominal"/></SingleValue></Datatype><Name textId="switch"/></ProcessDataIn>"#
                            }
                            "offline-float-state-name" => {
                                app.payload_inspector.pasted = "3FA00000".into();
                                r#"<ProcessDataIn id="IN" bitLength="32" gradient="2" displayFormat="Dec.2"><Datatype xsi:type="Float32T"><SingleValue value="1.250e0"><Name textId="nominal"/></SingleValue></Datatype><Name textId="level"/></ProcessDataIn>"#
                            }
                            "offline-hex-format" => {
                                app.payload_inspector.pasted = "FFFC".into();
                                r#"<ProcessDataIn id="IN" bitLength="16" displayFormat="Hex"><Datatype xsi:type="IntegerT" bitLength="16"><SingleValue value="-4"><Name textId="nominal"/></SingleValue></Datatype><Name textId="level"/></ProcessDataIn>"#
                            }
                            "offline-named-range" => {
                                app.payload_inspector.pasted = "0003".into();
                                r#"<ProcessDataIn id="IN" bitLength="16" gradient="2"><Datatype xsi:type="UIntegerT" bitLength="16"><ValueRange lowerValue="2" upperValue="4"><Name textId="nominal"/></ValueRange></Datatype><Name textId="level"/></ProcessDataIn>"#
                            }
                            "offline-octet-input" => {
                                app.payload_inspector.pasted = "0080FF00".into();
                                r#"<ProcessDataIn id="IN" bitLength="32"><Datatype xsi:type="OctetStringT" fixedLength="4"/><Name textId="octets"/></ProcessDataIn>"#
                            }
                            "offline-text-input" => {
                                app.payload_inspector.pasted = "41004200".into();
                                r#"<ProcessDataIn id="IN" bitLength="32"><Datatype xsi:type="StringT" fixedLength="4" encoding="US-ASCII"/><Name textId="text"/></ProcessDataIn>"#
                            }
                            "offline-temporal-input" => {
                                app.payload_inspector.pasted = "9DFF440080000000".into();
                                r#"<ProcessDataIn id="IN" bitLength="64"><Datatype xsi:type="TimeT"/><Name textId="clock"/></ProcessDataIn>"#
                            }
                            _ => {
                                r#"<ProcessDataIn id="IN" bitLength="12"><Datatype xsi:type="UIntegerT" bitLength="12"/><Name textId="integer"/></ProcessDataIn>"#
                            }
                        };
                        let xml = include_str!("../../../samples/sensor.xml").replace(
                            r#"<ProcessDataIn id="IN" bitLength="16"><DatatypeRef datatypeId="PD"/></ProcessDataIn>"#,
                            input,
                        );
                        let catalog = iodd::parse(&xml, format!("synthetic {label} view"))?;
                        let (identity, imported) = catalog.select(Some("SIM-SENSOR"), None)?;
                        app.profile.apply_iodd(identity, imported);
                        app.setup.sync(&app.profile);
                        app.tab = Tab::Offline;
                        app.workspace.offline = OfflinePage::Process;
                    }
                    "acyclic-profile" => {
                        let xml = include_str!("../../../samples/sensor.xml").replace(
                            "<ProcessDataIn id=\"IN\" bitLength=\"16\"><DatatypeRef datatypeId=\"PD\"/></ProcessDataIn>",
                            "",
                        );
                        let catalog = iodd::parse(&xml, "synthetic acyclic".into())?;
                        let (identity, imported) = catalog.select(Some("SIM-SENSOR"), None)?;
                        app.profile.apply_iodd(identity, imported);
                        app.profile.validate()?;
                        app.setup.sync(&app.profile);
                        app.tab = Tab::Mappings;
                    }
                    "offline-device-profile-comparison" => {
                        let snapshot = iolink_workbench::diagnostics::DeviceProfileSnapshot::read(
                            &Profile::default(),
                        )?;
                        let report = iolink_workbench::diagnostics::compare_device_profiles(
                            &snapshot, &snapshot,
                        )?;
                        ensure!(
                            report.ok(),
                            "synthetic saved profile comparison must decode"
                        );
                        app.acyclic.store_result(
                            Query::CompareDeviceProfiles(
                                ".local/left.json".into(),
                                ".local/right.json".into(),
                            ),
                            Ok(Output {
                                text: report.summary_text(),
                                comparison_sources: Some([report.left.text(), report.right.text()]),
                                details: None,
                            }),
                        );
                        app.tab = Tab::Offline;
                        app.workspace.offline = OfflinePage::DiagnosticSnapshots;
                    }
                    "diagnostics-device-revisions" => {
                        app.tab = Tab::Diagnostics;
                        app.workspace.diagnostics = DiagnosticsPage::Connection;
                    }
                    "diagnostics-device-profile" => {
                        let snapshot = iolink_workbench::diagnostics::DeviceProfileSnapshot::read(
                            &Profile::default(),
                        )?;
                        let review = snapshot.review()?;
                        ensure!(review.ok(), "synthetic profile read must decode");
                        app.acyclic
                            .store_result(Query::DeviceProfile, Ok(review.text().into()));
                        app.tab = Tab::Diagnostics;
                        app.workspace.diagnostics = DiagnosticsPage::DeviceProfile;
                    }
                    "offline-process-descriptor" => {
                        let catalog = iodd::parse(
                            include_str!("../../../samples/sensor.xml"),
                            "synthetic process descriptor view".into(),
                        )?;
                        let (identity, imported) = catalog.select(Some("SIM-SENSOR"), None)?;
                        app.profile.apply_iodd(identity, imported);
                        app.setup.sync(&app.profile);
                        app.tab = Tab::Offline;
                        app.workspace.offline = OfflinePage::Parameter;
                        app.offline_parameter.process_descriptor_payload = "010100030F01".into();
                    }
                    "offline-descriptor-plan" => {
                        app.profile = Profile::default();
                        app.setup.sync(&app.profile);
                        app.tab = Tab::Offline;
                        app.workspace.offline = OfflinePage::Parameter;
                        app.offline_parameter.process_descriptor_payload = "010200030E02".into();
                    }
                    "offline-parameter" => {
                        app.tab = Tab::Offline;
                        app.workspace.offline = OfflinePage::Parameter;
                        app.offline_parameter.picker.selected = Some("V_SIM_Threshold".into());
                    }
                    "offline-snapshot" => {
                        app.tab = Tab::Offline;
                        app.workspace.offline = OfflinePage::Snapshot;
                    }
                    "offline-raw-isdu-snapshot" => {
                        app.tab = Tab::Offline;
                        app.workspace.offline = OfflinePage::Snapshot;
                        app.acyclic.store_result(
                            Query::SavedRawIsdu(".local/synthetic-raw-isdu.json".into()),
                            Ok(Output {
                                text: "Saved ISDU reply · 66:1 · Synthetic bench\nRaw reply · FFEC"
                                    .into(),
                                details: None,
                                comparison_sources: None,
                            }),
                        );
                    }
                    "offline-error-count" => {
                        app.tab = Tab::Offline;
                        app.workspace.offline = OfflinePage::Events;
                        app.offline_diagnostics.error_count = "FFFF".into();
                    }
                    "offline-events" => {
                        app.tab = Tab::Offline;
                        app.workspace.offline = OfflinePage::Events;
                        app.offline_diagnostics.stage_error_type_fixture();
                    }
                    "offline-raw-isdu-profile" => {
                        app.tab = Tab::Offline;
                        app.workspace.offline = OfflinePage::Snapshot;
                        app.acyclic.store_result(
                            Query::ReviewRawIsduProfile(".local/synthetic-raw-isdu.json".into(), ".local/decoded-profile.toml".into()),
                            Ok(Output {
                                text: "Decode with Synthetic bench\nSelected profile identity · matched all configured identity fields".into(),
                                details: None,
                                comparison_sources: Some([
                                    "Saved ISDU reply · 66:1 · raw FFEC".into(),
                                    "Synthetic decoded value · -20".into(),
                                ]),
                            }),
                        );
                    }
                    "offline-raw-isdu-comparison" => {
                        app.tab = Tab::Offline;
                        app.workspace.offline = OfflinePage::Snapshot;
                        app.acyclic.store_result(
                            Query::CompareRawIsduSnapshots(".local/synthetic-left.json".into(), ".local/synthetic-right.json".into()),
                            Ok(Output {
                                text: "Saved raw ISDU comparison · left → right\nAddress · 66:1 → 66:1\nChanged byte positions · 1".into(),
                                details: Some(("Wire byte differences", "Byte 1 · 0xEC → 0xED · XOR 0x01".into())),
                                comparison_sources: Some([
                                    "Synthetic left read · raw FFEC".into(),
                                    "Synthetic right read · raw FFED".into(),
                                ]),
                            }),
                        );
                    }
                    "offline-master-snapshot" => {
                        app.tab = Tab::Offline;
                        app.workspace.offline = OfflinePage::DiagnosticSnapshots;
                        app.acyclic.store_result(
                            Query::SavedMasterInspection(".local/synthetic-master.json".into()),
                            Ok(Output {
                                text: "Saved profile Synthetic bench · Endpoint http://127.0.0.1:1"
                                    .into(),
                                details: Some((
                                    "Port configuration",
                                    "Port 1 · Cycle preset automatic".into(),
                                )),
                                comparison_sources: None,
                            }),
                        );
                    }
                    "offline-master-comparison" => {
                        app.tab = Tab::Offline;
                        app.workspace.offline = OfflinePage::DiagnosticSnapshots;
                        app.acyclic.store_result(
                            Query::CompareMasterSnapshots(
                                ".local/synthetic-master-left.json".into(),
                                ".local/synthetic-master-right.json".into(),
                            ),
                            Ok(Output {
                                text: "Saved master comparison · left → right\nPort 1 · Configured Vendor ID 310 → 311".into(),
                                details: None,
                                comparison_sources: Some([
                                    "Left recorded master supply".into(),
                                    "Right recorded master supply".into(),
                                ]),
                            }),
                        );
                    }
                    "offline-master-port-check" => {
                        app.tab = Tab::Offline;
                        app.workspace.offline = OfflinePage::DiagnosticSnapshots;
                        app.acyclic.store_result(
                            Query::ReviewMasterPort(".local/synthetic-master.json".into(), "Synthetic bench".into(), 8),
                            Ok(Output {
                                text: "Recorded port check · Synthetic bench · port 8\nConnected Vendor ID · Match · expected 65535 · recorded 65535".into(),
                                details: Some(("Port configuration", "Port 8 · Cycle preset automatic".into())),
                                comparison_sources: None,
                            }),
                        );
                    }
                    "offline-diagnostic-snapshot" | "offline-diagnostic-comparison" => {
                        app.tab = Tab::Offline;
                        app.workspace.offline = OfflinePage::DiagnosticSnapshots;
                        app.saved_diagnostics
                            .stage_render_fixture(label == "offline-diagnostic-comparison");
                    }
                    "offline-diagnostic-profile-preview" => {
                        app.tab = Tab::Offline;
                        app.workspace.offline = OfflinePage::DiagnosticSnapshots;
                        app.saved_diagnostics.stage_profile_comparison_fixture();
                    }
                    "profiles-dialog" => app.workspace.profile_dialog = true,
                    "profiles-files" => {
                        app.workspace.profile_dialog = true;
                        app.setup.profiles_page = super::super::setup::ProfilePage::Files;
                    }
                    "drop-preview" => {}
                    "drop-saved-preview" => app.tab = Tab::Offline,
                    "latest-recording" => {
                        app.tab = Tab::Logging;
                        app.latest_recording = Some(super::super::Recording {
                            directory: ".local/synthetic-recording".into(),
                            rows: 1250,
                            parts: 2,
                            unconfirmed_rows: 6,
                            has_error: true,
                        });
                    }
                    "port-capture-review" | "port-capture-results" | "port-status-results" => {
                        app.tab = Tab::Logging;
                        app.workspace.logging = LoggingPage::Ports;
                        app.port_capture
                            .stage_render_fixture(profile.clone(), label == "port-capture-results");
                        if label == "port-status-results" {
                            app.port_capture.stage_status_fixture();
                        }
                    }
                    "connection-dialog" => app.workspace.connect_dialog = true,
                    "connection-needs-endpoint"
                    | "al1351-connection"
                    | "al1352-connection"
                    | "al1353-connection" => {
                        app.profile = Profile::parse(match label {
                            "al1351-connection" => include_str!("../../../samples/ifm-al1351.toml"),
                            "al1352-connection" => include_str!("../../../samples/ifm-al1352.toml"),
                            "al1353-connection" => include_str!("../../../samples/ifm-al1353.toml"),
                            _ => include_str!("../../../samples/ifm-al1350.toml"),
                        })?;
                        if label != "connection-needs-endpoint" {
                            app.profile.connection.port = app.profile.connection.gateway.max_port();
                            app.profile.connection.endpoint = "http://127.0.0.1:1".into();
                            app.profile.validate()?;
                        }
                        app.setup.sync(&app.profile);
                        app.workspace.connect_dialog = true;
                    }
                    "connection-feed-settings" => {
                        app.api_enabled = true;
                        app.mqtt_enabled = true;
                        app.mqtt_topic = "lab/+/input".into();
                        app.shared_memory_enabled = true;
                        app.workspace.connect_dialog = true;
                    }
                    _ => unreachable!(),
                }
                views.push((name, label, app, None, None));
            }
        }
        if name == "time" {
            use iolink_workbench::transport::write::{Operation, Plan};
            let mut app = App::new();
            app.profile = profile.clone();
            app.profile.connection.gateway = Gateway::IfmAl1350;
            app.profile.connection.endpoint = "https://127.0.0.1:9".into();
            app.profile.connection.ifm_firmware = "3.1.42".into();
            app.profile
                .iodd
                .as_mut()
                .and_then(|iodd| {
                    iodd.parameters
                        .iter_mut()
                        .find(|parameter| parameter.index == 71)
                })
                .context("missing synthetic time parameter")?
                .access = iodd::Access::ReadWrite;
            app.setup.sync(&app.profile);
            app.setup.page = super::super::setup::Page::Writes;
            let operation = Operation::isdu_typed(
                &app.profile,
                71,
                0,
                "9DFF440000000000".into(),
                "1984-01-01T00:00:00.001Z",
            )?;
            app.writes
                .stage(Plan::new(&app.profile, "SYNTHETIC-MASTER", operation)?);
            views.push((name, "writes-time-review", app, None, None));
        }
    }

    for (name, state, snapshots) in [
        ("observation-recent", State::Recent, false),
        ("observation-held", State::HostSilence, false),
        ("observation-stopped", State::Stopped, false),
        ("observation-invalid", State::InvalidAtReceipt, false),
        ("observation-update-old", State::UpdateOld, false),
        ("observation-snapshot-unknown", State::Recent, true),
    ] {
        let (app, gate) = observation_fixture(state, snapshots)?;
        views.push((name, "Inputs", app, gate, Some(state)));
    }
    {
        let (mut app, gate) = observation_fixture(State::Stopped, true)?;
        let view = Observation::at(&app.live, false, Instant::now(), &app.profile.connection)
            .context("synthetic copied observation")?;
        app.payload_inspector.copy(
            app.live.input.context("synthetic copied bytes")?,
            view,
            &app.live,
            &app.profile,
        );
        app.tab = Tab::Offline;
        app.workspace.offline = super::super::workspace::OfflinePage::Process;
        views.push((
            "observation-copied-snapshot",
            "Process bytes",
            app,
            gate,
            None,
        ));
    }
    let mut cases = Vec::new();
    for (name, label, mut app, _gate, expected_observation) in views {
        let gated_session = app.worker.is_some();
        let before = app.profile.clone();
        let mut case = Case {
            profile: name,
            tab: label,
            width: SIZE[0],
            height: SIZE[1],
            passes: 0,
            shapes: 0,
            meshes: 0,
            triangles: 0,
        };
        for pass in 0..2 {
            let mut input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(SIZE[0] as f32, SIZE[1] as f32),
                )),
                time: Some(cases.len() as f64 + f64::from(pass) / 60.0),
                focused: false,
                ..Default::default()
            };
            if matches!(label, "drop-preview" | "drop-saved-preview") {
                input.hovered_files.push(egui::HoveredFile::default());
            }
            input
                .viewports
                .entry(egui::ViewportId::ROOT)
                .or_default()
                .native_pixels_per_point = Some(1.0);
            ensure!(
                input.events.is_empty(),
                "self-test must not inject input events"
            );
            let output = ctx.run(input, |ctx| app.render(ctx));
            let review_note = match label {
                "writes-review" => Some("Changed IODD members (1)"),
                "writes-output-review" => Some("IODD output · OUT · 13 bits"),
                "writes-boolean-output" => Some(
                    "Standalone Boolean byte 02 is noncanonical. Workbench interprets it as true.",
                ),
                "offline-process-output" => Some("true (raw true, bits 0x1)"),
                "offline-padded-input" => Some(
                    "Standalone integer input has noncanonical padding. The IODD value uses the declared low bits.",
                ),
                "offline-boolean-input" => Some(
                    "Standalone Boolean input has a noncanonical byte. The IODD interprets any nonzero byte as true.",
                ),
                "diagnostics-device-profile" => Some("Read device profile"),
                "diagnostics-device-revisions" => Some("Read device revisions"),
                "offline-device-revision" => Some("Raw reply · 48572D410000\nRevision · \"HW-A\""),
                "offline-device-profile-comparison" => Some("Compare device profile snapshots"),
                "offline-descriptor-plan" => Some(
                    "Suggested manual fields · 3\nInput width · 2 bytes\nInput bit 0 · Bool · width 1 · offset 0\nInput bit 1 · Bool · width 1 · offset 1\nInput bit 2 · Signed · width 14 · offset 2",
                ),
                "offline-process-descriptor" => Some(
                    "Descriptor matches mapped IODD fields\nRaw reply · 010100030F01\n1 · Set of BooleanT (0x01) · 1 bits at bit 0\n2 · IntegerT (0x03) · 15 bits at bit 1\nSelected IODD layout · IN · 2 bytes\nlevel [1] · IntegerT · 15 bits at bit 1 · Match\nswitch [2] · Set of BooleanT · 1 bits at bit 0 · Match",
                ),
                "offline-direct-page-comparison" => Some(
                    "Variant · SIM-SENSOR\nLayout · IN\nMinimum cycle (µs) · IODD 2300 · Page 2300 · Match\nSIO supported · IODD true · Page true · Match\nM-sequence capability · IODD 27 · Page 27 · Match\nInput bytes · IODD 2 · Page 2 · Match",
                ),
                "offline-direct-page" => Some(
                    "Direct Parameter Page 1 · 0:0\nRaw reply · 000A041B115082FFFF00000100000000\nProtocol revision · 1.1\nVendor ID · 0xFFFF\nDevice ID · 0x000001\nRecorded master cycle · 1000 µs\nRecorded device minimum cycle · 400 µs\nISDU · Supported · SIO · Supported\nM-sequence codes · PREOPERATE 1 · OPERATE 5\nProcess input · 16 bits\nProcess output · 3 octets (24 bits)",
                ),
                "offline-data-storage" => Some(
                    "Device Data Storage · 3:2\nRaw reply · 82\nState · Upload\nUpload request · Pending",
                ),
                "offline-access-locks" => Some(
                    "Device Access Locks · 12:0\nRaw reply · 000C\nBit 0 · Parameter write access · Clear · IODD support No · Legacy\nBit 1 · Data Storage · Clear · IODD support No · Legacy\nBit 2 · Local parameterization · Set · IODD support Yes\nBit 3 · Local user interface · Set · IODD support Yes",
                ),
                "offline-profile-ids" => Some(
                    "Profile IDs match the IODD\nRaw reply · 40008000\nIODD profile IDs · 0x4000 (16384), 0x8000 (32768)\nReply profile IDs · 0x4000 (16384), 0x8000 (32768)",
                ),
                "offline-float-state-name" => Some("Nominal setting (2.50)"),
                "offline-hex-format" => Some("Nominal setting (FFFCh)"),
                "offline-named-range" => Some("Nominal setting (6)"),
                "offline-octet-input" => Some("0x00,0x80,0xFF,0x00"),
                "offline-text-input" => {
                    Some("Invalid StringT (nonzero string padding follows the first NUL)")
                }
                "offline-temporal-input" => Some("1984-01-01 00:00:00.500 UTC"),
                "layout-condition" => Some("Condition matched · expected 1 · observed 1"),
                "mapping-iodd-features" => Some(
                    "Block parameter transfer · Yes\nDevice Data Storage · No\nProfile IDs · 0x4000 (16384), 0x8000 (32768)\nAccess lock support · Parameter No · Data Storage No · Local parameterization Yes · Local user interface Yes",
                ),
                "layout-condition-whole" => Some("Reads the whole value for selector subindex 2"),
                "acyclic-profile" => Some("Acyclic IODD layout"),
                "offline-master-snapshot" => {
                    Some("Saved profile Synthetic bench · Endpoint http://127.0.0.1:1")
                }
                "offline-raw-isdu-snapshot" => {
                    Some("Saved ISDU reply · 66:1 · Synthetic bench\nRaw reply · FFEC")
                }
                "offline-raw-isdu-profile" => Some("Decoded value details"),
                "offline-raw-isdu-comparison" => Some("Wire byte differences"),
                "offline-master-comparison" => Some("Right recorded master supply"),
                "offline-master-port-check" => Some(
                    "Recorded port check · Synthetic bench · port 8\nConnected Vendor ID · Match · expected 65535 · recorded 65535",
                ),
                "offline-diagnostic-snapshot" => Some("37:0 · synthetic fixture reply unavailable"),
                "offline-diagnostic-comparison" => Some("Wire slot positions"),
                "offline-diagnostic-profile-preview" => Some("Revised event interpretation"),
                "al1351-connection" => Some("ifm AL1351 · http://127.0.0.1:1"),
                "al1352-connection" => Some("ifm AL1352 · http://127.0.0.1:1"),
                "al1353-connection" => Some("ifm AL1353 · http://127.0.0.1:1"),
                "master-inspection" => Some(MASTER_INSPECTION_FIXTURE),
                "diagnostics-error-count" => Some(
                    "Device error count · 32:0\nRaw reply · 0005\nCount · 5\nDevice application errors since power-on or reset, as defined by the vendor",
                ),
                "offline-error-count" => Some(
                    "Device error count · 32:0\nRaw reply · FFFF\nCount · 65535\nDevice application errors since power-on or reset, as defined by the vendor",
                ),
                "offline-events" => Some(
                    "ErrorType 0x8011 · Standard device application error\nIndex is unavailable",
                ),
                "port-capture-review" => Some("Start capture set"),
                "port-capture-results" => Some("Synthetic device identity mismatch"),
                "port-status-results" => Some("Synthetic status request timed out"),
                "writes-text-review" => {
                    Some("Readback accepts the same IODD text with different zero padding.")
                }
                "writes-time-review" => Some(
                    "Typed input uses milliseconds. Fractions round by less than one tick. See exact ticks in the details.",
                ),
                _ => None,
            };
            if let Some(review_note) = review_note {
                let mut texts = Vec::new();
                for shape in &output.shapes {
                    text_shapes(&shape.shape, &mut texts);
                }
                ensure!(
                    texts.contains(&review_note),
                    "required note is missing from {label}"
                );
                if label == "master-inspection" {
                    ensure!(
                        texts.contains(&"Port configuration"),
                        "configuration control is missing"
                    );
                    ensure!(
                        texts
                            .iter()
                            .any(|text| text.contains("Configured Vendor ID 0")),
                        "configured port settings are missing from the expanded view"
                    );
                }
                if label == "offline-boolean-input" {
                    ensure!(
                        texts.contains(&"Nominal setting (true)"),
                        "named process value is missing"
                    );
                }
                if label == "offline-diagnostic-comparison" {
                    ensure!(
                        texts.iter().any(|text| text.contains("E48DFE · 1 → 0")),
                        "recorded pending-event count change is missing"
                    );
                }
                if label == "offline-diagnostic-profile-preview" {
                    ensure!(
                        texts.iter().any(|text| text.contains(
                            "Synthetic range warning (Warning) → Revised range warning (Warning)"
                        )),
                        "revised event interpretation is missing"
                    );
                }
                if label == "offline-master-port-check" {
                    ensure!(
                        texts.contains(&"Check current profile’s port")
                            && texts.contains(&"Port configuration"),
                        "saved port check controls are missing"
                    );
                }
            }
            if let Some(expected) = expected_observation {
                let observation = Observation::at(
                    &app.live,
                    gated_session,
                    Instant::now(),
                    &app.profile.connection,
                )
                .context("missing synthetic observation")?;
                ensure!(
                    observation.state == expected,
                    "unexpected observation state in {name}"
                );
                let mut texts = Vec::new();
                for shape in &output.shapes {
                    text_shapes(&shape.shape, &mut texts);
                }
                ensure!(
                    texts.contains(&"RAW  03E9"),
                    "raw observation missing in {name}"
                );
                ensure!(
                    texts.contains(&"50.0") == observation.show_typed(),
                    "typed observation visibility differs in {name}"
                );
                ensure!(
                    texts.contains(&expected.label()),
                    "observation label missing in {name}"
                );
            }
            ensure!(
                output.pixels_per_point == 1.0,
                "self-test requires nominal one-pixel-per-point rendering"
            );
            let shapes = output.shapes.len();
            let primitives = ctx.tessellate(output.shapes.clone(), output.pixels_per_point);
            let mut meshes = 0;
            let mut triangles = 0;
            for primitive in &primitives {
                match &primitive.primitive {
                    egui::epaint::Primitive::Mesh(mesh) => {
                        ensure!(mesh.is_valid(), "GUI produced an invalid mesh");
                        meshes += 1;
                        triangles += mesh.indices.len() / 3;
                    }
                    egui::epaint::Primitive::Callback(_) => {
                        anyhow::bail!("unexpected native callback in offscreen GUI self-test")
                    }
                }
            }
            ensure!(
                shapes > 0 && meshes > 0 && triangles > 0,
                "GUI view produced no drawable geometry"
            );
            ensure!(
                app.profile == before,
                "rendering changed the applied profile"
            );
            ensure!(
                app.worker.is_some() == gated_session && !app.acyclic.busy() && !app.setup.busy(),
                "rendering dispatched a worker"
            );
            paint(SIZE, &output, &primitives)?;
            case.passes += 1;
            case.shapes += shapes;
            case.meshes += meshes;
            case.triangles += triangles;
        }
        cases.push(case);
    }
    Ok(cases)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn saved_device_revision_panel_shows_comparison_and_source_reviews() -> Result<()> {
        use crate::desktop::acyclic::{Output, Query};
        use iolink_workbench::diagnostics::{DeviceRevisionsSnapshot, compare_device_revisions};

        let mut app = App::new();
        let before = app.profile.clone();
        ensure!(before.connection.gateway == Gateway::Simulator);
        let left = DeviceRevisionsSnapshot::read(&before)?;
        let mut right = DeviceRevisionsSnapshot::read(&before)?;
        right.reads[1].raw_hex = Some("53494D2D46572D312E33".into());
        let comparison = compare_device_revisions(&left, &right)?;
        app.acyclic.store_result(
            Query::CompareDeviceRevisions("left.json".into(), "right.json".into()),
            Ok(Output::from(comparison)),
        );
        let ctx = Context::default();
        configure_context(&ctx);
        ctx.memory_mut(|memory| memory.set_everything_is_visible(true));
        let output = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(SIZE[0] as f32, SIZE[1] as f32),
                )),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| app.saved_device_revisions_panel(ui));
            },
        );
        let mut texts = Vec::new();
        for shape in &output.shapes {
            text_shapes(&shape.shape, &mut texts);
        }
        assert!(texts.contains(&"Compare device revisions"));
        assert!(texts.contains(&"Left device revision snapshot"));
        assert!(texts.contains(&"Right device revision snapshot"));
        assert!(texts.iter().any(|text| {
            text.contains("Firmware revision text differs · \"SIM-FW-1.2\" → \"SIM-FW-1.3\"")
        }));
        assert!(!app.acyclic.busy());
        assert_eq!(app.profile, before);
        Ok(())
    }

    #[test]
    fn process_readback_panel_shows_direction_and_independent_time_basis() -> Result<()> {
        use crate::desktop::acyclic::{Output, Query};
        use iolink_workbench::diagnostics::{ProcessReadbackSnapshot, ReadbackDirection};

        let mut app = App::new();
        let profile = Profile::parse(include_str!("../../../samples/simulator.toml"))?;
        assert_eq!(profile.connection.gateway, Gateway::Simulator);
        app.profile = profile.clone();
        let direction = ReadbackDirection::Input;
        let snapshot = ProcessReadbackSnapshot::read(&profile, direction)?;
        app.acyclic.store_result(
            Query::ProcessReadback(direction),
            Ok(Output::from(snapshot.review()?.text())),
        );
        let ctx = Context::default();
        configure_context(&ctx);
        ctx.memory_mut(|memory| memory.set_everything_is_visible(true));
        let output = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(SIZE[0] as f32, SIZE[1] as f32),
                )),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| app.process_readback_panel(ui));
            },
        );
        let mut texts = Vec::new();
        for shape in &output.shapes {
            text_shapes(&shape.shape, &mut texts);
        }
        assert!(texts.contains(&"Input (40:0)") && texts.contains(&"Output (41:0)"));
        assert!(
            texts
                .iter()
                .any(|text| text.contains("sample time and current validity unavailable"))
        );
        assert!(texts.iter().any(|text| text.contains("Raw reply · 03E9")));
        assert!(!app.acyclic.busy());
        assert_eq!(app.profile, profile);
        Ok(())
    }

    #[test]
    fn saved_process_readback_panel_shows_byte_and_field_changes() -> Result<()> {
        use crate::desktop::acyclic::{Output, Query};
        use iolink_workbench::diagnostics::{
            ProcessReadbackSnapshot, ReadbackDirection, compare_process_readbacks,
        };

        let mut app = App::new();
        let profile = Profile::parse(include_str!("../../../samples/simulator.toml"))?;
        assert_eq!(profile.connection.gateway, Gateway::Simulator);
        app.profile = profile.clone();
        let left = ProcessReadbackSnapshot::read(&profile, ReadbackDirection::Input)?;
        let mut right = ProcessReadbackSnapshot::read(&profile, ReadbackDirection::Input)?;
        right.read.raw_hex = Some("03EB".into());
        let comparison = compare_process_readbacks(&left, &right)?;
        app.acyclic.store_result(
            Query::CompareProcessReadbacks("left.json".into(), "right.json".into()),
            Ok(Output::from(comparison)),
        );
        let ctx = Context::default();
        configure_context(&ctx);
        ctx.memory_mut(|memory| memory.set_everything_is_visible(true));
        let output = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(SIZE[0] as f32, SIZE[1] as f32),
                )),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| app.saved_process_readback_panel(ui));
            },
        );
        let mut texts = Vec::new();
        for shape in &output.shapes {
            text_shapes(&shape.shape, &mut texts);
        }
        assert!(texts.contains(&"Compare process readbacks"));
        assert!(texts.contains(&"Left process readback snapshot"));
        assert!(texts.contains(&"Right process readback snapshot"));
        assert!(
            texts
                .iter()
                .any(|text| text.contains("Byte 1 · 0xE9 → 0xEB · XOR 0x02"))
        );
        assert!(
            texts
                .iter()
                .any(|text| text.contains("level · bit 1 · 50.0 → 50.1 mm"))
        );
        assert!(!app.acyclic.busy());
        assert_eq!(app.profile, profile);
        Ok(())
    }

    #[test]
    fn saved_access_locks_panel_shows_flag_changes_and_both_source_reviews() -> Result<()> {
        use crate::desktop::acyclic::{Output, Query};
        use iolink_workbench::diagnostics::{AccessLocksSnapshot, compare_access_locks};

        let mut app = App::new();
        let profile = Profile::parse(include_str!("../../../samples/simulator.toml"))?;
        assert_eq!(profile.connection.gateway, Gateway::Simulator);
        let left = AccessLocksSnapshot::read(&profile)?;
        let mut right = AccessLocksSnapshot::read(&profile)?;
        right.read.raw_hex = Some("0004".into());
        let comparison = compare_access_locks(&left, &right)?;
        app.acyclic.store_result(
            Query::CompareAccessLocks("left.json".into(), "right.json".into()),
            Ok(Output::from(comparison)),
        );
        let ctx = Context::default();
        configure_context(&ctx);
        ctx.memory_mut(|memory| memory.set_everything_is_visible(true));
        let output = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(SIZE[0] as f32, SIZE[1] as f32),
                )),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| app.saved_access_locks_panel(ui));
            },
        );
        let mut texts = Vec::new();
        for shape in &output.shapes {
            text_shapes(&shape.shape, &mut texts);
        }
        assert!(texts.contains(&"Compare access locks"));
        assert!(texts.contains(&"Left access locks snapshot"));
        assert!(texts.contains(&"Right access locks snapshot"));
        assert!(texts.iter().any(|text| text.contains("Wire XOR · 0x0008")));
        assert!(
            texts
                .iter()
                .any(|text| text.contains("Bit 3 · Local user interface · Set → Clear"))
        );
        assert!(!app.acyclic.busy());
        Ok(())
    }

    #[test]
    fn saved_error_count_panel_shows_numeric_difference_and_interval_uncertainty() -> Result<()> {
        use crate::desktop::acyclic::{Output, Query};
        use iolink_workbench::diagnostics::{ErrorCountSnapshot, compare_error_counts};

        let mut app = App::new();
        let profile = Profile::parse(include_str!("../../../samples/simulator.toml"))?;
        assert_eq!(profile.connection.gateway, Gateway::Simulator);
        let left = ErrorCountSnapshot::read(&profile)?;
        let mut right = ErrorCountSnapshot::read(&profile)?;
        right.read.raw_hex = Some("0002".into());
        let comparison = compare_error_counts(&left, &right)?;
        app.acyclic.store_result(
            Query::CompareErrorCounts("before.json".into(), "after.json".into()),
            Ok(Output::from(comparison)),
        );
        let ctx = Context::default();
        configure_context(&ctx);
        ctx.memory_mut(|memory| memory.set_everything_is_visible(true));
        let output = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(SIZE[0] as f32, SIZE[1] as f32),
                )),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| app.saved_error_count_panel(ui));
            },
        );
        let mut texts = Vec::new();
        for shape in &output.shapes {
            text_shapes(&shape.shape, &mut texts);
        }
        assert!(texts.contains(&"Compare error counts"));
        assert!(texts.contains(&"Left error count snapshot"));
        assert!(texts.contains(&"Right error count snapshot"));
        let summary = texts
            .iter()
            .find(|text| text.contains("Recorded count · 5 → 2"))
            .context("error count comparison summary")?;
        assert!(summary.contains("Right minus left · -3"));
        assert!(summary.contains("The number of errors between reads is unknown"));
        assert!(!app.acyclic.busy());
        Ok(())
    }

    #[test]
    fn saved_input_mapping_worker_preserves_profiles_and_shows_the_changes() -> Result<()> {
        let serial = crate::desktop::WORKER_TEST_LOCK.lock().unwrap();
        let mut app = App::new();
        let active = app.profile.clone();
        let directory = tempfile::tempdir()?;
        let left_path = directory.path().join("before.toml");
        let right_path = directory.path().join("after.toml");
        let mut profile = Profile::parse(include_str!("../../../samples/simulator.toml"))?;
        profile.save_new(&left_path)?;
        profile.fields[0].scale = 0.2;
        profile.save_new(&right_path)?;
        let left_bytes = std::fs::read(&left_path)?;
        let right_bytes = std::fs::read(&right_path)?;

        app.start_mapping_comparison(
            crate::desktop::acyclic::MappingDirection::Input,
            left_path.clone(),
            right_path.clone(),
            Some("03 E9".into()),
        );
        assert!(app.acyclic.busy());
        let deadline = Instant::now() + Duration::from_secs(5);
        while app.acyclic.busy() && Instant::now() < deadline {
            app.acyclic.update();
            std::thread::sleep(Duration::from_millis(5));
        }
        drop(serial);
        assert!(!app.acyclic.busy());
        app.acyclic.clear_results();
        let ctx = Context::default();
        configure_context(&ctx);
        // Leave room for the test to paint both expanded source reviews.
        ctx.memory_mut(|memory| memory.set_everything_is_visible(true));
        let output = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(SIZE[0] as f32, 2400.0),
                )),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| app.saved_mapping_panel(ui));
            },
        );
        let mut texts = Vec::new();
        for shape in &output.shapes {
            text_shapes(&shape.shape, &mut texts);
        }
        assert!(texts.contains(&"Compare mappings"));
        assert!(texts.contains(&"First profile input mapping"));
        assert!(texts.contains(&"Second profile input mapping"));
        assert!(
            texts
                .iter()
                .any(|text| text.contains("level · Changed scale"))
        );
        assert!(
            texts
                .iter()
                .any(|text| text.contains("Recorded payload · 03E9"))
        );
        assert!(
            texts
                .iter()
                .any(|text| text.contains("Changed decoded values · 1")
                    && text.contains("50.0 mm (raw 500, bits 0x1F4)")
                    && text.contains("100.0 mm (raw 500, bits 0x1F4)"))
        );
        assert_eq!(app.profile, active);
        assert_eq!(std::fs::read(&left_path)?, left_bytes);
        assert_eq!(std::fs::read(&right_path)?, right_bytes);
        Ok(())
    }

    #[test]
    fn saved_mapping_worker_selects_output_and_preserves_both_profiles() -> Result<()> {
        use crate::desktop::acyclic::{Kind, MappingDirection};

        let xml = include_str!("../../../samples/sensor.xml").replace(
            "</ProcessData>",
            r#"<ProcessDataOut id="OUT" bitLength="8"><Datatype xsi:type="UIntegerT" bitLength="8"/></ProcessDataOut></ProcessData>"#,
        );
        let catalog = iodd::parse(&xml, "synthetic output mapping review".into())?;
        let (identity, imported) = catalog.select(Some("SIM-SENSOR"), None)?;
        let mut profile = Profile::default();
        profile.apply_iodd(identity, imported);
        let directory = tempfile::tempdir()?;
        let left = directory.path().join("first.toml");
        let right = directory.path().join("second.toml");
        profile.save_new(&left)?;
        let output = profile
            .iodd
            .as_mut()
            .and_then(|iodd| iodd.output.as_mut())
            .context("selected IODD output")?;
        output.fields[0].scale = 2.0;
        profile.save_new(&right)?;
        let originals = [std::fs::read(&left)?, std::fs::read(&right)?];

        let mut app = App::new();
        let active = app.profile.clone();
        let serial = crate::desktop::WORKER_TEST_LOCK.lock().unwrap();
        app.start_mapping_comparison(
            MappingDirection::Output,
            left.clone(),
            right.clone(),
            Some("05".into()),
        );
        let deadline = Instant::now() + Duration::from_secs(5);
        while app.acyclic.busy() && Instant::now() < deadline {
            app.acyclic.update();
            std::thread::sleep(Duration::from_millis(5));
        }
        drop(serial);
        let result = app
            .acyclic
            .latest(Kind::CompareMappings)
            .context("mapping worker result")?;
        let report = result
            .output
            .as_ref()
            .map_err(|error| anyhow::anyhow!("{error:#}"))?;
        assert!(report.text.contains("Recorded payload · 05"));
        assert!(
            report
                .text
                .contains("5 (raw 5, bits 0x5) → 10 (raw 5, bits 0x5)")
        );
        let sources = report
            .comparison_sources
            .as_ref()
            .context("both output layouts")?;
        assert!(
            sources
                .iter()
                .all(|text| text.contains("output_bytes = 1") && text.contains("Payload result"))
        );
        assert_eq!([std::fs::read(&left)?, std::fs::read(&right)?], originals);
        assert_eq!(app.profile, active);
        Ok(())
    }

    #[test]
    fn saved_catalog_worker_compares_record_access_and_preserves_profiles() -> Result<()> {
        use crate::desktop::acyclic::{Kind, ParameterReplySource};
        use iolink_workbench::iodd::Access;

        let catalog = iodd::parse(
            include_str!("../../../samples/sensor-record.xml"),
            "synthetic parameter catalog".into(),
        )?;
        let (identity, imported) = catalog.select(None, None)?;
        let mut profile = Profile::default();
        profile.apply_iodd(identity, imported);
        let directory = tempfile::tempdir()?;
        let left = directory.path().join("first.toml");
        let right = directory.path().join("second.toml");
        profile.save_new(&left)?;
        let member = &mut profile.iodd.as_mut().unwrap().parameters[0]
            .record
            .as_mut()
            .unwrap()
            .items[0]
            .parameter;
        member.access = Access::ReadWrite;
        member.displays[0].field.scale = 0.2;
        profile.save_new(&right)?;
        let originals = [std::fs::read(&left)?, std::fs::read(&right)?];

        let mut app = App::new();
        let active = app.profile.clone();
        let serial = crate::desktop::WORKER_TEST_LOCK.lock().unwrap();
        app.start_parameter_catalog_comparison(
            left.clone(),
            right.clone(),
            Some(ParameterReplySource::Hex {
                index: 66,
                subindex: 1,
                payload: "FF EC".into(),
            }),
        );
        let deadline = Instant::now() + Duration::from_secs(5);
        while app.acyclic.busy() && Instant::now() < deadline {
            app.acyclic.update();
            std::thread::sleep(Duration::from_millis(5));
        }
        drop(serial);
        let result = app
            .acyclic
            .latest(Kind::CompareParameterCatalogs)
            .context("catalog result")?;
        let report = result
            .output
            .as_ref()
            .map_err(|error| anyhow::anyhow!("{error:#}"))?;
        assert!(report.text.contains("Changed parameter indexes · 1"));
        assert!(report.text.contains("66:1 · Changed access"));
        assert!(report.text.contains("Recorded reply · 66:1 · FFEC"));
        assert!(
            report
                .text
                .contains("Changed interpretation · display values")
        );
        let [left_text, right_text] = report
            .comparison_sources
            .as_ref()
            .context("both catalogs")?;
        assert!(left_text.contains("access = \"ro\"") && right_text.contains("access = \"rw\""));
        assert!(left_text.contains("value = \"0.0\"") && right_text.contains("value = \"-2.0\""));
        assert_eq!([std::fs::read(&left)?, std::fs::read(&right)?], originals);
        assert_eq!(app.profile, active);
        Ok(())
    }

    #[test]
    fn catalog_worker_uses_the_saved_reply_and_reports_identity_mismatch() -> Result<()> {
        use crate::desktop::acyclic::{Kind, ParameterReplySource};
        use iolink_workbench::parameter_snapshot;

        let catalog = iodd::parse(
            include_str!("../../../samples/sensor-record.xml"),
            "synthetic catalog snapshot".into(),
        )?;
        let (identity, imported) = catalog.select(None, None)?;
        let mut profile = Profile::default();
        profile.apply_iodd(identity, imported);
        assert_eq!(profile.connection.gateway, Gateway::Simulator);
        let directory = tempfile::tempdir()?;
        let left = directory.path().join("before.toml");
        let right = directory.path().join("after.toml");
        let reply_path = directory.path().join("recorded.json");
        profile.save_new(&left)?;
        let (snapshot, _) = parameter_snapshot::read(&profile, "V_SIM_Record", 1)?;
        snapshot.save(&reply_path)?;
        let observed_id = snapshot
            .observation
            .identity
            .device_id
            .context("simulator device ID")?;
        profile.expected_identity.device_id = Some(observed_id + 1);
        profile.iodd.as_mut().unwrap().parameters[0]
            .record
            .as_mut()
            .unwrap()
            .items[0]
            .parameter
            .displays[0]
            .field
            .scale = 0.2;
        profile.save_new(&right)?;
        let originals = [
            std::fs::read(&left)?,
            std::fs::read(&right)?,
            std::fs::read(&reply_path)?,
        ];

        let mut app = App::new();
        let active = app.profile.clone();
        let serial = crate::desktop::WORKER_TEST_LOCK.lock().unwrap();
        app.start_parameter_catalog_comparison(
            left.clone(),
            right.clone(),
            Some(ParameterReplySource::Snapshot(reply_path.clone())),
        );
        let deadline = Instant::now() + Duration::from_secs(5);
        while app.acyclic.busy() && Instant::now() < deadline {
            app.acyclic.update();
            std::thread::sleep(Duration::from_millis(5));
        }
        drop(serial);
        let result = app
            .acyclic
            .latest(Kind::CompareParameterCatalogs)
            .context("catalog result")?;
        let report = result
            .output
            .as_ref()
            .map_err(|error| anyhow::anyhow!("{error:#}"))?;
        assert!(
            report.text.contains("recorded.json")
                && report.text.contains("Recorded reply · 66:1 · FFEC")
        );
        assert!(report.text.contains(snapshot.host_read_utc.as_str()));
        assert!(
            report
                .text
                .contains("Second profile identity · identity mismatch for device_id")
        );
        assert!(
            report
                .text
                .contains("Changed interpretation · display values")
        );
        assert_eq!(
            [
                std::fs::read(&left)?,
                std::fs::read(&right)?,
                std::fs::read(&reply_path)?
            ],
            originals
        );
        assert_eq!(app.profile, active);
        Ok(())
    }

    #[test]
    fn saved_readback_worker_compares_the_same_bytes_with_a_revised_profile() -> Result<()> {
        use crate::desktop::acyclic::Kind;
        use iolink_workbench::diagnostics::{ProcessReadbackSnapshot, ReadbackDirection};

        let mut profile = Profile::parse(include_str!("../../../samples/simulator.toml"))?;
        assert_eq!(profile.connection.gateway, Gateway::Simulator);
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("readback.json");
        let candidate = directory.path().join("revised.toml");
        let snapshot = ProcessReadbackSnapshot::read(&profile, ReadbackDirection::Input)?;
        snapshot.save(&path)?;
        profile.fields[0].scale = 0.2;
        profile.save_new(&candidate)?;
        let originals = [std::fs::read(&path)?, std::fs::read(&candidate)?];

        let mut app = App::new();
        let active = app.profile.clone();
        let serial = crate::desktop::WORKER_TEST_LOCK.lock().unwrap();
        app.start_process_readback_profile_comparison(path.clone(), candidate.clone());
        let deadline = Instant::now() + Duration::from_secs(5);
        while app.acyclic.busy() && Instant::now() < deadline {
            app.acyclic.update();
            std::thread::sleep(Duration::from_millis(5));
        }
        drop(serial);
        let result = app
            .acyclic
            .latest(Kind::SavedProcessReadback)
            .context("readback comparison result")?;
        let report = result
            .output
            .as_ref()
            .map_err(|error| anyhow::anyhow!("{error:#}"))?;
        assert!(report.text.contains("Raw reply · 03E9"));
        assert!(
            report
                .text
                .contains("sample time and current validity unavailable")
        );
        assert!(report.text.contains("level · Changed scale"));
        assert!(
            report
                .text
                .contains("level · 50.0 mm → 100.0 mm · bits 0x1F4 → 0x1F4")
        );
        let [original, revised] = report
            .comparison_sources
            .as_ref()
            .context("both mappings")?;
        assert!(original.contains("Saved mapping") && revised.contains("Revised mapping"));
        assert_eq!(
            [std::fs::read(&path)?, std::fs::read(&candidate)?],
            originals
        );
        assert_eq!(app.profile, active);
        Ok(())
    }

    #[test]
    fn all_built_in_views_render_without_input_or_profile_changes() -> Result<()> {
        let cases = render(&Context::default(), |_, _, _| Ok(()))?;
        assert_eq!(cases.len(), 146);
        assert!(
            cases
                .iter()
                .all(|case| case.passes == 2 && case.triangles > 0)
        );
        Ok(())
    }
}
