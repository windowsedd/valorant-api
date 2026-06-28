import { EventEmitter } from "events";
import { KeystonePresenceBuilder, PresenceBuilder } from "../builders/builders";
import type { XmppRegionObject } from "../helpers/endpoints";
import { parseJid } from "../helpers/parsers";
import type { CookieAuth, LocalAuth, QrAuth, TokenAuth, TokenStorage, ValorantAuthConfig } from "../../typing/auth/type";
import type { Friend, JidObject, matchMessageOutput, messageOutput, sendFriendRequestResponse } from "../../typing/xmpp/type";
import { formatIq } from "../iq/iq";
import type { IqOutput } from "../iq/iq";
import type { ItemObject } from "../models/item";
import { formatRoster } from "./friends/friends";
import type { RosterOutput } from "./friends/friends";
import { formatPresence } from "./presence/presence";
import type { PresenceOutput } from "./presence/presence";
import { ValorantAuth } from "./valorant-auth";
import { acceptFriendRequest, clientName, fetchFriends, joinMuc, leaveMuc, mechanism, removeOutgoingFriendRequest, rxep, sendFriendRequest, sendMessage, sendMucMessage, setupSession, xmlDeclaration } from "./xml-objects";
import { XmppClient } from "./xmpp";

const defaultConfig: ValorantXmppConfig = {
	autoReconnect: true,
	maxReconnectAttempts: 5,
	reconnectAttemptsTimeframe: 15000,
	updatePresenceInterval: 120000,
	autoAcceptIncomingRequests: false,
};

const defaultTokenStorage: TokenStorage = {
	accessToken: undefined,
	pasToken: undefined,
	entitlementsToken: undefined,
	puuid: undefined,
	region: undefined,
	ssidCookie: undefined,
};

const defaultAccount: Account = {
	jid: undefined,
	name: undefined,
	tagline: undefined,
	tokenStorage: undefined,
};

const buildConfig = (options: ValorantXmppConfig) => new Object({ ...defaultConfig, ...options });

export class ValorantXmppClient extends EventEmitter {
	_reconnects: Array<number> = [];

	_isReady: boolean = false;
	_isCloseRequested: boolean = false;

	_authInstance: ValorantAuth | undefined;
	_xmppInstance: XmppClient | undefined;

	_config: ValorantXmppConfig;

	_presence: PresenceBuilder | undefined;
	_presenceInterval: ReturnType<typeof setInterval> | undefined;

	_account!: Account;
	friends: Array<Friend> = [];

	getXmppInstance(): Promise<XmppClient> {
		// _xmppInstance is set during login() before sendPresence() is called,
		// so checking the instance directly avoids a deadlock with the ready event.
		if (this._xmppInstance) return Promise.resolve(this._xmppInstance);
		return new Promise((resolve) => {
			const onReady = () => {
				this.removeListener('ready', onReady);
				resolve(this._xmppInstance as XmppClient);
			};
			this.on('ready', onReady);
		});
	}

	get presence(): PresenceBuilder | undefined {
		if (typeof this._presence === "undefined" || !(this._presence instanceof PresenceBuilder)) this.presence = new PresenceBuilder().addKeystonePresence(new KeystonePresenceBuilder());
		return this._presence;
	}
	set presence(presence: PresenceBuilder | undefined) {
		this._presence = presence;
	}

	get tokenStorage(): {
		accessToken?: string;
		pasToken?: string;
		entitlementsToken?: string;
		puuid?: string;
		region?: XmppRegionObject;
		ssidCookie?: string;
	} {
		return { ...defaultTokenStorage, ...this.account.tokenStorage };
	}
	set tokenStorage(tokenStorage) {
		this.account = { tokenStorage: { ...this.tokenStorage, ...tokenStorage } };
	}

	get account(): {
		jid?: JidObject;
		name?: string;
		tagline?: string;
		tokenStorage?: TokenStorage;
	} {
		return { ...defaultAccount, ...this._account };
	}

	set account(account) {
		this._account = { ...this.account, ...account };
	}

	get reconnects(): number[] {
		this._reconnects = this._reconnects.filter((date) => date + this._config.reconnectAttemptsTimeframe! > Date.now());
		return this._reconnects;
	}

	constructor(config?: ValorantXmppConfig) {
		super();
		this._isReady = false;
		this._isCloseRequested = false;
		this._config = buildConfig(config!);
		this._reconnects = new Array();
	}

