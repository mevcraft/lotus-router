mod common;

use alloy_primitives::{address, utils::parse_ether, Address, Bytes, I256, U160, U256};
use common::{roundtrip, roundtrip_multi};
use lotus_router_encoder::{
    encode_actions, with_selector, Action, ActionBuilder, BBCDecoder, DecodeError,
    TAKE_ACTION_SELECTOR,
};

// ---------------------------------------------------------------------------
// Known vector test from README
// ---------------------------------------------------------------------------
#[test]
fn test_readme_swap_uni_v2_vector() {
    let pair = address!("0xB4e16d0168e52d35CaCD2c6185b44281Ec28C9Dc");
    let to = address!("0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266");
    let amount0_out = parse_ether("1").unwrap(); // 1 ether
    let amount1_out = U256::ZERO;
    let data = Bytes::from_static(b"deadbeef");

    let encoded = encode_actions(&[Action::SwapUniV2 {
        can_fail: false,
        pair,
        amount0_out,
        amount1_out,
        to,
        data,
    }]);

    let expected = alloy_primitives::hex::decode(
        "01\
         00\
         14\
         b4e16d0168e52d35cacd2c6185b44281ec28c9dc\
         08\
         0de0b6b3a7640000\
         00\
         14\
         f39fd6e51aad88f6f4ce6ab8827279cfffb92266\
         00000008\
         6465616462656566",
    )
    .unwrap();

    assert_eq!(encoded, expected);
}

// ---------------------------------------------------------------------------
// With selector
// ---------------------------------------------------------------------------
#[test]
fn test_with_selector() {
    let payload = vec![0x00]; // just a Halt
    let calldata = with_selector(&payload);
    assert_eq!(&calldata[..4], &TAKE_ACTION_SELECTOR);
    assert_eq!(&calldata[4..], &[0x00]);
}

// ---------------------------------------------------------------------------
// ActionBuilder
// ---------------------------------------------------------------------------
#[test]
fn test_action_builder() {
    let pair = address!("0xB4e16d0168e52d35CaCD2c6185b44281Ec28C9Dc");
    let to = address!("0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266");

    let calldata = ActionBuilder::new()
        .swap_uni_v2(
            false,
            pair,
            parse_ether("1").unwrap(),
            U256::ZERO,
            to,
            Bytes::from_static(b"deadbeef"),
        )
        .encode_with_selector();

    assert_eq!(&calldata[..4], &TAKE_ACTION_SELECTOR);

    let expected_payload = alloy_primitives::hex::decode(
        "01\
         00\
         14\
         b4e16d0168e52d35cacd2c6185b44281ec28c9dc\
         08\
         0de0b6b3a7640000\
         00\
         14\
         f39fd6e51aad88f6f4ce6ab8827279cfffb92266\
         00000008\
         6465616462656566",
    )
    .unwrap();
    assert_eq!(&calldata[4..], &expected_payload[..]);
}

// ---------------------------------------------------------------------------
// Round-trip tests for all action types
// ---------------------------------------------------------------------------
#[test]
fn test_roundtrip_halt() {
    roundtrip(Action::Halt);
}

#[test]
fn test_roundtrip_swap_uni_v2() {
    roundtrip(Action::SwapUniV2 {
        can_fail: true,
        pair: address!("0x00000000000000000000000000000000aabbccdd"),
        amount0_out: U256::from(0x45u64),
        amount1_out: U256::from(0x46u64),
        to: address!("0x00000000000000000000000000000000eeffaabb"),
        data: Bytes::from_static(&[0xde, 0xad, 0xbe, 0xef]),
    });
}

#[test]
fn test_roundtrip_swap_uni_v3() {
    roundtrip(Action::SwapUniV3 {
        can_fail: true,
        pool: address!("0x00000000000000000000000000000000aabbccdd"),
        recipient: address!("0x00000000000000000000000000000000eeffaabb"),
        zero_for_one: true,
        amount_specified: I256::try_from(0x02).unwrap(),
        sqrt_price_limit_x96: U160::from(0x03u64),
        data: Bytes::from_static(&[0xde, 0xad, 0xbe, 0xef]),
    });
}

