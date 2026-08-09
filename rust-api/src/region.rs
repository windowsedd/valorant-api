//! Port of `src/core/Region.ts`. TS's `types/api.ts` `region` union omits `"pbe"` even though
//! `Region.ts`'s `Default` map defines it — that's a pre-existing TS inconsistency. This enum
//! includes `Pbe`, which is a conscious fix rather than a gap.

use crate::error::ValError;
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Region {
    #[serde(rename = "na")]
    NorthAmerica,
    #[serde(rename = "latam")]
    LatinAmerica,
    #[serde(rename = "br")]
    Brazil,
    #[serde(rename = "pbe")]
    PublicBetaEnvironment,
    #[serde(rename = "eu")]
    Europe,
    #[serde(rename = "kr")]
    Korea,
    #[serde(rename = "ap")]
    AsiaPacific,
}

impl Region {
    /// Affinity id used in URLs, e.g. "na", "latam", "pbe".
    pub fn as_str(self) -> &'static str {
        match self {
            Region::NorthAmerica => "na",
            Region::LatinAmerica => "latam",
            Region::Brazil => "br",
            Region::PublicBetaEnvironment => "pbe",
            Region::Europe => "eu",
            Region::Korea => "kr",
            Region::AsiaPacific => "ap",
        }
    }

    /// Parses an affinity id (as returned by `riot-geo.pas.si.riotgames.com`) into a `Region`.
    /// Port of `Region.ts::fromID`.
    pub fn from_affinity(id: &str) -> Result<Self, ValError> {
        match id {
            "na" => Ok(Region::NorthAmerica),
            "latam" => Ok(Region::LatinAmerica),
            "br" => Ok(Region::Brazil),
            "pbe" => Ok(Region::PublicBetaEnvironment),
            "eu" => Ok(Region::Europe),
            "kr" => Ok(Region::Korea),
            "ap" => Ok(Region::AsiaPacific),
            other => Err(ValError::ResourceNotFound(other.to_string())),
        }
    }
}

impl fmt::Display for Region {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_all_variants() {
        let all = [
            Region::NorthAmerica,
            Region::LatinAmerica,
            Region::Brazil,
            Region::PublicBetaEnvironment,
            Region::Europe,
            Region::Korea,
            Region::AsiaPacific,
        ];
        for region in all {
            let s = region.as_str();
            assert_eq!(Region::from_affinity(s).unwrap(), region);
        }
    }

    #[test]
    fn rejects_unknown_affinity() {
        assert!(Region::from_affinity("mars").is_err());
    }
}
