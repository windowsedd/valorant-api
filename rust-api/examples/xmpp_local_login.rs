//! XMPP login via the local, already-running Riot Client (reads its lockfile — Windows-only at
//! runtime). No env vars needed; VALORANT must already be logged in locally. Not run in CI.

use valorant_api::xmpp::auth::{LocalAuthSource, ValorantAuthOptions};
use valorant_api::xmpp::{ValorantEvent, ValorantXmppClient, ValorantXmppConfig};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = ValorantXmppClient::new(ValorantXmppConfig::default());
    let mut events = client.events();

    client
        .login(Some(ValorantAuthOptions::Local(
            LocalAuthSource::FromLockfile,
        )))
        .await?;

    while let Ok(event) = events.recv().await {
        match event {
            ValorantEvent::Ready => println!("connected"),
            ValorantEvent::Roster(friends) => println!("roster: {} friends", friends.len()),
            ValorantEvent::Error(e) => {
                eprintln!("error: {e}");
                break;
            }
            _ => {}
        }
    }
    Ok(())
}
