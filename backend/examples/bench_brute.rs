use backend::domain::engine::generator::SingleThreadedCharacterGenerator;
use hex_literal::hex;
fn main() {
    let length = 3;
    let alphabet = vec!["a", "b", "c"];
    let expected_hash = &hex!("77e6f78af45f649c5f3b8ebe484a91a144eb203a34a89c8dc5b1c4ca87bc6f71");
    SingleThreadedCharacterGenerator(length, alphabet, expected_hash);
}