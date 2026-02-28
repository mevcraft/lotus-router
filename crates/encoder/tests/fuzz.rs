mod common;

use alloy_primitives::{Address, Bytes, I256, U160, U256};
use common::{roundtrip, roundtrip_multi};
use lotus_router_encoder::Action;
use proptest::prelude::*;

fn any_address() -> impl Strategy<Value = Address> {
    any::<[u8; 20]>().prop_map(Address::from)
}

fn any_u256() -> impl Strategy<Value = U256> {
    any::<[u8; 32]>().prop_map(|b| U256::from_be_bytes(b))
}

fn any_u160() -> impl Strategy<Value = U160> {
    any::<[u8; 20]>().prop_map(|b| U160::from_be_bytes(b))
}

fn any_i256() -> impl Strategy<Value = I256> {
    any::<[u8; 32]>().prop_map(|b| I256::from_be_bytes(b))
}

fn any_bytes() -> impl Strategy<Value = Bytes> {
    prop::collection::vec(any::<u8>(), 0..256).prop_map(Bytes::from)
}

prop_compose! {
    fn any_swap_uni_v2()(
        can_fail in any::<bool>(),
        pair in any_address(),
        amount0_out in any_u256(),
        amount1_out in any_u256(),
        to in any_address(),
        data in any_bytes(),
    ) -> Action {
        Action::SwapUniV2 { can_fail, pair, amount0_out, amount1_out, to, data }
    }
}

prop_compose! {
    fn any_swap_uni_v3()(
        can_fail in any::<bool>(),
        pool in any_address(),
        recipient in any_address(),
        zero_for_one in any::<bool>(),
        amount_specified in any_i256(),
        sqrt_price_limit_x96 in any_u160(),
        data in any_bytes(),
    ) -> Action {
        Action::SwapUniV3 {
            can_fail, pool, recipient, zero_for_one,
            amount_specified, sqrt_price_limit_x96, data,
        }
    }
}

prop_compose! {
    fn any_flash_uni_v3()(
        can_fail in any::<bool>(),
        pool in any_address(),
        recipient in any_address(),
        amount0 in any_u256(),
        amount1 in any_u256(),
        data in any_bytes(),
    ) -> Action {
        Action::FlashUniV3 { can_fail, pool, recipient, amount0, amount1, data }
    }
}

prop_compose! {
    fn any_transfer_erc20()(
        can_fail in any::<bool>(),
        token in any_address(),
        receiver in any_address(),
        amount in any_u256(),
    ) -> Action {
        Action::TransferERC20 { can_fail, token, receiver, amount }
    }
}

prop_compose! {
    fn any_transfer_from_erc20()(
        can_fail in any::<bool>(),
        token in any_address(),
        sender in any_address(),
        receiver in any_address(),
        amount in any_u256(),
    ) -> Action {
        Action::TransferFromERC20 { can_fail, token, sender, receiver, amount }
    }
}

prop_compose! {
    fn any_transfer_from_erc721()(
        can_fail in any::<bool>(),
        token in any_address(),
        sender in any_address(),
        receiver in any_address(),
        token_id in any_u256(),
    ) -> Action {
        Action::TransferFromERC721 { can_fail, token, sender, receiver, token_id }
    }
}

prop_compose! {
    fn any_transfer_erc6909()(
        can_fail in any::<bool>(),
        multitoken in any_address(),
        receiver in any_address(),
        token_id in any_u256(),
        amount in any_u256(),
    ) -> Action {
        Action::TransferERC6909 { can_fail, multitoken, receiver, token_id, amount }
    }
}

prop_compose! {
    fn any_transfer_from_erc6909()(
        can_fail in any::<bool>(),
        multitoken in any_address(),
        sender in any_address(),
        receiver in any_address(),
        token_id in any_u256(),
        amount in any_u256(),
    ) -> Action {
        Action::TransferFromERC6909 {
            can_fail, multitoken, sender, receiver, token_id, amount,
        }
    }
}

prop_compose! {
    fn any_deposit_weth()(
        can_fail in any::<bool>(),
        weth in any_address(),
        value in any_u256(),
    ) -> Action {
        Action::DepositWETH { can_fail, weth, value }
    }
}

prop_compose! {
    fn any_withdraw_weth()(
        can_fail in any::<bool>(),
        weth in any_address(),
        value in any_u256(),
    ) -> Action {
        Action::WithdrawWETH { can_fail, weth, value }
    }
}

prop_compose! {
    fn any_dyn_call()(
        can_fail in any::<bool>(),
        target in any_address(),
        value in any_u256(),
        data in any_bytes(),
    ) -> Action {
        Action::DynCall { can_fail, target, value, data }
    }
}

/// Generate a random action (excluding Halt, which would stop decoding).
fn any_action() -> impl Strategy<Value = Action> {
    prop_oneof![
        any_swap_uni_v2(),
        any_swap_uni_v3(),
        any_flash_uni_v3(),
        any_transfer_erc20(),
        any_transfer_from_erc20(),
        any_transfer_from_erc721(),
        any_transfer_erc6909(),
        any_transfer_from_erc6909(),
        any_deposit_weth(),
        any_withdraw_weth(),
        any_dyn_call(),
    ]
}

proptest! {
    #[test]
    fn fuzz_single_action(action in any_action()) {
        roundtrip(action);
    }

    #[test]
    fn fuzz_multi_action(
        actions in prop::collection::vec(any_action(), 1..8),
    ) {
        roundtrip_multi(actions);
    }
}
