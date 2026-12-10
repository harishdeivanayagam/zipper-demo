use crate::components::action_button::ActionButtonProps;
use crate::repo::todo::Todo;
use zipper::core::*;
use zipper::view;

pub fn action_call(name: &str, args: serde_json::Value) -> String {
    serde_json::json!({ "name": name, "args": args }).to_string()
}

/// Shared column grid so the header and every row line up.
pub const ROW_GRID: &str = "display:grid;grid-template-columns:56px 1fr 96px 220px;gap:12px;align-items:center;";

#[allow(non_snake_case)]
#[zipper::component]
pub fn TodoHeader() -> View {
    view! {
        <div class="grid py-2 border-b border-slate-200 text-xs uppercase tracking-wide text-slate-400" style={ROW_GRID}>
            <span>"#"</span>
            <span>"Task"</span>
            <span>"Status"</span>
            <span class="text-right">"Actions"</span>
        </div>
    }
}

#[allow(non_snake_case)]
#[zipper::component]
pub fn TodoRow(todo: Todo) -> View {
    let title = todo.title.clone();
    let id_text = format!("#{}", todo.id);
    let toggle = action_call(
        "todos/toggle_todo",
        serde_json::json!([todo.id, !todo.done]),
    );
    let remove = action_call("todos/delete_todo", serde_json::json!([todo.id]));
    let status = if todo.done { "done" } else { "open" };
    let done = todo.done;

    view! {
        <div class="flex items-center py-2.5 border-b border-slate-100 last:border-0" style={ROW_GRID}>
            <span class="text-sm text-slate-400 font-mono">{id_text}</span>
            <span class="text-sm text-slate-800">{title}</span>
            <span>
                { zipper::ui::badge(&status, if done { "green" } else { "slate" }) }
            </span>
            <span class="flex items-center gap-2 justify-end">
                <ActionButton label="toggle" variant="outline" icon="check" data-zk-action={toggle} />
                { zipper::ui::alert_dialog(
                    view! { <ActionButton label="" variant="ghost" icon="trash" aria-label="Delete" /> },
                    "Delete todo",
                    "This will permanently delete this todo. This action cannot be undone.",
                    "Delete",
                    "Cancel",
                    Some(remove.clone()),
                ) }
            </span>
        </div>
    }
}
