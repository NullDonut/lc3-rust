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
enum Flag {
    POS = 1 << 0,
    ZRO = 1 << 1,
    NEG = 1 << 2,
}

impl VM {
    // VM comaands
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
        let cond = Registers::RCOND as usize;

        self.reg[cond] = Flag::ZRO as u16;
        self.reg[pc] = 0x3000;

        loop {
            let mem = self.reg[pc] as usize;
            let inst = self.memory[mem];
            self.reg[pc] = self.reg[pc].wrapping_add(1);
            let opc = inst >> 12;
            match opc {
                0x1 => {
                    let dest_reg = (inst >> 9 & 0x7) as usize;
                    let first_inp_reg = (inst >> 6 & 0x7) as usize;
                    let second_inp_reg = (inst & 0x7) as usize;
                    let imm_flag = inst >> 5 & 0x1;

                    self.reg[dest_reg] =
                        self.reg[first_inp_reg].wrapping_add(self.reg[second_inp_reg]);
                    println!(
                        "ADD: {} {} = {}",
                        self.reg[first_inp_reg], self.reg[second_inp_reg], self.reg[dest_reg]
                    );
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
    vm.reg[Registers::R1 as usize] = 1024;
    vm.reg[Registers::R2 as usize] = 3;
    vm.memory[0x3000] = 0x1042;
    vm.memory[0x3001] = 0xF025;
    vm.run();
}
