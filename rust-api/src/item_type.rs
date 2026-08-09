//! Port of `src/types/ItemType.ts`.

/// Well-known Riot store/inventory item-type UUIDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemType {
    // Content types
    Agents,
    Contracts,
    Contract,
    Sprays,
    SprayLevel,
    GunBuddies,
    Cards,
    Skins,
    SkinVariants,
    Titles,
    Flex,
    Mission,
    Equippable,
    EquippableSkin,
    EquippableCharm,
    EquippableAttachment,

    // Currencies
    AresPoint,
    UpgradeToken,
    RecruitmentToken,
    JuiceEnergy,
    JuiceMaxEnergy,
    Dough,
    ContractXp,
    CurrencyReward,

    // Entitlement types
    PermanentEntitlement,
    LoyaltyEntitlement,
    XgpEntitlement,
    F2PEntitlement,
}

impl ItemType {
    pub fn as_uuid(self) -> &'static str {
        match self {
            ItemType::Agents => "01bb38e1-da47-4e6a-9b3d-945fe4655707",
            ItemType::Contracts => "f85cb6f7-33e5-4dc8-b609-ec7212301948",
            ItemType::Contract => "0381b6a6-e901-4225-a30c-b18afc6d0ad4",
            ItemType::Sprays => "d5f120f8-ff8c-4aac-92ea-f2b5acbe9475",
            ItemType::SprayLevel => "290f8769-97c6-492a-a1a8-caacf3d5b325",
            ItemType::GunBuddies => "dd3bf334-87f3-40bd-b043-682a57a8dc3a",
            ItemType::Cards => "3f296c07-64c3-494c-923b-fe692a4fa1bd",
            ItemType::Skins => "e7c63390-eda7-46e0-bb7a-a6abdacd2433",
            ItemType::SkinVariants => "3ad1b2b2-acdb-4524-852f-954a76ddae0a",
            ItemType::Titles => "de7caa6b-adf7-4588-bbd1-143831e786c6",
            ItemType::Flex => "03a572de-4234-31ed-d344-ababa488f981",
            ItemType::Mission => "ac3c307a-368f-4db8-940d-68914b26d89a",
            ItemType::Equippable => "51c9eb99-3e6b-4658-801f-a5a7fd64bb9d",
            ItemType::EquippableSkin => "bcef87d6-209b-46c6-8b19-fbe40bd95abc",
            ItemType::EquippableCharm => "77258665-71d1-4623-bc72-44db9bd5b3b3",
            ItemType::EquippableAttachment => "6520634c-bd1e-4fc4-81af-cac5dc723105",
            ItemType::AresPoint => "85ad13f7-3d1b-5128-9eb2-7cd8ee0b5741",
            ItemType::UpgradeToken => "e59aa87c-4cbf-517a-5983-6e81511be9b7",
            ItemType::RecruitmentToken => "f08d4ae3-939c-4576-ab26-09ce1f23bb37",
            ItemType::JuiceEnergy => "537bdf46-41ce-832a-8d79-328ec29d8a96",
            ItemType::JuiceMaxEnergy => "1e259454-4958-6ab9-1de7-739fe08c46bd",
            ItemType::Dough => "85ca954a-41f2-ce94-9b45-8ca3dd39a00d",
            ItemType::ContractXp => "8e755510-5d2b-4921-ad75-bed2de113b18",
            ItemType::CurrencyReward => "ea6fcd2e-8373-4137-b1c0-b458947aa86d",
            ItemType::PermanentEntitlement => "4e60e748-bce6-4faa-9327-ebbe6089d5fe",
            ItemType::LoyaltyEntitlement => "e632de5f-3ef9-45fe-97f2-10ee16ac1d50",
            ItemType::XgpEntitlement => "7a9330bf-8266-4b13-85e5-8013f63a63ae",
            ItemType::F2PEntitlement => "ca37f5be-0b15-4917-a0e7-a6e8600489f2",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn battlepass_uuid_matches_store_namespace_hardcoded_id() {
        // player.get_battlepass_purchase hardcodes this same UUID inline (mirrors api.ts).
        assert_eq!(
            ItemType::Contracts.as_uuid(),
            "f85cb6f7-33e5-4dc8-b609-ec7212301948"
        );
    }
}
