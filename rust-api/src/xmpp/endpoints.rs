//! Port of `src/xmpp/helpers/endpoints.ts`. Comments on each region ("confident"/"unsure") are
//! preserved verbatim from the upstream TS source rather than independently "corrected" — the
//! original author explicitly flagged those as unverified.

/// `affinity`/`domain`/`lookup_name` for one XMPP chat region.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct XmppRegionObject {
    pub affinity: &'static str,
    pub domain: &'static str,
    pub lookup_name: &'static str,
}

pub struct XmppRegions;

impl XmppRegions {
    // confident - I'm 100% or almost 100% sure that I named this region correctly
    // unsure - I'd need someone with this xmpp region to tell me where exactly the
    //          server resides so that I can give a non-generic name
    pub const ASIA1: XmppRegionObject = XmppRegionObject {
        affinity: "jp1",
        domain: "jp1",
        lookup_name: "asia",
    }; // unsure
    pub const ASIA2: XmppRegionObject = XmppRegionObject {
        affinity: "as2",
        domain: "as2",
        lookup_name: "as2",
    }; // unsure
    pub const BRASIL: XmppRegionObject = XmppRegionObject {
        affinity: "br",
        domain: "br1",
        lookup_name: "br1",
    }; // confident
    pub const EUROPE1: XmppRegionObject = XmppRegionObject {
        affinity: "ru1",
        domain: "ru1",
        lookup_name: "eu",
    }; // unsure - possibly central eu
    pub const EUROPE2: XmppRegionObject = XmppRegionObject {
        affinity: "eu3",
        domain: "eu3",
        lookup_name: "eu3",
    }; // unsure
    pub const EUROPE_NORDIC_AND_EAST: XmppRegionObject = XmppRegionObject {
        affinity: "eun1",
        domain: "eu2",
        lookup_name: "eun1",
    }; // confident
    pub const EUROPE_WEST: XmppRegionObject = XmppRegionObject {
        affinity: "euw1",
        domain: "eu1",
        lookup_name: "euw1",
    }; // confident
    pub const JAPAN: XmppRegionObject = XmppRegionObject {
        affinity: "jp1",
        domain: "jp1",
        lookup_name: "jp1",
    }; // confident
    pub const LATIN_AMERICA_NORTH: XmppRegionObject = XmppRegionObject {
        affinity: "la1",
        domain: "la1",
        lookup_name: "la1",
    }; // confident
    pub const LATIN_AMERICA_SOUTH: XmppRegionObject = XmppRegionObject {
        affinity: "la2",
        domain: "la2",
        lookup_name: "la2",
    }; // confident
    pub const NORTH_AMERICA1: XmppRegionObject = XmppRegionObject {
        affinity: "na2",
        domain: "na1",
        lookup_name: "na1",
    }; // unsure
    pub const NORTH_AMERICA2: XmppRegionObject = XmppRegionObject {
        affinity: "la1",
        domain: "la1",
        lookup_name: "us",
    }; // unsure
    pub const NORTH_AMERICA3: XmppRegionObject = XmppRegionObject {
        affinity: "br",
        domain: "br1",
        lookup_name: "us-br1",
    }; // unsure
    pub const NORTH_AMERICA4: XmppRegionObject = XmppRegionObject {
        affinity: "la2",
        domain: "la2",
        lookup_name: "us-la2",
    }; // unsure
    pub const NORTH_AMERICA5: XmppRegionObject = XmppRegionObject {
        affinity: "us2",
        domain: "us2",
        lookup_name: "us2",
    }; // unsure
    pub const OCEANIA: XmppRegionObject = XmppRegionObject {
        affinity: "oc1",
        domain: "oc1",
        lookup_name: "oc1",
    }; // confident
    pub const PBE: XmppRegionObject = XmppRegionObject {
        affinity: "pbe1",
        domain: "pb1",
        lookup_name: "pbe1",
    }; // confident
    pub const RUSSIA: XmppRegionObject = XmppRegionObject {
        affinity: "ru1",
        domain: "ru1",
        lookup_name: "ru1",
    }; // confident
    pub const SOUTH_EAST_ASIA1: XmppRegionObject = XmppRegionObject {
        affinity: "sa1",
        domain: "sa1",
        lookup_name: "sea1",
    }; // unsure
    pub const SOUTH_EAST_ASIA2: XmppRegionObject = XmppRegionObject {
        affinity: "sa2",
        domain: "sa2",
        lookup_name: "sea2",
    }; // unsure
    pub const SOUTH_EAST_ASIA3: XmppRegionObject = XmppRegionObject {
        affinity: "sa3",
        domain: "sa3",
        lookup_name: "sea3",
    }; // unsure
    pub const SOUTH_EAST_ASIA4: XmppRegionObject = XmppRegionObject {
        affinity: "sa4",
        domain: "sa4",
        lookup_name: "sea4",
    }; // unsure
    pub const SOUTH_KOREA: XmppRegionObject = XmppRegionObject {
        affinity: "kr1",
        domain: "kr1",
        lookup_name: "kr1",
    }; // confident
    pub const TURKEY: XmppRegionObject = XmppRegionObject {
        affinity: "tr1",
        domain: "tr1",
        lookup_name: "tr1",
    }; // confident

    pub const ALL: &'static [XmppRegionObject] = &[
        Self::ASIA1,
        Self::ASIA2,
        Self::BRASIL,
        Self::EUROPE1,
        Self::EUROPE2,
        Self::EUROPE_NORDIC_AND_EAST,
        Self::EUROPE_WEST,
        Self::JAPAN,
        Self::LATIN_AMERICA_NORTH,
        Self::LATIN_AMERICA_SOUTH,
        Self::NORTH_AMERICA1,
        Self::NORTH_AMERICA2,
        Self::NORTH_AMERICA3,
        Self::NORTH_AMERICA4,
        Self::NORTH_AMERICA5,
        Self::OCEANIA,
        Self::PBE,
        Self::RUSSIA,
        Self::SOUTH_EAST_ASIA1,
        Self::SOUTH_EAST_ASIA2,
        Self::SOUTH_EAST_ASIA3,
        Self::SOUTH_EAST_ASIA4,
        Self::SOUTH_KOREA,
        Self::TURKEY,
    ];

    /// Finds the region whose `lookup_name` matches the `affinity` claim from a decoded PAS JWT.
    /// Port of the linear search in `ValorantAuth._initWithAccessToken` (valorant-auth.ts:79-85).
    pub fn find_by_lookup_name(name: &str) -> Option<XmppRegionObject> {
        Self::ALL.iter().copied().find(|r| r.lookup_name == name)
    }
}

pub struct Endpoints;

impl Endpoints {
    pub fn auth() -> &'static str {
        "https://auth.riotgames.com"
    }
    pub fn entitlements() -> &'static str {
        "https://entitlements.auth.riotgames.com/api/token/v1"
    }
    pub fn pas() -> &'static str {
        "https://riot-geo.pas.si.riotgames.com"
    }
    pub fn valorant_api() -> &'static str {
        "https://valorant-api.com"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_region_by_lookup_name() {
        assert_eq!(
            XmppRegions::find_by_lookup_name("euw1"),
            Some(XmppRegions::EUROPE_WEST)
        );
        assert_eq!(XmppRegions::find_by_lookup_name("does-not-exist"), None);
    }
}
