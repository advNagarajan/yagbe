// Importing registers.rs
use crate::registers::Registers;


pub struct CPU {
    pub registers: Registers,
    pub memory: [u8:0x10000],
    pub cycles: u32,
}


impl CPU {
    pub fn fetch(&mut self) -> u8 {
            let opcode = self.memory[self.registers.pc as usize];
            self.registers.pc = self.registers.pc.wrapping_add(1);
            opcode
    }


    pub fn fetch16(&mut self) -> u16 {
        let low_byte = self.fetch();
        let high_byte = self.fetch();
        ((high_byte as u16) << 8) | (low_byte as u16)
    }


    pub fn decode(&mut self, opcode: u8) {
        let opcode = self.fetch();


        if opcode == 0xCB {
            let extendedOpcode = self.fetch();
            self.prefixExecute(extendedOpcode);
        }
        else {
            self.execute(opcode);
        }
    }


    pub fn execute(&mut self, opcode: u8) {
        match opcode {
            0x00 => self.nop() // NOP - No operation
            0x01 => self.ld_reg_nn("bc"), // LD BC,u16 - Load 16 bit value to BC
            0x02 => self.ld_reg_a("bc"),  // LD (BC),A - Load to the address pointed to by BC in the memory, the value of A
            0x03 => self.inc_reg_double("bc"), // INC BC - Increment BC by 1
            0x04 => self.inc_reg_single("b"), // INC B - Increment B by 1
            0x05 => self.dec_reg_single("b"), // DEC B - Decrement B by 1
            0x06 => self.ld_reg_n("b"), // LD B,u8 - Load 8 bit value to B
            0x07 => self.rlca(), // RLCA - Rotate contents of A (left)
            0x08 => self.ld_nn_sp(), // LD (u16),SP - Load to the address, the value of SP
            0x09 => self.add_reg_reg("hl", "bc"), // ADD HL,BC - Add the value of HL and BC, store it in HL
            0x0A => self.ld_a_reg("bc"), // LD A,(BC) - Load to A, the value pointed to in the memory by the address in BC
            0x0B => self.dec_reg_double("bc"), // DEC BC - Decrement BC by 1
            0x0C => self.inc_reg_single("c"), // INC C - Increment C by 1
            0x0D => self.dec_reg_single("c"), // DEC C - Decrement C by 1
            0x0E => self.ld_reg_n("c"), // LD C,u8 - Load 8 bit value to C
            0x0F => self.rrca(), // RRCA - Rotate contents of A (right)
            0x10 => self.stop(), // STOP - what do you think (O_O)
            0x11 => self.ld_reg_nn("de"), // LD DE,u16 - Load 16 bit value to DE
            0x12 => self.ld_reg_a("de"), // LD (DE),A - Load to the address pointed to by DE in the memory, the value of A
            0x13 => self.inc_reg_double("de"), // INC DE - Increment DE by 1
            0x14 => self.inc_reg_single("d"), // IND D - Increment D by 1
            0x15 => self.dec_reg_single("d"), // DEC D - Decrement D by 1
            0x16 => self.ld_reg_n("d") // LD D,u8 - Load 8 bit value to B
            0x17 => self.rla(); // RLA - Rotate contents of A using Carry flag (left)
            0x18 => self.jr_regular(); // JR i8 - Jump based on the value in the PC
            0x19 => self.add_reg_reg("hl", "de"), // ADD HL,DE - Add the value of HL and DE, store it in HL
            0x1A => self.ld_a_reg("de"), // LD A,(DE) - Load to A, the value pointed to in the memory by the address in DE
            0x1B => self.dec_reg_double("de"), // DEC DE -  Decrement BC by 1
            0x1C => self.inc_reg_single("e"), // INC E - Increment E by 1
            0x1D => self.dec_reg_single("e"), // DEC E - Decrement E by 1
            0x1E => self.ld_reg_n("e"), // LD E,u8 - Load 8 bit value to E
            0x1F => self.rra(), // RRA - Rotate contents of A using Carry flag (right)
            0x20 => self.jr_flag("Z", false) // JR NZ,i8 - Regular jump if Z is 0, or proceed with the next instruction
            0x21 => self.ld_reg_nn("hl"), // LD HL,u16 - Load 16 bit value to HL
            0x22 => self.ld_reg_a("hl", "+"), // LD (HL+),A - Load to the address pointed to by HL in the memory, the value of A, and increment HL
            0x23 => self.inc_rec_double("hl"), // INC HL - Increment HL by 1
            0x24 => self.inc_rec_single("h"), // INC H - Increment H by 1
            0x25 => self.dec_rec_single("h"), // DEC H - Decrement H by 1
            0x26 => self.ld_reg_n("h"), // LD H,u8 - Load 8 bit value to H
            0x27 => // DO LATER
            0x28 => self.jr_flag("Z", true), // JR Z,i8 - Regular jump is Z is 1, or proceed with the next instruction
            0x29 => self.add_reg_reg("hl", "hl"), // ADD HL,HL - Add the value of HL and HL, store it in HL
            0x2A => // DO LATER
            0x2B => self.dec_rec_double("hl"), // DEC HL - Decrement HL by 1
            0x2C => self.inc_rec_single("l"), // INC L - Increment L by 1
            0x2D => self.dec_rec_single("l"), // DEC L - Decrement L by 1
            0x2E => self.ld_reg_n("l"), // LD L,u8 - Load 8 bit value to L
            0x2F => 

            other=> panic!("Instruction {:2X} is not implemented", other),
        }
    }


