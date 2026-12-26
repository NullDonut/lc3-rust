enum Registers {
    R0 = 0,
    R1,
    R2,
    R3,
    R4,
    R5,
    R6,
    R7,
    RPC, // Program Counter
    RCOND,
}
enum OperationCodes {
    OpBr = 0,
    OpAdd,
    OpLd,
    OpSt,
    OpJsr,
    OpAnd,
    OpLdr,
    OpStr,
    OpRti,
    OpNot,
    OpLdi,
}

const REG_COUNT: usize = 10; // Register Count

#[derive(Debug)]
struct VM {
    memory: [u16; 65536],
    reg: [u16; REG_COUNT],
}

impl VM {
    fn new() -> Self {
        let mut reg = [0; REG_COUNT];
        reg[Registers::RPC as usize] = 0x3000;
        Self {
            memory: [0; 65536],
            reg,
        }
    }
}

fn main() {
    let vm: VM = VM::new();
    println!("Hello, world!: {:#06x}", vm.reg[Registers::RPC as usize]);
}
