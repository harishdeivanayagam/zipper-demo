# zipper-demo

Example application for the [zipper](https://github.com/harishdeivanayagam/zipper)
web framework — todos, counter (global stores), dashboard (DataGrid + charts),
playground, file-based pages/API/actions, and [lumnia](https://github.com/harishdeivanayagam/lumnia)
migrations.

## Run

```sh
cargo install lumnia        # once — migration CLI
lumnia migrate --up         # create + apply SQLite schema
cargo run                   # serves http://0.0.0.0:3000
```

## Layout

- `src/pages/` — file-based page routing (`router.rs` + `layout.rs`), dynamic segments (`todos/[id]`)
- `src/pages/*/actions.rs` — server actions → `/__actions/<name>`
- `src/api/` — file-based API routing → `/api/*`
- `src/components/` — `#[component]` functions
- `src/store/` — `#[writable]` global stores
- `src/repo/` — queries and models
- `schema.lumnia` + `migrations/` — lumnia schema and migrations

## License

MIT.
