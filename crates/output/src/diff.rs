//! Renders [`DiffResult`] as a `diff`-style human summary, JSON, or YAML.

use cloudctl_core::{OutputFormat, Renderer};
use cloudctl_errors::CloudctlResult;
use cloudctl_models::{ChangeKind, DiffResult};

use crate::format::{to_json, to_yaml};

/// Renders a [`DiffResult`].
#[derive(Debug, Default, Clone, Copy)]
pub struct DiffRenderer;

impl Renderer<DiffResult> for DiffRenderer {
    fn render(&self, format: OutputFormat, value: &DiffResult) -> CloudctlResult<String> {
        match format {
            OutputFormat::Json => to_json(value),
            OutputFormat::Yaml => to_yaml(value),
            OutputFormat::Human => Ok(render_human(value)),
        }
    }
}

fn render_human(diff: &DiffResult) -> String {
    let mut out = String::new();

    // Lead with the gaps: "no drift" over a partial scan is not the same
    // claim as "no drift", and the reader has to be able to tell.
    for kind in &diff.incomplete_kinds {
        out.push_str(&format!(
            "! {kind}: not fully readable — deletions were not checked for this kind\n"
        ));
    }
    if !diff.incomplete_kinds.is_empty() {
        out.push('\n');
    }

    if diff.is_empty() {
        out.push_str("No drift detected — snapshot matches current environment.");
        return out;
    }

    for entry in &diff.entries {
        out.push_str(&format!("{} {}\n", entry.kind, entry.resource_name));
        match entry.change {
            ChangeKind::Added => out.push_str("+ added\n"),
            ChangeKind::Removed => out.push_str("- removed\n"),
            ChangeKind::Modified => {
                for change in &entry.field_changes {
                    out.push_str(&format!("{} changed\n", change.field));
                    if let Some(old) = &change.old_value {
                        out.push_str(&format!("- {old}\n"));
                    }
                    if let Some(new) = &change.new_value {
                        out.push_str(&format!("+ {new}\n"));
                    }
                }
            }
        }
        out.push('\n');
    }

    let added = diff.count(ChangeKind::Added);
    let removed = diff.count(ChangeKind::Removed);
    let modified = diff.count(ChangeKind::Modified);
    out.push_str(&format!(
        "Summary: {added} added, {removed} removed, {modified} modified\n"
    ));

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use cloudctl_models::{FieldChange, ResourceDiff};

    #[test]
    fn empty_diff_reports_no_drift() {
        let renderer = DiffRenderer;
        let rendered = renderer
            .render(OutputFormat::Human, &DiffResult::default())
            .unwrap();
        assert!(rendered.contains("No drift detected"));
    }

    #[test]
    fn modified_entry_shows_old_and_new_values() {
        let diff = DiffResult {
            entries: vec![ResourceDiff {
                resource_id: "vm-1".into(),
                resource_name: "web-1".into(),
                kind: "virtual_machine".into(),
                change: ChangeKind::Modified,
                field_changes: vec![FieldChange {
                    field: "vm_size".into(),
                    old_value: Some("Standard_D4s_v5".into()),
                    new_value: Some("Standard_D8s_v5".into()),
                }],
            }],
            incomplete_kinds: Vec::new(),
        };
        let renderer = DiffRenderer;
        let rendered = renderer.render(OutputFormat::Human, &diff).unwrap();
        assert!(rendered.contains("- Standard_D4s_v5"));
        assert!(rendered.contains("+ Standard_D8s_v5"));
    }

    #[test]
    fn incomplete_kinds_are_surfaced_even_with_no_drift() {
        let diff = DiffResult {
            entries: Vec::new(),
            incomplete_kinds: vec!["managed_identity".to_string()],
        };
        let renderer = DiffRenderer;
        let rendered = renderer.render(OutputFormat::Human, &diff).unwrap();
        assert!(rendered.contains("managed_identity"));
        assert!(rendered.contains("not fully readable"));
        assert!(rendered.contains("No drift detected"));
    }
}
