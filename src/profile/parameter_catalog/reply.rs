//! Interpret one recorded ISDU payload separately under each saved declaration.
use super::{Profile, pair_by};
use crate::{
    decode::{hex, parse_hex_bounded},
    diagnostics::RawIsduSnapshot,
    iodd::{Access, DecodedParameter, Parameter, RecordValue},
    parameter_snapshot::{Observation, Snapshot},
};
use anyhow::{Context, Result};
use serde::Serialize;
use std::{
    fmt::Write,
    path::{Path, PathBuf},
};

pub struct ReplyRequest<'a> {
    pub index: u16,
    pub subindex: u8,
    pub payload: &'a str,
}

#[derive(Serialize)]
pub struct ReplyComparison<'a> {
    pub index: u16,
    pub subindex: u8,
    pub raw_hex: String,
    pub left: Side<'a>,
    pub right: Side<'a>,
    pub differences: Option<Differences>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snapshot_source: Option<SnapshotSource>,
}

#[derive(Serialize)]
pub struct SnapshotSource {
    pub file: PathBuf,
    pub workbench_version: String,
    pub profile_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameter_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<&'static str>,
    pub host_read_utc: String,
    pub read_duration_us: u64,
    pub observation: Observation,
    pub left_identity_check: String,
    pub right_identity_check: String,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub baseline_uses_embedded_profile: bool,
}

#[derive(Serialize)]
pub struct Side<'a> {
    pub declaration: Option<Declaration<'a>>,
    pub decoded: Option<DecodedParameter>,
    pub resolution_error: Option<String>,
}

#[derive(Serialize)]
pub struct Declaration<'a> {
    pub parent_id: &'a str,
    pub target_id: &'a str,
    pub name: &'a str,
    pub datatype: &'a str,
    pub access: Access,
    pub direct_subindex_access: Option<bool>,
}

#[derive(Serialize)]
pub struct Differences {
    pub properties: Vec<&'static str>,
    pub compared_members: usize,
    pub members: Vec<MemberDifference>,
}

#[derive(Serialize)]
pub struct MemberDifference {
    pub subindex: u8,
    pub properties: Vec<&'static str>,
}

impl<'a> Side<'a> {
    pub(crate) fn decode(profile: &'a Profile, index: u16, subindex: u8, bytes: &[u8]) -> Self {
        match target(profile, index, subindex) {
            Ok((parent, target)) => Self {
                declaration: Some(Declaration {
                    parent_id: &parent.id,
                    target_id: &target.id,
                    name: &target.name,
                    datatype: &target.datatype,
                    access: target.access,
                    direct_subindex_access: (subindex != 0).then(|| parent.subindex_access()),
                }),
                decoded: Some(target.decode(bytes)),
                resolution_error: None,
            },
            Err(error) => Self {
                declaration: None,
                decoded: None,
                resolution_error: Some(error.to_string()),
            },
        }
    }

    pub(crate) fn ok(&self) -> bool {
        self.decoded
            .as_ref()
            .is_some_and(|decoded| !decoded.needs_review())
    }

    pub(crate) fn write_summary(&self, text: &mut String, label: &str) {
        if let Some(error) = &self.resolution_error {
            let _ = write!(text, "\n{label} · {error}");
        }
        if let Some((declaration, decoded)) = self.declaration.as_ref().zip(self.decoded.as_ref()) {
            let _ = write!(
                text,
                "\n{label} · {} · {} · {}",
                declaration.name,
                declaration.datatype,
                declaration.access.label()
            );
            if let Some(error) = &decoded.decode_error {
                let _ = write!(text, " · {error}");
            } else if let Some(display) = decoded
                .preferred_display
                .as_ref()
                .or(decoded.displays.first())
            {
                let _ = write!(
                    text,
                    " · {}",
                    format!("{} {}", display.value, display.unit).trim_end()
                );
            } else if let Some(raw) = &decoded.raw_value {
                let _ = write!(text, " · Raw value {raw}");
            }
            for item in decoded.record_items.iter().chain(&decoded.array_items) {
                if let Some(error) = &item.value.decode_error {
                    let _ = write!(text, "\n  Subindex {} · {error}", item.subindex);
                }
            }
            if declaration.direct_subindex_access == Some(false) {
                let _ = write!(
                    text,
                    "\n{label} · Saved definition disables direct subindex access"
                );
            }
        }
    }
}

