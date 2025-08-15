pub fn compile(input: &str) -> Result<String, &'static str> {
    let num: i32 = input.trim().parse().map_err(|_| "parse error")?;
    let mut res = String::new();
    res += ".intel_syntax noprefix\n";
    res += ".globl main\nmain:\n";
    res += "main:\n";
    res += &format!("\tmov rax, {}\n", num);
    res += "\tret\n";
    Ok(res)
}