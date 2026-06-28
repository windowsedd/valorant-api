export { TwoCaptchaSolver, CapSolverSolver } from "./services";
export { CaptchaSolver } from "./struct";

import http from "http";
import { readFileSync } from "fs";
import { dirname, join } from "path";
import { fileURLToPath } from "url";
import open from "open";
import { CaptchaSolver } from "./struct";
import { HCaptchaTimeoutException } from "./exceptions";

const __dirname = dirname(fileURLToPath(import.meta.url));

export class WebServerSolver extends CaptchaSolver {
    constructor(
        private timeout = 120_000,
        private domain = "authenticate.riotgames.com",
    ) {
        super();
    }

    override token(rqdata: string, siteKey: string): Promise<string> {
        return new Promise((resolve, reject) => {
            const html = readFileSync(join(__dirname, "assets", "captcha.html"), "utf-8")
                .replace("SITE_KEY", siteKey)
                .replace("HOST", this.domain);

            const server = http.createServer((req, res) => {
                const cors = {
                    "Access-Control-Allow-Origin":  "*",
                    "Access-Control-Allow-Methods": "GET, POST, OPTIONS",
                };

                if (req.method === "OPTIONS") {
                    res.writeHead(204, cors);
                    res.end();
                } else if (req.method === "GET" && req.url === "/") {
                    res.writeHead(200, { ...cors, "Content-Type": "text/html" });
                    res.end(html);
                } else if (req.method === "GET" && req.url === "/rqdata") {
                    res.writeHead(200, { ...cors, "Content-Type": "text/plain" });
                    res.end(rqdata);
                } else if (req.method === "POST" && req.url === "/token") {
                    let body = "";
                    req.on("data", chunk => (body += chunk));
                    req.on("end", () => {
                        // Any non-empty payload is a valid hCaptcha token (they start with
                        // P0_, P1_, E0_, …); only reject an empty submission.
                        if (!body.trim()) {
                            res.writeHead(400, cors);
                            res.end("Bad token");
                            return;
                        }
                        res.writeHead(200, cors);
                        res.end("OK");
                        server.close(() => resolve(body));
                    });
                } else {
                    res.writeHead(404, cors);
                    res.end();
                }
            });

            const timer = setTimeout(() => {
                server.close(() => reject(new HCaptchaTimeoutException()));
            }, this.timeout);

            server.on("close", () => clearTimeout(timer));
            server.on("error", err => { clearTimeout(timer); reject(err); });

            server.listen(0, "127.0.0.1", () => {
                const { port } = server.address() as { port: number };
                const url = `http://127.0.0.1:${port}`;
                // Fall back to printing the URL when a browser can't be opened (headless/SSH/WSL).
                console.log(`Solve the captcha at: ${url}`);
                open(url).catch(() => {});
            });
        });
    }
}
