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
    workbench_version: String,
    profile: Profile,
    read: SavedRead,
}

#[derive(Serialize)]
pub struct RawIsduReview<'a> {
    workbench_version: &'a str,
    decoder_version: &'static str,
    profile_name: &'a str,
    read: &'a SavedRead,
    utf8: Option<String>,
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

    fn checked_payload(&self) -> Result<Option<Vec<u8>>> {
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
        let interpretation = bytes
            .as_deref()
            .filter(|_| self.profile.iodd.is_some())
            .map(|bytes| {
                RecordedInterpretation::decode(
                    &self.profile,
                    self.read.index,
                    self.read.subindex,
                    bytes,
                )
            });
        Ok(RawIsduReview {
            workbench_version: &self.workbench_version,
            decoder_version: env!("CARGO_PKG_VERSION"),
            profile_name: &self.profile.name,
            read: &self.read,
            utf8: bytes.and_then(|bytes| String::from_utf8(bytes).ok()),
            interpretation,
        })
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