	async _handleData(type: string, data: any): Promise<void> {
		switch (type) {
			case "presence":
				this.emit("presence", formatPresence(data));
				break;
			case "message":
				if (data?.["@_type"] === "groupchat") {
					const fromJid: string = data?.["@_from"] ?? "";
					const slashIdx = fromJid.indexOf("/");
					this.emit("matchmessage", {
						body: data?.body ?? "",
						room: slashIdx === -1 ? fromJid : fromJid.slice(0, slashIdx),
						senderNick: slashIdx === -1 ? "" : fromJid.slice(slashIdx + 1),
						id: data?.["@_id"] ?? "",
						type: "groupchat",
					} satisfies matchMessageOutput);
				} else {
					this.emit("message", data);
				}
				break;
			// case "iq":
			// 	const roster = formatRoster(data);
			// 	this.emit("roster", roster);
			case "iq":
				const iq = formatIq(data);
				this.emit("iq", data);
				if (iq.queryType === "jabber:iq:riotgames:roster") {
					if (iq.type === "result" && iq.query) {
						const roster = formatRoster(data);
						this.friends = roster.roster;
						if (this._config.autoAcceptIncomingRequests)
							await this.acceptAllFriendRequests();
						this.emit("roster", roster.roster);
					}
					if (iq.type === "set" && iq.query) {
						const item = iq.query.item as ItemObject;
						if (item.subscription === "pending_in") {
							if (this._config.autoAcceptIncomingRequests)
								await this.sendFriendRequest(item.id.name, item.id.tagline);
							this.emit("incomingRequest", data);
						}
					}
				}

				// if(roster.type === 'result')
				//     this.friends = roster.roster;
				// else if (roster.type === 'set') {
				//     if(typeof this.friends === 'undefined')
				//         throw new Error('friends list is undefined, did you forget to await somewhere?');
				//     // if(this.friends === null)

				// }
				// else throw new Error('unknown type');
				break;
		}
	}

	async _mainLoop(): Promise<boolean | void> {
		try {
			const updateInterval = typeof this._config.updatePresenceInterval === 'number'
				? this._config.updatePresenceInterval
				: typeof this._config.updatePresenceInterval === 'function'
					? (this._config.updatePresenceInterval as Function)()
					: defaultConfig.updatePresenceInterval as number;

			this._presenceInterval = setInterval(async () => {
				await this.sendPresence();
			}, updateInterval) as ReturnType<typeof setInterval>;

			while (true) {
				if (!this._xmppInstance) throw new Error('xmpp instance is not initialized');
				const responses: Array<[string, any]> = Object.entries(await this._xmppInstance.readXml());

				for (const response of responses) {
					const [type, data] = response;

					if (Array.isArray(data)) for (const xmlObj of data) this._handleData(type, xmlObj);
					else this._handleData(type, data);
				}
			}
		} catch (err: any) {
			this._isReady = false;

			// condition - so that if statement isn't enormous
			const isError = err && err.type === 'error' && (err.error?.code === 'EPIPE' || err.error?.code === 'ECONNRESET');

			// stop sending presence
			clearInterval(this._presenceInterval as NodeJS.Timeout);

			// if an error was thrown destroy the instance
			if (isError || (err && err.type === 'close' && err.hadError)) this._xmppInstance?.destroy();
			this._authInstance?.destroy();

			const recs = this.reconnects ?? [];
			const maxReconnects = this._config?.maxReconnectAttempts ?? defaultConfig.maxReconnectAttempts ?? 5;
			if (recs.length > maxReconnects) return this.emit('error', new Error('There have been too many reconnects within specified timeframe.'));

			// this disconnect was intentional so don't reconnect/throw error
			if (this._isCloseRequested) return;

			// if we have auto reconnect enabled and the connection was closed try reconnecting
			if (this._config?.autoReconnect && (err && (err.type === 'close' || isError))) return await this.login();

			this.emit('error', err instanceof Error ? err : new Error(String(err)));
		}
	}

	async login(options?: TokenAuth | CookieAuth | QrAuth | LocalAuth): Promise<void> {
		this.reconnects.push(Date.now());
		this._authInstance = new ValorantAuth(this, this._config?.authConfig);
		await this._authInstance.login(options);

		// connect to xmpp
		this._xmppInstance = await new XmppClient().connect({ port: 5223, host: `${this.tokenStorage.region!.affinity}.chat.si.riotgames.com` });

		// send declaration
		await this._xmppInstance.send(xmlDeclaration(this.tokenStorage.region!).replace(/\s\s+/gi, ''));

		// read declaration and mechanism request
		if (typeof XmppClient.parseXml(await this._xmppInstance.read())["stream:features"] === "undefined") await this._xmppInstance.read();

		// send mechanism
		await this._xmppInstance.sendXml(mechanism(this.tokenStorage.accessToken!, this.tokenStorage.pasToken!));

		// check if auth was succesful
		const { success } = await this._xmppInstance.readXml();
		if (typeof success === "undefined") throw new Error("auth error");

		await this._xmppInstance.send(xmlDeclaration(this.tokenStorage.region!).replace(/\s\s+/gi, ''));

		if (typeof XmppClient.parseXml(await this._xmppInstance.read())["stream:features"] === "undefined") await this._xmppInstance.read();

		await this._xmppInstance.sendXml(clientName());

		const { jid } = (await this._xmppInstance.readXml()).iq.bind;

		this.account = { jid: { jid, ...parseJid(jid) } };

		await this._xmppInstance.sendXml(rxep());

		await this._xmppInstance.read();

		await this._xmppInstance.sendXml(setupSession());

		const { name, tagline } = (await this._xmppInstance.readXml()).iq.session.id;

		this.account = { name, tagline };

		await this.sendPresence();

		await this._xmppInstance.sendXml(fetchFriends());

		this.emit("ready");
		this._isReady = true;
		this._mainLoop();
	}

