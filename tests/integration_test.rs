use c_compiler::compile::compile;
use std::{
    hash::Hasher, io::Write, process::{Command, Stdio}
};

use std::hash::{DefaultHasher, Hash};

fn exec(input: &str) -> Result<i32, &'static str> {
    let mut hasher = DefaultHasher::new();
    let asm = compile(input).map_err(|_| "cannot complie")?;
    // .expect(&format!("failed to compile {}", input));
    // eprintln!("complile: {}", asm);
    input.hash(&mut hasher);
    let filename = format!("./test{:016x}", hasher.finish());
    let mut com = Command::new("gcc")
        .current_dir("./tests")
        .args(&["-xassembler", "-static", "-o", &filename, "-"])
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|_| "failed to exec")?;
    // eprintln!("gcc spawn");
    {
        let mut stdin = if let Some(i) = com.stdin.take() {
            i
        } else {
            return Err("cannot get stdin");
        };
        stdin
            .write_all(asm.as_bytes())
            .map_err(|_| "failed to write to gcc")?;
    }
    com.wait().map_err(|_| "wait")?;
    // eprintln!("gcc end");
    let test_exec = Command::new(&filename)
        .current_dir("tests")
        .output()
        .map_err(|_| "failed to exec test")?;
    if let Some(n) = test_exec.status.code() {
        Ok(n)
    } else {
        Err("hello")
    }
}

fn exec_cmp_expected(input: &str, expected: i32) -> Result<(), ()> {
    eprintln!("test:\tinput: {:?}", input);
    if let Ok(code) = exec(input) {
        if code == expected {
            return Ok(());
        } else {
            eprintln!("expected: {}, got: {}", expected, code);
        }
    }
    Err(())
}

#[test]
fn test_an_interger() {
    // let output = Command::new("sh")
    //     .current_dir("./tests")
    //     .arg("./test.sh")
    //     .output()
    //     .expect("failed...");

    // let hello = String::from_utf8(output.stdout).expect("cannot convert to utf-8");
    // eprintln!("{}", hello);
    // let err = String::from_utf8(output.stderr).expect("cannot convert to utf-8");
    // eprintln!("{:?}", err);
    exec_cmp_expected("0", 0).unwrap();
    exec_cmp_expected("42", 42).unwrap();
    exec_cmp_expected("255", 255).unwrap();
}
