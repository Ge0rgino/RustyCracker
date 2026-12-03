use sha2::{Digest, Sha256};

fn Sha2Alg(input: String, expected_hash: &[u8]) -> bool {
    let hash = Sha256::digest(input.as_bytes());
    hash[..] == *expected_hash
}
fn MD5Alg(input: String, expected_hash: &[u8]) -> bool {
    let hash = md5::compute(input.as_bytes());
    hash[..] == *expected_hash
}

pub fn SingleThreadedCharacterGenerator(length: usize, alphabet: Vec<&str>, expected_hash: &[u8]) {

    let total = alphabet.len().pow(length as u32);

    for mut i in 0..total  {
        let mut combination = Vec::with_capacity(length);
        for _ in 0..length {
            let mut index = i % alphabet.len();
            combination.push(alphabet[index]);
            i = i / alphabet.len();
        }
        combination.reverse();
        let result = combination.join("");
        print!("{} ", result);

        
        if Sha2Alg(result, expected_hash) {
            println!("Hashe takie same!");
            break;
        }
        else {
            println!("Hashe różne!");
        }
    }
}