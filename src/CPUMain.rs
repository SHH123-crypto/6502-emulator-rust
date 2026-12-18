use core::ops::Not;
use core::str;
use crate::opcode;
use crate::opcode;



pub struct Emulator {
    pub cpu: cpuReg,
    pub ram: CpuRam,
}

pub static mosCPU: cpuReg = cpuReg {
    a: 0x00,
    x: 0x00,
    y: 0x00,
    stkp: 0x00,
    pc: 0x0000,
    status: 0x00,
};

#[derive(Debug)]
pub struct CpuRam {
    pub ram_data: [u8; 0x10000],
}

impl CpuRam {
    pub fn new() -> Self {
        Self {
            ram_data: [0; 0x10000],
        }
    }

    pub fn ram_clear(&mut self) {
        self.ram_data = [0; 0x10000];
    }

}
pub static mut RAM: CpuRam = CpuRam {
    ram_data: [0; 0x10000],
};

pub mod Bus {
    use crate::CpuRam;
    //use super::RAM;

    pub fn ram_read(ram: &CpuRam, addr: u16) -> u8 {
        //this needs to read from ram
        ram.ram_data[addr as usize]
    }

    pub fn ram_write(ram: &mut CpuRam, addr: u16, data: u8) {
        //this needs to write to ram
        //unsafe {
        ram.ram_data[addr as usize] = data;
        //}
    }
}



pub struct Instruction {
    name: &'static str,
    func: fn(&mut Emulator, u8, u16),
    mode: AddressingMode,
    cycles: u8
}


#[repr(u8)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Flags6502 {
    C = 1 << 0, // Carry Bit
    Z = 1 << 1, // Zero
    I = 1 << 2, // Disable Interrupts
    D = 1 << 3, // Decimal Mode
    B = 1 << 4, // Break
    U = 1 << 5, // Unused
    V = 1 << 6, // Overflow
    N = 1 << 7, // Negative
}

impl Not for Flags6502 {
    type Output = u8;

    fn not(self) -> Self::Output {
        !(self as u8)
    }
}

pub struct cpuReg {
    a: u8,          //A register
    x: u8,          //X register
    y: u8,          //Y register
    stkp: u8,       //Stack Pointer (Points to location on Bus)
    pc: u16,        //Program Counter
    pub status: u8, //Status register
}

impl cpuReg {
    pub fn new() -> Self{
        Self {
            a: 0,
            x: 0,
            y: 0,
            stkp: 0,
            pc: 0,
            status: 0,
        }
    }
    pub fn get_flag(&self, flag: Flags6502) -> bool {
        self.status & flag as u8 != 0
    }

    pub fn set_flag(&mut self, flag: Flags6502, value: bool) {
        if value {
            self.status |= flag as u8;
        } else {
            self.status &= !flag as u8;
        }
    }
}

impl Emulator {

    mod opcode;

    fn push(&mut self, value: u8) {
        let addr = 0x0100 + self.cpu.stkp as u16;
        Bus::ram_write(&mut self.ram, addr, value);
        self.cpu.stkp = self.cpu.stkp.wrapping_sub(1);
    }

    fn pull(&mut self) -> u8 {
        self.cpu.stkp = self.cpu.stkp.wrapping_add(1);
        let addr = 0x0100 + self.cpu.stkp as u16;
        let val = Bus::ram_read(&self.ram, addr);
        val
    }

    pub fn cpu_reset(&mut self) {
        let addr_abs: u16 = 0xFFFC;
        let lo: u16 = Bus::ram_read(&self.ram, addr_abs).into();
        let hi: u16 = Bus::ram_read(&self.ram, addr_abs + 1).into();
        self.cpu.pc = (hi << 8) | lo;
        self.cpu.a = 0;
        self.cpu.x = 0;
        self.cpu.y = 0;
        self.cpu.stkp = 0xFD;
        self.cpu.status = 0x00;
    }

    pub fn fetch_byte(&mut self) -> u8 {
        let val = Bus::ram_read(&self.ram, self.cpu.pc);
        self.cpu.pc += 1;
        val
    }

