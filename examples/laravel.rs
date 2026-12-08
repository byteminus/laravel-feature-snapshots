use laravel::feature::{self, flag};
use laravel_feature_snapshots::Snapshot;

#[flag]
fn new_checkout() -> bool {
    false
}

#[flag]
fn banner_variant() -> Option<String> {
    Some("standard".to_owned())
}

// Call inside an application context, such as a Laravel handler or command.
pub async fn capture() -> Result<Snapshot, Box<dyn std::error::Error>> {
    let mut snapshot = Snapshot::new();
    snapshot.record_flag(
        new_checkout,
        feature::value(new_checkout)
            .await
            .map_err(|error| error.to_string())?,
    )?;
    snapshot.record_flag(
        banner_variant,
        feature::value(banner_variant)
            .await
            .map_err(|error| error.to_string())?,
    )?;
    Ok(snapshot)
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = laravel::Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .create();
    let snapshot = app.scope(capture).await?;
    println!("{}", serde_json::to_string_pretty(&snapshot)?);
    Ok(())
}
