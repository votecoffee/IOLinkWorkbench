use super::{FileDigest, Observer, Row, Summary, inspect};
use crate::{
    capture::CSV_METADATA,
    profile::{Profile, input_mapping},
    transport::Validity,
};
use anyhow::{Context, Result, ensure};
use serde::Serialize;
use std::{fmt::Write, path::Path};

#[derive(Serialize)]
pub struct SampleReview {
    pub capture: Summary,
    pub sample: CaptureSample,
    #[serde(skip)]
    profile: Profile,
}

#[derive(Serialize)]
pub struct CaptureSample {
    pub sample_index: u64,
    pub csv_part: u64,
    pub host_elapsed_us: u64,
    pub generation: u64,
    pub row_kind: String,
    pub validity: Validity,
    pub stale: Option<bool>,
    pub source_counter: Option<u32>,
    pub source_time_us: Option<u64>,
    pub source_age_us: Option<u64>,
    pub diagnostic_code: Option<u16>,
    pub raw_hex: String,
    pub quality_allows_decoding: bool,
    pub logged_values: Vec<LoggedValue>,
}

#[derive(Serialize)]
pub struct LoggedValue {
    pub name: String,
    pub csv_value: String,
}

#[derive(Serialize)]
pub struct SampleMappingReview<'a> {
    pub recorded: &'a SampleReview,
    pub comparison: input_mapping::Comparison<'a>,
}

pub fn inspect_sample(directory: &Path, index: u64) -> Result<SampleReview> {
    ensure!(index > 0, "sample index must be at least 1");
    let mut selected = Selection {
        index,
        field_names: Vec::new(),
        sample: None,
    };
    let verified = inspect(directory, None, None, Some(&mut selected))?;
    let sample = selected
        .sample
        .with_context(|| format!("Sample index {index} is absent from the verified CSV parts"))?;
    Ok(SampleReview {
        capture: verified.summary,
        sample,
        profile: verified.profile,
    })
}

impl SampleReview {
    pub fn preview_mapping<'a>(&'a self, revised: &'a Profile) -> Result<SampleMappingReview<'a>> {
        let payload = self
            .sample
            .quality_allows_decoding
            .then_some(self.sample.raw_hex.as_str());
        let comparison = input_mapping::compare_with_payload(&self.profile, revised, payload)?;
        Ok(SampleMappingReview {
            recorded: self,
            comparison,
        })
    }

    pub fn text(&self) -> String {
        let row = &self.sample;
        let stale = match row.stale {
            Some(true) => "stale",
            Some(false) => "not stale",
            None => "staleness unknown",
        };
        let mut text = format!(
            "Sample {} · capture-{:04}.csv · {} · generation {}\nCapture start {} · host elapsed {} µs\nValidity {} · {}\nRaw bytes {}",
            row.sample_index,
            row.csv_part,
            row.row_kind,
            row.generation,
            self.capture.utc_start,
            row.host_elapsed_us,
            row.validity.label(),
            stale,
            if row.raw_hex.is_empty() {
                "empty"
            } else {
                &row.raw_hex
            },
        );
        for (label, value) in [
            ("Source counter", row.source_counter.map(u64::from)),
            ("Source time (µs)", row.source_time_us),
            ("Source age (µs)", row.source_age_us),
            ("Diagnostic code", row.diagnostic_code.map(u64::from)),
        ] {
            if let Some(value) = value {
                let _ = write!(text, "\n{label} · {value}");
            }
        }
        if self.capture.capture_had_error {
            text.push_str("\nThe capture report records an acquisition or writer error");
        }
        if !row.quality_allows_decoding {
            text.push_str("\nRecorded quality suppresses typed values");
        } else if row.logged_values.is_empty() {
            text.push_str("\nThe saved CSV records raw bytes only");
        } else {
            for field in &row.logged_values {
                let _ = write!(text, "\n{} · {}", field.name, field.csv_value);
            }
        }
        text
    }
}

struct Selection {
    index: u64,
    field_names: Vec<String>,
    sample: Option<CaptureSample>,
}

impl Observer for Selection {
    fn source(&mut self, profile: &Profile, _: &[u8], _: &[u8]) -> Result<()> {
        self.field_names = profile
            .log_fields()
            .iter()
            .map(|field| field.name.clone())
            .collect();
        Ok(())
    }

    fn row(
        &mut self,
        part: u64,
        row: &Row<'_>,
        record: &csv::StringRecord,
        _: &[u8],
        typed: bool,
    ) -> Result<()> {
        if row.sample_index == self.index {
            self.sample = Some(CaptureSample {
                sample_index: self.index,
                csv_part: part,
                host_elapsed_us: row.host_elapsed_us,
                generation: row.generation,
                row_kind: row.row_kind.into(),
                validity: row.validity,
                stale: row.stale,
                source_counter: row.source_counter,
                source_time_us: row.source_time_us,
                source_age_us: row.source_age_us,
                diagnostic_code: row.diagnostic_code,
                raw_hex: row.raw_hex.into(),
                quality_allows_decoding: typed,
                logged_values: self
                    .field_names
                    .iter()
                    .zip(record.iter().skip(CSV_METADATA.len()))
                    .map(|(name, value)| LoggedValue {
                        name: name.clone(),
                        csv_value: value.into(),
                    })
                    .collect(),
            });
        }
        Ok(())
    }

    fn source_part(&mut self, _: FileDigest) -> Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn exact_index_and_quality_are_preserved_across_parts() -> Result<()> {
        let files = super::super::redecode::tests::fixture(2)?;
        let path = files.path();
        let mut revised = Profile::load(&path.join("profile.toml"))?;
        revised.fields[0].scale = 2.0;
        let inspected = inspect_sample(path, 8)?;
        assert_eq!(inspected.sample.csv_part, 3);
        assert_eq!(inspected.sample.generation, 2);
        assert_eq!(inspected.sample.host_elapsed_us, 600);
        assert_eq!(inspected.sample.raw_hex, "FFF4");
        assert_eq!(inspected.sample.logged_values[0].csv_value, "-12");
        let preview = inspected
            .preview_mapping(&revised)?
            .comparison
            .payload
            .unwrap();
        assert_eq!(preview.right.fields.unwrap()[0].value.value, "-24");

        for index in [2, 4, 6] {
            let inspected = inspect_sample(path, index)?;
            assert!(!inspected.sample.quality_allows_decoding);
            assert!(inspected.sample.logged_values[0].csv_value.is_empty());
            assert!(
                inspected
                    .preview_mapping(&revised)?
                    .comparison
                    .payload
                    .is_none()
            );
        }
        assert_eq!(inspect_sample(path, 2)?.sample.diagnostic_code, Some(530));
        assert!(inspect_sample(path, 0).is_err());
        assert!(inspect_sample(path, 3).is_err());
        Ok(())
    }

    #[test]
    fn a_later_corrupt_part_prevents_inspection_of_an_earlier_row() -> Result<()> {
        let files = super::super::redecode::tests::fixture(2)?;
        let part = files.path().join("capture-0003.csv");
        let original = fs::read_to_string(&part)?;
        assert!(original.contains(",FFF4,-12"));
        let corrupt = original.replace(",FFF4,-12", ",FFF4,-120");
        fs::write(&part, &corrupt)?;
        let error = inspect_sample(files.path(), 1)
            .err()
            .context("expected capture validation failure")?;
        assert!(format!("{error:#}").contains("typed value"));
        assert_eq!(fs::read_to_string(&part)?, corrupt);
        Ok(())
    }
}
