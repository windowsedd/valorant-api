import type { IncomingHttpHeaders } from "http";
import https from "https";
const tlsCiphers = ["TLS_CHACHA20_POLY1305_SHA256", "TLS_AES_128_GCM_SHA256", "TLS_AES_256_GCM_SHA384", "ECDHE-ECDSA-CHACHA20-POLY1305", "ECDHE-RSA-CHACHA20-POLY1305", "ECDHE-ECDSA-AES128-SHA256", "ECDHE-RSA-AES128-SHA256", "ECDHE-ECDSA-AES256-GCM-SHA384", "ECDHE-RSA-AES256-GCM-SHA384", "ECDHE-ECDSA-AES128-SHA", "ECDHE-RSA-AES128-SHA", "ECDHE-ECDSA-AES256-SHA", "ECDHE-RSA-AES256-SHA", "RSA-PSK-AES128-GCM-SHA256", "RSA-PSK-AES256-GCM-SHA384", "RSA-PSK-AES128-CBC-SHA", "RSA-PSK-AES256-CBC-SHA"];

const tlsSigAlgs = ["ecdsa_secp256r1_sha256", "rsa_pss_rsae_sha256", "rsa_pkcs1_sha256", "ecdsa_secp384r1_sha384", "rsa_pss_rsae_sha384", "rsa_pkcs1_sha384", "rsa_pss_rsae_sha512", "rsa_pkcs1_sha512", "rsa_pkcs1_sha1"];

interface RequestOptions {
	method?: "GET" | "POST" | "PUT" | "DELETE" | "PATCH" | "HEAD" | "OPTIONS";
	headers?: Record<string, any>;
	body?: any;
	encoding?: BufferEncoding;
	minVersion?: boolean;
	rejectUnauthorized?: boolean;
}

interface Response {
	statusCode: number;
	headers: IncomingHttpHeaders;
	body: string;
}

/**
 * Sends an HTTPS request to the specified URL with the given options.
 *
 * @param url - The URL to send the request to.
 * @param options - Optional configuration for the request, including method, headers, body, encoding, TLS settings, and authorization.
 * @returns A promise that resolves with the response, including status code, headers, and body.
 *
 * @remarks
 * - Sets a dummy cookie and Accept-Language header to help bypass Cloudflare 1020 errors.
 * - Supports custom TLS cipher suites and signature algorithms.
 * - Handles request and response errors.
 */
export const fetch = (url: string, options: RequestOptions = {}): Promise<Response> => {
	return new Promise<Response>((resolve, reject) => {
		const req = https.request(
			url,
			{
				method: options.method || "GET",
				headers: {
					cookie: "dummy=cookie", // set dummy cookie, helps with cloudflare 1020
					"Accept-Language": "en-US,en;q=0.5", // same as above
					...options.headers,
				},
				ciphers: tlsCiphers.join(":"),
				sigalgs: tlsSigAlgs.join(":"),
				minVersion: options.minVersion === true ? "TLSv1.2" : "TLSv1.3",
				rejectUnauthorized: options.rejectUnauthorized,
			},
			(resp) => {
				let chunks: Buffer[] = [];
				resp.on("data", (chunk) => chunks.push(chunk));
				resp.on("end", () => {
					const body = Buffer.concat(chunks).toString(options.encoding || "utf8");
					resolve({
						statusCode: resp.statusCode!,
						headers: resp.headers,
						body,
					});
				});
				resp.on("error", (err) => {
					console.error(err);
					reject(err);
				});
			}
		);
		req.write(options.body || "");
		req.end();
		req.on("error", (err) => {
			console.error(err);
			reject(err);
		});
	});
};
