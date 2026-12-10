use crate::components::action_button::ActionButtonProps;
use crate::components::todo_row::{TodoHeaderProps, TodoRowProps};
use crate::repo::todo::Todo;
use zipper::core::*;
use zipper::view;

#[page]
pub async fn page(_ctx: PageCtx) -> View {
    // normal Rust fetch: call the repo directly, no HTTP hop
    let todos: Vec<Todo> = crate::repo::todo::list().await.unwrap_or_default();

    // TanStack-Query-style keyed query (zipper::core::query): the client
    // runtime fetches /api/todos after hydration, caches by key and updates
    // the loading/data/error signals reactively. `.refetch()` invalidates.
    // (Declare query signals after awaits in async pages — they are
    // thread-local and must not be held across an await.)
    query!(todos_q, "/api/todos", Vec<Todo>);

    // Effect API (React useEffect equivalent): runs once after hydration —
    // fetches/actions belong here, not in the render path.
    use_effect(move || todos_q.refetch());

    view! {
        <div class="mx-auto max-w-2xl space-y-4 p-8">
            <h1 class="zk-page-title flex items-center gap-2 text-2xl font-bold text-slate-900">
                <zipper::ui::icons::md::MdCheck />
                "Todos"
            </h1>
            <div class="flex items-center gap-3 text-sm">
                <span data-testid="query-status" class="font-mono text-slate-500">
                    {move || { if todos_q_loading.get() { "query: loading…".to_string() } else if !todos_q_error.get().is_empty() { format!("query: error — {}", todos_q_error.get()) } else { "query: ok".to_string() } }}
                </span>
                <ActionButton data-testid="refetch" label="refetch" variant="outline" icon="refresh" on:click={move || todos_q.refetch()} />
            </div>
            { zipper::ui::card(view! {
                <TodoHeader />
                <For each={move || todos.clone()} key={|t: &Todo| t.id}>
                    {|t: &Todo| view! { <TodoRow todo={t.clone()} /> }}
                </For>
            }, "") }
            <a href="/" data-zk-link class="text-sm text-blue-600 underline">"← home"</a>
        </div>
    }
}
