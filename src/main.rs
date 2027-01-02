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
// enum OperationCodes {
//     OpBr = 0,
//     OpAdd,  // 1
//     OpLd,   // 2
//     OpSt,   // 3
//     OpJsr,  // 4
//     OpAnd,  // 5
//     OpLdr,  // 6
//     OpStr,  // 7
//     OpRti,  // 8
//     OpNot,  // 9
//     OpLdi,  // A
//     OpSti,  // B
//     OpJmp,  // C
//     OpRes,  // D
//     OpLea,  // E
//     OpTrap, // F
// }

const MR_KBSR: u16 = 0xFE00;
const ME_KBDR: u16 = 0xFE02;

const REG_COUNT: usize = 10; // Register Count

#[derive(Debug)]
struct VM {
    memory: [u16; 65536],
    reg: [u16; REG_COUNT],
    keyboard_buffer: Option<u8>,
    quit: bool,
}
enum Flag {
    POS = 1 << 0,
    ZRO = 1 << 1,
    NEG = 1 << 2,
}
enum RunExit {
    Halted,
    Interrupted,
}
// enum Trap {
//     GETC = 0x20,  // Get character from keyboard , echoed to terminal
//     OUT = 0x21,   // Output a character
//     PUTS = 0x22,  // Output a word string
//     IN = 0x23,    // Get character from keyboard , echoed to terminal
//     PUTSP = 0x24, // Output a byte string
//     HALT = 0x25,  // Halt the program
// }

