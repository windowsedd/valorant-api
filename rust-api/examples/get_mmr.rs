//! Requires env vars: VALORANT_ACCESS_TOKEN, VALORANT_ENTITLEMENTS_TOKEN, VALORANT_PUUID,
//! VALORANT_REGION (one of na/latam/br/pbe/eu/kr/ap). Not run in CI.

use valorant_api::region::Region;
use valorant_api::rest::InitTokens;
use valorant_api::Api;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let access_token = std::env::var("VALORANT_ACCESS_TOKEN")?;
    let entitlements_token = std::env::var("VALORANT_ENTITLEMENTS_TOKEN")?;
    let puuid = std::env::var("VALORANT_PUUID")?;
    let region = Region::from_affinity(&std::env::var("VALORANT_REGION")?)?;

    let api = Api::new()?;
    api.init(InitTokens {
        access_token,
        entitlements_token,
        puuid: puuid.clone(),
        region,
    })
    .await?;

    let mmr = api.player().get_mmr(&puuid).await?;
    println!("{mmr:#?}");
    Ok(())
}
