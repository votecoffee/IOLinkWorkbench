use super::{DetailedStatus, Review, Snapshot, decode_detailed};
use crate::{iodd::EventDefinition, profile::Profile};
use anyhow::Result;
use serde::Serialize;
use std::fmt::Write;

#[derive(Serialize)]
pub struct DiagnosticProfileComparison<'a> {
    pub original: Review,
    pub revised_profile: &'a str,
    pub revised_iodd_source: Option<&'a str>,
    pub revised_iodd_stamp: Option<&'a crate::iodd::stamp::Report>,
    pub identity_checks: Vec<ReadIdentityCheck>,
    pub revised_detailed_status: Option<DetailedStatus>,
    pub changed_slots: Option<Vec<EventInterpretationChange>>,
}

#[derive(Serialize)]
pub struct ReadIdentityCheck {
    pub index: u16,
    pub subindex: u8,
    pub detail: Option<String>,
    pub conflict: bool,
}

#[derive(Serialize)]
pub struct EventInterpretationChange {
    pub slot: usize,
    pub raw_hex: String,
    pub code_hex: String,
    pub original_definition: Option<EventDefinition>,
    pub revised_definition: Option<EventDefinition>,
    pub original_review: Vec<String>,
    pub revised_review: Vec<String>,
}

pub fn compare_diagnostics_profile<'a>(
    snapshot: &Snapshot,
    candidate: &'a Profile,
) -> Result<DiagnosticProfileComparison<'a>> {
    candidate.validate()?;
    let (original, bytes) = snapshot.review_with_detailed_bytes()?;
    let revised_detailed_status = bytes
        .as_deref()
        .map(|bytes| decode_detailed(candidate, bytes));
    let changed_slots = original
        .detailed_status
        .as_ref()
        .zip(revised_detailed_status.as_ref())
        .filter(|(original, revised)| {
            original.decode_error.is_none() && revised.decode_error.is_none()
        })
        .map(|(original, revised)| {
            original
                .events
                .iter()
                .zip(&revised.events)
                .filter(|(a, b)| a.definition != b.definition || a.review != b.review)
                .map(|(a, b)| EventInterpretationChange {
                    slot: a.slot,
                    raw_hex: a.raw_hex.clone(),
                    code_hex: a.code_hex.clone(),
                    original_definition: a.definition.clone(),
                    revised_definition: b.definition.clone(),
                    original_review: a.review.clone(),
                    revised_review: b.review.clone(),
                })
                .collect()
        });
    let identity_checks = original
        .reads
        .iter()
        .map(|read| {
            let result = read
                .observation
                .as_ref()
                .map(|observation| candidate.expected_identity.verify(&observation.identity));
            ReadIdentityCheck {
                index: read.index,
                subindex: read.subindex,
                conflict: result.as_ref().is_some_and(Result::is_err),
                detail: result.map(|result| match result {
                    Ok(detail) => detail.to_owned(),
                    Err(error) => error.to_string(),
                }),
            }
        })
        .collect();
    Ok(DiagnosticProfileComparison {
        original,
        revised_profile: &candidate.name,
        revised_iodd_source: candidate.iodd.as_ref().map(|iodd| iodd.source.as_str()),
        revised_iodd_stamp: candidate
            .iodd
            .as_ref()
            .and_then(|iodd| iodd.stamp_validation.as_ref()),
        identity_checks,
        revised_detailed_status,
        changed_slots,
    })
}

impl DiagnosticProfileComparison<'_> {
    pub fn ok(&self) -> bool {
        self.original.ok() && !self.identity_checks.iter().any(|check| check.conflict)
    }

    pub fn summary_text(&self) -> String {
        let mut text = format!(
            "Saved diagnostic reply under revised profile · {}",
            self.revised_profile
        );
        if let Some(source) = self.revised_iodd_source {
            let _ = write!(text, "\nRevised IODD · {source}");
        }
        if let Some(stamp) = self.revised_iodd_stamp {
            let _ = write!(text, "\n{}", stamp.summary());
        }
        for check in &self.identity_checks {
            let _ = write!(
                text,
                "\n{}:{} · Revised identity pins · {}",
                check.index,
                check.subindex,
                check
                    .detail
                    .as_deref()
                    .unwrap_or("saved observation unavailable")
            );
        }
        if let Some(changes) = &self.changed_slots {
            let _ = write!(
                text,
                "\nSlots with changed IODD interpretation · {}",
                changes.len()
            );
            for change in changes {
                let label = |definition: Option<&EventDefinition>| {
                    definition.map_or_else(
                        || "No definition".to_owned(),
                        |event| format!("{} ({:?})", event.name, event.event_type),
                    )
                };
                let _ = write!(
                    text,
                    "\nSlot {} · {} · {} → {}",
                    change.slot,
                    change.code_hex,
                    label(change.original_definition.as_ref()),
                    label(change.revised_definition.as_ref())
                );
            }
        } else {
            text.push_str("\nSlot interpretation comparison unavailable");
        }
        text
    }
}
