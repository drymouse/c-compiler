use std::io::{stdin, Read};

use c_compiler::compile::compile;

fn main() {
    // println!("# Hello, world!");
    let mut input = Vec::new();
    stdin().read_to_end(&mut input).unwrap();
    let input = String::from_utf8(input).unwrap();

    let asm = compile(&input).unwrap();
    print!("{}", asm);
}