    pub fn get_helper(&self, reg: &str) -> u8 {
        match reg {
            "a" => self.registers.get_a(),
            "b" => self.registers.get_b(),
            "c" => self.registers.get_c(),
            "d" => self.registers.get_d(),
            "e" => self.registers.get_e(),
            "h" => self.registers.get_h(),
            "l" => self.registers.get_l(),
            _ => panic!("Invalid register name: {}", reg),
        }
    }


    pub fn get_helper_double(&self, reg: &str) -> u16 {
        match reg {
            "bc" => self.registers.get_bc(),
            "de" => self.registers.get_de(),
            "hl" => self.registers.get_hl(),
            _ => panic!("Invalid register name: {}", reg),
        }
    }


    pub fn set_helper(&mut self, reg: &str, value: u8) {
        match reg {
            "a" => self.registers.set_a(value),
            "b" => self.registers.set_b(value),
            "c" => self.registers.set_c(value),
            "d" => self.registers.set_d(value),
            "e" => self.registers.set_e(value),
            "h" => self.registers.set_h(value),
            "l" => self.registers.set_l(value),
            _ => panic!("Invalid register name: {}", reg),
        }
    }

    pub fn set_helper_double(&mut self, reg: &str, value: u16) {
        match reg {
            "bc" => self.registers.set_bc(value),
            "de" => self.registers.set_de(value),
            "hl" => self.registers.set_hl(value),
            _ => panic!("Invalid register name: {}", reg),
        }
    }


    pub fn nop(&mut self) {
        // Nothing because no operation

        // 0x00
        self.cycles += 4
    }


    pub fn ld_reg_nn(&mut self, reg1: &str) {
        // 0x01, 0x11, 31
        let value = self.fetch16();
        self.set_helper_double(reg, value);


       self.cycles += 12
    }


    pub fn ld_reg_a(&mut self, reg: &str, modifier: Option<&str>) { // Memory
        // 0x02, 0x12, 0x22
        let address = self.get_helper_double(reg);
        let value = self.registers.get_a();
       
        self.memory[address as usize] = value;

        match modifier {
            Some("+") => {
                let value = self.get_helper_double(reg);
                let new_value = value.wrapping_add(1);
                self.set_helper_double(reg, new_value);
            }
            Some("-") => {
                let value = self.get_helper_double(reg);
                let new_value = value.wrapping_sub(1);
                self.set_helper_double(reg, new_value);
            }
            _ => {
                // Nothing
            }
        }

        self.cycles += 8
    }


    pub fn inc_reg_double(&mut self, reg: &str) {
        // 0x03, 0x13, 0x23
        let value = self.get_helper_double(reg);
        let new_value = value.wrapping_add(1);
        self.set_helper_double(reg, new_value);

        self.cycles += 4
    }


    pub fn inc_reg_single(&mut self, reg: &str) {
        // 0x04, 0x0C, 0x14, 0x1C, 0x24, 0x2C
        let value = self.get_helper(reg);
        let new_value = value.wrapping_add(1);
        self.set_helper(reg, new_value);


        self.registers.set_flag(FLAG_Z, new_value == 0);
        self.registers.set_flag(FLAG_N, false);
        self.registers.set_flag(FLAG_H, (value & 0x0F) == 0x0F);


        self.cycles += 4;
    }


    pub fn dec_reg_single(&mut self, reg: &str) {
        // 0x05, 0x0D, 0x15, 0x1D, 0x25, 0x2D
        let value = self.get_helper(reg);
        let new_value = value.wrapping_sub(1);
        self.set_helper(reg, new_value);


        self.registers.set_flag(FLAG_Z, new_value == 0);
        self.registers.set_flag(FLAG_N, true);
        self.registers.set_flag(FLAG_H, (value & 0x0F) == 0x00);


        self.cycles += 4;
    }


    pub fn ld_reg_n(&mut self, reg: &str) {
        // 0x06, 0x0E, 0x16, 0x1E, 0x26, 0x2E
        let value = self.fetch();
        self.set_helper(reg, value);


        self.cycles += 8;
    }


