
//Program hitung Pph21 Tahunan menggunakan Rust
// Author : Gesang Paudra Jaya

//import stdio
use std::io::{self, BufRead};
use thousands::Separable;

fn main(){

    let ptkp_array:[f64;8]=
    [54000000.0,58500000.0,58500000.0,63000000.0,
     67500000.0,63000000.0,67500000.0,72000000.0,
    ];

    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    println!("Selamat Datang Di Program Hitung Pph21 Tahunan Berbasis Rust");
    println!("Auhor : Gesang Paudra Jaya");
    println!("");
    println!("Ketik gaji netto tahunan anda :");

    let gaji_line = lines.next().unwrap().unwrap();
    let inputgaji:f64 = gaji_line.trim().parse().expect("Error : Input harus angka!");

    println!("===========================");
    println!("Pilih kategori anda : ");
    println!("1. Tidak Menikah Tanggungan 0");
    println!("2. Tidak Menikah Tanggungan 1");
    println!("3. Menikah Tanggungan 0");
    println!("4. Tidak Menikah Tanggungan 2");
    println!("5. Tidak Menikah Tanggungan 3");
    println!("6. Menikah Tanggungan 1");
    println!("7. Menikah Tanggungan 2");
    println!("8. Menikah Tanggungan 3");
    // println!(" ");
    println!("Pilih dengan input 1-8 kemudian tekan ENTER");

    let pilihan_line = lines.next().unwrap().unwrap();
    let pilihan:u32 = pilihan_line.trim().parse().expect("Error : Input harus angka!");

    let ptkp:f64 = match pilihan {
        1 => ptkp_array[0],
        2 => ptkp_array[1],
        3 => ptkp_array[2],
        4 => ptkp_array[3],
        5 => ptkp_array[4],
        6 => ptkp_array[5],
        7 => ptkp_array[6],
        8 => ptkp_array[7],
        _ => {
            println!("Error : Pilihan harus 1 - 8!");
            return;
        }
    };

    let pkp:f64 = hitung_pkp(inputgaji, ptkp);

    if pkp > 0.00 {
        let hasil:f64 = hitung_pph21(pkp);
        let pembulatan:i32 = hasil.trunc() as i32;
        println!("Estimasi Ph21 Tahunan anda : Rp{}", pembulatan.separate_with_commas());
    }
    else{
        println!("PKP anda bernilai 0, jadi anda tidak memiliki tanggungan Pph21");

    }
    
}
// fungsi hitung PKP
fn hitung_pkp(g:f64,p:f64)-> f64{
    if g > p {
        g - p
    }
    else {
        0.00
    }

}
// fungsi hitung Pph21
fn hitung_pph21(p:f64)->f64{
    if p<=60000000.0{
        p * 0.05
    }
    else if p <= 250000000.0 {
        p * 0.15
    }
    else if p <= 500000000.0 {
        p * 0.25
    }
    else if p <= 5000000000.0 {
        p * 0.30
    }
    else{
        p * 0.35
    }

}


