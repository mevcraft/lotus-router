use alloy_primitives::{Address, Bytes, I256, U160, U256};

use crate::action::Action;
use crate::byte_len::{byte_len_i256, byte_len_u256};

/// The entry point selector for `takeAction()` on the Lotus Router.
pub const TAKE_ACTION_SELECTOR: [u8; 4] = [0x19, 0xff, 0x80, 0x34];

/// Encode a sequence of actions into BBC-encoded bytes (without selector).
pub fn encode_actions(actions: &[Action]) -> Vec<u8> {
    let mut buf = Vec::new();
    for action in actions {
        encode_action(&mut buf, action);
    }
    buf
}

/// Prepend the `takeAction` selector to encoded payload for direct contract calls.
pub fn with_selector(encoded: &[u8]) -> Vec<u8> {
    let mut calldata = Vec::with_capacity(4 + encoded.len());
    calldata.extend_from_slice(&TAKE_ACTION_SELECTOR);
    calldata.extend_from_slice(encoded);
    calldata
}

fn write_bool(buf: &mut Vec<u8>, val: bool) {
    buf.push(if val { 0x01 } else { 0x00 });
}

fn write_address(buf: &mut Vec<u8>, addr: Address) {
    write_u160(buf, U160::from_be_bytes(addr.into_array()));
}

fn write_u256(buf: &mut Vec<u8>, val: U256) {
    let len = byte_len_u256(val);
    buf.push(len);
    if len > 0 {
        let bytes = val.to_be_bytes::<32>();
        let start = 32 - len as usize;
        buf.extend_from_slice(&bytes[start..]);
    }
}

fn write_i256(buf: &mut Vec<u8>, val: I256) {
    let len = byte_len_i256(val);
    buf.push(len);
    if len > 0 {
        let bytes = val.to_be_bytes::<32>();
        let start = 32 - len as usize;
        buf.extend_from_slice(&bytes[start..]);
    }
}

fn write_bytes(buf: &mut Vec<u8>, data: &[u8]) {
    let len: u32 = data
        .len()
        .try_into()
        .expect("dynamic bytes length exceeds u32::MAX");
    buf.extend_from_slice(&len.to_be_bytes());
    buf.extend_from_slice(data);
}

fn write_u160(buf: &mut Vec<u8>, val: U160) {
    write_u256(buf, U256::from(val));
}

fn encode_action(buf: &mut Vec<u8>, action: &Action) {
    buf.push(action.opcode() as u8);

    match action {
        Action::Halt => {}
        Action::SwapUniV2 {
            can_fail,
            pair,
            amount0_out,
            amount1_out,
            to,
            data,
        } => {
            write_bool(buf, *can_fail);
            write_address(buf, *pair);
            write_u256(buf, *amount0_out);
            write_u256(buf, *amount1_out);
            write_address(buf, *to);
            write_bytes(buf, data);
        }
        Action::SwapUniV3 {
            can_fail,
            pool,
            recipient,
            zero_for_one,
            amount_specified,
            sqrt_price_limit_x96,
            data,
        } => {
            write_bool(buf, *can_fail);
            write_address(buf, *pool);
            write_address(buf, *recipient);
            write_bool(buf, *zero_for_one);
            write_i256(buf, *amount_specified);
            write_u160(buf, *sqrt_price_limit_x96);
            write_bytes(buf, data);
        }
        Action::FlashUniV3 {
            can_fail,
            pool,
            recipient,
            amount0,
            amount1,
            data,
        } => {
            write_bool(buf, *can_fail);
            write_address(buf, *pool);
            write_address(buf, *recipient);
            write_u256(buf, *amount0);
            write_u256(buf, *amount1);
            write_bytes(buf, data);
        }
        Action::TransferERC20 {
            can_fail,
            token,
            receiver,
            amount,
        } => {
            write_bool(buf, *can_fail);
            write_address(buf, *token);
            write_address(buf, *receiver);
            write_u256(buf, *amount);
        }
        Action::TransferFromERC20 {
            can_fail,
            token,
            sender,
            receiver,
            amount,
        } => {
            write_bool(buf, *can_fail);
            write_address(buf, *token);
            write_address(buf, *sender);
            write_address(buf, *receiver);
            write_u256(buf, *amount);
        }
        Action::TransferFromERC721 {
            can_fail,
            token,
            sender,
            receiver,
            token_id,
        } => {
            write_bool(buf, *can_fail);
            write_address(buf, *token);
            write_address(buf, *sender);
            write_address(buf, *receiver);
            write_u256(buf, *token_id);
        }
        Action::TransferERC6909 {
            can_fail,
            multitoken,
            receiver,
            token_id,
            amount,
        } => {
            write_bool(buf, *can_fail);
            write_address(buf, *multitoken);
            write_address(buf, *receiver);
            write_u256(buf, *token_id);
            write_u256(buf, *amount);
        }
        Action::TransferFromERC6909 {
            can_fail,
            multitoken,
            sender,
            receiver,
            token_id,
            amount,
        } => {
            write_bool(buf, *can_fail);
            write_address(buf, *multitoken);
            write_address(buf, *sender);
            write_address(buf, *receiver);
            write_u256(buf, *token_id);
            write_u256(buf, *amount);
        }
        Action::DepositWETH {
            can_fail,
            weth,
            value,
        } => {
            write_bool(buf, *can_fail);
            write_address(buf, *weth);
            write_u256(buf, *value);
        }
        Action::WithdrawWETH {
            can_fail,
            weth,
            value,
        } => {
            write_bool(buf, *can_fail);
            write_address(buf, *weth);
            write_u256(buf, *value);
        }
        Action::DynCall {
            can_fail,
            target,
            value,
            data,
        } => {
            write_bool(buf, *can_fail);
            write_address(buf, *target);
            write_u256(buf, *value);
            write_bytes(buf, data);
        }
    }
}

