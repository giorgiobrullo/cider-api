//! Ask the user for an API token and print it.
//!
//! `cargo run --example request_token -- "My App"`

use cider_api::{v2::Scope, CiderClient};

#[tokio::main]
async fn main() -> Result<(), cider_api::CiderError> {
    let app = std::env::args().nth(1).unwrap_or("cider-api".into());
    eprintln!("Approve the request in Cider within 30 seconds…");
    let scopes = [
        Scope::Playback,
        Scope::Queue,
        Scope::Library,
        Scope::Audio,
        Scope::Lyrics,
        Scope::Config,
        Scope::Account,
    ];
    let grant = CiderClient::new().v2().request_auth(&app, &scopes).await?;
    eprintln!("Granted: {:?}", grant.scopes);
    println!("{}", grant.token);
    Ok(())
}
