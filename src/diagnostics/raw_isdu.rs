//! Saved evidence from a single explicit ISDU read by address.
use super::{SavedRead, observe_at};
use crate::{
    profile::{Profile, parameter_catalog::RecordedInterpretation},
    snapshot_file,
};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::{fmt::Write, path::Path};

const DESCRIPTION: &str = "raw ISDU snapshot";
const FORMAT_VERSION: u32 = 1;

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    RawIsdu,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawIsduSnapshot {
    kind: Kind,
    format_version: u32,
    pub(crate) workbench_version: String,
    pub(crate) profile: Profile,
    pub(crate) read: SavedRead,
}

#[derive(Serialize)]
pub struct RawIsduReview<'a> {
    workbench_version: &'a str,
    decoder_version: &'static str,
    profile_name: &'a str,
    pub(super) read: &'a SavedRead,
    utf8: Option<String>,
    interpretation: Option<RecordedInterpretation<'a>>,
}

#[derive(Serialize)]
pub struct RawIsduProfileReview<'a> {
    original: RawIsduReview<'a>,
    decode_profile: &'a str,
    decode_iodd_source: Option<&'a str>,
    decode_iodd_stamp: Option<&'a crate::iodd::stamp::Report>,
    decoded_identity_check: Option<String>,
    identity_conflict: bool,
    interpretation: Option<RecordedInterpretation<'a>>,
}

impl RawIsduSnapshot {
    /// Attempt one read and publish its reply or error to a new file.
    pub fn read_and_save(profile: &Profile, index: u16, subindex: u8, path: &Path) -> Result<Self> {
        snapshot_file::check_destination(path)?;
        profile.validate()?;
        let read = observe_at(profile, index, subindex);
        let snapshot = Self {
            kind: Kind::RawIsdu,
            format_version: FORMAT_VERSION,
            workbench_version: env!("CARGO_PKG_VERSION").into(),
            profile: profile.clone(),
            read: SavedRead::new(profile.connection.gateway, &read),
        };
        snapshot.checked_payload()?;
        snapshot_file::save(&snapshot, path, DESCRIPTION)?;
        Ok(snapshot)
    }

    pub fn load(path: &Path) -> Result<Self> {
        let snapshot: Self = snapshot_file::load(path, DESCRIPTION)?;
        snapshot.checked_payload()?;
        Ok(snapshot)
    }

    pub(crate) fn checked_payload(&self) -> Result<Option<Vec<u8>>> {
        ensure!(
            self.format_version == FORMAT_VERSION,
            "unsupported raw ISDU snapshot version"
        );
        ensure!(
            !self.workbench_version.trim().is_empty(),
            "snapshot producer version is empty"
        );
        self.profile.validate()?;
        self.read.checked_payload(&self.profile)
    }

    pub fn review(&self) -> Result<RawIsduReview<'_>> {
        let bytes = self.checked_payload()?;
        Ok(self.review_payload(bytes.as_deref()))
    }

    pub fn review_with_profile<'a>(
        &'a self,
        profile: &'a Profile,
    ) -> Result<RawIsduProfileReview<'a>> {
        profile.validate()?;
        let bytes = self.checked_payload()?;
        let original = self.review_payload(bytes.as_deref());
        let pin_check = self
            .read
            .observation
            .as_ref()
            .map(|observation| profile.expected_identity.verify(&observation.identity));
        let identity_conflict = pin_check.as_ref().is_some_and(Result::is_err);
        let decoded_identity_check = pin_check.map(|check| match check {
            Ok(detail) => detail.to_owned(),
            Err(error) => error.to_string(),
        });
        let interpretation = bytes.as_deref().map(|bytes| {
            RecordedInterpretation::decode(profile, self.read.index, self.read.subindex, bytes)
        });
        Ok(RawIsduProfileReview {
            original,
            decode_profile: &profile.name,
            decode_iodd_source: profile.iodd.as_ref().map(|iodd| iodd.source.as_str()),
            decode_iodd_stamp: profile
                .iodd
                .as_ref()
                .and_then(|iodd| iodd.stamp_validation.as_ref()),
            decoded_identity_check,
            identity_conflict,
            interpretation,
        })
    }

    pub(super) fn review_payload(&self, bytes: Option<&[u8]>) -> RawIsduReview<'_> {
        let interpretation = bytes.filter(|_| self.profile.iodd.is_some()).map(|bytes| {
            RecordedInterpretation::decode(
                &self.profile,
                self.read.index,
                self.read.subindex,
                bytes,
            )
        });
        RawIsduReview {
            workbench_version: &self.workbench_version,
            decoder_version: env!("CARGO_PKG_VERSION"),
            profile_name: &self.profile.name,
            read: &self.read,
            utf8: bytes
                .and_then(|bytes| std::str::from_utf8(bytes).ok())
                .map(str::to_owned),
            interpretation,
        }
    }
}

