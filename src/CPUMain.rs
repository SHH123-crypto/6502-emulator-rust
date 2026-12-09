use core::ops::Not;



pub struct Emulator {
    CPU: cpuReg,
    RAM: CpuRam,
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
        unsafe { ram.ram_data[addr as usize] }
    }

    pub fn ram_write(ram: &mut CpuRam, addr: u16, data: u8) {
        //this needs to write to ram
        //unsafe {
        unsafe {
            ram.ram_data[addr as usize] = data;
        }
        //}
    }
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

    pub fn cpu_reset(&mut self) {
        let addr_abs: u16 = 0xFFFC;
        let lo: u16 = Bus::ram_read(&ram, addr_abs + 0).into();
        let hi: u16 = Bus::ram_read(&ram, addr_abs + 1).into();
        self.pc = (hi << 8) | lo;
        self.a = 0;
        self.x = 0;
        self.y = 0;
        self.stkp = 0xFD;
        self.status = 0x00;
    }

    pub fn fetch_byte(&mut self, ram: &CpuRam) -> u8 {
        let val = Bus::ram_read(&ram, self.pc);
        self.pc = self.pc + 1;
        val
    }

    fn adc(&mut self, val: u8) {
        let a = self.a; 
        let carry_in = u16::from(self.get_flag(Flags6502::C)); 
        let binary_sum = a as u16 + val as u16 + carry_in;
        self.set_flag(Flags6502::Z, binary_sum as u8 == 0);
        let mut sum = binary_sum;
        if self.get_flag(Flags6502::D) {
            let mut low = (a & 0x0F) as u16 + (val & 0x0F) as u16 + carry_in;
            if low >= 0x0A {
                low = ((low + 0x06) & 0x0F) + 0x10;
            }
            sum = (a as u16 & 0xF0) + (val as u16 & 0xF0) + low;
            let intermediate = sum as u8;
            let overflow = (!(a ^ val) & (a ^ intermediate) & 0x80) != 0;
            self.set_flag(Flags6502::V, overflow);
            self.set_flag(Flags6502::N, intermediate & 0x80 != 0);
            if sum >= 0xA0 {
                sum += 0x60;
            }
        } else {
            let result = sum as u8;
            let overflow = (!(a ^ val) & (a ^ result) & 0x80) != 0;
            self.set_flag(Flags6502::V, overflow);
            self.set_flag(Flags6502::N, result & 0x80 != 0);
        }
        self.set_flag(Flags6502::C, sum > 0xFF);
        self.a = sum as u8;
    }
    
    fn and(&mut self, val: u8) {
        let result: u8 = val & self.a;
        if self.a == 0 {
            self.set_flag(Flags6502::Z, true);
        }
        self.set_flag(Flags6502::N, result & 0x80 != 0);
    }

    fn asl(&mut self, mut mem_val: u8) {
        if mem_val == 0 {
            mem_val = self.a;
        }
        let last_bit = mem_val & 0x80;
        self.set_flag(Flags6502::C, last_bit == 1);
        let result = mem_val << 1;
        self.set_flag(Flags6502::N, result == 1);
        if result == 0 {
            self.set_flag(Flags6502::Z, true);
        }
    }

    fn bcc(&mut self, offset: u8) {
        if !(self.get_flag(Flags6502::C)) {    
            self.pc += (offset as u16);
        }
    }

    fn bcs(&mut self, offset: u8) {
        if self.get_flag(Flags6502::C) {
            self.pc += (offset as u16);
        }
    }

    fn beq(&mut self, offset: u8) {
        if self.get_flag(Flags6502::Z) {
            self.pc += (offset as u16);
        }
    }

    fn bit(&mut self, val: u8) {
        let result = self.a & val;
        self.set_flag(Flags6502::Z, result == 0);
        self.set_flag(Flags6502::V, val & 0x40 == 1);
        self.set_flag(Flags6502::N, val & 0x80 == 1);
    }

    fn bmi(&mut self, offset: u8) {
        if self.get_flag(Flags6502::N) {
            self.pc += (offset as u16);
        }
    }

    fn bne(&mut self, offset: u8) {
        if !(self.get_flag(Flags6502::Z)) {
            self.pc += (offset as u16);
        }
    }

    fn bpl(&mut self, offset: u8) {
        if !(self.get_flag(Flags6502::N)) {
            self.pc += (offset as u16);
        }
    }

    /*
     The return address pushed to the stack is       *
     PC+2, providing an extra byte of spacing for a break mark
     (identifying a reason for the break.)
     The status register will be pushed to the stack with the break
     flag set to 1. However, when retrieved during RTI or by a PLP
     instruction, the break flag will be ignored.
     The interrupt disable flag is not set automatically.
     */
    fn brk(&mut self) {}

    fn bvc(&mut self, offset: u8) {
        if self.get_flag(Flags6502::V) {
            self.pc += (offset as u16);
        }
    }

    fn bvs(&mut self, offset: u8) {
        if !(self.get_flag(Flags6502::V)) {
            self.pc += (offset as u16);
        }
    }


    fn clc(&mut self) {
        self.set_flag(Flags6502::C, false);
    }

    fn cld(&mut self) {
        self.set_flag(Flags6502::D, false);
    }

    fn cli(&mut self) {
        self.set_flag(Flags6502::I, false);
    }

    fn clv(&mut self) {
        self.set_flag(Flags6502::V, false);
    }

    
}
