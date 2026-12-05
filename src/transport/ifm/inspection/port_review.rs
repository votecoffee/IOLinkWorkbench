use super::{MasterInspectionSnapshot, PortInspection};
use crate::profile::{Connection, Profile};
use anyhow::Result;
use serde::Serialize;
use std::fmt::{Display, Write};

#[derive(Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Outcome {
    Match,
    Present,
    Conflict,
    Unavailable,
    Unpinned,
}

#[derive(Serialize)]
struct Check {
    field: &'static str,
    outcome: Outcome,
    expected: Option<String>,
    recorded: Option<String>,
}

impl Check {
    fn compare<T: PartialEq + Display>(
        field: &'static str,
        expected: Option<T>,
        recorded: Option<T>,
        required: bool,
    ) -> Self {
        let outcome = match (&expected, &recorded) {
            (Some(expected), Some(recorded)) if expected == recorded => Outcome::Match,
            (Some(_), Some(_)) => Outcome::Conflict,
            (Some(_), None) => Outcome::Unavailable,
            (None, None) if required => Outcome::Unavailable,
            (None, Some(_)) if required => Outcome::Present,
            (None, _) => Outcome::Unpinned,
        };
        Self {
            field,
            outcome,
            expected: expected.map(|value| value.to_string()),
            recorded: recorded.map(|value| value.to_string()),
        }
    }
}

#[derive(Serialize)]
pub struct MasterPortReview<'a> {
    snapshot: &'a MasterInspectionSnapshot,
    profile: &'a str,
    port: u8,
    checks: Vec<Check>,
    port_issue: Option<&'static str>,
    recorded_port: Option<&'a PortInspection>,
}

pub fn review_master_port<'a>(
    snapshot: &'a MasterInspectionSnapshot,
    profile: &'a Profile,
) -> Result<MasterPortReview<'a>> {
    snapshot.validate()?;
    profile.validate()?;
    let connection = &profile.connection;
    let master = &snapshot.inspection;
    let saved_origin = Connection {
        gateway: master.gateway,
        endpoint: snapshot.endpoint.clone(),
        ..Connection::default()
    }
    .origin()?;
    let gateway = Check::compare(
        "Gateway",
        Some(connection.gateway.label()),
        Some(master.gateway.label()),
        true,
    );
    let mut endpoint = Check::compare(
        "Endpoint",
        connection.origin().ok(),
        Some(saved_origin),
        true,
    );
    if endpoint.expected.is_none() {
        endpoint.outcome = Outcome::Unavailable;
    }
    // A port number is meaningful only within a common configured route.
    let route_matches = gateway.outcome == Outcome::Match && endpoint.outcome == Outcome::Match;
    let mut checks = vec![gateway, endpoint];
    let mut port_issue =
        Some("The profile needs the same ifm gateway and endpoint as the inspection");
    let mut recorded_port = None;
    if route_matches {
        checks.extend([
            Check::compare(
                "Master model",
                connection.gateway.ifm_model(),
                master.master.model.as_deref(),
                true,
            ),
            Check::compare(
                "Firmware",
                Some(connection.ifm_firmware.as_str()).filter(|pin| !pin.is_empty()),
                master
                    .master
                    .firmware
                    .as_deref()
                    .filter(|value| !value.trim().is_empty()),
                false,
            ),
        ]);
        recorded_port = master
            .ports
            .iter()
            .find(|port| port.port == connection.port);
        port_issue = if let Some(port) = recorded_port {
            checks.extend(port_checks(connection, profile, port));
            None
        } else {
            Some("The recorded inspection has no observation for the selected port")
        };
    }
    Ok(MasterPortReview {
        snapshot,
        profile: &profile.name,
        port: connection.port,
        checks,
        port_issue,
        recorded_port,
    })
}

fn port_checks(connection: &Connection, profile: &Profile, port: &PortInspection) -> [Check; 6] {
    let pins = &profile.expected_identity;
    let identity = &port.identity;
    let mode = port.mode.as_deref().filter(|mode| !mode.trim().is_empty());
    let outcome = match mode {
        Some(mode) if super::super::port_mode_matches(mode, connection.ifm_mode) => Outcome::Match,
        Some(_) => Outcome::Conflict,
        None => Outcome::Unavailable,
    };
    [
        Check {
            field: "Port mode",
            outcome,
            expected: Some(connection.ifm_mode.map_or_else(
                || "IO-Link".into(),
                |pin| format!("IO-Link or recorded mode code {pin}"),
            )),
            recorded: mode.map(str::to_owned),
        },
        Check::compare(
            "Connected Vendor ID",
            pins.vendor_id,
            identity.vendor_id.filter(|id| *id != 0),
            true,
        ),
        Check::compare(
            "Connected Device ID",
            pins.device_id,
            identity.device_id.filter(|id| *id != 0),
            true,
        ),
        Check::compare(
            "Product ID",
            pins.product_id.as_deref(),
            identity.product_id.as_deref(),
            false,
        ),
        Check::compare(
            "Product name",
            pins.product_name.as_deref(),
            identity.product_name.as_deref(),
            false,
        ),
        Check::compare(
            "Device serial",
            pins.serial.as_deref(),
            identity.serial.as_deref(),
            false,
        ),
    ]
}

impl MasterPortReview<'_> {
    pub fn ok(&self) -> bool {
        self.port_issue.is_none()
            && self.checks.iter().all(|check| {
                matches!(
                    check.outcome,
                    Outcome::Match | Outcome::Present | Outcome::Unpinned
                )
            })
    }

    pub fn text(&self) -> String {
        let mut text = format!(
            "Recorded port check · {} · port {}\n{}\nMaster inspection completed {}",
            self.profile,
            self.port,
            if self.ok() {
                "Recorded evidence satisfies the checks"
            } else {
                "Recorded evidence needs review"
            },
            self.snapshot.inspection.host_finished_utc
        );
        if let Some(issue) = self.port_issue {
            let _ = write!(text, "\n{issue}");
        }
        if let Some(error) = &self.snapshot.inspection.error {
            let _ = write!(text, "\nSaved inspection error · {error}");
        }
        if let Some(port) = self.recorded_port {
            let cycle = port.port_cycle_us.map_or_else(
                || {
                    port.port_cycle_raw
                        .as_ref()
                        .map_or_else(|| "unavailable".into(), |raw| format!("raw {raw}"))
                },
                |us| format!("{us} µs"),
            );
            let _ = write!(
                text,
                "\nRecorded port cycle · {cycle} · COM speed {}",
                port.comspeed_raw.as_deref().unwrap_or("unavailable")
            );
        }
        for check in &self.checks {
            let outcome = match check.outcome {
                Outcome::Match => "Match",
                Outcome::Present => "Present",
                Outcome::Conflict => "Conflict",
                Outcome::Unavailable => "Unavailable",
                Outcome::Unpinned => "Unpinned",
            };
            let _ = write!(
                text,
                "\n{} · {} · expected {} · recorded {}",
                check.field,
                outcome,
                check.expected.as_deref().unwrap_or("—"),
                check.recorded.as_deref().unwrap_or("—"),
            );
        }
        text
    }

    pub fn port_configuration_text(&self) -> Option<String> {
        let port = self.recorded_port?;
        let mut text = String::new();
        port.append_configuration(&mut text);
        text.truncate(text.trim_end().len());
        Some(text)
    }
}