fn target(profile: &Profile, index: u16, subindex: u8) -> Result<(&Parameter, &Parameter)> {
    let catalog = profile
        .iodd
        .as_ref()
        .context("No saved IODD parameter catalog")?;
    let parent = catalog
        .parameters
        .iter()
        .find(|parameter| parameter.index == index)
        .with_context(|| format!("Index {index} is absent from the saved catalog"))?;
    Ok((parent, parent.target(subindex)?))
}

impl<'a> ReplyComparison<'a> {
    pub(super) fn new(
        left: &'a Profile,
        right: &'a Profile,
        request: ReplyRequest<'_>,
    ) -> Result<Self> {
        let ReplyRequest {
            index,
            subindex,
            payload,
        } = request;
        let bytes = parse_hex_bounded(payload, 232)?;
        Ok(Self::from_bytes(left, right, index, subindex, &bytes))
    }

    fn from_bytes(
        left: &'a Profile,
        right: &'a Profile,
        index: u16,
        subindex: u8,
        bytes: &[u8],
    ) -> Self {
        let left = Side::decode(left, index, subindex, bytes);
        let right = Side::decode(right, index, subindex, bytes);
        let differences = left
            .decoded
            .as_ref()
            .zip(right.decoded.as_ref())
            .filter(|(left, right)| left.decode_error.is_none() && right.decode_error.is_none())
            .map(|(left, right)| compare_decoded(left, right));
        Self {
            index,
            subindex,
            raw_hex: hex(bytes),
            left,
            right,
            differences,
            snapshot_source: None,
        }
    }

    pub(super) fn from_snapshot(
        left: &'a Profile,
        right: &'a Profile,
        path: &Path,
        snapshot: &Snapshot,
        baseline_uses_embedded_profile: bool,
    ) -> Result<Self> {
        let mut reply = Self::new(
            left,
            right,
            ReplyRequest {
                index: snapshot.index,
                subindex: snapshot.subindex,
                payload: &snapshot.raw_hex,
            },
        )?;
        reply.snapshot_source = Some(SnapshotSource {
            file: path.to_owned(),
            workbench_version: snapshot.workbench_version.clone(),
            profile_name: snapshot.profile.name.clone(),
            parameter_id: Some(snapshot.parameter_id.clone()),
            kind: None,
            host_read_utc: snapshot.host_read_utc.clone(),
            read_duration_us: snapshot.read_duration_us,
            left_identity_check: identity_check(left, &snapshot.observation),
            right_identity_check: identity_check(right, &snapshot.observation),
            observation: snapshot.observation.clone(),
            baseline_uses_embedded_profile,
        });
        Ok(reply)
    }

    pub(super) fn from_raw_snapshot(
        left: &'a Profile,
        right: &'a Profile,
        path: &Path,
        snapshot: &RawIsduSnapshot,
    ) -> Result<Self> {
        let read = &snapshot.read;
        let bytes = snapshot.checked_payload()?.with_context(|| {
            format!(
                "Saved raw ISDU {}:{} has no reply · {}",
                read.index,
                read.subindex,
                read.read_error.as_deref().unwrap_or("unavailable")
            )
        })?;
        let observation = read
            .observation
            .as_ref()
            .context("Saved raw reply has no connection observation")?;
        let mut reply = Self::from_bytes(left, right, read.index, read.subindex, &bytes);
        reply.snapshot_source = Some(SnapshotSource {
            file: path.to_owned(),
            workbench_version: snapshot.workbench_version.clone(),
            profile_name: snapshot.profile.name.clone(),
            parameter_id: None,
            kind: Some("raw_isdu"),
            host_read_utc: read.host_read_utc.clone(),
            read_duration_us: read.read_duration_us,
            left_identity_check: identity_check(left, observation),
            right_identity_check: identity_check(right, observation),
            observation: observation.clone(),
            baseline_uses_embedded_profile: false,
        });
        Ok(reply)
    }