    fn adc(&mut self, val: u8, _addr: u16) {
        let a = self.cpu.a;
        let carry_in = u16::from(self.cpu.get_flag(Flags6502::C));
        let binary_sum = a as u16 + val as u16 + carry_in;
        self.cpu.set_flag(Flags6502::Z, binary_sum as u8 == 0);

        let mut sum = binary_sum;
        if self.cpu.get_flag(Flags6502::D) {
            let mut low =
            (a & 0x0F) as u16 + (val & 0x0F) as u16 + carry_in;
            if low >= 0x0A {
                low = ((low + 0x06) & 0x0F) + 0x10;
            }

            sum = (a as u16 & 0xF0)
            + (val as u16 & 0xF0)
            + low;

            let intermediate = sum as u8;
            let overflow =
            (!(a ^ val) & (a ^ intermediate) & 0x80) != 0;
            self.cpu.set_flag(Flags6502::V, overflow);
            self.cpu.set_flag(Flags6502::N, intermediate & 0x80 != 0);

            if sum >= 0xA0 {
                sum += 0x60;
            }
        } else {
            let result = sum as u8;
            let overflow =
            (!(a ^ val) & (a ^ result) & 0x80) != 0;
            self.cpu.set_flag(Flags6502::V, overflow);
            self.cpu.set_flag(Flags6502::N, result & 0x80 != 0);
        }

        self.cpu.set_flag(Flags6502::C, sum > 0xFF);
        self.cpu.a = sum as u8;
    }

    fn and(&mut self, val: u8, _addr: u16) {
        let result = val & self.cpu.a;
        self.cpu.set_flag(Flags6502::Z, result == 0);
        self.cpu.set_flag(Flags6502::N, result & 0x80 != 0);
    }

    fn asl(&mut self, mut mem_val: u8, _addr: u16) {
        if mem_val == 0 {
            mem_val = self.cpu.a;
        }

        let last_bit = mem_val & 0x80;
        self.cpu.set_flag(Flags6502::C, last_bit != 0);

        let result = mem_val << 1;
        self.cpu.set_flag(Flags6502::Z, result == 0);
        self.cpu.set_flag(Flags6502::N, result & 0x80 != 0);

        if mem_val == self.cpu.a {
            self.cpu.a = result;
        }
    }

    fn bcc(&mut self, offset: u8, _addr: u16) {
        if !self.cpu.get_flag(Flags6502::C) {
            self.cpu.pc = self.cpu.pc.wrapping_add(offset as u16);
        }
    }

    fn bcs(&mut self, offset: u8, _addr: u16) {
        if self.cpu.get_flag(Flags6502::C) {
            self.cpu.pc = self.cpu.pc.wrapping_add(offset as u16);
        }
    }

    fn beq(&mut self, offset: u8, _addr: u16) {
        if self.cpu.get_flag(Flags6502::Z) {
            self.cpu.pc = self.cpu.pc.wrapping_add(offset as u16);
        }
    }

    fn bit(&mut self, val: u8, _addr: u16) {
        let result = self.cpu.a & val;
        self.cpu.set_flag(Flags6502::Z, result == 0);
        self.cpu.set_flag(Flags6502::V, val & 0x40 != 0);
        self.cpu.set_flag(Flags6502::N, val & 0x80 != 0);
    }

    fn bmi(&mut self, offset: u8, _addr: u16) {
        if self.cpu.get_flag(Flags6502::N) {
            self.cpu.pc = self.cpu.pc.wrapping_add(offset as u16);
        }
    }

    fn bne(&mut self, offset: u8, _addr: u16) {
        if !self.cpu.get_flag(Flags6502::Z) {
            self.cpu.pc = self.cpu.pc.wrapping_add(offset as u16);
        }
    }

    fn bpl(&mut self, offset: u8, _addr: u16) {
        if !self.cpu.get_flag(Flags6502::N) {
            self.cpu.pc = self.cpu.pc.wrapping_add(offset as u16);
        }
    }

    fn brk(&mut self, _val: u8, _addr: u16) {
        let ret_addr = self.cpu.pc + 2;
        let lo: u8 = (ret_addr >> 8) as u8;
        let hi: u8 = ret_addr as u8;
        self.push(hi);
        self.push(lo);
        self.cpu.set_flag(Flags6502::B, false);
    }

    fn bvc(&mut self, offset: u8, _addr: u16) {
        if self.cpu.get_flag(Flags6502::V) {
            self.cpu.pc = self.cpu.pc.wrapping_add(offset as u16);
        }
    }

    fn bvs(&mut self, offset: u8, _addr: u16) {
        if !self.cpu.get_flag(Flags6502::V) {
            self.cpu.pc = self.cpu.pc.wrapping_add(offset as u16);
        }
    }

    fn clc(&mut self, _val: u8, _addr: u16) {
        self.cpu.set_flag(Flags6502::C, false);
    }

    fn cld(&mut self, _val: u8, _addr: u16) {
        self.cpu.set_flag(Flags6502::D, false);
    }

