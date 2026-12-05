use super::{
    RawIsduReview, RawIsduSnapshot, ReadbackByteChange,
    comparison::{ContextIssue, match_context},
    process_readback_comparison::compare_bytes,
};
use anyhow::Result;
use serde::Serialize;
use std::fmt::Write;

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum RecordedContext {
    Matches,
    Differs,
    Unavailable,
}

#[derive(Serialize)]
pub struct RawIsduComparison<'a> {
    pub left: RawIsduReview<'a>,
    pub right: RawIsduReview<'a>,
    address_matches: bool,
    comparison_issue: Option<&'static str>,
    recorded_context: RecordedContext,
    context_issue: Option<&'static str>,
    same_wire_bytes: Option<bool>,
    byte_changes: Option<Vec<ReadbackByteChange>>,
}

pub fn compare_raw_isdu_snapshots<'a>(
    left: &'a RawIsduSnapshot,
    right: &'a RawIsduSnapshot,
) -> Result<RawIsduComparison<'a>> {
    let left_payload = left.checked_payload()?;
    let right_payload = right.checked_payload()?;
    let (a, b) = (&left.read, &right.read);
    let address_matches = (a.index, a.subindex) == (b.index, b.subindex);
    let pair = left_payload
        .as_deref()
        .zip(right_payload.as_deref())
        .filter(|_| address_matches);
    let comparison_issue = if !address_matches {
        Some("Saved ISDU addresses differ")
    } else if pair.is_none() {
        Some("One or both saved replies are unavailable")
    } else {
        None
    };
    let context = match_context(a, b).and_then(|()| {
        if left.profile.connection.gateway.ifm_model().is_none() {
            return Ok(());
        }
        let origins = left
            .profile
            .connection
            .origin()
            .ok()
            .zip(right.profile.connection.origin().ok());
        match origins {
            Some((left, right)) if left == right => Ok(()),
            Some(_) => Err(ContextIssue::Different("Saved gateway endpoints differ")),
            None => Err(ContextIssue::Unavailable(
                "Saved gateway endpoint is unavailable",
            )),
        }
    });
    let recorded_context = match &context {
        Ok(()) => RecordedContext::Matches,
        Err(ContextIssue::Different(_)) => RecordedContext::Differs,
        Err(ContextIssue::Unavailable(_)) => RecordedContext::Unavailable,
    };
    Ok(RawIsduComparison {
        left: left.review_payload(left_payload.as_deref()),
        right: right.review_payload(right_payload.as_deref()),
        address_matches,
        comparison_issue,
        recorded_context,
        context_issue: context.err().map(ContextIssue::message),
        same_wire_bytes: pair.map(|(left, right)| left == right),
        byte_changes: pair.map(|(left, right)| compare_bytes(left, right)),
    })
}

impl RawIsduComparison<'_> {
    pub fn ok(&self) -> bool {
        self.same_wire_bytes.is_some()
    }

    pub fn summary_text(&self) -> String {
        let (left, right) = (self.left.read, self.right.read);
        let mut text = format!(
            "Saved raw ISDU comparison · left → right\nAddress · {}:{} → {}:{}",
            left.index, left.subindex, right.index, right.subindex,
        );
        if let Some(issue) = self.comparison_issue {
            let _ = write!(text, "\nWire comparison unavailable · {issue}");
        } else if let Some(changes) = &self.byte_changes {
            if changes.is_empty() {
                text.push_str("\nRecorded wire bytes match");
            } else {
                let _ = write!(text, "\nChanged byte positions · {}", changes.len());
            }
        }
        let context = match self.recorded_context {
            RecordedContext::Matches => "matches",
            RecordedContext::Differs => "differs",
            RecordedContext::Unavailable => "unavailable",
        };
        let _ = write!(text, "\nRecorded connection context · {context}");
        if let Some(issue) = self.context_issue {
            let _ = write!(text, "\n{issue}");
        }
        text
    }

    pub fn byte_changes_text(&self) -> Option<String> {
        let changes = self
            .byte_changes
            .as_ref()
            .filter(|changes| !changes.is_empty())?;
        Some(
            changes
                .iter()
                .map(ReadbackByteChange::text)
                .collect::<Vec<_>>()
                .join("\n"),
        )
    }
}