#[test]
fn test_roundtrip_swap_uni_v3_negative() {
    roundtrip(Action::SwapUniV3 {
        can_fail: true,
        pool: address!("0x00000000000000000000000000000000aabbccdd"),
        recipient: address!("0x00000000000000000000000000000000eeffaabb"),
        zero_for_one: true,
        amount_specified: I256::try_from(-2).unwrap(),
        sqrt_price_limit_x96: U160::from(0x03u64),
        data: Bytes::from_static(&[0xde, 0xad, 0xbe, 0xef]),
    });
}

#[test]
fn test_roundtrip_flash_uni_v3() {
    roundtrip(Action::FlashUniV3 {
        can_fail: true,
        pool: address!("0x00000000000000000000000000000000aabbccdd"),
        recipient: address!("0x00000000000000000000000000000000eeffaabb"),
        amount0: U256::from(0x45u64),
        amount1: U256::from(0x46u64),
        data: Bytes::from_static(&[0xde, 0xad, 0xbe, 0xef]),
    });
}

#[test]
fn test_roundtrip_transfer_erc20() {
    roundtrip(Action::TransferERC20 {
        can_fail: true,
        token: address!("0x00000000000000000000000000000000aabbccdd"),
        receiver: address!("0x00000000000000000000000000000000eeffaabb"),
        amount: U256::from(0x45u64),
    });
}

#[test]
fn test_roundtrip_transfer_from_erc20() {
    roundtrip(Action::TransferFromERC20 {
        can_fail: true,
        token: address!("0x00000000000000000000000000000000aabbccdd"),
        sender: address!("0x00000000000000000000000000000000eeffaabb"),
        receiver: address!("0x00000000000000000000000000000000ccddeeff"),
        amount: U256::from(0x45u64),
    });
}

#[test]
fn test_roundtrip_transfer_from_erc721() {
    roundtrip(Action::TransferFromERC721 {
        can_fail: true,
        token: address!("0x00000000000000000000000000000000aabbccdd"),
        sender: address!("0x00000000000000000000000000000000eeffaabb"),
        receiver: address!("0x00000000000000000000000000000000ccddeeff"),
        token_id: U256::from(0x45u64),
    });
}

#[test]
fn test_roundtrip_transfer_erc6909() {
    roundtrip(Action::TransferERC6909 {
        can_fail: false,
        multitoken: address!("0x00000000000000000000000000000000aabbccdd"),
        receiver: address!("0x00000000000000000000000000000000eeffaabb"),
        token_id: U256::from(0x45u64),
        amount: U256::from(0x46u64),
    });
}

#[test]
fn test_roundtrip_transfer_from_erc6909() {
    roundtrip(Action::TransferFromERC6909 {
        can_fail: false,
        multitoken: address!("0x00000000000000000000000000000000aabbccdd"),
        sender: address!("0x00000000000000000000000000000000eeffaabb"),
        receiver: address!("0x00000000000000000000000000000000ccddeeff"),
        token_id: U256::from(0x45u64),
        amount: U256::from(0x46u64),
    });
}

#[test]
fn test_roundtrip_deposit_weth() {
    roundtrip(Action::DepositWETH {
        can_fail: false,
        weth: address!("0x00000000000000000000000000000000aabbccdd"),
        value: U256::from(0x45u64),
    });
}

#[test]
fn test_roundtrip_withdraw_weth() {
    roundtrip(Action::WithdrawWETH {
        can_fail: false,
        weth: address!("0x00000000000000000000000000000000aabbccdd"),
        value: U256::from(0x45u64),
    });
}

#[test]
fn test_roundtrip_dyn_call() {
    roundtrip(Action::DynCall {
        can_fail: false,
        target: address!("0x00000000000000000000000000000000aabbccdd"),
        value: U256::from(0x45u64),
        data: Bytes::from_static(&[0xde, 0xad, 0xbe, 0xef]),
    });
}

