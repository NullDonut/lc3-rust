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
    RCOUNT,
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

struct VM {
    memory: [u16; 65536],
}

fn main() {
    println!("Hello, world!");
}
