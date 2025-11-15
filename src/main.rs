use std::{collections::HashMap, fs};
use std::fmt::{Display};

mod math_utils;
mod string_utils;

fn main() {
    println!("Hello, world!");
    println!("Hello, Rust!");

    // let number: i32 = 10;
    // let number: &'static str = "10";
    // println!("The number is {}", number);

    // let besar: i64 = 200;
    // let x = 50_i64;
    // let x = 50_000;

    // println!("1 + 2 = {}", 1u32 + 2);
    // println!("1 - 2 = {}", 1u32 - 2);

    // let x = 2.5; // f64
    // let y: f32 = 3.5; // f32

    // let benar = true;
    // let salah: bool = false;

    // let tup: (i32, f64, u8) = (400, 5.4, 1);
    // let (a, b, c) = tup;
    // println!("The value of b is: {}", b);
    // println!("the value of tup.0 is {}", tup.0);
    // println!("Tuple tup = {:?}", tup);
    // println!("Hasil destrukturisasi: a={}, b={}, c={}", a, b, c);

    // let single_value_tuple = (400,);
    // let not_a_tuple = (400);

    // let nested_tuple: ((i32, i32), f64) = ((1, 2), 4.5);
    // println!("(nested.0).1: {}", (nested_tuple.0).1);
    // println!("(nested.0).1: {}", nested_tuple.0.1);

    // // penjumlahan
    // let sum = 5 + 10;
    // println!("5 + 10 = {}", sum);

    // // pengurangan
    // let difference = 95.5 - 4.3;
    // println!("95.5 - 4.3 = {}", difference);

    // // perkalian
    // let product = 4 * 30;
    // println!("4 * 30 = {}", product);

    // // pembagian
    // let quotient = 56.7 / 32.2;
    // println!("56.7 / 32.2 = {}", quotient);

    // // modulus
    // let remainder = 43 % 5;
    // println!("43 mod 5 = {}", remainder);

    // let angka = 2;
    // match angka {
    //     1 => println!("Angka satu"),
    //     2 => println!("Angka dua"),
    //     _ => println!("Angka lainnya"),
    // }

    // sapa();
    // println!("Hasil penjumlahan: {}", sum(32, 90));
    // println!("Hasil penjumlahan: {}", sum2(32, 90));

    // let a= 5;
    // {
    //     let b = 6;
    //     println!("Nilai a di dalam blok: {}", a);
    //     println!("Nilai b di dalam blok: {}", b);
    // }

    // println!("nilai a di luar blok: {}", a);
    // println!("nilai b di luar blok: {}", b); // error

    // owernshipt.rs
    // let s1 = String::from("Hello, Rust");
    // let s2 = s1;

    // println!("{}", s2);

    // println!("{}", s1);

    // let light  = TrafficLight::Yellow;

    // match light {
    //     TrafficLight::Red => {
    //         println!("Lampu merah, berhenti!");
    //     }
    //     TrafficLight::Yellow => {
    //         println!("Lampu kuning, hati - hati!");
    //     }
    //     TrafficLight::Green => {
    //         println!("Lampu hijau, boleh jalan!");
    //     }
    //     _ => {
    //         println!("Lampu tidak dikenali!");
    //     }
    // }

    // let some_number = Some(5);
    // match some_number {
    //     Some(value) => println!("Nilai some number: {}", value),
    //     None => println!("Tidak ada nilai"),
    // }
    
    // let mut s1 = String::from("hello");
    // s1.push_str(" world");
    // s1.push('!');
    // println!("s1: {}", s1);

    // let s2 = String::from("Pemrograman");
    // let s3 = String::from("Rust");
    // let s4 = s2 + " " + &s3;
    // // Catatan: setelah operasi diatas, s2 *pindah* dan tidak dapat digunakan lagi, s3 masi bisa digunakan

    // println!("s4: {}", s4);

    // // println!("s2: {}", s2);

    // // Cara lain yang lebih nyaman: menggunakan format!
    // let s5 = format!("{} {} {}", "Bahasa", "Rust", "seru");

    // println!("s5: {}", s5);

    // let mut scores = HashMap::new();

    // // Insert pasangan key value ke HashMap
    // scores.insert(String::from("Blue"), 10);
    // scores.insert(String::from("Yellow"), 50);
    // println!("Scores: {:?}", scores);

    // // Overwrite nilai dengan key yang sama
    // scores.insert(String::from("Blue"), 25);
    // println!("Scores setelah tim Blue di-update {:?}", scores);

    // // Mengambil nilai berdasaran key
    // let team_name = String::from("Blue");

    // if let Some(score) = scores.get(&team_name) {
    //     println!("Skor tim {} adalah {}", team_name, score);
    // }

    // // Mencoba mengambil dengan kunci yang tidak ada
    // let team_name2 = String::from("Green");
    // match scores.get(&team_name2) {
    //     Some(score) => println!("Skor tim {} adalah {}", team_name2, score),
    //     None => println!("Tim {} tidak ditemukan", team_name2),
    // }

    let sum = math_utils::add(7, 5);
    let upper = string_utils::to_uppercase("rustacean");

    println!("Sum: {}", sum);
    println!("Upper: {}", upper);
}

// enum TrafficLight {
//     Red,
//     Yellow,
//     Green
// }

// fn sapa() {
//     println!("Selamat datang!");
// }

// fn sum(a: i32, b: i32) -> i32 {
//     return a + b;
// }

// fn sum2(a: i32, b: i32) -> i32 {
//     println!("test");
//     a + b
// }

// fn parse_number(s: &str) -> Result<i32, String> {
//     let number = s.trim().parse::<i32>();
//     match number {
//         Ok(x) => Ok(x),
//         Err(_) => Err("Failed to parse input".to_string())
//     }
// }

// fn add_numbers(a: &str, b: &str) -> Result<i32, String> {
//     let number_a = parse_number(a)?;
//     let number_b = parse_number(b)?;
//     Ok(number_a + number_b)
// }

// fn get_element(vec: &Vec<i32>, index: usize) -> Option<i32> {
//     vec.get(index).copied()
// }

// struct Wrapper<T> {
//     value: T
// }

// fn print_wrapper<T: Display>(item: Wrapper<T>) {
//     println!("Wrapper contains: {}", item.value);
// }

// struct Pair<T> {
//     x: T,
//     y: T,
// }

// impl <T: PartialOrd> Pair<T> {
//     fn compare(&self) -> &T {
//         if self.x >= self.y {
//             &self.x
//         } else {
//             &self.y
//         }
//     }
// }

// fn longest_str<'a>(a: &'a str, b: &'a str) -> &'a str {
//     if a.len() >= b.len() {
//         a
//     } else {
//         b
//     }
// }