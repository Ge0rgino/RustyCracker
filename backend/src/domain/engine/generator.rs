use sha2::{Digest, Sha256};
use zip::read::ZipArchive;
use std::{io::Read};

fn Sha2Alg(input: &str, expected_hash: &[u8]) -> bool {
    let hash = Sha256::digest(input.as_bytes());
    hash[..] == *expected_hash
}
fn MD5Alg(input: &str, expected_hash: &[u8]) -> bool {
    let hash = md5::compute(input.as_bytes());
    hash[..] == *expected_hash
}

fn ZipOpen(
    zip_path: &str,
    file_name: &str,
    passwd: &[u8],
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let file = std::fs::File::open(zip_path)?;
    let mut zip = ZipArchive::new(file)?;
    let mut contents = Vec::new();
    let mut file = zip.by_name_decrypt(file_name, passwd)?;
    file.read_to_end(&mut contents)?;
    Ok(contents)
}

pub fn SingleThreadedCharacterGenerator(length: usize, alphabet: Vec<&str>, expected_hash: &[u8]) {
    

    if alphabet.len() == 0 || length == 0 {
        println!("Alphabet and length must be greater than 0");
        return;
    } else {
        let total = alphabet.len().pow(length as u32);
        for mut i in 0..total {
            let mut combination = Vec::with_capacity(length);
            for _ in 0..length {
                let mut index = i % alphabet.len();
                combination.push(alphabet[index]);
                i = i / alphabet.len();
            }
            combination.reverse();
            let result = combination.join("");
            print!("{} ", result);

            

            if Sha2Alg(&result, expected_hash) {
                println!("Hashe takie same!");
            } else {
                println!("Hashe różne!");
            }

            let zip_path = "SCIEZKA DO ZIPA";
            let file_contents = match ZipOpen(zip_path, "ZAWARTOŚĆ ARCHIWUM", result.as_bytes()) {
                Ok(contents) => contents, 
                Err(e) => {
                    println!("Error opening zip file: {}", e);
                    continue;
                }
            };

            for i in 0..file_contents.len() {
                print!("{}", file_contents[i] as char);
            }
            print!("\n");
        }
    }
}