    fn cli(&mut self, _val: u8, _addr: u16) {
        self.cpu.set_flag(Flags6502::I, false);
    }

    fn clv(&mut self, _val: u8, _addr: u16) {
        self.cpu.set_flag(Flags6502::V, false);
    }

    fn cmp(&mut self, operand: u8, _addr: u16) {
        self.cpu.set_flag(Flags6502::C, self.cpu.a >= operand);
        self.cpu.set_flag(Flags6502::Z, self.cpu.a == operand);
        self.cpu.set_flag(Flags6502::N, self.cpu.a < operand);
    }

    fn cpx(&mut self, operand: u8, _addr: u16) {
        self.cpu.set_flag(Flags6502::C, self.cpu.x >= operand);
        self.cpu.set_flag(Flags6502::Z, self.cpu.x == operand);
        self.cpu.set_flag(Flags6502::N, self.cpu.x < operand);
    }

    fn cpy(&mut self, operand: u8, _addr: u16) {
        self.cpu.set_flag(Flags6502::C, self.cpu.y >= operand);
        self.cpu.set_flag(Flags6502::Z, self.cpu.y == operand);
        self.cpu.set_flag(Flags6502::N, self.cpu.y < operand);
    }

    fn dec(&mut self, mut operand: u8, _addr: u16) -> u8 {
        operand -= 1;
        self.cpu.set_flag(Flags6502::N, operand & 0x80 != 0);
        self.cpu.set_flag(Flags6502::Z, operand == 0);
        operand
    }

    fn dex(&mut self, _val: u8, _addr: u16) {
        self.cpu.x -= 1;
        if self.cpu.x < 0 {
            self.cpu.set_flag(Flags6502::N, true);
        }
        else if self.cpu.x == 0 {
            self.cpu.set_flag(Flags6502::Z, true);
        }
    }

    fn dey(&mut self, _val: u8, _addr: u16) {
        self.cpu.y -= 1;
        if self.cpu.y < 0 {
            self.cpu.set_flag(Flags6502::N, true);
        }
        else if self.cpu.y == 0 {
            self.cpu.set_flag(Flags6502::Z, true);
        }
    }

    fn eor(&mut self, operand: u8, _addr: u16) {
        let result = self.cpu.a ^ operand;
        self.cpu.set_flag(Flags6502::Z, result == 0);
        self.cpu.set_flag(Flags6502::N, result & 0x80 != 0);
    }

    fn inc(&mut self, mut operand: u8, _addr: u16) -> u8 {
        operand += 1;
        if operand < 0 {
            self.cpu.set_flag(Flags6502::N, true);
        }
        else if operand == 0 {
            self.cpu.set_flag(Flags6502::Z, true);
        }
        operand
    }

    fn inx(&mut self, _val: u8, _addr: u16) {
        self.cpu.x += 1;
        self.cpu.set_flag(Flags6502::N, self.cpu.x & 0x80 != 0);
        self.cpu.set_flag(Flags6502::Z, self.cpu.x == 0);
    }

    fn iny(&mut self, _val: u8, _addr: u16) {
        self.cpu.y += 1;
        if self.cpu.y < 0 {
            self.cpu.set_flag(Flags6502::N, true);
        }
        else if self.cpu.y == 0 {
            self.cpu.set_flag(Flags6502::Z, true);
        }
    }

    fn jmp(&mut self, _val: u8, addr: u16) {
        self.cpu.pc = addr;
    }

    fn jsr(&mut self, _val: u8, _addr: u16) {
        let ret_addr = self.cpu.pc - 1;
        self.push((ret_addr >> 8) as u8);
        self.push(ret_addr as u8);
    }

    fn lda(&mut self, val: u8, _addr: u16) {
        self.cpu.set_flag(Flags6502::Z, val == 0);
        self.cpu.set_flag(Flags6502::N, val & 0x80 != 0);
        self.cpu.a = val;
    }

    fn ldx(&mut self, val: u8, _addr: u16) {
        self.cpu.set_flag(Flags6502::Z, val == 0);
        self.cpu.set_flag(Flags6502::N, val & 0x80 != 0);
        self.cpu.x = val;
    }

    fn ldy(&mut self, val: u8, _addr: u16) {
        self.cpu.set_flag(Flags6502::Z, val == 0);
        self.cpu.set_flag(Flags6502::N, val & 0x80 != 0);
        self.cpu.y = val;
    }