impl VM {
    // Supported commands
    fn sign_extend(mut x: u16, bit_count: u32) -> u16 {
        if (x >> (bit_count - 1)) & 1 != 0 {
            x |= 0xFFFF << bit_count
        }
        x
    }
    fn update_flags(&mut self, r: usize) {
        if self.reg[r] == 0 {
            self.reg[Registers::RCOND as usize] = Flag::ZRO as u16;
        } else if self.reg[r] >> 15 != 0 {
            self.reg[Registers::RCOND as usize] = Flag::NEG as u16;
        } else {
            self.reg[Registers::RCOND as usize] = Flag::POS as u16;
        }
    }
    fn read_image_file(&mut self, path: &str) -> std::io::Result<u16> {
        let data = std::fs::read(path)?;
        if data.len() < 2 || data.len() % 2 != 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "Invalid LC-3 object file.",
            ));
        }
        let origin = u16::from_be_bytes([data[0], data[1]]);
        let words = &data[2..];
        for (i, chunk) in words.as_chunks::<2>().0.iter().enumerate() {
            self.memory[origin as usize + i] = u16::from_be_bytes([chunk[0], chunk[1]]);
        }
        Ok(origin)
    }

    fn mem_write(&mut self, address: u16, val: u16) {
        self.memory[address as usize] = val;
    }
    fn mem_read(&mut self, address: u16) -> u16 {
        match address {
            MR_KBSR => {
                if self.keyboard_buffer.is_none() {
                    self.check_key().expect("Check key error");
                }
                if let Some(character) = self.keyboard_buffer {
                    self.memory[ME_KBDR as usize] = character as u16;
                    self.memory[MR_KBSR as usize] = 1 << 15;
                } else {
                    self.memory[MR_KBSR as usize] = 0;
                }
            }

            // reset
            ME_KBDR => {
                let value = self.keyboard_buffer.take().map(u16::from).unwrap_or(0);

                self.memory[MR_KBSR as usize] = 0;
                self.memory[ME_KBDR as usize] = 0;
                return value;
            }
            _ => {}
        }
        self.memory[address as usize]
    }
    fn is_ctrl_c(key: &crossterm::event::KeyEvent) -> bool {
        key.modifiers
            .contains(crossterm::event::KeyModifiers::CONTROL)
            && key.code == crossterm::event::KeyCode::Char('c')
    }
    fn check_key(&mut self) -> std::io::Result<()> {
        use crossterm::event::{self, Event, KeyCode};
        if event::poll(std::time::Duration::ZERO)?
            && let Event::Key(key) = event::read()?
        {
            if Self::is_ctrl_c(&key) {
                self.quit = true;
                return Ok(());
            }
            let character = match key.code {
                KeyCode::Char(c) if c.is_ascii() => c as u8,
                KeyCode::Enter => 10,
                KeyCode::Backspace => 8,
                KeyCode::Esc => 27,
                _ => return Ok(()),
            };
            self.keyboard_buffer = Some(character);
        }
        Ok(())
    }
    // VM comaands
    fn new() -> Self {
        let mut reg = [0; REG_COUNT];
        reg[Registers::RPC as usize] = 0x3000;
        Self {
            memory: [0; 65536],
            reg,
            keyboard_buffer: None,
            quit: false,
        }
    }
    fn run(&mut self) -> RunExit {
        let pc = Registers::RPC as usize;
        let cond = Registers::RCOND as usize;

        self.reg[cond] = Flag::ZRO as u16;

        loop {
            if self.quit {
                return RunExit::Interrupted;
            }
            let mem = self.reg[pc] as usize;
            let inst = self.memory[mem];
            self.reg[pc] = self.reg[pc].wrapping_add(1);
            let opc = inst >> 12;
            match opc {
                0x1 => {
                    // Add
                    let r0 = (inst >> 9 & 0x7) as usize;
                    let r1 = (inst >> 6 & 0x7) as usize;
                    let imm_flag = inst >> 5 & 0x1;

                    if imm_flag != 0 {
                        let imm5: u16 = Self::sign_extend(inst & 0x1F, 5);
                        self.reg[r0] = self.reg[r1].wrapping_add(imm5);
                    } else {
                        let r2 = (inst & 0x7) as usize;
                        self.reg[r0] = self.reg[r1].wrapping_add(self.reg[r2]);
                    }
                    Self::update_flags(self, r0);
                    //
                    // self.reg[r0] = self.reg[r1].wrapping_add(self.reg[second_inp_reg]);
                    // println!(
                    //     "ADD: {} {} = {}",
                    //     self.reg[r1], self.reg[second_inp_reg], self.reg[r0]
                    // );
                }

                // LDI
                0xA => {
                    // dest reg
                    let r0 = (inst >> 9 & 0x7) as usize;
                    let offset = Self::sign_extend(inst & 0x1FF, 9);
                    let address = self.reg[pc].wrapping_add(offset);
                    let indirect_address = self.mem_read(address);

                    self.reg[r0] = self.mem_read(indirect_address);
                    Self::update_flags(self, r0);
                }

                // RTI and RES
                0xD => {
                    std::process::abort();
                }
                0x8 => {
                    std::process::abort();
                }

                // Bitwise And
                0x5 => {
                    let r0 = (inst >> 9 & 0x7) as usize;
                    let r1 = (inst >> 6 & 0x7) as usize;
                    let imm_flag = (inst >> 5) & 0x1;

                    if imm_flag != 0 {
                        let imm5: u16 = Self::sign_extend(inst & 0x1F, 5);
                        self.reg[r0] = self.reg[r1] & imm5;
                    } else {
                        let r2 = (inst & 0x7) as usize;
                        self.reg[r0] = self.reg[r1] & self.reg[r2];
                    }
                    Self::update_flags(self, r0);
                }

                // Load
                0x2 => {
                    let r0 = (inst >> 9 & 0x7) as usize;
                    let pc_off = Self::sign_extend(inst & 0x1FF, 9);
                    self.reg[r0] = self.mem_read(self.reg[pc].wrapping_add(pc_off));
                    Self::update_flags(self, r0);
                }

                // Load register
                0x6 => {
                    let r0 = (inst >> 9 & 0x7) as usize;
                    let r1 = (inst >> 6 & 0x7) as usize;
                    let off = Self::sign_extend(inst & 0x3F, 6);
                    self.reg[r0] = self.mem_read(self.reg[r1].wrapping_add(off));
                    Self::update_flags(self, r0);
                }

                // Load effective address LEA
                0xE => {
                    let r0 = (inst >> 9 & 0x7) as usize;
                    let pc_off = Self::sign_extend(inst & 0x1FF, 9);
                    self.reg[r0] = self.reg[pc].wrapping_add(pc_off);
                    Self::update_flags(self, r0);
                }

                // Store (ST)
                0x3 => {
                    let r0 = (inst >> 9 & 0x7) as usize;
                    let pc_off = Self::sign_extend(inst & 0x1FF, 9);

                    self.mem_write(self.reg[pc].wrapping_add(pc_off), self.reg[r0]);
                }

                // Store indirect
                0xB => {
                    let r0 = (inst >> 9 & 0x7) as usize;
                    let pc_off = Self::sign_extend(inst & 0x1FF, 9);
                    let address = self.mem_read(self.reg[pc].wrapping_add(pc_off));
                    self.mem_write(address, self.reg[r0]);
                }

                // Store Register str
                0x7 => {
                    let r0 = (inst >> 9 & 0x7) as usize;
                    let r1 = (inst >> 6 & 0x7) as usize;
                    let off = Self::sign_extend(inst & 0x3F, 6);
                    let address = self.reg[r1].wrapping_add(off);
                    self.mem_write(address, self.reg[r0]);
                }

                // Jump
                0xC => {
                    let r1 = (inst >> 6 & 0x7) as usize;
                    self.reg[pc] = self.reg[r1];
                }

                // Jump register (JSR)
                0x4 => {
                    let long_flag = (inst >> 11) & 1;
                    self.reg[Registers::R7 as usize] = self.reg[pc];
                    if long_flag != 0 {
                        let long_pc_offset = Self::sign_extend(inst & 0x7FF, 11);
                        self.reg[pc] = self.reg[pc].wrapping_add(long_pc_offset); // JSR
                    } else {
                        let r1 = (inst >> 6 & 0x7) as usize;
                        self.reg[pc] = self.reg[r1]; // JSRR
                    }
                }

                // Branch (Br)
                0x0 => {
                    let pc_off = Self::sign_extend(inst & 0x1FF, 9);
                    let cond_flag = (inst >> 9) & 0x7;
                    if (cond_flag & self.reg[cond]) != 0 {
                        self.reg[pc] = self.reg[pc].wrapping_add(pc_off);
                    }
                }

                // Bitwise Not
                0x9 => {
                    let r0 = (inst >> 9 & 0x7) as usize;
                    let r1 = (inst >> 6 & 0x7) as usize;

                    self.reg[r0] = !self.reg[r1];
                    Self::update_flags(self, r0);
                }

                // TRAP
                0xF => {
                    self.reg[Registers::R7 as usize] = self.reg[pc];
                    match inst & 0xFF {
                        0x20 => {
                            // Getc
                            let Some(ch) = read_char() else {
                                return RunExit::Interrupted;
                            };
                            self.reg[Registers::R0 as usize] = ch as u16;
                            Self::update_flags(self, Registers::R0 as usize);
                        }
                        0x21 => {
                            // out
                            let ch = self.reg[Registers::R0 as usize] as u8 as char;
                            write_output(&ch.to_string());
                        }
                        0x22 => {
                            // puts
                            let mut c = self.reg[Registers::R0 as usize];
                            let mut output = String::new();
                            loop {
                                let word = self.memory[c as usize];
                                if word == 0 {
                                    break;
                                }
                                output.push((word & 0xFF) as u8 as char);
                                c = c.wrapping_add(1);
                            }
                            write_output(&output);
                        }
                        0x23 => {
                            // In
                            write_output("Enter a character: \n");
                            let Some(ch) = read_char() else {
                                return RunExit::Interrupted;
                            };
                            self.reg[Registers::R0 as usize] = ch as u16;
                            Self::update_flags(self, Registers::R0 as usize);
                        }
                        0x24 => {
                            // PutsP
                            let mut c = self.reg[Registers::R0 as usize];
                            let mut output = String::new();
                            loop {
                                let word = self.memory[c as usize];
                                if word == 0 {
                                    break;
                                }
                                let char1 = word & 0xFF;
                                output.push(char1 as u8 as char);
                                let char2 = word >> 8;
                                if char2 != 0 {
                                    output.push(char2 as u8 as char);
                                }
                                c = c.wrapping_add(1);
                            }
                            write_output(&output);
                        }
                        0x25 => {
                            write_output("HALT");
                            return RunExit::Halted;
                            // Halt
                        }
                        _ => {}
                    }
                }
                _ => println!("Not done {}", opc),
            }
        }
    }
}

