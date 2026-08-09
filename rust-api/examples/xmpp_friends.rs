//! Requires env var VALORANT_SSID_COOKIE (a valid Riot `ssid` cookie value). Not run in CI.

use valorant_api::xmpp::auth::ValorantAuthOptions;
use valorant_api::xmpp::{ValorantEvent, ValorantXmppClient, ValorantXmppConfig};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ssid_cookie = std::env::var("VALORANT_SSID_COOKIE")?;

    let mut client = ValorantXmppClient::new(ValorantXmppConfig::default());
    let mut events = client.events();

    client
        .login(Some(ValorantAuthOptions::cookie(ssid_cookie)))
        .await?;

    while let Ok(event) = events.recv().await {
        match event {
            ValorantEvent::Ready => println!("connected"),
            ValorantEvent::Roster(friends) => println!("roster: {} friends", friends.len()),
            ValorantEvent::Presence(p) => println!("presence update: {p:?}"),
            ValorantEvent::Error(e) => {
                eprintln!("error: {e}");
                break;
            }
            _ => {}
        }
    }
    Ok(())
}
