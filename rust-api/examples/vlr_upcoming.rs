//! No credentials needed — vlr.gg requires no Riot auth. Not run in CI (hits the live network).

use valorant_api::Vlr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let vlr = Vlr::new()?;
    let matches = vlr.get_upcoming_matches().await?;
    for m in matches.iter().take(10) {
        println!(
            "{} vs {} — {}",
            m.team_one_name, m.team_two_name, m.match_time
        );
    }
    Ok(())
}
