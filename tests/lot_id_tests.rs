use tantra_core::LotId;

#[test]
fn lot_id_roundtrips_as_transparent_string() {
    let id = LotId::new("L1:DM:a1");
    assert_eq!(serde_json::to_string(&id).unwrap(), "\"L1:DM:a1\"");
    assert_eq!(
        serde_json::from_str::<LotId>("\"L1\"").unwrap(),
        LotId::from("L1")
    );
    assert_eq!(id.as_str(), "L1:DM:a1");
    assert_eq!(id.to_string(), "L1:DM:a1");
}
