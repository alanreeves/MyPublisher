use serde::{Deserialize, Serialize};
use crate::Publication;

/// Semantic tag emitted with every executed command so the Interactive Tutorial Engine
/// can verify real user actions automatically.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActionTag {
    InsertTextBox,
    EditText,
    LinkTextBoxes,
    BreakTextLink,
    ApplyStyle,
    ApplyDropCap,
    ChangeWrapMode,
    InsertShape,
    StyleShape,
    InsertPicture,
    CropPicture,
    SwapPicture,
    InsertTable,
    EditTable,
    InsertWordArt,
    InsertBuildingBlock,
    InsertCalendar,
    TransformObject,
    AlignOrGroup,
    InsertPage,
    DeletePage,
    EditMasterPage,
    ApplyColorScheme,
    ApplyFontScheme,
    ChangePageSetup,
    UpdateBusinessInfo,
    ImportMailMergeData,
    InsertMergeField,
    ToggleMailMergePreview,
    ExecuteMailMerge,
    RunDesignChecker,
    RunSpellCheck,
    ExportPdf,
    ExportImage,
    ExportPackAndGo,
    SavePublication,
    LoadTemplate,
    Other(String),
}

#[derive(Debug, Clone)]
pub struct HistoryEntry {
    pub label: String,
    pub tag: ActionTag,
    pub coalesce_key: Option<String>,
    pub before: Publication,
    pub after: Publication,
}

/// Transactional Undo / Redo Command Stack with action coalescing and tutorial event log.
#[derive(Debug, Clone, Default)]
pub struct CommandStack {
    undo_stack: Vec<HistoryEntry>,
    redo_stack: Vec<HistoryEntry>,
    action_log: Vec<ActionTag>,
    max_depth: usize,
    dirty: bool,
}

impl CommandStack {
    pub fn new(max_depth: usize) -> Self {
        Self {
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            action_log: Vec::new(),
            max_depth: max_depth.max(10),
            dirty: false,
        }
    }

    /// Execute a mutation on `doc`, recording undo/redo state and emitting `tag`.
    pub fn commit<F>(
        &mut self,
        doc: &mut Publication,
        label: impl Into<String>,
        tag: ActionTag,
        coalesce_key: Option<&str>,
        mutate: F,
    ) where
        F: FnOnce(&mut Publication),
    {
        let before = doc.clone();
        mutate(doc);
        if *doc == before {
            // Still record action tag for non-mutating user verifications if needed
            return;
        }
        let after = doc.clone();
        self.redo_stack.clear();
        self.dirty = true;
        self.action_log.push(tag.clone());

        if let Some(key) = coalesce_key {
            if let Some(last) = self.undo_stack.last_mut() {
                if last.coalesce_key.as_deref() == Some(key) {
                    last.after = after;
                    last.label = label.into();
                    return;
                }
            }
        }

        self.undo_stack.push(HistoryEntry {
            label: label.into(),
            tag,
            coalesce_key: coalesce_key.map(|s| s.to_string()),
            before,
            after,
        });
        if self.undo_stack.len() > self.max_depth {
            self.undo_stack.remove(0);
        }
    }

    /// Record a non-document action (e.g. ExportPdf, RunDesignChecker, TogglePreview) for Tutorial tracking.
    pub fn record_event(&mut self, tag: ActionTag) {
        self.action_log.push(tag);
    }

    pub fn undo(&mut self, doc: &mut Publication) -> Option<String> {
        let entry = self.undo_stack.pop()?;
        *doc = entry.before.clone();
        let label = entry.label.clone();
        self.redo_stack.push(entry);
        self.dirty = true;
        Some(label)
    }

    pub fn redo(&mut self, doc: &mut Publication) -> Option<String> {
        let entry = self.redo_stack.pop()?;
        *doc = entry.after.clone();
        let label = entry.label.clone();
        self.undo_stack.push(entry);
        self.dirty = true;
        Some(label)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn undo_labels(&self) -> Vec<String> {
        self.undo_stack.iter().rev().map(|e| e.label.clone()).collect()
    }

    pub fn redo_labels(&self) -> Vec<String> {
        self.redo_stack.iter().rev().map(|e| e.label.clone()).collect()
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn mark_saved(&mut self) {
        self.dirty = false;
        self.action_log.push(ActionTag::SavePublication);
    }

    pub fn clear(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.dirty = false;
    }

    pub fn action_log(&self) -> &[ActionTag] {
        &self.action_log
    }

    pub fn clear_action_log(&mut self) {
        self.action_log.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PageSetup, Rect};

    #[test]
    fn undo_redo_and_coalescing_work() {
        let mut doc = Publication::new_blank("Test", PageSetup::letter());
        let mut stack = CommandStack::new(50);

        let id = {
            let mut created = None;
            stack.commit(&mut doc, "Insert Text Box", ActionTag::InsertTextBox, None, |d| {
                created = Some(d.add_text_box(0, Rect::from_inches(1.0, 1.0, 3.0, 2.0), "Hello"));
            });
            created.unwrap()
        };
        assert_eq!(doc.pages[0].objects.len(), 1);
        assert!(stack.can_undo());

        // Coalesced drag updates collapse into one undo step
        stack.commit(&mut doc, "Move", ActionTag::TransformObject, Some("drag-1"), |d| {
            d.find_object_mut(id).unwrap().1.bounds.x = crate::Emu::from_inches(1.5);
        });
        stack.commit(&mut doc, "Move", ActionTag::TransformObject, Some("drag-1"), |d| {
            d.find_object_mut(id).unwrap().1.bounds.x = crate::Emu::from_inches(2.0);
        });
        assert_eq!(stack.undo_labels().len(), 2);

        stack.undo(&mut doc);
        assert_eq!(doc.find_object(id).unwrap().1.bounds.x, crate::Emu::from_inches(1.0));
        stack.redo(&mut doc);
        assert_eq!(doc.find_object(id).unwrap().1.bounds.x, crate::Emu::from_inches(2.0));
    }

    #[test]
    fn link_and_break_text_boxes() {
        let mut doc = Publication::default();
        let a = doc.add_text_box(0, Rect::from_inches(0.5, 0.5, 3.0, 2.0), "Story part A");
        let b = doc.add_text_box(0, Rect::from_inches(4.0, 0.5, 3.0, 2.0), "Part B");
        assert!(doc.link_text_boxes(a, b));
        let sid = match &doc.find_object(a).unwrap().1.kind {
            crate::ObjectKind::TextBox(tb) => tb.story_id,
            _ => unreachable!(),
        };
        assert_eq!(doc.get_story(sid).unwrap().linked_frames, vec![a, b]);
        assert!(doc.get_story(sid).unwrap().plain_text().contains("Part B"));

        assert!(doc.break_forward_link(a));
        assert_eq!(doc.get_story(sid).unwrap().linked_frames, vec![a]);
    }
}
