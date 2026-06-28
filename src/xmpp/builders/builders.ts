import { KeystonePresenceBuilder } from './keystone';
import { ValorantPresenceBuilder } from './valorant';

export { KeystonePresenceBuilder, ValorantPresenceBuilder };

type XmlObject = Record<string, any>;

const defaultConfig: PresenceBuilderConfig = {
    mergeDefaultPresenceObject: true,
    mergeGamesObject: true,
};

const defaultPresence = (presenceCount: number): Presence => ({
    '@_id': 'presence_' + presenceCount,
    show: 'chat',
    status: ''
});

export class PresenceBuilder {
    private _presenceCount = 0;
    private _config: PresenceBuilderConfig;

    private _presence?: Presence;
    private _keystonePresence?: KeystonePresenceBuilder;
    private _valorantPresence?: ValorantPresenceBuilder;

    get presenceCount(): number {
        this._presenceCount++;
        return this._presenceCount;
    }

    get keystonePresence(): XmlObject | undefined {
        if (!(this._keystonePresence instanceof KeystonePresenceBuilder)) return undefined;
        return this._keystonePresence._toXmlObject();
    }

    get valorantPresence(): XmlObject | undefined {
        if (!(this._valorantPresence instanceof ValorantPresenceBuilder)) return undefined;
        return this._valorantPresence._toXmlObject();
    }

    constructor(config?: PresenceBuilderConfig) {
        this._config = { ...defaultConfig, ...config };
        return this;
    }

    addKeystonePresence(presence: KeystonePresenceBuilder): this {
        this._keystonePresence = presence;
        return this;
    }

    addValorantPresence(presence: ValorantPresenceBuilder): this {
        this._valorantPresence = presence;
        return this;
    }

    private _buildDefaultPresence(): Presence {
        const def = defaultPresence(this.presenceCount);
        const configured = this._config.defaultPresence;

        if (this._config.mergeDefaultPresenceObject) {
            if (typeof configured === 'function') return { ...def, ...configured(this.presenceCount) };
            if (configured && typeof configured === 'object') return { ...def, ...configured };
            return def;
        }

        if (typeof configured === 'function') return configured(this.presenceCount);
        if (configured && typeof configured === 'object') return configured as Presence;
        return {} as Presence;
    }

    private _buildPresenceObject(): Presence {
        const base = this._buildDefaultPresence();
        if (!this._config.mergeGamesObject) return base;

        return {
            ...base,
            games: {
                ...(this.keystonePresence ?? {}),
                ...(this.valorantPresence ?? {})
            }
        } as Presence;
    }

    _toXmlObject(): XmlObject {
        return { presence: this._buildPresenceObject() };
    }
}

interface PresenceBuilderConfig {
    defaultPresence?: ((presenceCount?: number) => Presence) | Presence;
    mergeDefaultPresenceObject?: boolean;
    mergeGamesObject?: boolean;
}

interface Presence {
    '@_id'?: string;
    show?: 'chat' | 'away' | 'dnd' | 'mobile' | (string & {});
    status?: string;
    games?: any;
}