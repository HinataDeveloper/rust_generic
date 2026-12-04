// main.rs
// Date: Fri Dec 04 2026
// Educational and Practice Rust Programming Language Code

// Project: Generic in Rust Programming Language
// Goal: ...
// Dependency: ...

// Kernel Version: 7.3.4-300.fc45.x86_64

// rustc 1.102.0-nightly (6c709eb42 2026-11-25)
// binary: rustc
// commit-hash: 6c709eb428d472a3c3d93681c1ba37d44a1c27cf
// commit-date: 2026-11-25
// host: x86_64-unknown-linux-gnu
// release: 1.102.0-nightly
// LLVM version: 23.1.6

// cargo 1.102.0-nightly (ae8f06eb4 2026-11-21)
// release: 1.102.0-nightly
// commit-hash: ae8f06eb41b8c4a534d0f280f1b9d287f45ead73
// commit-date: 2026-11-21
// host: x86_64-unknown-linux-gnu
// libgit2: 1.9.6 (sys:0.21.0 vendored)
// libcurl: 8.21.0-DEV (sys:0.4.90+curl-8.21.0 vendored ssl:OpenSSL/3.6.3)
// ssl: OpenSSL 3.6.3 9 Jun 2026
// os: Fedora 45.0.0 [64-bit]

use rust_generic::Pair;
use rust_generic::separator;

fn main() {
    println!("\n");

    let pair_one = Pair::new_from("Apple", "Banana");
    println!("values of pair_one is: {pair_one}");
    separator();
    

    let pair_two = Pair::new_from(1379, 9731);
    println!("values of pair_two is: {pair_two}");
    separator();

    let mut pair_three = Pair::new();
    pair_three.set_number_one(13.9717);
    pair_three.set_number_two(793.1579);
    println!("values of pair_three is: {pair_three}");
    separator();

    println!("\nThe End ...\n");
}
