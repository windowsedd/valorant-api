export { API } from "./core/api";
export { ValError } from "./core/error";
export { QRAuth } from "./core/qr-auth";
export { VLR } from "./vlr/index";
export type {
	VlrRegion,
	VlrPlayerStat,
	VlrRankedTeam,
	VlrEvent,
	VlrEventDetail,
	VlrMatchPreview,
	VlrMatchPlayer,
	VlrMatchMap,
	VlrRound,
	VlrMatchDetail,
} from "./vlr/type";
export type { region } from "./types/api";
export { ItemType } from "./types/ItemType";
export * as utils from "./utils";
export * as xmpp from "./xmpp/index";
export * as local from "./core/local";
export * from "./typing/index";

import pkg from "../package.json";
export const version: string = pkg.version;
