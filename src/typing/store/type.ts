type StoreOffer = {
	OfferID: string;
	IsDirectPurchase: boolean;
	StartDate: string;
	Cost: Record<string, number>;
	Rewards: {
		ItemTypeID: string;
		ItemID: string;
		Quantity: number;
	}[];
};

type StoreBundle = {
	ID: string;
	DataAssetID: string;
	CurrencyID: string;
	Items: {
		Item: {
			ItemTypeID: string;
			ItemID: string;
			Amount: number;
		};
		BasePrice: number;
		CurrencyID: string;
		DiscountPercent: number;
		DiscountedPrice: number;
		IsPromoItem: boolean;
	}[];
	ItemOffers: {
		BundleItemOfferID: string;
		Offer: StoreOffer;
		DiscountPercent: number;
		DiscountedCost: Record<string, number>;
	}[] | null;
	TotalBaseCost: Record<string, number> | null;
	TotalDiscountedCost: Record<string, number> | null;
	TotalDiscountPercent: number;
	DurationRemainingInSeconds: number;
	WholesaleOnly: boolean;
};

export type StorefrontResponse = {
	FeaturedBundle: {
		Bundle: StoreBundle;
		Bundles: StoreBundle[];
		BundleRemainingDurationInSeconds: number;
	};
	SkinsPanelLayout: {
		SingleItemOffers: string[];
		SingleItemStoreOffers: StoreOffer[];
		SingleItemOffersRemainingDurationInSeconds: number;
	};
	UpgradeCurrencyStore: {
		UpgradeCurrencyOffers: {
			OfferID: string;
			StorefrontItemID: string;
			Offer: StoreOffer;
			DiscountedPercent: number;
		}[];
	};
	AccessoryStore: {
		AccessoryStoreOffers: {
			Offer: StoreOffer;
			ContractID: string;
		}[];
		AccessoryStoreRemainingDurationInSeconds: number;
		StorefrontID: string;
	};
	BonusStore?: {
		BonusStoreOffers: {
			BonusOfferID: string;
			Offer: StoreOffer;
			DiscountPercent: number;
			DiscountCosts: Record<string, number>;
			IsSeen: boolean;
		}[];
		BonusStoreRemainingDurationInSeconds: number;
	} | undefined;
};

export type WalletResponse = {
	Balances: Record<string, number>;
};

export type OwnedItemsResponse = {
	ItemTypeID: string;
	Entitlements: {
		TypeID: string;
		ItemID: string;
	}[];
};

export type getEntitlementResponse = {
	EntitlementsByTypes: {
		ItemTypeID: string;
		Entitlements: {
			TypeID: string;
			ItemID: string;
			InstanceID?: string;
		}[];
	}[];
};

export type getFavoritesResponse = {
	Subject: string;
	FavoritedContent: {
		[key: string]: {
			FavoriteID: string;
			ItemID: string;
		};
	};
};

export type getPurchaseHistoryResponse = {
	account: {
		billing: {
			paymentHistory: {
				storefrontAccountCode: unknown;
				dateCreatedStr: Date;
				paymentMethodId: unknown;
				amount: string;
				currency: unknown;
			}[];
		};
		ares: {
			walletTransactions: {
				deltas: {
					amount: number;
					type: string;
				}[];
				createdTime: string;
			}[];
		};
	};
};

// ─── Orders ───────────────────────────────────────────────────────────────────

export type OrderStatus = "ACCEPTED" | "COMPLETE" | "FAILED";

export type CreateOrderBody = {
	/** 36-char idempotency ID (UUID format) */
	XID: string;
	/** Offer UUID from the storefront */
	OfferID: string;
};

export type CreateOrderResponse = {
	/** Poll with `api.store.getOrder(OrderID)` */
	OrderID: string;
	Status: OrderStatus;
};

export type GetOrderResponse = {
	OrderID: string;
	Status: OrderStatus;
	/** Reward category (e.g. `Skins`, `Cards`, `Buddies`, `Bundles`) → reward items */
	OrderRewards: Record<string, { RewardID: string; Amount: number }[]>;
};

// ─── Gifting ──────────────────────────────────────────────────────────────────

export type GiftPurchaserEligibilityResponse = {
	FailureReasons: string[];
	/** 0 = not eligible, 2 = eligible */
	GiftingEligibleStatus: number;
};

export type GiftRecipientEligibilityResponse = {
	PurchaserFailureReasons: string[];
	RecipientFailureReasons: string[];
	RecipientOffers: unknown[];
};

// ─── Agent Storefront ─────────────────────────────────────────────────────────

export type AgentStorefrontResponse = {
	AgentStore: {
		AgentStoreOffers: {
			AgentID: string;
			StoreOffers: {
				OfferID: string;
				IsDirectPurchase: boolean;
				/** ISO 8601 */
				StartDate: string;
				/** Currency ID → price */
				Cost: Record<string, number>;
				Rewards: { ItemTypeID: string; ItemID: string; Quantity: number }[];
			}[];
		}[];
		CurrentFeaturedAgent: string;
		NextFeaturedAgent: string;
	};
};
