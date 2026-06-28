// https://datatracker.ietf.org/doc/html/rfc7622#section-3.2
export const parseJid = (jid: string): Jid | undefined => {
    if (!jid) return undefined;
    const [restOfJid, ...resourcePart] = jid.split('/');
    const resource = resourcePart.join('/') || undefined;

    const [local, ...rest] = (restOfJid ?? '').split('@');

    const domain = rest.join('@') || local;
    return { local: rest.length === 0 ? undefined : local, domain, resource };
}

// inefficient but makes the code look cleaner as I don't have to manually
// parse every date element (arguments "need" to be string)
export const parseLastOnline = (dateString: string): Date => {
    const [date, time] = dateString.trim().split(/\ +/g);
    if (!date || !time) {
        throw new Error("Invalid date string format");
    }
    const [year, month, day] = date.trim().split('-').map(element => parseInt(element));
    const [hour, min, sec, ms] = time.trim().split('.').join(':').split(':').map(element => parseInt(element));

    return new Date(Date.UTC(
        year ?? 0,
        (month ?? 1) - 1,
        day ?? 1,
        hour ?? 0,
        min ?? 0,
        sec ?? 0,
        ms ?? 0
    ));
}

export interface Jid {
    local?: string
    domain?: string
    resource?: string
}