	async sendPresence(): Promise<null> {
		return (await this.getXmppInstance()).send(XmppClient.buildXml(this.presence!._toXmlObject()));
	}

	fetchFriends = async (): Promise<Friend[]> => {
		await (await this.getXmppInstance()).sendXml(fetchFriends());
		return this.friends;
	};

	async acceptFriendRequest(puuid: string): Promise<void> {
		await (await this.getXmppInstance()).sendXml(acceptFriendRequest(puuid));
	}

	acceptAllFriendRequests = async (): Promise<void> => {
		const friends = this.friends.filter((friend) => friend.isIncoming);
		for (const friend of friends) {
			if (typeof friend.name === "string" && typeof friend.tagline === "string") {
				await (
					await this.getXmppInstance()
				).sendXml(sendFriendRequest(friend.name, friend.tagline));
			} else {
				// Optionally handle or log the error for missing name/tagline
				continue;
			}
		}
	};

	removeAllSentRequests = async (): Promise<void> => {
		const friends = this.friends.filter((friend) => friend.isOutgoing);
		for (const friend of friends) {
			if (friend.jid && friend.jid.jid) {
				await (
					await this.getXmppInstance()
				).sendXml(removeOutgoingFriendRequest(friend.jid.jid));
			}
		}
	};

	async sendFriendRequest(username: string, tagline: string): Promise<sendFriendRequestResponse> {
		if (!this._xmppInstance) throw new Error('xmpp instance not initialized');
		await this._xmppInstance.sendXml(sendFriendRequest(username, tagline));
		// Wait for _mainLoop to emit the iq roster result rather than reading
		// from the socket directly (which races with _mainLoop's readXml loop).
		return new Promise((resolve, reject) => {
			const timer = setTimeout(() => {
				this.removeListener('iq', onIq);
				reject(new Error('sendFriendRequest timed out'));
			}, 10000);
			const onIq = (data: any) => {
				const raw = data?.query?.item;
				const items: any[] = Array.isArray(raw) ? raw : raw ? [raw] : [];
				const found = items.find(
					(f: any) => f.id?.name === username && f.id?.tagline === tagline
				);
				if (found) {
					clearTimeout(timer);
					this.removeListener('iq', onIq);
					resolve(found as sendFriendRequestResponse);
				}
			};
			this.on('iq', onIq);
		});
	}

	async removeFriendOutgoing(jid: string): Promise<void> {
		await (await this.getXmppInstance()).sendXml(removeOutgoingFriendRequest(jid));
	}

	async sendMessage(jid: string, content: string): Promise<void> {
		await (await this.getXmppInstance()).sendXml(sendMessage(content, jid, this.tokenStorage.region!.domain));
	}

	async joinMatchMuc(mucJid: string, matchToken?: string): Promise<void> {
		const nick = this.tokenStorage.puuid ?? this.account.jid?.local ?? "player";
		await (await this.getXmppInstance()).sendXml(joinMuc(mucJid, nick, matchToken));
	}

	async leaveMatchMuc(mucJid: string): Promise<void> {
		const nick = this.tokenStorage.puuid ?? this.account.jid?.local ?? "player";
		await (await this.getXmppInstance()).sendXml(leaveMuc(mucJid, nick));
	}

	async sendMucMessage(mucJid: string, content: string): Promise<void> {
		await (await this.getXmppInstance()).sendXml(sendMucMessage(content, mucJid));
	}

	end(): void {
		this._isCloseRequested = true;
		this._xmppInstance?.end();
		this.removeAllListeners();
	}
}

interface ValorantXmppClientEvents {
	ready: () => void;
	presence: (presence: PresenceOutput) => void;
	message: (message: messageOutput) => void;
	matchmessage: (message: matchMessageOutput) => void;
	roster: (roster: RosterOutput) => void;
	iq: (iq: IqOutput) => void;
	error: (error: Error) => void;
	incomingRequest: (data: any) => void;
}

export declare interface ValorantXmppClient {
	on<U extends keyof ValorantXmppClientEvents>(event: U, listener: ValorantXmppClientEvents[U]): this;

	once<U extends keyof ValorantXmppClientEvents>(event: U, listener: ValorantXmppClientEvents[U]): this;

	emit<U extends keyof ValorantXmppClientEvents>(event: U, ...args: Parameters<ValorantXmppClientEvents[U]>): boolean;
}

interface ValorantXmppConfig {
	autoReconnect?: boolean;
	maxReconnectAttempts?: number;
	reconnectAttemptsTimeframe?: number;
	authConfig?: ValorantAuthConfig;
	autoAcceptIncomingRequests?: boolean;
	updatePresenceInterval?: number | Function;
}

interface Account {
	jid?: JidObject;
	name?: string;
	tagline?: string;
	tokenStorage?: TokenStorage;
}

export type { Friend, JidObject };
