mod components;
mod db;
mod repo;
mod store;

include!(concat!(env!("OUT_DIR"), "/zipper_routes.rs"));

/// Builds the full app (db init + page routes + actions + api routes).
/// Shared by `main` and the e2e test suite.
async fn app() -> anyhow::Result<axum::Router> {
    db::init().await?;
    Ok(zipper::server::router(build_routes(), build_actions()).merge(build_api()))
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let app = app().await?;

    let addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:3000".to_string());
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    println!("listening on http://{addr}");
    axum::serve(listener, app).await?;
    Ok(())
}

#[cfg(test)]
mod e2e;
#[allow(unused)]
const PROBE1: () = { let _f = zipper::ui::tags::Alert; () };
#[allow(unused)]
const PROBE2: () = { let _f = zipper::ui::Alert; () };
