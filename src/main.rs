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
    OpSti,
    OpJmp,
    OpRes,
    OpLea,
    OpTrap,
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
    fn run(&mut self) {
        let pc = Registers::RPC as usize;

        loop {
            let mem = self.reg[pc] as usize;
            let inst = self.memory[mem];
            self.reg[pc] = self.reg[pc].wrapping_add(1);
            let opc = inst >> 12;
            match opc {
                0x1 => {
                    println!("ADD");
                    continue;
                }
                0xF => {
                    println!("TRAP");
                    break;
                }
                _ => println!("Not done {}", opc),
            }
        }
    }
}

fn main() {
    let mut vm: VM = VM::new();
    vm.memory[0x3000] = 0x1000;
    vm.memory[0x3001] = 0xF025;
    vm.run();
}
