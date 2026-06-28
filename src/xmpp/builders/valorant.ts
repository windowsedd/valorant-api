import { MapUrls } from "../content/maps";
import { QueueIds } from "../content/queues";
import { Ranks } from "../content/ranks";

const defaultPresence = (): ValorantPresence => new Object({
    st: 'chat',
    's.t': new Date().getTime(),
    's.d': '',
    's.l': '',
    m: '',
    's.a': '',
    's.p': 'valorant',
    's.r': "PC"
});

const defaultConfig: ValorantPresenceBuilderConfig = {
    mergeDefaultPresence: true,
    mergeDefaultPresenceObject: true
}

const defaultPresenceObject = (): ValorantPresenceObject => new Object({
    isValid: true,
    sessionLoopState: 'MENUS',
    partyOwnerSessionLoopState: 'MENUS',
    customGameName: '',
    customGameTeam: '',
    partyOwnerMatchMap: '',
    partyOwnerMatchCurrentTeam: '',
    partyOwnerMatchScoreAllyTeam: 0,
    partyOwnerMatchScoreEnemyTeam: 0,
    partyOwnerProvisioningFlow: 'Invalid',
    provisioningFlow: 'Invalid',
    matchMap: '',
    // party id is required so that you appear in the online group
    partyId: '00000000-0000-0000-0000-000000000000',
    isPartyOwner: true,
    partyState: 'DEFAULT',
    partyAccessibility: 'CLOSED',
    maxPartySize: 5,
    queueId: 'unrated',
    partyLFM: false,
    partyClientVersion: 'release-04.03-shipping-6-671292',
    partySize: 1,
    tournamentId: '',
    rosterId: '',
    partyVersion: new Date().getTime(),
    queueEntryTime: '0001.01.01-00.00.00',
    playerCardId: '9fb348bc-41a0-91ad-8a3e-818035c4e561',
    playerTitleId: '',
    preferredLevelBorderId: '',
    accountLevel: 1,
    competitiveTier: Ranks.IRON1,
    leaderboardPosition: 0,
    isIdle: false
});

export class ValorantPresenceBuilder {
    private _presence?: (() => ValorantPresenceObject) | ValorantPresenceObject;
    private _config: ValorantPresenceBuilderConfig;

    constructor(config?: ValorantPresenceBuilderConfig) {
        this._config = { ...defaultConfig, ...config };
    }

    setPresence(presence?: (() => ValorantPresenceObject) | ValorantPresenceObject): this {
        this._presence = presence;
        return this;
    }

    _buildDefaultPresence(): ValorantPresence | undefined {
        if (this._config.mergeDefaultPresence) {
            if (typeof this._config.defaultPresence === 'function') return { ...defaultPresence(), ...this._config.defaultPresence() };
            if (this._config.defaultPresence && typeof this._config.defaultPresence === 'object') return { ...defaultPresence(), ...this._config.defaultPresence };
            return defaultPresence();
        }

        if (typeof this._config.defaultPresence === 'function') return this._config.defaultPresence();
        return this._config.defaultPresence;
    }

    _buildDefaultPresenceObject(): ValorantPresenceObject | undefined {
        if (this._config.mergeDefaultPresenceObject) {
            if (typeof this._presence === 'function') return { ...defaultPresenceObject(), ...this._presence() };
            if (this._presence && typeof this._presence === 'object') return { ...defaultPresenceObject(), ...this._presence };
            return defaultPresenceObject();
        }

        if (typeof this._presence === 'function') return this._presence();
        return this._presence;
    }

    _toJSON(replacer?: (this: any, key: string, value: any) => any, space?: string | number): string {
        return JSON.stringify(this._buildDefaultPresenceObject(), replacer, space);
    }

    _toBase64(): string {
        return Buffer.from(this._toJSON()).toString('base64');
    }

    _toXmlObject(): Record<string, any> {
        return { valorant: { ...(this._buildDefaultPresence() ?? {}), p: this._toBase64() } };
    }
}

type LoopStates = ('MENUS' | 'PREGAME' | 'INGAME') | (string & {});
type PartyState = ('DEFAULT' | 'MATCHMAKING' | 'MATCHMADE_GAME_STARTING' | 'CUSTOM_GAME_SETUP' | 'CUSTOM_GAME') | (string & {});
type PartyAccessibility = ('OPEN' | 'CLOSED') | (string & {});
type TeamName = ('Blue' | 'Red') | (string & {});
type CustomTeamName = ('TeamOne' | 'TeamTwo' | 'TeamSpectate' | 'TeamOneCoaches' | 'TeamTwoCoaches') | (string & {});
type ProvisioningFlow = ('Invalid' | 'Matchmaking') | (string & {});

interface ValorantPresenceBuilderConfig {
    defaultPresence?: (() => ValorantPresence) | ValorantPresence
    mergeDefaultPresence?: boolean
    mergeDefaultPresenceObject?: boolean
}

interface ValorantPresence {
    st?: ('away' | 'chat') | (string & {})
    's.t'?: number
    's.d'?: string
    's.l'?: string
    m?: string
    's.a'?: string
    p?: ValorantPresenceObject
    's.p'?: ('valorant') | (string & {})
    [propName: string]: any
}

interface ValorantPresenceObject {
    isValid?: boolean
    sessionLoopState?: LoopStates
    partyOwnerSessionLoopState?: LoopStates
    customGameName?: string
    customGameTeam?: CustomTeamName
    partyOwnerMatchMap?: MapUrls
    partyOwnerMatchCurrentTeam?: TeamName
    partyOwnerMatchScoreAllyTeam?: number
    partyOwnerMatchScoreEnemyTeam?: number
    partyOwnerProvisioningFlow?: ProvisioningFlow
    provisioningFlow?: ProvisioningFlow
    matchMap?: MapUrls
    partyId?: string
    isPartyOwner?: boolean
    partyState?: PartyState
    partyAccessibility?: PartyAccessibility
    maxPartySize?: number
    queueId?: QueueIds
    partyLFM?: boolean
    partyClientVersion?: string
    partySize?: number
    tournamentId?: string
    rosterId?: string
    partyVersion?: number
    queueEntryTime?: string
    playerCardId?: string
    playerTitleId?: string
    preferredLevelBorderId?: string
    accountLevel?: number
    competitiveTier?: Ranks | number
    leaderboardPosition?: number
    isIdle?: boolean
    [propName: string]: any
}