/// Builder for constructing Lotus Router calldata with a chain API.
#[derive(Debug, Default)]
pub struct ActionBuilder {
    actions: Vec<Action>,
}

impl ActionBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn halt(mut self) -> Self {
        self.actions.push(Action::Halt);
        self
    }

    pub fn swap_uni_v2(
        mut self,
        can_fail: bool,
        pair: Address,
        amount0_out: U256,
        amount1_out: U256,
        to: Address,
        data: Bytes,
    ) -> Self {
        self.actions.push(Action::SwapUniV2 {
            can_fail,
            pair,
            amount0_out,
            amount1_out,
            to,
            data,
        });
        self
    }

    #[allow(clippy::too_many_arguments)]
    pub fn swap_uni_v3(
        mut self,
        can_fail: bool,
        pool: Address,
        recipient: Address,
        zero_for_one: bool,
        amount_specified: I256,
        sqrt_price_limit_x96: U160,
        data: Bytes,
    ) -> Self {
        self.actions.push(Action::SwapUniV3 {
            can_fail,
            pool,
            recipient,
            zero_for_one,
            amount_specified,
            sqrt_price_limit_x96,
            data,
        });
        self
    }

    pub fn flash_uni_v3(
        mut self,
        can_fail: bool,
        pool: Address,
        recipient: Address,
        amount0: U256,
        amount1: U256,
        data: Bytes,
    ) -> Self {
        self.actions.push(Action::FlashUniV3 {
            can_fail,
            pool,
            recipient,
            amount0,
            amount1,
            data,
        });
        self
    }

    pub fn transfer_erc20(
        mut self,
        can_fail: bool,
        token: Address,
        receiver: Address,
        amount: U256,
    ) -> Self {
        self.actions.push(Action::TransferERC20 {
            can_fail,
            token,
            receiver,
            amount,
        });
        self
    }

    pub fn transfer_from_erc20(
        mut self,
        can_fail: bool,
        token: Address,
        sender: Address,
        receiver: Address,
        amount: U256,
    ) -> Self {
        self.actions.push(Action::TransferFromERC20 {
            can_fail,
            token,
            sender,
            receiver,
            amount,
        });
        self
    }

    pub fn transfer_from_erc721(
        mut self,
        can_fail: bool,
        token: Address,
        sender: Address,
        receiver: Address,
        token_id: U256,
    ) -> Self {
        self.actions.push(Action::TransferFromERC721 {
            can_fail,
            token,
            sender,
            receiver,
            token_id,
        });
        self
    }

    pub fn transfer_erc6909(
        mut self,
        can_fail: bool,
        multitoken: Address,
        receiver: Address,
        token_id: U256,
        amount: U256,
    ) -> Self {
        self.actions.push(Action::TransferERC6909 {
            can_fail,
            multitoken,
            receiver,
            token_id,
            amount,
        });
        self
    }

    pub fn transfer_from_erc6909(
        mut self,
        can_fail: bool,
        multitoken: Address,
        sender: Address,
        receiver: Address,
        token_id: U256,
        amount: U256,
    ) -> Self {
        self.actions.push(Action::TransferFromERC6909 {
            can_fail,
            multitoken,
            sender,
            receiver,
            token_id,
            amount,
        });
        self
    }

    pub fn deposit_weth(mut self, can_fail: bool, weth: Address, value: U256) -> Self {
        self.actions.push(Action::DepositWETH {
            can_fail,
            weth,
            value,
        });
        self
    }

    pub fn withdraw_weth(mut self, can_fail: bool, weth: Address, value: U256) -> Self {
        self.actions.push(Action::WithdrawWETH {
            can_fail,
            weth,
            value,
        });
        self
    }

    pub fn dyn_call(mut self, can_fail: bool, target: Address, value: U256, data: Bytes) -> Self {
        self.actions.push(Action::DynCall {
            can_fail,
            target,
            value,
            data,
        });
        self
    }

    /// Encode all queued actions into raw BBC payload (no selector).
    pub fn encode(self) -> Vec<u8> {
        encode_actions(&self.actions)
    }

    /// Encode all queued actions with the `takeAction` selector prepended.
    pub fn encode_with_selector(self) -> Vec<u8> {
        with_selector(&self.encode())
    }
}
