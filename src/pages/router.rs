use crate::components::action_button::ActionButtonProps;
use crate::components::todo_row::{TodoHeaderProps, TodoRowProps};
use crate::repo::todo::Todo;
use zipper::core::*;
use zipper::view;

#[page]
pub async fn page(_ctx: PageCtx) -> View {
    // normal Rust fetch: call the repo directly, no HTTP hop
    let todos: Vec<Todo> = crate::repo::todo::list().await.unwrap_or_default();
    let done_count = todos.iter().filter(|t| t.done).count();

    view! {
        <div class="mx-auto max-w-2xl p-8">
            <div class="flex items-baseline justify-between mb-6">
                <h1 class="text-2xl font-bold text-slate-900">"Todos"</h1>
                <span class="text-sm text-slate-500">{format!("{} of {} done", done_count, todos.len())}</span>
            </div>

            <form data-zk-action-form="add_todo" data-zk-disable-empty-submit class="mb-8 flex gap-2">
                { zipper::ui::input("title", "What needs doing?", "flex-1") }
                <ActionButton type="submit" label="Add" variant="default" icon="plus" />
            </form>

            { zipper::ui::card(view! {
                <TodoHeader />
                <For each={move || todos.clone()} key={|t: &Todo| t.id}>
                    {|t: &Todo| view! { <TodoRow todo={t.clone()} /> }}
                </For>
            }, "") }

            <div class="mt-6 text-right">
                <ActionButton label="Clear all (server action)" variant="outline" icon="trash" on:click={move || clear_todos()} />
            </div>
        </div>
    }
}
