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
