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