impl RawIsduProfileReview<'_> {
    pub fn ok(&self) -> bool {
        !self.identity_conflict
            && self
                .interpretation
                .as_ref()
                .is_some_and(RecordedInterpretation::ok)
    }

    pub fn summary_text(&self) -> String {
        let read = self.original.read;
        let mut text = format!(
            "Saved ISDU · {}:{} · host {}\nDecode with {}",
            read.index, read.subindex, read.host_read_utc, self.decode_profile
        );
        if let Some(source) = self.decode_iodd_source {
            let _ = write!(text, "\nSelected IODD · {source}");
        }
        if let Some(stamp) = self.decode_iodd_stamp {
            let _ = write!(text, "\n{}", stamp.summary());
        }
        let _ = write!(
            text,
            "\nSelected profile identity · {}",
            self.decoded_identity_check
                .as_deref()
                .unwrap_or("saved observation unavailable")
        );
        if let Some(interpretation) = &self.interpretation {
            interpretation.write_summary(&mut text, "Interpretation");
        } else {
            text.push_str("\nRecorded reply unavailable");
        }
        text
    }

    pub fn source_texts(&self) -> [String; 2] {
        let details = self.interpretation.as_ref().map_or_else(
            || "Recorded reply unavailable".into(),
            |interpretation| {
                if let Some(decoded) = &interpretation.decoded {
                    decoded.text()
                } else {
                    interpretation.resolution_error.clone().unwrap_or_default()
                }
            },
        );
        [self.original.text(), details]
    }
}

impl RawIsduReview<'_> {
    pub fn ok(&self) -> bool {
        self.read.raw_hex.is_some()
    }

    pub fn text(&self) -> String {
        let mut text = format!(
            "Saved ISDU reply · {}:{} · {}\nHost read completed {} · {} µs\nProducer {} · decoder {}",
            self.read.index,
            self.read.subindex,
            self.profile_name,
            self.read.host_read_utc,
            self.read.read_duration_us,
            self.workbench_version,
            self.decoder_version
        );
        if let Some(observation) = &self.read.observation {
            let _ = write!(
                text,
                "\nMaster {} · firmware {} · serial {} · port {} · {}\nVendor ID {:?} · Device ID {:?} · Device serial {}",
                observation.model,
                observation.firmware,
                observation
                    .master_serial
                    .as_deref()
                    .unwrap_or("unavailable"),
                observation.port,
                observation.port_mode,
                observation.identity.vendor_id,
                observation.identity.device_id,
                observation
                    .identity
                    .serial
                    .as_deref()
                    .unwrap_or("unavailable"),
            );
        }
        if let Some(error) = &self.read.read_error {
            let _ = write!(text, "\nRead error · {error}");
        }
        if let Some(raw) = &self.read.raw_hex {
            let _ = write!(
                text,
                "\nRaw reply · {}",
                if raw.is_empty() { "Empty" } else { raw }
            );
        }
        if let Some(text_value) = &self.utf8 {
            let _ = write!(text, "\nUTF-8 · {text_value:?}");
        }
        if let Some(interpretation) = &self.interpretation {
            interpretation.write_summary(&mut text, "Saved IODD");
        }
        text
    }
}
