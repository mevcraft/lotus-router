use alloy_primitives::{Address, Bytes, I256, U160, U256};

use crate::action::{Action, Opcode};

/// Errors that can occur during BBC decoding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    /// Unexpected end of input.
    UnexpectedEof,
    /// Invalid opcode byte.
    InvalidOpcode(u8),
    /// Invalid byte length prefix (> 32 for U256/I256, > 20 for Address).
    InvalidLength,
}

impl core::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::UnexpectedEof => write!(f, "unexpected end of input"),
            Self::InvalidOpcode(op) => write!(f, "invalid opcode: 0x{op:02x}"),
            Self::InvalidLength => write!(f, "invalid byte length prefix"),
        }
    }
}

impl std::error::Error for DecodeError {}

/// BBC decoder that consumes a byte slice and produces `Action`s.
pub struct BBCDecoder<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> BBCDecoder<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    /// Decode all actions until a Halt or end of data.
    pub fn decode_all(&mut self) -> Result<Vec<Action>, DecodeError> {
        let mut actions = Vec::new();
        while self.pos < self.data.len() {
            let action = self.decode_one()?;
            let is_halt = matches!(action, Action::Halt);
            actions.push(action);
            if is_halt {
                break;
            }
        }
        Ok(actions)
    }

    fn decode_one(&mut self) -> Result<Action, DecodeError> {
        let opcode_byte = self.read_u8()?;
        let opcode = Opcode::try_from(opcode_byte).map_err(DecodeError::InvalidOpcode)?;

        match opcode {
            Opcode::Halt => Ok(Action::Halt),

            Opcode::SwapUniV2 => {
                let can_fail = self.read_bool()?;
                let pair = self.read_address()?;
                let amount0_out = self.read_u256()?;
                let amount1_out = self.read_u256()?;
                let to = self.read_address()?;
                let data = self.read_bytes()?;
                Ok(Action::SwapUniV2 {
                    can_fail,
                    pair,
                    amount0_out,
                    amount1_out,
                    to,
                    data,
                })
            }

            Opcode::SwapUniV3 => {
                let can_fail = self.read_bool()?;
                let pool = self.read_address()?;
                let recipient = self.read_address()?;
                let zero_for_one = self.read_bool()?;
                let amount_specified = self.read_i256()?;
                let sqrt_price_limit_x96 = self.read_u160()?;
                let data = self.read_bytes()?;
                Ok(Action::SwapUniV3 {
                    can_fail,
                    pool,
                    recipient,
                    zero_for_one,
                    amount_specified,
                    sqrt_price_limit_x96,
                    data,
                })
            }

            Opcode::FlashUniV3 => {
                let can_fail = self.read_bool()?;
                let pool = self.read_address()?;
                let recipient = self.read_address()?;
                let amount0 = self.read_u256()?;
                let amount1 = self.read_u256()?;
                let data = self.read_bytes()?;
                Ok(Action::FlashUniV3 {
                    can_fail,
                    pool,
                    recipient,
                    amount0,
                    amount1,
                    data,
                })
            }

            Opcode::TransferERC20 => {
                let can_fail = self.read_bool()?;
                let token = self.read_address()?;
                let receiver = self.read_address()?;
                let amount = self.read_u256()?;
                Ok(Action::TransferERC20 {
                    can_fail,
                    token,
                    receiver,
                    amount,
                })
            }

            Opcode::TransferFromERC20 => {
                let can_fail = self.read_bool()?;
                let token = self.read_address()?;
                let sender = self.read_address()?;
                let receiver = self.read_address()?;
                let amount = self.read_u256()?;
                Ok(Action::TransferFromERC20 {
                    can_fail,
                    token,
                    sender,
                    receiver,
                    amount,
                })
            }

            Opcode::TransferFromERC721 => {
                let can_fail = self.read_bool()?;
                let token = self.read_address()?;
                let sender = self.read_address()?;
                let receiver = self.read_address()?;
                let token_id = self.read_u256()?;
                Ok(Action::TransferFromERC721 {
                    can_fail,
                    token,
                    sender,
                    receiver,
                    token_id,
                })
            }

            Opcode::TransferERC6909 => {
                let can_fail = self.read_bool()?;
                let multitoken = self.read_address()?;
                let receiver = self.read_address()?;
                let token_id = self.read_u256()?;
                let amount = self.read_u256()?;
                Ok(Action::TransferERC6909 {
                    can_fail,
                    multitoken,
                    receiver,
                    token_id,
                    amount,
                })
            }

            Opcode::TransferFromERC6909 => {
                let can_fail = self.read_bool()?;
                let multitoken = self.read_address()?;
                let sender = self.read_address()?;
                let receiver = self.read_address()?;
                let token_id = self.read_u256()?;
                let amount = self.read_u256()?;
                Ok(Action::TransferFromERC6909 {
                    can_fail,
                    multitoken,
                    sender,
                    receiver,
                    token_id,
                    amount,
                })
            }

            Opcode::DepositWETH => {
                let can_fail = self.read_bool()?;
                let weth = self.read_address()?;
                let value = self.read_u256()?;
                Ok(Action::DepositWETH {
                    can_fail,
                    weth,
                    value,
                })
            }

            Opcode::WithdrawWETH => {
                let can_fail = self.read_bool()?;
                let weth = self.read_address()?;
                let value = self.read_u256()?;
                Ok(Action::WithdrawWETH {
                    can_fail,
                    weth,
                    value,
                })
            }

            Opcode::DynCall => {
                let can_fail = self.read_bool()?;
                let target = self.read_address()?;
                let value = self.read_u256()?;
                let data = self.read_bytes()?;
                Ok(Action::DynCall {
                    can_fail,
                    target,
                    value,
                    data,
                })
            }
        }
    }

    fn read_u8(&mut self) -> Result<u8, DecodeError> {
        if self.pos >= self.data.len() {
            return Err(DecodeError::UnexpectedEof);
        }
        let val = self.data[self.pos];
        self.pos += 1;
        Ok(val)
    }

    fn read_bool(&mut self) -> Result<bool, DecodeError> {
        Ok(self.read_u8()? != 0)
    }

    fn read_u160(&mut self) -> Result<U160, DecodeError> {
        let len = self.read_u8()? as usize;
        if len > 20 {
            return Err(DecodeError::InvalidLength);
        }
        if len == 0 {
            return Ok(U160::ZERO);
        }
        if self.pos + len > self.data.len() {
            return Err(DecodeError::UnexpectedEof);
        }
        let bytes = &self.data[self.pos..self.pos + len];
        self.pos += len;

        let mut full = [0u8; 20];
        full[20 - len..].copy_from_slice(bytes);
        Ok(U160::from_be_bytes(full))
    }

    fn read_address(&mut self) -> Result<Address, DecodeError> {
        let val = self.read_u160()?;
        Ok(Address::from(val.to_be_bytes::<20>()))
    }

    fn read_u256(&mut self) -> Result<U256, DecodeError> {
        let len = self.read_u8()? as usize;
        if len > 32 {
            return Err(DecodeError::InvalidLength);
        }
        if len == 0 {
            return Ok(U256::ZERO);
        }
        if self.pos + len > self.data.len() {
            return Err(DecodeError::UnexpectedEof);
        }
        let bytes = &self.data[self.pos..self.pos + len];
        self.pos += len;

        let mut full = [0u8; 32];
        full[32 - len..].copy_from_slice(bytes);
        Ok(U256::from_be_bytes(full))
    }

    /// Read an I256 with sign extension, replicating the EVM `signextend` opcode.
    fn read_i256(&mut self) -> Result<I256, DecodeError> {
        let len = self.read_u8()? as usize;
        if len > 32 {
            return Err(DecodeError::InvalidLength);
        }
        if len == 0 {
            return Ok(I256::ZERO);
        }
        if self.pos + len > self.data.len() {
            return Err(DecodeError::UnexpectedEof);
        }
        let bytes = &self.data[self.pos..self.pos + len];
        self.pos += len;

        // Sign extend: check the highest bit of the encoded bytes
        let negative = bytes[0] & 0x80 != 0;
        let mut full = if negative { [0xffu8; 32] } else { [0u8; 32] };
        full[32 - len..].copy_from_slice(bytes);
        Ok(I256::from_be_bytes(full))
    }

    fn read_bytes(&mut self) -> Result<Bytes, DecodeError> {
        if self.pos + 4 > self.data.len() {
            return Err(DecodeError::UnexpectedEof);
        }
        let len_bytes: [u8; 4] = self.data[self.pos..self.pos + 4].try_into().unwrap();
        let len = u32::from_be_bytes(len_bytes) as usize;
        self.pos += 4;

        if self.pos + len > self.data.len() {
            return Err(DecodeError::UnexpectedEof);
        }
        let bytes = self.data[self.pos..self.pos + len].to_vec();
        self.pos += len;
        Ok(Bytes::from(bytes))
    }
}
