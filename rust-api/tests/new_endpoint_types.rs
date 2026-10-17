use valorant_api::typing::{
    activities::SharedJoinLinkResponse, goldstars::*, mailbox::MailboxResponse,
};

#[test]
fn deserialize_documented_shapes() {
    let gs: GoldstarsResponse =
        serde_json::from_str(r#"[{"id":"745b27f0-4bc2-13a4-4ee7-77be323155c2","tempT":"MVP"}]"#)
            .unwrap();
    assert_eq!(gs[0].name, "MVP");

    let p: PlayerGoldstarsResponse = serde_json::from_str(r#"{"puuid":"p","version":32,
        "tempS":{"00000000-0000-0000-0000-000000000000":{"tempS":"00000000-0000-0000-0000-000000000000","tempA":{"g":{"id":"g","tempC":12,"tempB":24.000001}}}},
        "tempM":[{"id":"","tempG":1710822021429,"tempP":{"p":{"tempA":{"g":{"id":"g","tempV":49,"tempB":true}}}}},{"id":"","tempG":1,"tempP":{}}]}"#).unwrap();
    assert_eq!(p.matches.len(), 2);
    assert!(p.matches[0].players["p"].goldstars["g"].is_act_record);

    let link: SharedJoinLinkResponse = serde_json::from_str(r#"{"joinCode":"0000-0000-0000","smartUrl":"https://gg.riotgames.com/VAL?joinCode=0000-0000-0000","expiresAt":"2026-10-11T20:41:46.688Z","isActive":true}"#).unwrap();
    assert!(link.is_active);

    let mail: MailboxResponse = serde_json::from_str(r#"[{"mailId":"m","puuid":"p","message":"{\"category\":\"COMMS_ABUSE_TEXT\"}","product":"valorant","region":null,"tags":["ga-reporter-feedback-notification"],"mailType":"ACK_REQUIRED","state":"ACKNOWLEDGED","createdAt":1710822021429}]"#).unwrap();
    assert_eq!(mail[0].state, "ACKNOWLEDGED");
}

#[test]
fn deserialize_bloomline_and_friends() {
    use valorant_api::typing::{bloomline::*, local::PresencesResponse, player::*, store::*};

    let bl: BloomlinePlayerResponse = serde_json::from_str(r#"{"Subject":"p","Bonsais":[
        {"BonsaiID":"22697a3d-45bf-8dd7-4fec-84a9e28c69d7","Flourish":{},"TrackProgressList":[{"TrackID":"t"}]},
        {"BonsaiID":"0e38b510-41a8-5780-5e8f-568b2a4f2d6c","Flourish":{"ShortLevel":3,"PreviousShortLevel":4,"LongLevel":7,"FlourishID":"f","Points":21039,"PointsVersion":8},
         "NumberModules":[{"ModuleID":"m","NumberID":"00000000-0000-0000-0000-000000000000","Value":0}],"TrackProgressList":[{"TrackID":"t","TrackLevel":7}]}
    ],"LongGroupVersion":16}"#).unwrap();
    assert!(bl.Bonsais[0].Flourish.Points.is_none());
    assert_eq!(bl.Bonsais[1].Flourish.LongLevel, Some(7));

    let body = UpdateBloomlineBonsaiBody {
        bonsai_id: "b".into(),
        hype_id: "h".into(),
        background_id: "bg".into(),
        clip_id: "c".into(),
        border_id: "bd".into(),
        module_updates: vec![BloomlineModuleUpdate {
            id: "i".into(),
            kind: "t".into(),
            item: "x".into(),
        }],
    };
    let json = serde_json::to_string(&body).unwrap();
    assert!(
        json.contains(r#""bonsaiId":"b""#)
            && json.contains(r#""moduleUpdates":[{"iD":"i","type":"t","item":"x"}]"#)
    );

    let ri: PlayerRegionIndexResponse = serde_json::from_str(r#"{"subject":"p","platformGroup":"pc","seasonId":"s","regionData":{"map":{
        "regionId":"r","version":1,"topAgents":[{"agentId":"a"}],
        "values":{"winRate":0.5,"attackWinRate":0.4,"defenseWinRate":0.6,"tempValueF":210.5,"regionIndex":312,"totalGames":9,"computedFromValidSeasons":true},
        "deltaValues":{"winRate":0,"attackWinRate":0,"defenseWinRate":0,"tempValueF":0,"regionIndex":0,"totalGames":0,"computedFromValidSeasons":false},
        "bestMatch":{"matchId":"m","agentId":"a","actIndexBefore":0,"actIndexAfter":300,"tempValueF":250,"attackWinRate":1,"defenseWinRate":0.5,"outcome":"Win"},
        "matchHistory":[]}}}"#).unwrap();
    assert_eq!(ri.region_data["map"].values.region_index, 312.0);

    let order: GetOrderResponse = serde_json::from_str(r#"{"OrderID":"o","Status":"COMPLETE","OrderRewards":{"Skins":[{"RewardID":"r","Amount":1}]}}"#).unwrap();
    assert_eq!(order.OrderRewards["Skins"][0].Amount, 1);

    let pres: PresencesResponse = serde_json::from_str(r#"{"presences":[{"actor":null,"basic":"","game_name":"n","game_tag":"t","name":"n","pid":"p@x","private":null,"product":"valorant","puuid":"p","region":"ap","resource":"r","state":"chat","summary":"","time":1}]}"#).unwrap();
    assert_eq!(pres.presences[0].game_name, "n");
}