    pub fn ok(&self) -> bool {
        self.left.ok() && self.right.ok()
    }

    pub(super) fn write_summary(&self, text: &mut String) {
        let _ = write!(
            text,
            "\n\nRecorded reply · {}:{} · {}",
            self.index,
            self.subindex,
            if self.raw_hex.is_empty() {
                "Empty"
            } else {
                &self.raw_hex
            }
        );
        if let Some(source) = &self.snapshot_source {
            if source.baseline_uses_embedded_profile {
                text.push_str("\nBaseline · profile embedded in the saved snapshot");
            }
            let observed = &source.observation;
            let _ = write!(
                text,
                "\nSaved snapshot · {}\n{} · {} · host {}\nRecorded master {} · firmware {} · port {}\nRecorded Vendor ID {:?} · Device ID {:?}\nFirst profile identity · {}\nSecond profile identity · {}",
                source.file.display(),
                source.profile_name,
                source.parameter_id.as_deref().unwrap_or("Raw ISDU"),
                source.host_read_utc,
                observed.model,
                observed.firmware,
                observed.port,
                observed.identity.vendor_id,
                observed.identity.device_id,
                source.left_identity_check,
                source.right_identity_check,
            );
        }
        self.left.write_summary(text, "First profile");
        self.right.write_summary(text, "Second profile");
        let Some(diff) = &self.differences else {
            text.push_str("\nDecoded value comparison unavailable");
            return;
        };
        if !diff.properties.is_empty() {
            let _ = write!(
                text,
                "\nChanged interpretation · {}",
                diff.properties.join(", ")
            );
        }
        if diff.compared_members != 0 {
            let _ = write!(text, "\nCommon decoded members · {}", diff.compared_members);
        }
        for member in &diff.members {
            let _ = write!(
                text,
                "\n{}:{} · Changed {}",
                self.index,
                member.subindex,
                member.properties.join(", ")
            );
        }
    }
}

fn identity_check(profile: &Profile, observation: &Observation) -> String {
    match profile.expected_identity.verify(&observation.identity) {
        Ok(check) => check.to_owned(),
        Err(error) => error.to_string(),
    }
}

fn compare_decoded(left: &DecodedParameter, right: &DecodedParameter) -> Differences {
    let usable_pairs = |a: &[RecordValue], b: &[RecordValue]| {
        pair_by(a, b, |item| item.subindex)
            .into_iter()
            .filter_map(|(subindex, (left, right))| {
                let (left, right) = left.zip(right)?;
                (left.value.decode_error.is_none() && right.value.decode_error.is_none()).then(
                    || MemberDifference {
                        subindex,
                        properties: changed_properties(&left.value, &right.value),
                    },
                )
            })
            .collect::<Vec<_>>()
    };
    let mut members = usable_pairs(&left.record_items, &right.record_items);
    members.extend(usable_pairs(&left.array_items, &right.array_items));
    let compared_members = members.len();
    members.retain(|member| !member.properties.is_empty());
    Differences {
        properties: changed_properties(left, right),
        compared_members,
        members,
    }
}

fn changed_properties(left: &DecodedParameter, right: &DecodedParameter) -> Vec<&'static str> {
    [
        (left.raw_hex != right.raw_hex, "member bytes"),
        (left.raw_value != right.raw_value, "raw value"),
        (left.choice_name != right.choice_name, "named value"),
        (
            left.value_assessment != right.value_assessment,
            "value assessment",
        ),
        (left.displays != right.displays, "display values"),
        (
            left.preferred_display != right.preferred_display,
            "preferred display",
        ),
        (left.time_value != right.time_value, "time interpretation"),
    ]
    .into_iter()
    .filter_map(|(changed, label)| changed.then_some(label))
    .collect()
}
