import { XmppRegionObject } from '../helpers/endpoints';

// does not work due to the way parser currently handles non empty unpaired nodes
// export const xmlDeclaration = (region: XmppRegionObject) => new Object({
//     '?xml': {
//         '@_version': "1.0",
//     },
//     'stream:stream': {
//         '@_to': `${region.domain}.pvp.net`,
//         '@_xmlns:stream': "http://etherx.jabber.org/streams"
//     },
// });

export const xmlDeclaration = (region: XmppRegionObject) => `
    <?xml version="1.0"?>
    <stream:stream to="${region.domain}.pvp.net" version="1.0" xmlns:stream="http://etherx.jabber.org/streams">
`;

export const mechanism = (authToken: string, pasToken: string): Object => new Object({
    'auth': {
        '@_mechanism': "X-Riot-RSO-PAS",
        '@_xmlns': "urn:ietf:params:xml:ns:xmpp-sasl",
        'rso_token': authToken,
        'pas_token': pasToken
    }
});

export const clientName = (): Object => new Object({
    'iq': {
        '@_id': "_xmpp_bind1",
        '@_type': "set",
        'bind': {
            '@_xmlns': "urn:ietf:params:xml:ns:xmpp-bind",
            'puuid-mode': {
                '@_enabled': "true"
            },
            'resource': "RC-VALORANT-NODE"
        }
    }
});

export const setEntitlements = (entitlementsToken: string): Object => new Object({
    'iq': {
        '@_id': "xmpp_entitlements_0",
        '@_type': "set",
        'entitlements': {
            '@_xmlns': "urn:riotgames:entitlements",
            'token': entitlementsToken
        }
    }
});

export const rxep = (): Object => new Object({
    'iq': {
        '@_id': "set_rxep_1",
        '@_type': "set",
        'rxcep': {
            '@_xmlns': "urn:riotgames:rxep",
            'last-online-state': {
                '@_enabled': "true"
            }
        }
    }
})

export const setupSession = (): Object => new Object({
    'iq': {
        '@_id': "_xmpp_session1",
        '@_type': "set",
        'session': {
            '@_xmlns': "urn:ietf:params:xml:ns:xmpp-session"
        }
    }
});

export const fetchFriends = (): Object => new Object({
    'iq': {
        '@_type': "get",
        'query': {
            '@_xmlns': "jabber:iq:riotgames:roster"
        }
    }
});

export const sendFriendRequest = (username: string, tagline: string): Object => new Object({
    'iq': {
        '@_type': "set",
        '@_id': "roster_add_10",
        'query': {
            '@_xmlns': "jabber:iq:riotgames:roster",
            'item': {
                '@_subscription': "pending_out",
                'id': {
                    '@_name': username,
                    '@_tagline': tagline
                }
            }
        }
    }
});

export const removeOutgoingFriendRequest = (jid: string): Object => new Object({
    'iq': {
        '@_type': "set",
        '@_id': "roster_remove_1",
        'query': {
            '@_xmlns': "jabber:iq:riotgames:roster",
            'item': {
                '@_subscription': "remove",
                '@_jid': jid
            }
        }
    }
});

export const acceptFriendRequest = (puuid: string): Object => new Object({
    'iq': {
        '@_type': "set",
        '@_id': "roster_set_9",
        'query': {
            '@_xmlns': "jabber:iq:riotgames:roster",
            'item': {
                '@_subscription': "pending_out",
                '@_puuid': puuid
            }
        }
    }
})

export const sendMessage = (content: string, jid: String, domain: String): Object => new Object({
    "message": {
        "body": content,
        "@_id": Math.floor(Date.now() / 1000) + ":1",
        "@_to": `${jid}@${domain}`,
        "@_type": "chat",
    }
})

export const joinMuc = (mucJid: string, nick: string, matchToken?: string): Object => {
    const presence: Record<string, any> = {
        "@_to": `${mucJid}/${nick}`,
        "x": {
            "@_xmlns": "http://jabber.org/protocol/muc",
            "history": {
                "@_maxstanzas": "0"
            }
        }
    };
    if (matchToken) {
        presence["token"] = {
            "@_xmlns": "urn:riotgames:match:token",
            "#text": matchToken
        };
    }
    return { presence };
};

export const leaveMuc = (mucJid: string, nick: string): Object => new Object({
    "presence": {
        "@_to": `${mucJid}/${nick}`,
        "@_type": "unavailable"
    }
});

export const sendMucMessage = (content: string, mucJid: string): Object => new Object({
    "message": {
        "body": content,
        "@_id": Math.floor(Date.now() / 1000) + ":1",
        "@_to": mucJid,
        "@_type": "groupchat",
    }
});