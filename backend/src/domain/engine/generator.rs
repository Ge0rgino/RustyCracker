use rayon::prelude::*;
use sha2::{Digest, Sha256};
use std::{
    cell::RefCell,
    io::{Cursor, Read, Write},
    sync::Arc,
};
use zip::read::ZipArchive;

fn Sha2Alg(input: &str, expected_hash: &[u8]) -> bool {
    let hash = Sha256::digest(input.as_bytes());
    hash[..] == *expected_hash
}
fn MD5Alg(input: &str, expected_hash: &[u8]) -> bool {
    let hash = md5::compute(input.as_bytes());
    hash[..] == *expected_hash
}

// Mamy ArcBytes, który przechowuje dane zip w Arc, aby można było je bezpiecznie udostępniać między wątkami. Dzięki temu każdy wątek może korzystać z tych samych danych zip bez ryzyka wyścigów danych.
// ArcBytes implementuje AsRef<[u8]>, które nie jest implementowanie w Arc<Vec<u8>>, aby można było łatwo uzyskać dostęp do danych zip jako slice bajtów.
#[derive(Clone)]
struct ArcBytes (Arc<Vec<u8>>);
impl AsRef<[u8]>for ArcBytes {
    fn as_ref(&self) -> &[u8] {
        &self.0.as_slice()
    }
}

// thread local! przechowuje ZipARchive per wątek
// Każdy wątek zbuduje ZipArchive tylko raz (przy pierwszym użyciu) i będzie go używał dla każdej próby hasła
thread_local! {
    static THREAD_ZIP: RefCell<Option<ZipArchive<Cursor<ArcBytes>>>> = RefCell::new(None);
}

// Używamy Kursora aby wczytać bajty Zipa raz przed pętlą generatora i współdzielić je w Arc<Vec<u8>> budując ZipArchive w pamięci zamiast na dysku za każdym razem. Dzięki temu każdy wątek może korzystać z tych samych danych zip bez ryzyka wyścigów danych.
fn ZipOpen(
    zip_bytes: &ArcBytes,
    file_name: &str,
    passwd: &[u8],
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    THREAD_ZIP.with(|cell| {
        let mut archive_opt = cell.borrow_mut();
        if archive_opt.is_none() {
            let cursor = Cursor::new(zip_bytes.clone());
            let zip = ZipArchive::new(cursor)?;
            *archive_opt = Some(zip);
        }
        let zip = archive_opt.as_mut().unwrap();
        let mut file = zip.by_name_decrypt(file_name, passwd)?;
        let mut contents = Vec::new();
        file.read_to_end(&mut contents)?;
        Ok(contents)
    })
}

pub fn SingleThreadedCharacterGenerator(length: usize, alphabet: Vec<&str>, expected_hash: &[u8]) {
    if alphabet.len() == 0 || length == 0 {
        println!("Alphabet and length must be greater than 0");
        return;
    } else {
        let total = alphabet.len().pow(length as u32);

        // Otwieramy archiwum zip przed pętlą generatora i przechowujemy jego zawartość w ArcBytes, aby można było go bezpiecznie udostępniać między wątkami.
        let zip_path = "D:\\MOJE\\Studia\\Rok3\\Projekt RustyCracker\\Test_zip.zip";
        let zip_bytes = match std::fs::read(zip_path) {
            Ok(bytes) => ArcBytes(Arc::new(bytes)),
            Err(e) => {
                println!("Error loading zip file: {}", e);
                return;
            }
        };

        (0..total).into_par_iter().for_each(|mut i| {
            let mut combination = Vec::with_capacity(length);
            for _ in 0..length {
                let mut index = i % alphabet.len();
                combination.push(alphabet[index]);
                i = i / alphabet.len();
            }
            combination.reverse();
            let result = combination.join("");

            
            
            // Stdout używamy tylko gdy coś się zgadza zamiast przy każdej kombuinacji, żeby nie zaśmiecać konsoli wątkami, które nie znalazły hasła.
            if Sha2Alg(&result, expected_hash) {
                let stdout = std::io::stdout();
                let mut lock = stdout.lock();
                let _ = writeln!(lock, "Hashe takie same! {}", result);
            }

            //Każdy wątke dostaje referencje do zip_bytes, który jest w Arc, więc każdy wątek może korzystać z tych samych danych zip bez ryzyka wyścigów danych.
            // Stdout używamy tylko gdy coś się zgadza, żeby nie zaśmiecać konsoli wątkami, które nie znalazły hasła.
            match ZipOpen(&zip_bytes, "Test_zip/test.txt", result.as_bytes()) {
                Ok(contents) => {
                    let stdout = std::io::stdout();
                    let mut lock = stdout.lock();
                    let text = String::from_utf8_lossy(&contents);
                    let _ = writeln!(lock, "Zawartość pliku: {}", text);
                    let _ = writeln!(lock, "Hasło: {}", result);
                }
                Err(_) => {
                }
            };
        })
    }
}
