use leptos::prelude::*;
use mypub_check::{apply_quick_fix, run_design_checker, DesignIssue, QuickFix, SpellChecker, SpellingError};
use mypub_layout::{align_objects, group_objects, reorder_object, ungroup_object, AlignOp, SmartGuide, ZOrderOp};
use mypub_model::{
    ActionTag, BusinessInfoSet, Color, ColorScheme, CommandStack, DropCapSpec, Emu, FillStyle,
    FontScheme, ObjectId, ObjectKind, PageObject, PictureData, Publication, Rect, ShapeData,
    ShapeKind, StrokeStyle, TableData, WordArtData, WrapMode,
};
use mypub_templates::{
    built_in_color_schemes, create_from_template, insert_building_block, insert_calendar,
    BuildingBlockKind,
};
use mypub_tutorial::{all_tutorial_modules, build_lesson_starter, is_step_complete};
use crate::storage::{self, RecentEntry};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RibbonTab {
    Home,
    Insert,
    PageDesign,
    Mailings,
    Review,
    View,
    Help,
    // Dynamic Contextual Tabs
    CtxTextBox,
    CtxDrawing,
    CtxPicture,
    CtxTable,
    CtxMasterPage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackstageSection {
    Info,
    New,
    Open,
    Print,
    Export,
    Tutorial,
    Options,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskPane {
    None,
    FormatObject,
    DesignChecker,
    Spelling,
    GraphicsManager,
    MailMerge,
    FindReplace,
    BusinessInfo,
    Tutorial,
    Manual,
}

#[derive(Clone, Copy)]
pub struct AppState {
    pub doc: RwSignal<Publication>,
    pub stack: RwSignal<CommandStack>,
    pub active_page: RwSignal<usize>,
    pub selected_ids: RwSignal<Vec<ObjectId>>,
    pub active_tab: RwSignal<RibbonTab>,
    pub backstage_open: RwSignal<bool>,
    pub backstage_section: RwSignal<BackstageSection>,
    pub task_pane: RwSignal<TaskPane>,
    pub editing_text_id: RwSignal<Option<ObjectId>>,
    pub linking_from_id: RwSignal<Option<ObjectId>>,
    pub cursor_emu: RwSignal<(Emu, Emu)>,
    pub pan_x: RwSignal<f64>,
    pub pan_y: RwSignal<f64>,
    pub smart_guides: RwSignal<Vec<SmartGuide>>,
    pub marquee_rect: RwSignal<Option<Rect>>,
    pub toast: RwSignal<Option<String>>,
    pub clipboard: RwSignal<Vec<PageObject>>,
    pub format_painter_source: RwSignal<Option<PageObject>>,
    // Preflight & Proofing
    pub design_issues: RwSignal<Vec<DesignIssue>>,
    pub spelling_errors: RwSignal<Vec<SpellingError>>,
    pub custom_dict: RwSignal<Vec<String>>,
    // Recents
    pub recents: RwSignal<Vec<RecentEntry>>,
    // Interactive Tutorial & Reference Manual
    pub active_tutorial_id: RwSignal<Option<String>>,
    pub completed_tutorials: RwSignal<Vec<String>>,
    pub manual_query: RwSignal<String>,
    pub tell_me_query: RwSignal<String>,
    // Render revision counter for triggering canvas repaints
    pub render_rev: RwSignal<u64>,
}

impl AppState {
    pub fn new() -> Self {
        let initial_doc = storage::load_autosave().unwrap_or_else(|| {
            create_from_template(
                "newsletter",
                ColorScheme::office_teal(),
                FontScheme::default(),
                BusinessInfoSet::default(),
            )
        });
        Self {
            doc: RwSignal::new(initial_doc),
            stack: RwSignal::new(CommandStack::new(80)),
            active_page: RwSignal::new(0),
            selected_ids: RwSignal::new(Vec::new()),
            active_tab: RwSignal::new(RibbonTab::Home),
            backstage_open: RwSignal::new(false),
            backstage_section: RwSignal::new(BackstageSection::New),
            task_pane: RwSignal::new(TaskPane::Tutorial),
            editing_text_id: RwSignal::new(None),
            linking_from_id: RwSignal::new(None),
            cursor_emu: RwSignal::new((Emu::ZERO, Emu::ZERO)),
            pan_x: RwSignal::new(0.0),
            pan_y: RwSignal::new(0.0),
            smart_guides: RwSignal::new(Vec::new()),
            marquee_rect: RwSignal::new(None),
            toast: RwSignal::new(None),
            clipboard: RwSignal::new(Vec::new()),
            format_painter_source: RwSignal::new(None),
            design_issues: RwSignal::new(Vec::new()),
            spelling_errors: RwSignal::new(Vec::new()),
            custom_dict: RwSignal::new(storage::load_custom_dict()),
            recents: RwSignal::new(storage::load_recents()),
            active_tutorial_id: RwSignal::new(Some("mod-01-workspace".into())),
            completed_tutorials: RwSignal::new(storage::load_tutorial_progress()),
            manual_query: RwSignal::new(String::new()),
            tell_me_query: RwSignal::new(String::new()),
            render_rev: RwSignal::new(1),
        }
    }

    pub fn notify(&self, msg: impl Into<String>) {
        self.toast.set(Some(msg.into()));
    }

    pub fn bump_render(&self) {
        self.render_rev.update(|r| *r += 1);
    }

    /// Commits a document mutation with Undo/Redo support, autosave, and tutorial completion check.
    pub fn commit<F>(&self, label: &str, tag: ActionTag, coalesce: Option<&str>, f: F)
    where
        F: FnOnce(&mut Publication),
    {
        self.doc.update(|doc| {
            self.stack.update(|st| {
                st.commit(doc, label, tag, coalesce, f);
            });
            storage::save_autosave(doc);
        });
        self.bump_render();
        self.check_tutorial_progress();
    }

    pub fn record_event(&self, tag: ActionTag) {
        self.stack.update(|st| st.record_event(tag));
        self.check_tutorial_progress();
    }

    pub fn check_tutorial_progress(&self) {
        let Some(mod_id) = self.active_tutorial_id.get_untracked() else { return; };
        let mods = all_tutorial_modules();
        let Some(m) = mods.into_iter().find(|m| m.id == mod_id) else { return; };
        let doc = self.doc.get_untracked();
        let actions = self.stack.with_untracked(|s| s.action_log().to_vec());
        let all_done = m.steps.iter().all(|st| is_step_complete(&st.verifier, &doc, &actions));
        if all_done {
            self.completed_tutorials.update(|done| {
                if !done.contains(&mod_id) {
                    done.push(mod_id.clone());
                    storage::save_tutorial_progress(done);
                }
            });
        }
    }

    pub fn active_spotlight_id(&self) -> Option<String> {
        if self.task_pane.get() != TaskPane::Tutorial {
            return None;
        }
        let mod_id = self.active_tutorial_id.get()?;
        let mods = all_tutorial_modules();
        let m = mods.into_iter().find(|m| m.id == mod_id)?;
        let doc = self.doc.get();
        let actions = self.stack.with(|s| s.action_log().to_vec());
        m.steps
            .into_iter()
            .find(|st| !is_step_complete(&st.verifier, &doc, &actions))
            .and_then(|st| st.spotlight_id)
    }

    pub fn undo(&self) {
        let mut undone = None;
        self.doc.update(|doc| {
            self.stack.update(|st| { undone = st.undo(doc); });
            storage::save_autosave(doc);
        });
        if let Some(lbl) = undone {
            self.notify(format!("Undo: {lbl}"));
            self.bump_render();
        }
    }

    pub fn redo(&self) {
        let mut redone = None;
        self.doc.update(|doc| {
            self.stack.update(|st| { redone = st.redo(doc); });
            storage::save_autosave(doc);
        });
        if let Some(lbl) = redone {
            self.notify(format!("Redo: {lbl}"));
            self.bump_render();
        }
    }

    pub fn primary_selected_object(&self) -> Option<PageObject> {
        let sel = self.selected_ids.get();
        let first = *sel.first()?;
        let doc = self.doc.get();
        if doc.view.master_page_view {
            doc.masters.first()?.objects.iter().find(|o| o.id == first).cloned()
        } else {
            doc.find_object(first).map(|(_, o)| o.clone())
        }
    }

    pub fn select_objects(&self, ids: Vec<ObjectId>) {
        // Format Painter application if armed!
        if let Some(src) = self.format_painter_source.get_untracked() {
            if let Some(&target_id) = ids.first() {
                self.apply_format_painter(src, target_id);
                self.format_painter_source.set(None);
                self.notify("Applied Format Painter styling");
            }
        }
        self.selected_ids.set(ids.clone());
        // If current contextual tab no longer matches selection, gracefully return to Home
        let tab = self.active_tab.get_untracked();
        if ids.is_empty() && matches!(tab, RibbonTab::CtxTextBox | RibbonTab::CtxDrawing | RibbonTab::CtxPicture | RibbonTab::CtxTable) {
            self.active_tab.set(RibbonTab::Home);
        }
        self.bump_render();
    }

    fn apply_format_painter(&self, src: PageObject, target_id: ObjectId) {
        self.commit("Apply Format Painter", ActionTag::ApplyStyle, None, |doc| {
            if let Some((_, dst)) = doc.find_object_mut(target_id) {
                dst.opacity = src.opacity;
                dst.wrap = src.wrap.clone();
                match (&src.kind, &mut dst.kind) {
                    (ObjectKind::Shape(s), ObjectKind::Shape(d)) => {
                        d.fill = s.fill.clone();
                        d.stroke = s.stroke.clone();
                        d.effects = s.effects.clone();
                    }
                    (ObjectKind::TextBox(s), ObjectKind::TextBox(d)) => {
                        d.fill = s.fill.clone();
                        d.stroke = s.stroke.clone();
                        d.columns = s.columns;
                    }
                    (ObjectKind::Picture(s), ObjectKind::Picture(d)) => {
                        d.border = s.border.clone();
                        d.recolor = s.recolor.clone();
                        d.crop_shape = s.crop_shape.clone();
                    }
                    _ => {}
                }
            }
        });
    }

    // ===== INSERT OPERATIONS =====
    pub fn insert_text_box(&self) {
        let p_idx = self.active_page.get_untracked();
        let mut created = None;
        self.commit("Draw Text Box", ActionTag::InsertTextBox, None, |doc| {
            let offset = Emu::from_inches((doc.pages.get(p_idx).map(|p| p.objects.len()).unwrap_or(0) % 5) as f64 * 0.25);
            let r = Rect::new(
                Emu::from_inches(1.0) + offset,
                Emu::from_inches(1.2) + offset,
                Emu::from_inches(3.4),
                Emu::from_inches(1.4),
            );
            let id = doc.add_text_box(p_idx, r, "Double-click to edit this text box.");
            created = Some(id);
        });
        if let Some(id) = created {
            self.selected_ids.set(vec![id]);
            self.active_tab.set(RibbonTab::CtxTextBox);
        }
    }

    pub fn insert_shape(&self, kind: ShapeKind) {
        let p_idx = self.active_page.get_untracked();
        let mut created = None;
        self.commit(&format!("Insert {}", kind.label()), ActionTag::InsertShape, None, |doc| {
            let id = doc.alloc_object_id();
            let offset = Emu::from_inches((doc.pages.get(p_idx).map(|p| p.objects.len()).unwrap_or(0) % 5) as f64 * 0.22);
            let bounds = Rect::new(
                Emu::from_inches(1.5) + offset,
                Emu::from_inches(1.8) + offset,
                Emu::from_inches(2.2),
                Emu::from_inches(1.5),
            );
            let obj = PageObject::new(id, kind.label(), bounds, ObjectKind::Shape(ShapeData::new(kind)));
            if doc.view.master_page_view {
                if let Some(m) = doc.masters.first_mut() { m.objects.push(obj); }
            } else if let Some(page) = doc.pages.get_mut(p_idx) {
                page.objects.push(obj);
            }
            created = Some(id);
        });
        if let Some(id) = created {
            self.selected_ids.set(vec![id]);
            self.active_tab.set(RibbonTab::CtxDrawing);
        }
    }

    pub fn insert_picture_placeholder(&self) {
        let p_idx = self.active_page.get_untracked();
        let mut created = None;
        self.commit("Insert Picture Placeholder", ActionTag::InsertPicture, None, |doc| {
            let id = doc.alloc_object_id();
            let obj = PageObject::new(
                id,
                format!("Picture {}", id.0),
                Rect::from_inches(1.2, 1.5, 3.2, 2.2),
                ObjectKind::Picture(PictureData::default()),
            );
            if let Some(p) = doc.pages.get_mut(p_idx) { p.objects.push(obj); }
            created = Some(id);
        });
        if let Some(id) = created {
            self.selected_ids.set(vec![id]);
            self.active_tab.set(RibbonTab::CtxPicture);
        }
    }

    pub fn insert_picture_bytes(&self, name: String, mime: String, bytes: Vec<u8>) {
        let (w, h) = image::load_from_memory(&bytes)
            .map(|im| (im.width(), im.height()))
            .unwrap_or((800, 600));
        let p_idx = self.active_page.get_untracked();
        let sel = self.selected_ids.get_untracked();
        let mut created = None;
        self.commit("Insert Picture", ActionTag::InsertPicture, None, |doc| {
            let aid = doc.add_asset(name.clone(), mime, bytes, w, h);
            // If a Picture Placeholder is selected, fill it directly!
            if let Some(&sid) = sel.first() {
                if let Some((_, obj)) = doc.find_object_mut(sid) {
                    if let ObjectKind::Picture(ref mut pic) = obj.kind {
                        pic.asset_id = Some(aid);
                        created = Some(sid);
                        return;
                    }
                }
            }
            let ratio = w as f64 / h.max(1) as f64;
            let bw = 3.2;
            let bh = (bw / ratio).clamp(0.8, 5.0);
            let id = doc.alloc_object_id();
            let mut pic = PictureData::default();
            pic.asset_id = Some(aid);
            let obj = PageObject::new(id, name, Rect::from_inches(1.2, 1.4, bw, bh), ObjectKind::Picture(pic));
            if let Some(p) = doc.pages.get_mut(p_idx) { p.objects.push(obj); }
            created = Some(id);
        });
        if let Some(id) = created {
            self.selected_ids.set(vec![id]);
            self.active_tab.set(RibbonTab::CtxPicture);
            self.notify("Picture inserted");
        }
    }

    pub fn insert_table(&self, rows: usize, cols: usize) {
        let p_idx = self.active_page.get_untracked();
        let mut created = None;
        self.commit("Insert Table", ActionTag::InsertTable, None, |doc| {
            let id = doc.alloc_object_id();
            let bounds = Rect::from_inches(0.8, 2.0, 5.5, (rows as f64 * 0.42).clamp(1.2, 4.5));
            let tbl = TableData::new(rows, cols, bounds.width, bounds.height);
            let obj = PageObject::new(id, format!("Table {}×{}", rows, cols), bounds, ObjectKind::Table(tbl));
            if let Some(p) = doc.pages.get_mut(p_idx) { p.objects.push(obj); }
            created = Some(id);
        });
        if let Some(id) = created {
            self.selected_ids.set(vec![id]);
            self.active_tab.set(RibbonTab::CtxTable);
        }
    }

    pub fn insert_wordart(&self, text: &str, warp: mypub_model::WordArtWarp) {
        let p_idx = self.active_page.get_untracked();
        let mut created = None;
        self.commit("Insert WordArt", ActionTag::InsertWordArt, None, |doc| {
            let id = doc.alloc_object_id();
            let mut wa = WordArtData::default();
            wa.text = text.to_string();
            wa.warp = warp;
            let obj = PageObject::new(id, "WordArt", Rect::from_inches(1.0, 1.0, 5.5, 1.3), ObjectKind::WordArt(wa));
            if let Some(p) = doc.pages.get_mut(p_idx) { p.objects.push(obj); }
            created = Some(id);
        });
        if let Some(id) = created {
            self.selected_ids.set(vec![id]);
        }
    }

    pub fn insert_building_block_action(&self, kind: BuildingBlockKind) {
        let p_idx = self.active_page.get_untracked();
        let mut created = Vec::new();
        self.commit(kind.label(), ActionTag::InsertBuildingBlock, None, |doc| {
            created = insert_building_block(doc, p_idx, kind, (Emu::from_inches(0.8), Emu::from_inches(1.6)));
        });
        if !created.is_empty() {
            self.selected_ids.set(created);
            self.notify(format!("Inserted {}", kind.label()));
        }
    }

    pub fn insert_calendar_action(&self, year: i32, month: u32, monday_start: bool) {
        let p_idx = self.active_page.get_untracked();
        let mut created = None;
        self.commit("Insert Calendar", ActionTag::InsertCalendar, None, |doc| {
            created = Some(insert_calendar(doc, p_idx, year, month, monday_start, Rect::from_inches(0.75, 2.2, 6.8, 4.2)));
        });
        if let Some(id) = created {
            self.selected_ids.set(vec![id]);
            self.active_tab.set(RibbonTab::CtxTable);
            self.notify(format!("Inserted {} {} Calendar", mypub_templates::month_name(month), year));
        }
    }

    // ===== OBJECT TRANSFORMS & ARRANGE =====
    pub fn delete_selected(&self) {
        let ids = self.selected_ids.get_untracked();
        if ids.is_empty() { return; }
        let p_idx = self.active_page.get_untracked();
        self.commit("Delete Objects", ActionTag::TransformObject, None, |doc| {
            if doc.view.master_page_view {
                if let Some(m) = doc.masters.first_mut() {
                    m.objects.retain(|o| !ids.contains(&o.id));
                }
            } else if let Some(p) = doc.pages.get_mut(p_idx) {
                p.objects.retain(|o| !ids.contains(&o.id));
            }
        });
        self.selected_ids.set(Vec::new());
        self.editing_text_id.set(None);
    }

    pub fn copy_selected(&self) {
        let ids = self.selected_ids.get_untracked();
        let doc = self.doc.get_untracked();
        let copied: Vec<PageObject> = ids.iter().filter_map(|id| doc.find_object(*id).map(|(_, o)| o.clone())).collect();
        if !copied.is_empty() {
            self.clipboard.set(copied);
            self.notify("Copied to clipboard");
        }
    }

    pub fn paste_clipboard(&self) {
        let items = self.clipboard.get_untracked();
        if items.is_empty() { return; }
        let p_idx = self.active_page.get_untracked();
        let mut new_ids = Vec::new();
        self.commit("Paste Objects", ActionTag::TransformObject, None, |doc| {
            for mut obj in items {
                let fresh = doc.alloc_object_id();
                obj.id = fresh;
                obj.bounds.x += Emu::from_inches(0.25);
                obj.bounds.y += Emu::from_inches(0.25);
                if let ObjectKind::TextBox(ref mut tb) = obj.kind {
                    if let Some(src) = doc.get_story(tb.story_id).cloned() {
                        let nsid = doc.alloc_story_id();
                        let mut st = src;
                        st.id = nsid;
                        st.linked_frames = vec![fresh];
                        doc.stories.insert(nsid.0, st);
                        tb.story_id = nsid;
                    }
                }
                if let Some(p) = doc.pages.get_mut(p_idx) { p.objects.push(obj); }
                new_ids.push(fresh);
            }
        });
        self.selected_ids.set(new_ids);
    }

    pub fn duplicate_selected(&self) {
        self.copy_selected();
        self.paste_clipboard();
    }

    pub fn select_all_on_page(&self) {
        let p_idx = self.active_page.get_untracked();
        let ids = self.doc.with_untracked(|d| {
            d.pages.get(p_idx).map(|p| p.objects.iter().map(|o| o.id).collect()).unwrap_or_default()
        });
        self.selected_ids.set(ids);
        self.bump_render();
    }

    pub fn nudge_selected(&self, dx: Emu, dy: Emu) {
        let ids = self.selected_ids.get_untracked();
        if ids.is_empty() { return; }
        self.commit("Nudge Objects", ActionTag::TransformObject, Some("nudge"), |doc| {
            for id in &ids {
                if let Some((_, obj)) = doc.find_object_mut(*id) {
                    obj.bounds.x += dx;
                    obj.bounds.y += dy;
                }
            }
        });
    }

    pub fn align_selected(&self, op: AlignOp) {
        let ids = self.selected_ids.get_untracked();
        if ids.is_empty() { return; }
        let p_idx = self.active_page.get_untracked();
        self.commit("Align Objects", ActionTag::AlignOrGroup, None, |doc| {
            align_objects(doc, p_idx, &ids, op, ids.len() == 1);
        });
    }

    pub fn reorder_selected(&self, op: ZOrderOp) {
        let ids = self.selected_ids.get_untracked();
        let Some(&id) = ids.first() else { return; };
        let p_idx = self.active_page.get_untracked();
        self.commit("Arrange Z-Order", ActionTag::AlignOrGroup, None, |doc| {
            if let Some(p) = doc.pages.get_mut(p_idx) {
                reorder_object(p, id, op);
            }
        });
    }

    pub fn group_selected(&self) {
        let ids = self.selected_ids.get_untracked();
        if ids.len() < 2 {
            self.notify("Select 2 or more objects (Shift+Click) to Group");
            return;
        }
        let p_idx = self.active_page.get_untracked();
        let mut gid = None;
        self.commit("Group Objects", ActionTag::AlignOrGroup, None, |doc| {
            gid = group_objects(doc, p_idx, &ids);
        });
        if let Some(id) = gid {
            self.selected_ids.set(vec![id]);
            self.notify("Objects grouped");
        }
    }

    pub fn ungroup_selected(&self) {
        let ids = self.selected_ids.get_untracked();
        let Some(&id) = ids.first() else { return; };
        let p_idx = self.active_page.get_untracked();
        let mut children = Vec::new();
        self.commit("Ungroup Objects", ActionTag::AlignOrGroup, None, |doc| {
            children = ungroup_object(doc, p_idx, id);
        });
        if !children.is_empty() {
            self.selected_ids.set(children);
            self.notify("Group ungrouped");
        }
    }

    pub fn set_wrap_mode(&self, mode: WrapMode) {
        let ids = self.selected_ids.get_untracked();
        if ids.is_empty() { return; }
        self.commit("Change Text Wrapping", ActionTag::ChangeWrapMode, None, |doc| {
            for id in &ids {
                if let Some((_, obj)) = doc.find_object_mut(*id) {
                    obj.wrap.mode = mode;
                }
            }
        });
    }

    pub fn rotate_selected(&self, delta_deg: f64) {
        let ids = self.selected_ids.get_untracked();
        if ids.is_empty() { return; }
        self.commit("Rotate Object", ActionTag::TransformObject, None, |doc| {
            for id in &ids {
                if let Some((_, obj)) = doc.find_object_mut(*id) {
                    obj.rotation_deg = (obj.rotation_deg + delta_deg) % 360.0;
                }
            }
        });
    }

    pub fn flip_selected(&self, horizontal: bool) {
        let ids = self.selected_ids.get_untracked();
        if ids.is_empty() { return; }
        self.commit("Flip Object", ActionTag::TransformObject, None, |doc| {
            for id in &ids {
                if let Some((_, obj)) = doc.find_object_mut(*id) {
                    if horizontal { obj.flip_h = !obj.flip_h; } else { obj.flip_v = !obj.flip_v; }
                }
            }
        });
    }

    // ===== TYPOGRAPHY & STYLE MUTATIONS =====
    pub fn apply_text_style(&self, style_name: &str) {
        let ids = self.selected_ids.get_untracked();
        if ids.is_empty() { return; }
        let name = style_name.to_string();
        self.commit(&format!("Apply Style: {name}"), ActionTag::ApplyStyle, None, |doc| {
            for id in &ids {
                if let Some((_, obj)) = doc.find_object(*id) {
                    if let ObjectKind::TextBox(tb) = &obj.kind {
                        let sid = tb.story_id;
                        if let Some(st) = doc.get_story_mut(sid) {
                            for p in &mut st.paragraphs {
                                p.style_name = name.clone();
                                for r in &mut p.runs {
                                    r.font_size_pt = None;
                                    r.bold = None;
                                    r.color = None;
                                }
                            }
                        }
                    }
                }
            }
        });
    }

    pub fn toggle_drop_cap(&self) {
        let ids = self.selected_ids.get_untracked();
        let Some(&id) = ids.first() else { return; };
        self.commit("Toggle Drop Cap", ActionTag::ApplyDropCap, None, |doc| {
            if let Some((_, obj)) = doc.find_object(id) {
                if let ObjectKind::TextBox(tb) = &obj.kind {
                    let sid = tb.story_id;
                    if let Some(st) = doc.get_story_mut(sid) {
                        if let Some(p) = st.paragraphs.first_mut() {
                            if p.drop_cap.is_some() {
                                p.drop_cap = None;
                            } else {
                                p.drop_cap = Some(DropCapSpec::default());
                            }
                        }
                    }
                }
            }
        });
    }

    pub fn mutate_selected_story<F>(&self, label: &str, tag: ActionTag, f: F)
    where
        F: FnOnce(&mut mypub_model::Story),
    {
        let ids = self.selected_ids.get_untracked();
        let Some(&id) = ids.first() else { return; };
        self.commit(label, tag, None, |doc| {
            let sid = doc.find_object(id).and_then(|(_, o)| match &o.kind {
                ObjectKind::TextBox(tb) => Some(tb.story_id),
                _ => None,
            });
            if let Some(sid) = sid {
                if let Some(st) = doc.get_story_mut(sid) {
                    f(st);
                }
            }
        });
    }

    pub fn set_selected_fill(&self, color: Color) {
        let ids = self.selected_ids.get_untracked();
        if ids.is_empty() { return; }
        self.commit("Change Fill Color", ActionTag::StyleShape, None, |doc| {
            for id in &ids {
                if let Some((_, obj)) = doc.find_object_mut(*id) {
                    let fill = if color.is_none() { FillStyle::None } else { FillStyle::Solid(color.clone()) };
                    match &mut obj.kind {
                        ObjectKind::Shape(sd) => sd.fill = fill,
                        ObjectKind::TextBox(tb) => tb.fill = fill,
                        ObjectKind::WordArt(wa) => wa.fill = fill,
                        ObjectKind::Table(tbl) => {
                            for c in 0..tbl.cols {
                                tbl.cells[0][c].fill = fill.clone();
                            }
                        }
                        _ => {}
                    }
                }
            }
        });
    }

    pub fn set_selected_stroke(&self, color: Color, width_pt: Option<f32>) {
        let ids = self.selected_ids.get_untracked();
        if ids.is_empty() { return; }
        self.commit("Change Outline", ActionTag::StyleShape, None, |doc| {
            for id in &ids {
                if let Some((_, obj)) = doc.find_object_mut(*id) {
                    let apply = |st: &mut StrokeStyle| {
                        st.color = color.clone();
                        if let Some(w) = width_pt { st.width_pt = w; }
                        else if st.width_pt <= 0.0 { st.width_pt = 1.5; }
                    };
                    match &mut obj.kind {
                        ObjectKind::Shape(sd) => apply(&mut sd.stroke),
                        ObjectKind::TextBox(tb) => apply(&mut tb.stroke),
                        ObjectKind::Picture(pic) => apply(&mut pic.border),
                        ObjectKind::WordArt(wa) => apply(&mut wa.stroke),
                        _ => {}
                    }
                }
            }
        });
    }

    // ===== PAGES, SCHEMES & TEMPLATES =====
    pub fn insert_page(&self, duplicate: bool) {
        let p_idx = self.active_page.get_untracked();
        self.commit(if duplicate { "Duplicate Page" } else { "Insert Page" }, ActionTag::InsertPage, None, |doc| {
            let dup = if duplicate { Some(p_idx) } else { None };
            doc.insert_page(p_idx + 1, dup);
        });
        self.active_page.set(p_idx + 1);
        self.selected_ids.set(Vec::new());
    }

    pub fn delete_active_page(&self) {
        let p_idx = self.active_page.get_untracked();
        self.commit("Delete Page", ActionTag::DeletePage, None, |doc| {
            doc.delete_page(p_idx);
        });
        let len = self.doc.with_untracked(|d| d.pages.len());
        self.active_page.set(p_idx.min(len.saturating_sub(1)));
        self.selected_ids.set(Vec::new());
    }

    pub fn load_template(&self, template_id: &str, cs: ColorScheme, fs: FontScheme, biz: BusinessInfoSet) {
        let new_doc = create_from_template(template_id, cs, fs, biz);
        storage::save_autosave(&new_doc);
        storage::save_recent(&new_doc);
        self.recents.set(storage::load_recents());
        self.doc.set(new_doc);
        self.stack.update(|s| {
            s.clear();
            s.record_event(ActionTag::LoadTemplate);
        });
        self.active_page.set(0);
        self.selected_ids.set(Vec::new());
        self.backstage_open.set(false);
        self.bump_render();
        self.notify("Created new publication from template");
    }

    pub fn start_tutorial(&self, module_id: &str) {
        let starter = build_lesson_starter(module_id);
        storage::save_autosave(&starter);
        self.doc.set(starter);
        self.stack.update(|s| {
            s.clear();
            s.clear_action_log();
        });
        self.active_page.set(0);
        self.selected_ids.set(Vec::new());
        self.active_tutorial_id.set(Some(module_id.to_string()));
        self.task_pane.set(TaskPane::Tutorial);
        self.backstage_open.set(false);
        self.bump_render();
        self.notify("Loaded interactive tutorial starter project");
    }

    // ===== CHECKERS & EXPORT =====
    pub fn run_design_check(&self) {
        let issues = self.doc.with_untracked(run_design_checker);
        let count = issues.len();
        self.design_issues.set(issues);
        self.task_pane.set(TaskPane::DesignChecker);
        self.record_event(ActionTag::RunDesignChecker);
        self.notify(if count == 0 {
            "Design Checker: No issues found!".into()
        } else {
            format!("Design Checker found {count} item(s)")
        });
    }

    pub fn apply_design_fix(&self, fix: QuickFix) {
        self.commit("Design Checker Quick Fix", ActionTag::RunDesignChecker, None, |doc| {
            apply_quick_fix(doc, &fix);
        });
        self.run_design_check();
    }

    pub fn run_spell_check(&self) {
        let mut checker = SpellChecker::new();
        for w in self.custom_dict.get_untracked() {
            checker.add_word(&w);
        }
        let errs = self.doc.with_untracked(|d| checker.check_publication(d));
        let n = errs.len();
        self.spelling_errors.set(errs);
        self.task_pane.set(TaskPane::Spelling);
        self.record_event(ActionTag::RunSpellCheck);
        self.notify(if n == 0 { "Spell Check complete — no issues found!".into() } else { format!("Found {n} potential spelling item(s)") });
    }

    pub fn export_mypub_file(&self) {
        let doc = self.doc.get_untracked();
        match mypub_io::save_mypub(&doc) {
            Ok(bytes) => {
                let fname = format!("{}.mypub", sanitize_filename(&doc.title));
                storage::trigger_download(&fname, "application/zip", &bytes);
                storage::save_recent(&doc);
                self.recents.set(storage::load_recents());
                self.stack.update(|s| s.mark_saved());
                self.notify(format!("Saved {fname}"));
            }
            Err(e) => self.notify(format!("Save error: {e}")),
        }
    }

    pub fn export_pdf_file(&self) {
        let doc = self.doc.get_untracked();
        match mypub_io::export_pdf(&doc) {
            Ok(bytes) => {
                let fname = format!("{}_PrintReady.pdf", sanitize_filename(&doc.title));
                storage::trigger_download(&fname, "application/pdf", &bytes);
                self.record_event(ActionTag::ExportPdf);
                self.notify(format!("Exported {fname} ({} KB)", bytes.len() / 1024));
            }
            Err(e) => self.notify(format!("PDF export error: {e}")),
        }
    }

    pub fn export_png_file(&self, dpi: f64) {
        let doc = self.doc.get_untracked();
        let p_idx = self.active_page.get_untracked();
        match mypub_render::export_page_png(&doc, p_idx, dpi) {
            Ok(bytes) => {
                let fname = format!("{}_Page{}_{:.0}dpi.png", sanitize_filename(&doc.title), p_idx + 1, dpi);
                storage::trigger_download(&fname, "image/png", &bytes);
                self.record_event(ActionTag::ExportImage);
                self.notify(format!("Exported {fname}"));
            }
            Err(e) => self.notify(format!("PNG export error: {e}")),
        }
    }

    pub fn export_jpeg_file(&self, dpi: f64) {
        let doc = self.doc.get_untracked();
        let p_idx = self.active_page.get_untracked();
        match mypub_render::export_page_jpeg(&doc, p_idx, dpi, 92) {
            Ok(bytes) => {
                let fname = format!("{}_Page{}_{:.0}dpi.jpg", sanitize_filename(&doc.title), p_idx + 1, dpi);
                storage::trigger_download(&fname, "image/jpeg", &bytes);
                self.record_event(ActionTag::ExportImage);
                self.notify(format!("Exported {fname}"));
            }
            Err(e) => self.notify(format!("JPEG export error: {e}")),
        }
    }

    pub fn export_svg_file(&self) {
        let doc = self.doc.get_untracked();
        let p_idx = self.active_page.get_untracked();
        let svg = mypub_render::render_page_to_svg(&doc, p_idx, false);
        let fname = format!("{}_Page{}.svg", sanitize_filename(&doc.title), p_idx + 1);
        storage::trigger_download(&fname, "image/svg+xml", svg.as_bytes());
        self.record_event(ActionTag::ExportImage);
        self.notify(format!("Exported {fname}"));
    }

    pub fn export_pack_and_go_file(&self) {
        let doc = self.doc.get_untracked();
        match mypub_io::export_pack_and_go(&doc) {
            Ok(bytes) => {
                let fname = format!("{}_PackAndGo.zip", sanitize_filename(&doc.title));
                storage::trigger_download(&fname, "application/zip", &bytes);
                self.record_event(ActionTag::ExportPackAndGo);
                self.notify(format!("Exported Pack and Go bundle ({fname})"));
            }
            Err(e) => self.notify(format!("Pack and Go error: {e}")),
        }
    }

    pub fn export_manual_file(&self) {
        let html = mypub_tutorial::export_manual_html();
        storage::trigger_download("MyPublisher_User_Manual.html", "text/html;charset=utf-8", html.as_bytes());
        self.notify("Exported printable Reference Manual (MyPublisher_User_Manual.html)");
    }

    pub fn fit_whole_page(&self) {
        self.doc.update(|d| d.view.zoom = 0.72);
        self.pan_x.set(0.0);
        self.pan_y.set(0.0);
        self.bump_render();
    }

    pub fn toggle_f9_zoom(&self) {
        self.doc.update(|d| {
            d.view.zoom = if (d.view.zoom - 1.0).abs() < 0.05 { 0.72 } else { 1.0 };
        });
        self.bump_render();
    }
}

pub fn sanitize_filename(name: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    if s.is_empty() { "Publication".into() } else { s }
}

#[allow(dead_code)]
fn _keep() {
    let _ = built_in_color_schemes();
}
