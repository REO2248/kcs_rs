use kcs::{load, kcs_to_utf8, utf8_to_kcs};

fn main() {
    let cod_path = std::env::args().nth(1).expect("Usage: example <path-to.cod>");
    println!("Loading .cod file: {}", cod_path);

    match load(&cod_path) {
        Ok(cod) => {
            println!("Loaded successfully!");
            println!("  mem size: {} bytes", cod.mem.len());
            println!("  arrays: {}", cod.arrays.len());
            println!("  lookup_map size: {}", cod.lookup_map.len());
            println!("  johab_to_kcs_table size: {}", cod.johab_to_kcs_table.len());

            let test_text = "안녕하십니까";
            println!("\nTesting UTF-8 to KCS: {:?}", test_text);
            let kcs_bytes = utf8_to_kcs(test_text, &cod);
            println!("  KCS bytes: {:?}", kcs_bytes);

            println!("\nTesting KCS to UTF-8:");
            let utf8_result = kcs_to_utf8(&kcs_bytes, &cod);
            println!("  Result: {:?}", utf8_result);

            let single = "가";
            println!("\nTesting single syllable: {:?}", single);
            let kcs_single = utf8_to_kcs(single, &cod);
            println!("  KCS bytes: {:?}", kcs_single);
            let utf8_single = kcs_to_utf8(&kcs_single, &cod);
            println!("  Back to UTF-8: {:?}", utf8_single);

            let test_cases = "가나다라마바사아자차카타파하";
            println!("\nTesting roundtrip: {:?}", test_cases);
            let kcs_all = utf8_to_kcs(test_cases, &cod);
            let utf8_all = kcs_to_utf8(&kcs_all, &cod);
            println!("  Original: {:?}", test_cases);
            println!("  Roundtrip: {:?}", utf8_all);
            println!("  Match: {}", test_cases == utf8_all);
        }
        Err(e) => {
            eprintln!("Failed to load .cod file: {}", e);
        }
    }
}
