import type { IqObject } from "../models/iq";
import type { QueryObject, QueryTypes } from "../models/query";

export const formatIq = (iqData: IqObject): IqOutput => {
    const { from, to, type, id, query, ...other } = iqData;
    return {
        type,
        queryType: query?.xmlns ?? "jabber:iq:riotgames:roster",
        query,
    };
};

export interface IqOutput {
    /* sender: JidObject;
    recipient: JidObject; */
    queryType: QueryTypes;
    type: string;
    query?: QueryObject;
    /* id: string | null;
    [propName: string]: any; */
}