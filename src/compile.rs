pub fn compile(input: &str) -> Result<String, &'static str> {
    let num: i32 = input.trim().parse().unwrap();
    Ok(format!(".intel_syntax noprefix\n.globl main\nmain:\n\tmov rax, {}\n\tret\n", num))
}