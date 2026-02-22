use dotenvy::dotenv;
use std::env;
use tidalrs::{AudioQuality, TidalClient};

#[tokio::main]

async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv().ok();

    let client_id = env::var("CLIENT_ID").expect("TIDAL_CLIENT_ID must be set");
    let client_secret = env::var("CLIENT_SECRET").expect("TIDAL CLIENT SECRET must be set");

    let client = TidalClient::new(client_id.to_string());

    // Authenticate using device flow
    let device_auth = client.device_authorization().await?;
    println!("Visit: {}", device_auth.url);
    println!("Enter code: {}", device_auth.user_code);

    // After user authorizes, complete the flow
    let _authz_token = client
        .authorize(&device_auth.device_code, &client_secret)
        .await?;

    // Now you can use the authenticated client
    let track = client.track(123456789).await?;
    println!("Track: {} by {}", track.title, track.artists[0].name);

    // Play the track
    let track_stream = client
        .track_stream(123456789, AudioQuality::Lossless)
        .await?;
    let _music_bytes_stream = track_stream.stream().await?;

    Ok(())
}
