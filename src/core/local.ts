import axios from "axios";
import type { AxiosInstance, AxiosResponse } from "axios";
import fs from "fs";
import https from "https";
import { spawn } from "child_process";
import type {
	AccountAliasResponse,
	ChatConversationsResponse,
	ChatHistoryResponse,
	ChatMessageType,
	ChatParticipantsResponse,
	ChatSessionResponse,
	ClientRegionResponse,
	PresencesResponse,
	RSOUserInfoResponse,
	SendChatBody,
	SessionsResponse,
} from "../typing/local/type";
import type { ChildProcess } from "child_process";

export interface LockFile {
	raw: string;
	name: string;
	pid: string;
	port: string;
	password: string;
	protocol: string;
}

/**
 * Interact with the RiotClientServices.exe HTTP API that runs locally when VALORANT is running.
 *
 * ```ts
 * const local = LocalRiotClientAPI.initFromLockFile();
 * const local = LocalRiotClientAPI.launch(null, '12345', '0.0.0.0', 'valorant', 'live');
 * const local = new LocalRiotClientAPI('127.0.0.1', 'port', 'riot', 'yourtoken');
 * ```
 *
 * Some endpoints take a few seconds before they are available after login — you'll receive HTTP 503 if not ready.
 */
export class LocalRiotClientAPI {
	public ip: string;
	public port: string;
	public username: string;
	public password: string;
	private authorization: string;
	private client: AxiosInstance;

	constructor(ip: string, port: string, username: string, password: string) {
		this.ip = ip;
		this.port = port;
		this.username = username;
		this.password = password;

		this.authorization = Buffer.from(`${this.username}:${this.password}`, "utf8").toString("base64");

		this.client = axios.create({
			baseURL: `https://${this.ip}:${this.port}`,
			headers: {
				Authorization: `Basic ${this.authorization}`,
				"rchat-blocking": "true",
			},
			httpsAgent: new https.Agent({
				rejectUnauthorized: false,
			}),
		});
	}

	/**
	 * Launch RiotClientServices.exe as a child process.
	 * @param path Absolute path to RiotClientServices.exe
	 * @param appPort Port to run the webserver on
	 * @param appListenAddress Address to bind the webserver to (set to 0.0.0.0 for LAN access)
	 * @param launchProduct Game to launch after login: 'valorant' or 'league_of_legends' (invalid value prevents launch)
	 * @param launchPatchline Patchline, usually 'live'
	 */
	static launch(path: string | null = null, appPort: string = "12345", appListenAddress: string = "127.0.0.1", launchProduct: string = "test", launchPatchline: string = "test"): ChildProcess {
		if (!path) {
			path = `C:\\Riot Games\\Riot Client\\RiotClientServices.exe`;
		}

		return spawn(path, [`--launch-product=${launchProduct}`, `--launch-patchline=${launchPatchline}`, `--insecure`, `--app-port=${appPort}`, `--app-listen-address=${appListenAddress}`]);
	}

	/**
	 * Read the RiotClientServices lockfile and return a new LocalRiotClientAPI instance.
	 */
	static initFromLockFile(path: string | null = null): LocalRiotClientAPI {
		const lockFile = LocalRiotClientAPI.parseLockFile(path);
		return new LocalRiotClientAPI("127.0.0.1", lockFile.port, "riot", lockFile.password);
	}

	/**
	 * Read the local RiotClientServices lockfile and return parsed data.
	 */
	static parseLockFile(path: string | null = null): LockFile {
		if (!path) {
			const localAppDataPath = process.env["LOCALAPPDATA"];
			path = `${localAppDataPath}\\Riot Games\\Riot Client\\Config\\lockfile`;
		}

		const lockfileContents = fs.readFileSync(path, "utf8");

		// format: name:pid:port:password:https
		const matches = lockfileContents.match(/(.*):(.*):(.*):(.*):(.*)/);
		const name = matches![1]!;
		const pid = matches![2]!;
		const port = matches![3]!;
		const password = matches![4]!;
		const protocol = matches![5]!;

		return { raw: lockfileContents, name, pid, port, password, protocol };
	}

