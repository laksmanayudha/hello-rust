// TODO: Buatlah konstanta PI dengan tipe f32 dan nilai awal 3.14
const PI: f32 = 3.14;

// TODO: Buatlah fungsi untuk menghitung luas lingkaran
fn luas_lingkaran(radius: f32) -> f32 {
  return PI * radius * radius;
}

fn main() {
    // TODO: Buat variabel immutable bernama `radius` dengan tipe f32 dan nilai awal 4.0.    
  	let radius: f32 = 4.0;
  
    // TODO: Lakukan percabangan if/else untuk memvalidasi radius
    // Jika `radius` > 0.0, panggil fungsi `luas_lingkaran` dan cetak hasilnya.
    // radius tidak valid; tidak mencetak apa-apa
   	if radius > 0.0 {
      println!("{}", luas_lingkaran(radius));
  	}

    // TODO: Lakukan for loop untuk mencetak angka 1 sampai 5
    for i in 1..=5 {
      println!("{}", i);
    }

    // TODO: Lakukan match untuk mencetak kategori berdasarkan nilai radius
    // - Jika `radius` <= 5.0, cetak "Kecil".
    // - Jika `radius` <= 10.0, cetak "Sedang".
    // - Jika lebih dari 10.0, cetak "Besar".
    match radius {
      0.0..=5.0 => println!("Kecil"),
      5.1..=10.0 => println!("Sedang"),
      _ => println!("Besar"),
    }
}

/*
* Expected output:
* 50.24
* 1
* 2
* 3
* 4
* 5
* Kecil
* 
*/
