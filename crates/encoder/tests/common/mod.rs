use lotus_router_encoder::{encode_actions, Action, BBCDecoder};

pub fn roundtrip(action: Action) {
    let encoded = encode_actions(&[action.clone()]);
    let mut decoder = BBCDecoder::new(&encoded);
    let decoded = decoder.decode_all().unwrap();
    assert_eq!(decoded.len(), 1);
    assert_eq!(decoded[0], action);
}

pub fn roundtrip_multi(actions: Vec<Action>) {
    let encoded = encode_actions(&actions);
    let mut decoder = BBCDecoder::new(&encoded);
    let decoded = decoder.decode_all().unwrap();
    assert_eq!(decoded, actions);
}