    fn lsr(&mut self, mut val: u8, _addr: u16) {
        if val == 0 {
            val = self.cpu.a;
        }

        let last_bit = val & 0x80;
        self.cpu.set_flag(Flags6502::C, last_bit != 0);
        let result = val >> 1;
        self.cpu.set_flag(Flags6502::Z, result == 0);
        self.cpu.set_flag(Flags6502::N, false);

        if val == self.cpu.a {
            self.cpu.a = result;
        }
    }

    fn nop(&mut self, _val: u8, _addr: u16) {
        ()
    }

    fn ora(&mut self, val: u8, _addr: u16) {
        let result = val | self.cpu.a;
        self.cpu.set_flag(Flags6502::Z, result == 0);
        self.cpu.set_flag(Flags6502::N, result & 0x80 != 0);
    }

    fn pha(&mut self, _val: u8, _addr: u16) {
        self.push(self.cpu.a);
    }

    fn php(&mut self, _val: u8, _addr: u16) {
        self.push(self.cpu.status);
    }

    fn pla(&mut self, _val: u8, _addr: u16) {
        let val = self.pull();
        self.cpu.set_flag(Flags6502::Z, val == 0);
        self.cpu.set_flag(Flags6502::N, val & 0x80 != 0);
        self.cpu.a = val;
    }

    fn plp(&mut self, _val: u8, _addr: u16) {
        let val = self.pull();
        self.cpu.status = val;
        self.cpu.set_flag(Flags6502::C, 0x01 & val != 0);
        self.cpu.set_flag(Flags6502::Z, 0x02 & val != 0);
        self.cpu.set_flag(Flags6502::I, 0x04 & val != 0);
        self.cpu.set_flag(Flags6502::D, 0x08 & val != 0);
        self.cpu.set_flag(Flags6502::B, 0x10 & val != 0);
        self.cpu.set_flag(Flags6502::U, 0x20 & val != 0);
        self.cpu.set_flag(Flags6502::V, 0x40 & val != 0);
        self.cpu.set_flag(Flags6502::N, 0x80 & val != 0);
    }

    fn rol(&mut self, mut val: u8, _addr: u16) {
        if val == 0 {
            val = self.cpu.a;
        }
        self.cpu.set_flag(Flags6502::C, 0x80 & val != 0);
        val = val << 1;
        self.cpu.set_flag(Flags6502::Z, val == 0);
        self.cpu.set_flag(Flags6502::N, val & 0x80 != 0);
    }

    fn ror(&mut self, mut val: u8, _addr: u16) {
        if val == 0 {
            val = self.cpu.a;
        }
        self.cpu.set_flag(Flags6502::C, 0x80 & val != 0);
        val = val >> 1;
        self.cpu.set_flag(Flags6502::Z, val == 0);
        self.cpu.set_flag(Flags6502::N, val & 0x80 != 0);
    }

    fn rti(&mut self, _val: u8, _addr: u16) {
        let flags = self.pull();
        self.cpu.status = flags;
        self.cpu.set_flag(Flags6502::C, 0x01 & flags != 0);
        self.cpu.set_flag(Flags6502::Z, 0x02 & flags != 0);
        self.cpu.set_flag(Flags6502::I, 0x04 & flags != 0);
        self.cpu.set_flag(Flags6502::B, 0x10 & flags != 0);
        self.cpu.set_flag(Flags6502::U, 0x20 & flags != 0);
        self.cpu.set_flag(Flags6502::V, 0x40 & flags != 0);
        self.cpu.set_flag(Flags6502::N, 0x80 & flags != 0);
        self.cpu.set_flag(Flags6502::D, 0x08 & flags != 0);
        let lo_pc = self.pull();
        let hi_pc = self.pull();
        let pc = (lo_pc as u16) | (hi_pc as u16);
        self.cpu.pc = pc;
    }

    fn rts(&mut self, _val: u8, _addr: u16) {
        let lo_pc = self.pull();
        let hi_pc = self.pull();
        let pc = (lo_pc as u16) | (hi_pc as u16);
        self.cpu.pc = pc - 1;
    }

