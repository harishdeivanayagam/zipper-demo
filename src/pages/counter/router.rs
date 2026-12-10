use crate::components::action_button::ActionButtonProps;
use crate::store;
use zipper::core::*;
use zipper::view;

#[page]
pub fn page(ctx: PageCtx) -> View {
    // zustand-like global stores, shared across the client app
    let count = store::count();
    let note = store::note();
    let _router = ctx.router();

    view! {
        <div class="mx-auto max-w-xl space-y-8 p-8">
            <h1 class="text-2xl font-bold text-slate-900">"Counter"</h1>

            <div class="flex items-center gap-4">
                <ActionButton label="+1" variant="default" icon="" on:click={move |_| count.update(|c| *c += 1)} />
                <span class="min-w-16 text-center font-mono text-3xl text-slate-900">{move || count.get()}</span>
                <ActionButton label="x2" variant="outline" icon="" on:click={move |_| count.update(|c| *c *= 2)} />
                <ActionButton label="reset" variant="ghost" icon="" on:click={move |_| count.set(0)} />
            </div>

            <div class="space-y-2">
                <label class="text-sm font-medium text-slate-700">"Two-way binding"</label>
                <input bind:value=note class="w-full rounded-md border border-slate-300 bg-white px-3 py-2 text-sm focus:border-slate-500 focus:outline-none" />
                <p class="text-sm text-slate-600">"You typed: " {move || note.get()}</p>
            </div>

            <div class="flex items-center gap-4">
                <a href="/about" data-zk-link class="text-sm text-blue-600 underline">"router.push → /about"</a>
                <ActionButton label="router.back()" variant="outline" icon="" on:click={move || _router.back()} />
            </div>
        </div>
    }
}
