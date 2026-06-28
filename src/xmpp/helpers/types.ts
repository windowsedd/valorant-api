export interface messageOutput {
    body: String,
    from: any,
    to: String,
    stamp: String,
    roster: any
    id: String,
    type: String
}

export interface ID {
    name: string;
    tagline: string;
}

export interface sendFriendRequestResponse {
    id: {
        name: String,
        tagline: String
    }
    platforms: {
        riot: ID
    };
    jid: string;
    subscription: string;
    puuid: string;
}