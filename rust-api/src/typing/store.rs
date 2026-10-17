//! Port of the shapes referenced by `StoreNamespace` in `src/core/api.ts` (`src/types/riot.ts`).
#![allow(non_snake_case)]

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Offer {
    pub OfferID: String,
    pub IsDirectPurchase: bool,
    pub StartDate: String,
    #[serde(default)]
    pub Cost: HashMap<String, i64>,
    pub Rewards: Vec<OfferReward>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OfferReward {
    pub ItemTypeID: String,
    pub ItemID: String,
    pub Quantity: i64,
}

/// `StorefrontResponse` (src/types/riot.ts). `FeaturedBundle` is Riot's deepest nested shape in
/// this endpoint family (bundles-of-items-of-offers with several nullable discount fields) — kept
/// as raw JSON rather than fully modeled; every other section is typed.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorefrontResponse {
    pub FeaturedBundle: serde_json::Value,
    pub SkinsPanelLayout: SkinsPanelLayout,
    pub UpgradeCurrencyStore: UpgradeCurrencyStore,
    pub AccessoryStore: AccessoryStore,
    #[serde(default)]
    pub BonusStore: Option<BonusStore>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkinsPanelLayout {
    pub SingleItemOffers: Vec<String>,
    pub SingleItemStoreOffers: Vec<Offer>,
    pub SingleItemOffersRemainingDurationInSeconds: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpgradeCurrencyStore {
    pub UpgradeCurrencyOffers: Vec<UpgradeCurrencyOffer>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpgradeCurrencyOffer {
    pub OfferID: String,
    pub StorefrontItemID: String,
    pub Offer: Offer,
    pub DiscountedPercent: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessoryStore {
    pub AccessoryStoreOffers: Vec<AccessoryStoreOffer>,
    pub AccessoryStoreRemainingDurationInSeconds: i64,
    pub StorefrontID: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessoryStoreOffer {
    pub Offer: Offer,
    pub ContractID: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BonusStore {
    pub BonusStoreOffers: Vec<BonusStoreOffer>,
    pub BonusStoreRemainingDurationInSeconds: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BonusStoreOffer {
    pub BonusOfferID: String,
    pub Offer: Offer,
    pub DiscountPercent: f64,
    #[serde(default)]
    pub DiscountCosts: HashMap<String, i64>,
    pub IsSeen: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletResponse {
    #[serde(default)]
    pub Balances: HashMap<String, i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetEntitlementResponse {
    pub EntitlementsByTypes: Vec<EntitlementsByType>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntitlementsByType {
    pub ItemTypeID: String,
    pub Entitlements: Vec<Entitlement>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entitlement {
    pub TypeID: String,
    pub ItemID: String,
    #[serde(default)]
    pub InstanceID: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OwnedItemsResponse {
    pub ItemTypeID: String,
    pub Entitlements: Vec<Entitlement>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetFavoritesResponse {
    pub Subject: String,
    #[serde(default)]
    pub FavoritedContent: HashMap<String, FavoritedItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FavoritedItem {
    pub FavoriteID: String,
    pub ItemID: String,
}

/// `getPurchaseHistoryResponse` (src/types/riot.ts) — camelCase.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetPurchaseHistoryResponse {
    pub account: PurchaseHistoryAccount,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseHistoryAccount {
    pub billing: PurchaseHistoryBilling,
    pub ares: PurchaseHistoryAres,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseHistoryBilling {
    pub payment_history: Vec<PaymentHistoryEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentHistoryEntry {
    #[serde(default)]
    pub storefront_account_code: Option<serde_json::Value>,
    pub date_created_str: String,
    #[serde(default)]
    pub payment_method_id: Option<serde_json::Value>,
    pub amount: String,
    #[serde(default)]
    pub currency: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseHistoryAres {
    pub wallet_transactions: Vec<WalletTransaction>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WalletTransaction {
    pub deltas: Vec<WalletDelta>,
    pub created_time: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WalletDelta {
    pub amount: i64,
    #[serde(rename = "type")]
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateOrderBody {
    /// 36-char idempotency ID (UUID format).
    pub XID: String,
    /// Offer UUID from the storefront.
    pub OfferID: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateOrderResponse {
    /// Poll with `store().get_order`.
    pub OrderID: String,
    /// `ACCEPTED`, `COMPLETE`, or `FAILED`.
    pub Status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetOrderResponse {
    pub OrderID: String,
    /// `ACCEPTED`, `COMPLETE`, or `FAILED`.
    pub Status: String,
    /// Reward category (e.g. `Skins`, `Cards`, `Buddies`, `Bundles`) → reward items.
    #[serde(default)]
    pub OrderRewards: HashMap<String, Vec<OrderReward>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderReward {
    pub RewardID: String,
    pub Amount: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GiftPurchaserEligibilityResponse {
    #[serde(default)]
    pub FailureReasons: Vec<String>,
    /// 0 = not eligible, 2 = eligible.
    pub GiftingEligibleStatus: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GiftRecipientEligibilityResponse {
    #[serde(default)]
    pub PurchaserFailureReasons: Vec<String>,
    #[serde(default)]
    pub RecipientFailureReasons: Vec<String>,
    #[serde(default)]
    pub RecipientOffers: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentStorefrontResponse {
    pub AgentStore: AgentStore,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentStore {
    #[serde(default)]
    pub AgentStoreOffers: Vec<AgentStoreOffer>,
    pub CurrentFeaturedAgent: String,
    pub NextFeaturedAgent: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentStoreOffer {
    pub AgentID: String,
    #[serde(default)]
    pub StoreOffers: Vec<AgentOffer>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentOffer {
    pub OfferID: String,
    pub IsDirectPurchase: bool,
    /// ISO 8601.
    pub StartDate: String,
    /// Currency ID → price.
    #[serde(default)]
    pub Cost: HashMap<String, i64>,
    #[serde(default)]
    pub Rewards: Vec<OfferReward>,
}

/// `GET /contract-definitions/v3/item-upgrades` — skin level/chroma upgrade definitions.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemUpgradesResponse {
    #[serde(default)]
    pub Definitions: Vec<ItemUpgradeDefinition>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemRef {
    pub ItemTypeID: String,
    pub ItemID: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemUpgradeReward {
    pub Amount: i64,
    pub ItemTypeID: String,
    pub ItemID: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemUpgradeDefinition {
    pub ID: String,
    pub Item: ItemRef,
    pub RequiredEntitlement: ItemRef,
    pub ProgressionSchedule: ProgressionSchedule,
    pub RewardSchedule: RewardSchedule,
    #[serde(default)]
    pub Sidegrades: Option<Vec<Sidegrade>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgressionSchedule {
    pub Name: String,
    pub ProgressionCurrencyID: String,
    #[serde(default)]
    pub ProgressionDeltaPerLevel: Option<Vec<i64>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RewardSchedule {
    pub ID: String,
    pub Name: String,
    #[serde(default)]
    pub RewardsPerLevel: Option<Vec<LevelRewards>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LevelRewards {
    #[serde(default)]
    pub EntitlementRewards: Vec<ItemUpgradeReward>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sidegrade {
    pub SidegradeID: String,
    #[serde(default)]
    pub Options: Vec<SidegradeOption>,
    pub Prerequisites: SidegradePrerequisites,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SidegradeOption {
    pub OptionID: String,
    pub Cost: SidegradeCost,
    #[serde(default)]
    pub Rewards: Vec<ItemUpgradeReward>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SidegradeCost {
    #[serde(default)]
    pub WalletCosts: Vec<WalletCost>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletCost {
    pub CurrencyID: String,
    pub AmountToDeduct: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SidegradePrerequisites {
    #[serde(default)]
    pub RequiredEntitlements: Vec<ItemRef>,
}
