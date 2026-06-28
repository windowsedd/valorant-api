/**
 * Parses an array of 'Set-Cookie' header strings into an object mapping cookie names to their values.
 *
 * @param setCookie - An array of 'Set-Cookie' header strings.
 * @returns An object where each key is a cookie name and each value is the corresponding cookie value.
 *          Returns an empty object if the input is falsy.
 */
export function parseSetCookie(setCookie: string[]): Record<string, string> {
	if (!setCookie) {
		console.error("Riot didn't return any cookies during the auth request! Cloudflare might have something to do with it...");
		return {};
	}

	const cookies = {};
	for (const cookie of setCookie) {
		const sep = cookie.indexOf("=");
		(cookies as Record<string, string>)[cookie.slice(0, sep)] = cookie.slice(sep + 1, cookie.indexOf(";"));
	}
	return cookies;
}

export function extractTokensFromUri(uri: any): [string | null, string | null] {
	const match = uri.match(/access_token=((?:[a-zA-Z]|\d|\.|-|_)*).*id_token=((?:[a-zA-Z]|\d|\.|-|_)*).*expires_in=(\d*)/);
	if (!match) return [null, null];

	const [, accessToken, idToken] = match;
	return [accessToken, idToken];
}

export function stringifyCookies(cookies: string | Record<string, string>): string {
	const cookieList = [];
	for (let [key, value] of Object.entries(cookies)) {
		cookieList.push(key + "=" + value);
	}
	return cookieList.join("; ");
}