    pub fn rlca(&mut self) {
        // 0x07
        let value = self.registers.get_a();
        let carry = (a & 0x80) >> 7;


        let new_value = (value << 1) | carry;
        self.registers.set_a(new_value);


        self.registers.set_flag(FLAG_Z, false);
        self.registers.set_flag(FLAG_N, false);
        self.registers.set_flag(FLAG_H, false);
        self.registers.set_flag(FLAG_C, carry != 0);


        self.cycles += 4;
    }


    pub fn ld_nn_sp(&mut self) { // Memory
        // 0x08
        let address = self.fetch16();
        let sp = self.registers.sp;  


        self.memory[address as usize] = (sp & 0xFF) as u8;          
        self.memory[(address + 1) as usize] = (sp >> 8) as u8;  


        self.cycles += 20;


    }

    pub fn add_reg_reg(&mut self, reg1: &str, reg2: &str) {
        // 0x09, 0x19, 0x29
        let value_1 = self.get_helper_double(reg1);
        let value_2 = self.get_helper_double(reg2);


        let result = value_1.wrapping_add(value_2);
        self.set_helper_double(reg1, result);


        self.registers.set_flag(FLAG_N, false);
        self.registers.set_flag(FLAG_H, ((value_1 & 0x0FFF) + (value_2 & 0x0FFF)) > 0x0FFF);
        self.registers.set_flag(FLAG_C, value_1 > 0xFFFF - value_2);


        self.cycles += 8;
    }


    pub fn ld_a_reg(&mut self, reg: &str, modifier: Option<&str>) { // Memory
        // 0x0A, 0x1A
        let address = self.get_helper_double(reg);
        let value = self.memory[address as usize];
        self.registers.set_a(value);

        match modifier {
            Some("+") => {
                let value = self.get_helper_double(reg);
                let new_value = value.wrapping_add(1);
                self.set_helper_double(reg, new_value);
            }
            Some("-") => {
                let value = self.get_helper_double(reg);
                let new_value = value.wrapping_sub(1);
                self.set_helper_double(reg, new_value);
            }
            _ => {
                // Nothing
            }
        }

        self.cycles += 8;
    }


    pub fn dec_reg_double(&mut self, reg: &str) {
        // 0x0B, 0x1B, 0x2B
        let value = self.get_helper_double(reg);
        let new_value = value.wrapping_sub(1);
        self.set_helper_double(reg, new_value);

        self.cycles += 8;
    }


    pub fn rrca(&mut self) {
        // 0x0F
        let a = self.registers.get_a();
        let carry = a & 0x01;    
        let new_a = (a >> 1) | (carry << 7);
        self.registers.set_a(new_a);


        self.registers.set_flag(FLAG_Z, false);
        self.registers.set_flag(FLAG_N, false);
        self.registers.set_flag(FLAG_H, false);
        self.registers.set_flag(FLAG_C, carry != 0);
   
        self.cycles += 4;
    }


    pub fn stop(&mut self) { // Possible memory
        // Some sort of stop thing here.
       
        // 0x10
        self.cycles += 4;
    }


    pub fn rla(&mut self) {
        // 0x17
        let value = self.registers.get_a();
        let carry = self.registers.get_flag(FLAG_C);


        let new_value = (value << 1) | carry;
        self.registers.set_a(new_value);


        self.registers.set_flag(FLAG_Z, false);
        self.registers.set_flag(FLAG_N, false);
        self.registers.set_flag(FLAG_H, false);
        self.registers.set_flag(FLAG_C, (value & 0x80) != 0);
   
        self.cycles += 4;
    }


    pub fn jr_regular(&mut self) {
        // 0x18
        let offset = self.fetch() as i8;
        let pc = self.registers.pc as i32;
        let new_pc = (pc + offset as i32) as u16;


        self.registers.pc = new_pc;


        self.cycles += 12;
    }


    pub fn rra(&mut self) {
        // 0x1F
        let value = self.registers.get_a();
        let carry = self.registers.get_flag(FLAG_C);
   
        let new_value = (value >> 1) | ((carry as u8) << 7);
        self.registers.set_a(new_value);
   
        self.registers.set_flag(FLAG_Z, false);
        self.registers.set_flag(FLAG_N, false);
        self.registers.set_flag(FLAG_H, false);
        self.registers.set_flag(FLAG_C, (value & 0x01) != 0);
   
        self.cycles += 4;
    }
   
    pub fn jr_flag(&mut self, flag: &str, target: bool) {
        // 0x20, 0x28, 0x30, 0x38
        if flag == "Z" {
            if self.registers.get_flag(FLAG_Z) == target {
                self.jr_regular();
            } else {
                self.registers.pc = self.registers.pc.wrapping_add(1);


                self.cycles += 8;
            }
        } else if flag == "C" {
            if self.registers.get_flag(FLAG_C) == target {
                self.jr_regular();
            } else {
                self.registers.pc = self.registers.pc.wrapping_add(1);

                self.cycles += 8;
            }
        }
    }
}
