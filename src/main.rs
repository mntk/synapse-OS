use synapse_os::{build_app, db::connect_and_migrate, AppState};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "synapse_os=info".into()),
        )
        .init();

    let db_url =
        std::env::var("SYNAPSE_DB").unwrap_or_else(|_| "sqlite://synapse-os.db?mode=rwc".into());
    let admin_token = std::env::var("SYNAPSE_ADMIN_TOKEN").unwrap_or_else(|_| {
        tracing::warn!("SYNAPSE_ADMIN_TOKEN not set; using development default (localhost only)");
        "synapse-dev-admin".into()
    });
    let addr = std::env::var("SYNAPSE_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".into());

    let pool = connect_and_migrate(&db_url).await?;
    let app = build_app(AppState { pool, admin_token });

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!(addr = %addr, "synapse-os control plane listening");
    axum::serve(listener, app).await?;
    Ok(())
}
