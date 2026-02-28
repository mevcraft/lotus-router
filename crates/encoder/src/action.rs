use alloy_primitives::{Address, Bytes, I256, U160, U256};

/// Opcodes for the Lotus Router, matching the Solidity `Action` enum.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opcode {
    Halt = 0x00,
    SwapUniV2 = 0x01,
    SwapUniV3 = 0x02,
    FlashUniV3 = 0x03,
    TransferERC20 = 0x04,
    TransferFromERC20 = 0x05,
    TransferFromERC721 = 0x06,
    TransferERC6909 = 0x07,
    TransferFromERC6909 = 0x08,
    DepositWETH = 0x09,
    WithdrawWETH = 0x0a,
    DynCall = 0x0b,
}

impl TryFrom<u8> for Opcode {
    type Error = u8;

    fn try_from(val: u8) -> Result<Self, u8> {
        match val {
            0x00 => Ok(Self::Halt),
            0x01 => Ok(Self::SwapUniV2),
            0x02 => Ok(Self::SwapUniV3),
            0x03 => Ok(Self::FlashUniV3),
            0x04 => Ok(Self::TransferERC20),
            0x05 => Ok(Self::TransferFromERC20),
            0x06 => Ok(Self::TransferFromERC721),
            0x07 => Ok(Self::TransferERC6909),
            0x08 => Ok(Self::TransferFromERC6909),
            0x09 => Ok(Self::DepositWETH),
            0x0a => Ok(Self::WithdrawWETH),
            0x0b => Ok(Self::DynCall),
            other => Err(other),
        }
    }
}

/// A single action in a Lotus Router batch, with all its parameters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Halt,

    SwapUniV2 {
        can_fail: bool,
        pair: Address,
        amount0_out: U256,
        amount1_out: U256,
        to: Address,
        data: Bytes,
    },

    SwapUniV3 {
        can_fail: bool,
        pool: Address,
        recipient: Address,
        zero_for_one: bool,
        amount_specified: I256,
        sqrt_price_limit_x96: U160,
        data: Bytes,
    },

    FlashUniV3 {
        can_fail: bool,
        pool: Address,
        recipient: Address,
        amount0: U256,
        amount1: U256,
        data: Bytes,
    },

    TransferERC20 {
        can_fail: bool,
        token: Address,
        receiver: Address,
        amount: U256,
    },

    TransferFromERC20 {
        can_fail: bool,
        token: Address,
        sender: Address,
        receiver: Address,
        amount: U256,
    },

    TransferFromERC721 {
        can_fail: bool,
        token: Address,
        sender: Address,
        receiver: Address,
        token_id: U256,
    },

    TransferERC6909 {
        can_fail: bool,
        multitoken: Address,
        receiver: Address,
        token_id: U256,
        amount: U256,
    },

    TransferFromERC6909 {
        can_fail: bool,
        multitoken: Address,
        sender: Address,
        receiver: Address,
        token_id: U256,
        amount: U256,
    },

    DepositWETH {
        can_fail: bool,
        weth: Address,
        value: U256,
    },

    WithdrawWETH {
        can_fail: bool,
        weth: Address,
        value: U256,
    },

    DynCall {
        can_fail: bool,
        target: Address,
        value: U256,
        data: Bytes,
    },
}

impl Action {
    /// Returns the opcode for this action.
    pub fn opcode(&self) -> Opcode {
        match self {
            Self::Halt => Opcode::Halt,
            Self::SwapUniV2 { .. } => Opcode::SwapUniV2,
            Self::SwapUniV3 { .. } => Opcode::SwapUniV3,
            Self::FlashUniV3 { .. } => Opcode::FlashUniV3,
            Self::TransferERC20 { .. } => Opcode::TransferERC20,
            Self::TransferFromERC20 { .. } => Opcode::TransferFromERC20,
            Self::TransferFromERC721 { .. } => Opcode::TransferFromERC721,
            Self::TransferERC6909 { .. } => Opcode::TransferERC6909,
            Self::TransferFromERC6909 { .. } => Opcode::TransferFromERC6909,
            Self::DepositWETH { .. } => Opcode::DepositWETH,
            Self::WithdrawWETH { .. } => Opcode::WithdrawWETH,
            Self::DynCall { .. } => Opcode::DynCall,
        }
    }
}
