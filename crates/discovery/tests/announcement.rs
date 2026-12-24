use teasup_discovery::AgentAnnouncement;

#[test]
fn announcement_json_roundtrip() {
    let a = AgentAnnouncement {
        id: "dev-1".into(),
        name: "pc-01".into(),
        port: 11100,
        fingerprint: "abc".into(),
        version: "0.1".into(),
        address: "192.168.1.21".into(),
    };
    let j = a.to_json();
    let back = AgentAnnouncement::from_json(&j).unwrap();
    assert_eq!(a, back);
}
