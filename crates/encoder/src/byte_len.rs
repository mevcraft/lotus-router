use alloy_primitives::{Address, I256, U256};

/// Returns the minimum number of bytes needed to represent a U256 value (0-32).
///
/// Matches the Solidity `BBCEncoder.byteLen(uint256)` function.
pub fn byte_len_u256(val: U256) -> u8 {
    if val.is_zero() {
        return 0;
    }
    let bits = 256 - val.leading_zeros();
    bits.div_ceil(8) as u8
}

/// Returns the minimum number of bytes needed to represent an address (0-20).
///
/// Matches the Solidity `BBCEncoder.byteLen(address)` function.
pub fn byte_len_address(addr: Address) -> u8 {
    byte_len_u256(U256::from_be_slice(addr.as_slice()))
}

/// Returns the minimum number of bytes needed to represent a signed I256 value (0-32).
///
/// Matches the Solidity `BBCEncoder.byteLen(int256)` function.
/// The logic ensures enough bytes are encoded so that the EVM `signextend` opcode
/// can reconstruct the original value.
pub fn byte_len_i256(val: I256) -> u8 {
    if val == I256::MIN {
        return 32;
    }

    let abs_val: U256 = val.unsigned_abs();
    let abs_byte_len = byte_len_u256(abs_val);

    if abs_byte_len == 32 {
        return 32;
    }

    // Shift left by 1 to account for the sign bit
    let doubled = abs_val << 1;
    byte_len_u256(doubled)
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloy_primitives::address;

    #[test]
    fn test_byte_len_u256_zero() {
        assert_eq!(byte_len_u256(U256::ZERO), 0);
    }

    #[test]
    fn test_byte_len_u256_one_byte() {
        assert_eq!(byte_len_u256(U256::from(0x01u64)), 1);
        assert_eq!(byte_len_u256(U256::from(0xffu64)), 1);
    }

    #[test]
    fn test_byte_len_u256_two_bytes() {
        assert_eq!(byte_len_u256(U256::from(0x100u64)), 2);
        assert_eq!(byte_len_u256(U256::from(0xffffu64)), 2);
    }

    #[test]
    fn test_byte_len_u256_eight_bytes() {
        // 1 ether = 0x0de0b6b3a7640000
        assert_eq!(byte_len_u256(U256::from(0x0de0b6b3a7640000u64)), 8);
    }

    #[test]
    fn test_byte_len_u256_max() {
        assert_eq!(byte_len_u256(U256::MAX), 32);
    }

    #[test]
    fn test_byte_len_u256_bit_boundary() {
        // 2^255
        assert_eq!(byte_len_u256(U256::from(1) << 255), 32);
        // 2^248
        assert_eq!(byte_len_u256(U256::from(1) << 248), 32);
        // 2^247
        assert_eq!(byte_len_u256(U256::from(1) << 247), 31);
    }

    #[test]
    fn test_byte_len_address_zero() {
        assert_eq!(byte_len_address(Address::ZERO), 0);
    }

    #[test]
    fn test_byte_len_address_small() {
        // 0x000000000000000000000000000000aabbccdd
        assert_eq!(
            byte_len_address(address!("0x00000000000000000000000000000000aabbccdd")),
            4
        );
    }

    #[test]
    fn test_byte_len_address_full() {
        assert_eq!(
            byte_len_address(address!("0xb4e16d0168e52d35cacd2c6185b44281ec28c9dc")),
            20
        );
    }

    #[test]
    fn test_byte_len_i256_zero() {
        assert_eq!(byte_len_i256(I256::ZERO), 0);
    }

    #[test]
    fn test_byte_len_i256_positive_small() {
        // 1: abs=1, byteLen(1)=1≠32, doubled=2, byteLen(2)=1
        assert_eq!(byte_len_i256(I256::try_from(1).unwrap()), 1);
        // 127: abs=127=0x7f, byteLen(127)=1≠32, doubled=254=0xfe, byteLen(0xfe)=1
        assert_eq!(byte_len_i256(I256::try_from(127).unwrap()), 1);
        // 128: abs=128=0x80, byteLen(128)=1≠32, doubled=256=0x100, byteLen(0x100)=2
        assert_eq!(byte_len_i256(I256::try_from(128).unwrap()), 2);
    }

    #[test]
    fn test_byte_len_i256_negative() {
        // -1: abs=1, doubled=2, byteLen(2)=1
        assert_eq!(byte_len_i256(I256::try_from(-1).unwrap()), 1);
        // -2: abs=2, doubled=4, byteLen(4)=1
        assert_eq!(byte_len_i256(I256::try_from(-2).unwrap()), 1);
        // -128: abs=128=0x80, doubled=256=0x100, byteLen(0x100)=2
        assert_eq!(byte_len_i256(I256::try_from(-128).unwrap()), 2);
        // -129: abs=129=0x81, doubled=258=0x102, byteLen(0x102)=2
        assert_eq!(byte_len_i256(I256::try_from(-129).unwrap()), 2);
    }

    #[test]
    fn test_byte_len_i256_min() {
        assert_eq!(byte_len_i256(I256::MIN), 32);
    }
}