// ---------------------------------------------------------------------------
// Multi-action round-trip
// ---------------------------------------------------------------------------
#[test]
fn test_roundtrip_multi_action() {
    let actions = vec![
        Action::TransferERC20 {
            can_fail: false,
            token: address!("0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48"),
            receiver: address!("0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266"),
            amount: U256::from(1_000_000u64),
        },
        Action::SwapUniV2 {
            can_fail: false,
            pair: address!("0xB4e16d0168e52d35CaCD2c6185b44281Ec28C9Dc"),
            amount0_out: parse_ether("1").unwrap(),
            amount1_out: U256::ZERO,
            to: address!("0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266"),
            data: Bytes::new(),
        },
        Action::DepositWETH {
            can_fail: true,
            weth: address!("0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2"),
            value: parse_ether("1").unwrap(),
        },
    ];

    roundtrip_multi(actions);
}

// ---------------------------------------------------------------------------
// Edge cases
// ---------------------------------------------------------------------------
#[test]
fn test_zero_address_and_amount() {
    roundtrip(Action::TransferERC20 {
        can_fail: false,
        token: Address::ZERO,
        receiver: Address::ZERO,
        amount: U256::ZERO,
    });
}

#[test]
fn test_max_u256() {
    roundtrip(Action::TransferERC20 {
        can_fail: false,
        token: address!("0xffffffffffffffffffffffffffffffffffffffff"),
        receiver: address!("0xffffffffffffffffffffffffffffffffffffffff"),
        amount: U256::MAX,
    });
}

#[test]
fn test_i256_negative_roundtrip() {
    for val in [-1i64, -2, -127, -128, -129, -255, -256, -32768, -1_000_000] {
        roundtrip(Action::SwapUniV3 {
            can_fail: false,
            pool: address!("0x00000000000000000000000000000000aabbccdd"),
            recipient: address!("0x00000000000000000000000000000000eeffaabb"),
            zero_for_one: true,
            amount_specified: I256::try_from(val).unwrap(),
            sqrt_price_limit_x96: U160::from(1u64),
            data: Bytes::new(),
        });
    }
}

#[test]
fn test_empty_dynamic_data() {
    roundtrip(Action::SwapUniV2 {
        can_fail: false,
        pair: address!("0x00000000000000000000000000000000aabbccdd"),
        amount0_out: U256::from(1u64),
        amount1_out: U256::ZERO,
        to: address!("0x00000000000000000000000000000000eeffaabb"),
        data: Bytes::new(),
    });
}

// ---------------------------------------------------------------------------
// Decoder error paths
// ---------------------------------------------------------------------------
#[test]
fn test_decode_empty_input() {
    let mut decoder = BBCDecoder::new(&[]);
    let actions = decoder.decode_all().unwrap();
    assert!(actions.is_empty());
}

#[test]
fn test_decode_invalid_opcode() {
    let mut decoder = BBCDecoder::new(&[0xff]);
    let err = decoder.decode_all().unwrap_err();
    assert_eq!(err, DecodeError::InvalidOpcode(0xff));
}

#[test]
fn test_decode_truncated_action() {
    // SwapUniV2 opcode + canFail, then EOF mid-action
    let mut decoder = BBCDecoder::new(&[0x01, 0x00]);
    let err = decoder.decode_all().unwrap_err();
    assert_eq!(err, DecodeError::UnexpectedEof);
}

#[test]
fn test_decode_invalid_address_length() {
    // TransferERC20 opcode + canFail=0 + address length=21 (invalid, max 20)
    let mut decoder = BBCDecoder::new(&[0x04, 0x00, 21]);
    let err = decoder.decode_all().unwrap_err();
    assert_eq!(err, DecodeError::InvalidLength);
}

#[test]
fn test_decode_invalid_u256_length() {
    // TransferERC20: opcode + canFail + valid token(len=0) + valid receiver(len=0) + amount len=33
    let mut decoder = BBCDecoder::new(&[0x04, 0x00, 0x00, 0x00, 33]);
    let err = decoder.decode_all().unwrap_err();
    assert_eq!(err, DecodeError::InvalidLength);
}

#[test]
fn test_decode_truncated_dynamic_bytes() {
    // DynCall: opcode + canFail + target(len=0) + value(len=0) + data length=0x00000008 but no data
    let mut decoder = BBCDecoder::new(&[0x0b, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x08]);
    let err = decoder.decode_all().unwrap_err();
    assert_eq!(err, DecodeError::UnexpectedEof);
}
