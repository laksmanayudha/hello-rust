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
    let s1 = String::from("Hello, Rust");
    let s2 = s1;

    println!("{}", s2);

    // println!("{}", s1);
}

fn sapa() {
    println!("Selamat datang!");
}

fn sum(a: i32, b: i32) -> i32 {
    return a + b;
}

fn sum2(a: i32, b: i32) -> i32 {
    println!("test");
    a + b
}