fn read_char() -> Option<u8> {
    use crossterm::event::{self, Event, KeyCode};
    loop {
        if let Event::Key(key) = event::read().expect("Error: occured in reading") {
            if VM::is_ctrl_c(&key) {
                return None;
            }
            match key.code {
                KeyCode::Char(c) if c.is_ascii() => return Some(c as u8),
                KeyCode::Enter => return Some(10),
                KeyCode::Backspace => return Some(8),
                KeyCode::Esc => return Some(27),
                _ => {}
            }
        }
    }
}

fn write_output(s: &str) {
    use std::io::Write;
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    for b in s.bytes() {
        if b == b'\n' {
            out.write_all(b"\r\n").unwrap();
        } else {
            out.write_all(&[b]).unwrap();
        }
    }
    out.flush().unwrap();
}

struct RawModeGuard;

impl Drop for RawModeGuard {
    fn drop(&mut self) {
        let _ = crossterm::terminal::disable_raw_mode();
    }
}

fn main() {
    let Some(path) = std::env::args().nth(1) else {
        eprintln!("Usage: lc3 <program.obj>");
        std::process::exit(2);
    };
    let mut vm: VM = VM::new();
    match vm.read_image_file(&path) {
        Ok(origin) => vm.reg[Registers::RPC as usize] = origin,
        Err(e) => {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
    };
    crossterm::terminal::enable_raw_mode().unwrap();
    let _raw_mode_guard = RawModeGuard;
    match vm.run() {
        RunExit::Halted | RunExit::Interrupted => {}
    }
}
