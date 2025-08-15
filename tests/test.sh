set -x
./../target/debug/c-compiler < ./input > asm.s
gcc asm.s -o asm -std=c11 -g -static
./asm
echo $?
