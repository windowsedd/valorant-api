const defaultPresence = (): KeystonePresence => ({
    st: 'chat',
    's.t': new Date().getTime(),
    m: '',
    's.p': 'keystone'
});

const defaultConfig: KeystonePresenceBuilderConfig = {
    mergeDefaultPresence: true
};

export class KeystonePresenceBuilder {
    private _config: KeystonePresenceBuilderConfig;

    constructor(config?: KeystonePresenceBuilderConfig) {
        this._config = { ...defaultConfig, ...config };
    }

    _buildDefaultPresence(): KeystonePresence | undefined {
        if (this._config.mergeDefaultPresence) {
            if (typeof this._config.defaultPresence === 'function') return { ...defaultPresence(), ...this._config.defaultPresence() };
            if (this._config.defaultPresence && typeof this._config.defaultPresence === 'object') return { ...defaultPresence(), ...this._config.defaultPresence };
            return defaultPresence();
        }

        if (typeof this._config.defaultPresence === 'function') return this._config.defaultPresence();
        return this._config.defaultPresence;
    }

    _toXmlObject(): Record<string, any> {
        return { keystone: this._buildDefaultPresence() };
    }
}

interface KeystonePresenceBuilderConfig {
    defaultPresence?: (() => KeystonePresence) | KeystonePresence;
    mergeDefaultPresence?: boolean;
}

interface KeystonePresence {
    st?: 'away' | 'chat' | (string & {});
    's.t'?: number;
    m?: string;
    's.p'?: 'keystone' | (string & {});
    [propName: string]: any;
}