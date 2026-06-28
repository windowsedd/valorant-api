import qrcode from "qrcode";
import { QRAuth } from "../src/index";
import { utils } from "../src/index";

const qr = new QRAuth();

console.log("Creating QR session...");
const { loginUrl, sessionCookies, sdkSid } = await qr.create("HK");

console.log("\nScan this QR code with the Riot Mobile app:\n");
console.log(await qrcode.toString(loginUrl, { type: "terminal", small: true }));
console.log("URL:", loginUrl, "\n");
console.log("Waiting for scan...");

let attempt = 0;
while (true) {
	await new Promise(r => setTimeout(r, 2000));
	attempt++;
	process.stdout.write(`\r[attempt ${attempt}] polling...`);

	const raw = await qr.poll(sdkSid, sessionCookies, "HK");
	if (!raw) continue;

	console.log("\nScan detected! Exchanging token...");
	const cookies = await qr.exchange(raw.success.login_token);

	const parsed = utils.parseSetCookie(cookies);
	console.log("\nSuccess!");
	console.log("PUUID  :", raw.success.puuid);
	console.log("Cookies:", cookies.map(c => c.split("=")[0]).join(", "));
	console.log("SSID   :", parsed["ssid"] ? "present" : "missing");
	break;
}
