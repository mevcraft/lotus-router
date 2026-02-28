use alloy_primitives::{address, hex, utils::parse_ether, Bytes, U256};
use lotus_router_encoder::ActionBuilder;

fn main() {
    let pair = address!("0xB4e16d0168e52d35CaCD2c6185b44281Ec28C9Dc");
    let to = address!("0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266");
    let token = address!("0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48");
    let weth = address!("0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2");
    let one_ether = parse_ether("1").unwrap();

    // Single action
    let calldata = ActionBuilder::new()
        .swap_uni_v2(false, pair, one_ether, U256::ZERO, to, Bytes::new())
        .encode_with_selector();

    println!("SwapUniV2 calldata ({} bytes):", calldata.len());
    println!("0x{}\n", hex::encode(&calldata));

    // Batch: transfer → swap → deposit
    let calldata = ActionBuilder::new()
        .transfer_erc20(false, token, pair, U256::from(1_000_000u64))
        .swap_uni_v2(false, pair, one_ether, U256::ZERO, to, Bytes::new())
        .deposit_weth(false, weth, one_ether)
        .encode_with_selector();

    println!("Batch calldata ({} bytes):", calldata.len());
    println!("0x{}", hex::encode(&calldata));
}
