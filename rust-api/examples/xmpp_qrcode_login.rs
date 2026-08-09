//! QR-code XMPP login flow, rendered as a scannable QR code in the terminal (via the `qrcode`
//! crate). No env vars needed — scan it with the Riot Mobile app. Not run in CI (interactive:
//! waits for a real phone scan).
//!
//! Riot invalidates an unscanned QR session under a minute after creation, so
//! `ValorantAuthOptions::qr` auto-refreshes the session (and calls this callback again with a new
//! URL) roughly every 50s if you haven't scanned yet — just re-scan whichever QR is current.

use qrcode::render::unicode;
use qrcode::QrCode;
use std::collections::HashMap;
use std::time::Duration;
use valorant_api::xmpp::auth::ValorantAuthOptions;
use valorant_api::xmpp::{
    Friend, PresenceOutput, ValorantEvent, ValorantXmppClient, ValorantXmppConfig,
};
use valorant_api::ValError;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = ValorantXmppClient::new(ValorantXmppConfig::default());
    let mut events = client.events();

    let options = ValorantAuthOptions::qr(
        Some("US".to_string()),
        Duration::from_secs(2),
        |url| async move {
            let code = QrCode::new(url.as_bytes()).map_err(|e| ValError::Other(e.to_string()))?;
            let image = code
                .render::<unicode::Dense1x2>()
                .dark_color(unicode::Dense1x2::Light)
                .light_color(unicode::Dense1x2::Dark)
                .build();
            println!("Scan with the Riot Mobile app (refreshes automatically if it expires):\n{image}\n{url}");
            Ok(())
        },
    );

    client.login(Some(options)).await?;

    let mut friends: Vec<Friend> = Vec::new();
    let mut presence_by_puuid: HashMap<String, PresenceOutput> = HashMap::new();

    while let Ok(event) = events.recv().await {
        match event {
            ValorantEvent::Ready => {
                let account = client.account().await;
                let tokens = client.token_storage().await;
                println!(
                    "logged in as {}#{}",
                    account.name.as_deref().unwrap_or("?"),
                    account.tagline.as_deref().unwrap_or("?")
                );
                println!("puuid: {}", tokens.puuid.as_deref().unwrap_or("?"));
                println!("region: {:?}", tokens.region);
                println!(
                    "access token: {}",
                    tokens.access_token.as_deref().unwrap_or("?")
                );
            }
            ValorantEvent::Roster(new_friends) => {
                friends = new_friends;
                print_roster(&friends, &presence_by_puuid);
            }
            // The roster doesn't carry live online/offline status — that arrives separately as
            // per-friend `presence` stanzas, keyed by the sender JID's local part (the friend's
            // puuid). Merge each update in and reprint.
            ValorantEvent::Presence(presence) => {
                if let Some(puuid) = presence.sender.as_ref().and_then(|jid| jid.local.clone()) {
                    presence_by_puuid.insert(puuid, presence);
                }
                print_roster(&friends, &presence_by_puuid);
            }
            ValorantEvent::Error(e) => {
                eprintln!("error: {e}");
                break;
            }
            _ => {}
        }
    }
    Ok(())
}

fn print_roster(friends: &[Friend], presence_by_puuid: &HashMap<String, PresenceOutput>) {
    println!("--- roster ({} friends) ---", friends.len());
    for friend in friends {
        let display_name = match (&friend.name, &friend.tagline) {
            (Some(name), Some(tagline)) => format!("{name}#{tagline}"),
            (Some(name), None) => name.clone(),
            _ => friend
                .preferred_name
                .clone()
                .unwrap_or_else(|| "?".to_string()),
        };

        let state = friend
            .puuid
            .as_ref()
            .and_then(|puuid| presence_by_puuid.get(puuid))
            .map(|p| {
                if p.presence_type.as_deref() == Some("unavailable") {
                    "offline".to_string()
                } else {
                    p.status.clone().unwrap_or_else(|| "online".to_string())
                }
            })
            .unwrap_or_else(|| "unknown".to_string());

        let note = friend.note.as_deref().unwrap_or("");
        let note_suffix = if note.is_empty() {
            String::new()
        } else {
            format!("  note: {note}")
        };

        println!("  {display_name:<30} [{state}]{note_suffix}");
    }
}
