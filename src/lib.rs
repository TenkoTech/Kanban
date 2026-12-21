//! Arrange the board and library, set column defaults and choose a board template.
use tenko_workspace_sdk::{export_workspace, EditorView, Kind, Part, Slot};

/// Reorder these parts to change the starting layout of new files. Existing
/// documents and canonical storage are independent of this preference.
fn new_document(choice: &str) -> &'static [&'static str] {
    match choice {
        "review" => &["backlog", "ready", "in-progress", "review", "done"],
        "personal" => &["ideas", "backlog", "next", "in-progress", "waiting", "done"],
        "flow" => &["backlog", "in-progress", "blocked", "done"],
        _ => &[],
    }
}

/// Customize what this editor offers. No document values are available here.
fn editor_tools(setting: tenko_workspace_sdk::EditorSetting<'_>) -> Vec<tenko_workspace_sdk::EditorTool> {
    // Resized and collapsed columns keep their own widths.
    match setting {
        tenko_workspace_sdk::EditorSetting::ColumnWidth(px) =>
            vec![tenko_workspace_sdk::EditorTool::ColumnWidth(px.clamp(160, 640))],
        _ => vec![],
    }
}

/// Additional view preferences are independent of the existing editor defaults.
fn editor_plan(setting: tenko_workspace_sdk::EditorSetting<'_>) -> Vec<tenko_workspace_sdk::EditorTool> {
    match setting {
        tenko_workspace_sdk::EditorSetting::CardLimit(n) =>
            vec![tenko_workspace_sdk::EditorTool::CardLimit(n.min(99))],
        other => editor_tools(other),
    }
}

// Tenko's own Kanban board and its library, arranged by the `editor-view`
// setting (editors `board` and `library`). Tenko sends only that choice,
// draws every column, lane and card and runs every command.
// - board tools: the corner controls after the Tree toggle, in order:
//   `expand` (all lanes, on boards with lanes), `add` and `filters` (both
//   required). Left out, `expand` is not shown. The Kanban, Tree and
//   Timeline toggles stay Tenko's.
// - board columns: each card's details, in order: `priority`,
//   `description`, `due`, `tags` and `color`. Priority first is the badge
//   above the title. Anywhere else it is a pill there, and left out it
//   still ends the pills. The `color` caption labels its pill.
// - board parts: `cards`, whose `collapse` and `details` buttons (both
//   required) follow the declared order. Its groups are the Tree view's
//   Root by choices in order: `column`, `swimlane` and `priority`. The
//   first is where a tree opens. No group keeps Tenko's three. `compact`
//   draws every card compact, an Urgent one too.
// - library tools: Create and Open as `create` and `open` (both required).
// - library parts: `heading` (the title and subtitle), then `favorites` and
//   `recent` (required) in order. Columns: type, size or modified after Name.
// Tenko keeps its own editor for a table it cannot read. Keep `standard`
// first: it reproduces Tenko's layout.
const STANDARD: EditorView = EditorView {
    compact: false,
    tools: &[Slot("expand", "", ""), Slot("add", "", ""), Slot("filters", "", "")],
    columns: &[("priority", "Priority"), ("description", "Description"), ("due", "Due"), ("tags", "Tags"), ("color", "Color")],
    parts: &[Part {
        groups: &["column", "swimlane", "priority"],
        tools: &[Slot("collapse", "", ""), Slot("details", "", "")],
        ..Part::of("cards", Kind::Records)
    }],
};

// Review: compact cards with the due date first, then priority and tags,
// Open with an info glyph on each card's details button, Add and Filters
// before Expand, and trees rooted by priority, then by column.
const REVIEW: EditorView = EditorView {
    compact: true,
    tools: &[Slot("add", "", ""), Slot("filters", "", ""), Slot("expand", "", "")],
    columns: &[("due", "Due"), ("priority", "Priority"), ("tags", "Tags")],
    parts: &[Part {
        groups: &["priority", "column"],
        tools: &[Slot("details", "Open", "info"), Slot("collapse", "", "")],
        ..Part::of("cards", Kind::Records)
    }],
};

// The Kanban library, the same for every choice: Tenko's actions in its
// order, the heading, Favorites then Recent, and Type, Size and Modified.
const LIBRARY: EditorView = EditorView {
    compact: false,
    tools: &[Slot("create", "", ""), Slot("open", "", "")],
    columns: &[("type", "Type"), ("size", "Size"), ("modified", "Modified")],
    parts: &[
        Part::of("heading", Kind::Summary),
        Part::of("favorites", Kind::Records),
        Part::of("recent", Kind::Records),
    ],
};

/// The board's and library's arrangement for one `editor-view` choice. An
/// unknown choice keeps Tenko's layout, and an editor this package does not
/// arrange gets none.
fn editor_view(editor: &str, choice: &str) -> Option<&'static EditorView> {
    match (editor, choice) {
        ("board", "review") => Some(&REVIEW),
        ("board", _) => Some(&STANDARD),
        ("library", _) => Some(&LIBRARY),
        _ => None,
    }
}

export_workspace!(view = editor_view, document = new_document, editor = editor_plan);
