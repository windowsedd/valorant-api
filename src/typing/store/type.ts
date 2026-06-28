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