	/**
	 * Log in to RiotClientServices.exe with Riot credentials.
	 */
	login(username: string, password: string, persistLogin: boolean = false): Promise<AxiosResponse> {
		return this.client.put("/rso-auth/v1/session/credentials", { username, password, persistLogin });
	}

	logout(): Promise<AxiosResponse> {
		return this.client.delete("/rso-auth/v1/session");
	}

	getFriends(): Promise<AxiosResponse> {
		return this.client.get("/chat/v4/friends");
	}

	getFriendRequests(): Promise<AxiosResponse> {
		return this.client.get("/chat/v4/friendrequests");
	}

	addFriend(gameName: string, gameTag: string): Promise<AxiosResponse> {
		return this.client.post("/chat/v4/friendrequests", { game_name: gameName, game_tag: gameTag });
	}

	sendMessage(message: string, cid: string): Promise<AxiosResponse> {
		return this.client.post("/chat/v5/messages", { message, cid });
	}

	removeFriend(puuid: string): Promise<AxiosResponse> {
		return this.client.delete("/chat/v4/friends", { data: { puuid } });
	}

	/**
	 * Fetch the current access token and entitlements token from the running Riot Client.
	 * Returns `{ accessToken, token (entitlements JWT), subject (puuid) }`.
	 */
	getEntitlementsToken(): Promise<AxiosResponse> {
		return this.client.get("/entitlements/v1/token");
	}

	getPartyChatInfo(): Promise<AxiosResponse<ChatConversationsResponse>> {
		return this.client.get("/chat/v6/conversations/ares-parties");
	}

	getPreGameChatInfo(): Promise<AxiosResponse<ChatConversationsResponse>> {
		return this.client.get("/chat/v6/conversations/ares-pregame");
	}

	getCurrentGameChatInfo(): Promise<AxiosResponse<ChatConversationsResponse>> {
		return this.client.get("/chat/v6/conversations/ares-coregame");
	}

	getAllChatInfo(): Promise<AxiosResponse<ChatConversationsResponse>> {
		return this.client.get("/chat/v6/conversations");
	}

	getChatParticipants(cid?: string): Promise<AxiosResponse<ChatParticipantsResponse>> {
		return this.client.get("/chat/v5/participants", { params: cid ? { cid } : undefined });
	}

	sendChat(cid: string, message: string, type: ChatMessageType = "groupchat"): Promise<AxiosResponse<ChatHistoryResponse>> {
		return this.client.post("/chat/v6/messages", { cid, message, type } satisfies SendChatBody);
	}

	getChatHistory(cid?: string): Promise<AxiosResponse<ChatHistoryResponse>> {
		return this.client.get("/chat/v6/messages", { params: cid ? { cid } : undefined });
	}

	getHelp(): Promise<AxiosResponse> {
		return this.client.post("/help");
	}

	/** Running product sessions, keyed by session ID. Shard/region/PUUID can be parsed from `launchConfiguration.arguments`. */
	getSessions(): Promise<AxiosResponse<SessionsResponse>> {
		return this.client.get("/product-session/v1/external-sessions");
	}

	/** `userInfo` is a JSON-encoded string. */
	getRSOUserInfo(): Promise<AxiosResponse<RSOUserInfoResponse>> {
		return this.client.get("/rso-auth/v1/authorization/userinfo");
	}

	getClientRegion(): Promise<AxiosResponse<ClientRegionResponse>> {
		return this.client.get("/riotclient/region-locale");
	}

	getAccountAlias(): Promise<AxiosResponse<AccountAliasResponse>> {
		return this.client.get("/player-account/aliases/v1/active");
	}

	getChatSession(): Promise<AxiosResponse<ChatSessionResponse>> {
		return this.client.get("/chat/v1/session");
	}

	/** Friend presences. For VALORANT, `private` is base64-encoded JSON. */
	getPresences(): Promise<AxiosResponse<PresencesResponse>> {
		return this.client.get("/chat/v4/presences");
	}

	/** OpenAPI document describing every local endpoint. */
	getSwaggerDocs(): Promise<AxiosResponse<unknown>> {
		return this.client.get("/swagger/v3/openapi.json");
	}
}