    fn sbc(&mut self, val: u8, _addr: u16) {
        if !(self.cpu.get_flag(Flags6502::D)) {
            self.adc(!val, _addr);
            return;
        }
        let c = u16::from(self.cpu.get_flag(Flags6502::C));
        let borrow = 1 - c;
        let diff = (self.cpu.a as u16).wrapping_sub(val as u16).wrapping_sub(borrow);
        self.cpu.set_flag(Flags6502::C, diff < 0x100);
        self.cpu.set_flag(Flags6502::Z, (diff as u8) == 0);
        self.cpu.set_flag(Flags6502::N, (diff & 0x80) != 0);
        self.cpu.set_flag(Flags6502::V, ((self.cpu.a ^ (diff as u8)) & (self.cpu.a ^ val) & 0x80) != 0);
        let mut lo = ((self.cpu.a & 0b00001111) as u16).wrapping_sub((val & 0b00001111) as u16).wrapping_sub(borrow);
        if (lo & 0x10) != 0 {
            lo = (lo.wrapping_sub(6) & 0b00001111).wrapping_sub(0x10);
        }
        let mut hi = ((self.cpu.a & 0b11110000) as u16).wrapping_sub((val & 0b11110000) as u16).wrapping_add(lo);
        if (hi & 0x100) != 0 {
            hi = hi.wrapping_sub(0x60);
        }
        self.cpu.a = hi as u8;
    }

    fn sec(&mut self, _val: u8, _addr: u16) {
        self.cpu.set_flag(Flags6502::C, true);
    }

    fn sed(&mut self, _val: u8, _addr: u16) {
        self.cpu.set_flag(Flags6502::D, true);
    }

    fn sei(&mut self, _val: u8, _addr: u16) {
        self.cpu.set_flag(Flags6502::I, true);
    }

    fn sta(&mut self, _val: u8, addr: u16) {
        Bus::ram_write(&mut self.ram, addr, self.cpu.a);
    }

    fn stx(&mut self, _val: u8, addr: u16) {
        Bus::ram_write(&mut self.ram, addr, self.cpu.x);
    }

    fn sty(&mut self, _val: u8, addr: u16) {
        Bus::ram_write(&mut self.ram, addr, self.cpu.y);
    }

    fn tax(&mut self, _val: u8, _addr: u16) {
        self.cpu.x = self.cpu.a;
        self.cpu.set_flag(Flags6502::Z, self.cpu.x == 0);
        self.cpu.set_flag(Flags6502::N, self.cpu.x & 0x80 != 0);
    }

    fn tay(&mut self, _val: u8, _addr: u16) {
        self.cpu.y = self.cpu.a;
        self.cpu.set_flag(Flags6502::Z, self.cpu.y == 0);
        self.cpu.set_flag(Flags6502::N, self.cpu.y & 0x80 != 0);
    }

    fn tsx(&mut self, _val: u8, _addr: u16) {
        self.cpu.x = self.cpu.stkp;
        self.cpu.set_flag(Flags6502::Z, self.cpu.x == 0);
        self.cpu.set_flag(Flags6502::N, self.cpu.x & 0x80 != 0);
    }

    fn txa(&mut self, _val: u8, _addr: u16) {
        self.cpu.a = self.cpu.x;
        self.cpu.set_flag(Flags6502::Z, self.cpu.a == 0);
        self.cpu.set_flag(Flags6502::N, self.cpu.a & 0x80 != 0);
    }

    fn txs(&mut self, _val: u8, _addr: u16) {
        self.cpu.stkp = self.cpu.x;
        self.cpu.set_flag(Flags6502::Z, self.cpu.stkp == 0);
        self.cpu.set_flag(Flags6502::N, self.cpu.stkp & 0x80 != 0);
    }

    fn tya(&mut self, _val: u8, _addr: u16) {
        self.cpu.a = self.cpu.y;
        self.cpu.set_flag(Flags6502::Z, self.cpu.a == 0);
        self.cpu.set_flag(Flags6502::N, self.cpu.a & 0x80 != 0);
    }



    fn execute(&mut self, opc: u8) {
        let operation: opcode::Opcode = opcode::OPCODE_TABLE[opc as usize];
        let op_mode: opcode::AddressingMode = operation.mode;
        match op_mode {
            opcode::AddressingMode::Accumulator => {}
            opcode::AddressingMode::Immediate => {}
            opcode::AddressingMode::Absolute => {}
            opcode::AddressingMode::ZeroPage => {}
            opcode::AddressingMode::ZeroPageX => {}
            opcode::AddressingMode::ZeroPageY => {}
            opcode::AddressingMode::AbsoluteX => {}
            opcode::AddressingMode::AbsoluteY => {}
            opcode::AddressingMode::Implied => {}
            opcode::AddressingMode::Relative => {}
            opcode::AddressingMode::IndexedIndirectX => {}
            opcode::AddressingMode::IndirectIndexedY => {}
            opcode::AddressingMode::Indirect => {}
        }
    }






















}
