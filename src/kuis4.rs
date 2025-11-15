/*
    Tugas:
    Lengkapi fungsi-fungsi berikut untuk:
    - Membaca angka dari string menggunakan parsing dan mengembalikan Result
    - Menjumlahkan dua string yang merepresentasikan angka (dalam Result)
    - Menampilkan hasil jika parsing sukses, atau pesan error jika gagal
    - Menangani kasus None saat mengambil elemen dari vector

    Contoh Output:
    Sum is: 30
    Failed to parse input.
    Found: Some(99)
    No value at index
*/

fn parse_number(s: &str) -> Result<i32, String> {
    let number = s.trim().parse::<i32>();
    match number {
        Ok(x) => Ok(x),
        Err(_) => Err("Failed to parse input.".to_string())
    }
}

// fn parse_number(s: &str) -> Result<i32, String> {
//     match s.trim().parse::<i32>() {
//         Ok(n) => Ok(n),
//         Err(_) => Err("Failed to parse input.".to_string()),
//     }
// }


fn add_numbers(a: &str, b: &str) -> Result<i32, String> {
    let number_a = parse_number(a)?;
    let number_b = parse_number(b)?;
    Ok(number_a + number_b)
}

fn get_element(vec: &Vec<i32>, index: usize) -> Option<i32> {
    vec.get(index).copied()
}

fn main() {
    let result = add_numbers("10", "20");
    match result {
        Ok(sum) => println!("Sum is: {}", sum),
        Err(e) => println!("{}", e),
    }

    let failed = add_numbers("10", "abc");
    match failed {
        Ok(sum) => println!("Sum is: {}", sum),
        Err(e) => println!("{}", e),
    }

    let data = vec![11, 22, 33, 99];
    let found = get_element(&data, 3);
    match found {
        Some(value) => println!("Found: Some({})", value),
        None => println!("No value at index"),
    }

    let not_found = get_element(&data, 10);
    match not_found {
        Some(value) => println!("Found: Some({})", value),
        None => println!("No value at index"),
    }
}
