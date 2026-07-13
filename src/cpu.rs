pub const FLAG_CARRY: u8 = 0b0001_0000;
pub const FLAG_HALF_CARRY: u8 = 0b0010_0000;
pub const FLAG_SUBTRACT: u8 = 0b0100_0000;
pub const FLAG_ZERO: u8 = 0b1000_0000;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuLr35902 {
    bytes: [u8; 12],
}

impl CpuLr35902 {
    pub fn new(reset_addr: u16, skip_boot_rom: bool) -> Self {
        let mut cpu = Self { bytes: [0; 12] };
        cpu.set_pc(reset_addr);
        cpu.set_sp(0xFFFE);

        if !skip_boot_rom {
            cpu.set_af(0x01B0);
            cpu.set_bc(0x0013);
            cpu.set_de(0x00D8);
            cpu.set_hl(0x014D);
        }

        cpu
    }

    #[inline(always)]
    pub fn pc(&self) -> u16 {
        u16::from_le_bytes([self.bytes[0], self.bytes[1]])
    }

    #[inline(always)]
    pub fn set_pc(&mut self, val: u16) {
        self.bytes[0..2].copy_from_slice(&val.to_le_bytes());
    }

    #[inline(always)]
    pub fn advance_pc(&mut self, n: u16) {
        let next = self.pc().wrapping_add(n);
        self.set_pc(next);
    }

    #[inline(always)]
    pub fn sp(&self) -> u16 {
        u16::from_le_bytes([self.bytes[2], self.bytes[3]])
    }
    #[inline(always)]
    pub fn set_sp(&mut self, val: u16) {
        self.bytes[2..4].copy_from_slice(&val.to_le_bytes());
    }

    #[inline(always)]
    pub fn af(&self) -> u16 {
        u16::from_le_bytes([self.bytes[4], self.bytes[5]])
    }
    #[inline(always)]
    pub fn set_af(&mut self, val: u16) {
        self.bytes[4..6].copy_from_slice(&val.to_le_bytes());
    }

    #[inline(always)]
    pub fn a(&self) -> u8 {
        self.bytes[4]
    }
    #[inline(always)]
    pub fn set_a(&mut self, val: u8) {
        self.bytes[4] = val;
    }

    #[inline(always)]
    pub fn f(&self) -> u8 {
        self.bytes[5] & 0xF0
    }
    #[inline(always)]
    pub fn set_f(&mut self, val: u8) {
        self.bytes[5] = val & 0xF0;
    }

    #[inline(always)]
    pub fn bc(&self) -> u16 {
        u16::from_le_bytes([self.bytes[6], self.bytes[7]])
    }
    #[inline(always)]
    pub fn set_bc(&mut self, val: u16) {
        self.bytes[6..8].copy_from_slice(&val.to_le_bytes());
    }
    #[inline(always)]
    pub fn b(&self) -> u8 {
        self.bytes[6]
    }
    #[inline(always)]
    pub fn set_b(&mut self, val: u8) {
        self.bytes[6] = val;
    }
    #[inline(always)]
    pub fn c(&self) -> u8 {
        self.bytes[7]
    }
    #[inline(always)]
    pub fn set_c(&mut self, val: u8) {
        self.bytes[7] = val;
    }

    #[inline(always)]
    pub fn de(&self) -> u16 {
        u16::from_le_bytes([self.bytes[8], self.bytes[9]])
    }
    #[inline(always)]
    pub fn set_de(&mut self, val: u16) {
        self.bytes[8..10].copy_from_slice(&val.to_le_bytes());
    }
    #[inline(always)]
    pub fn d(&self) -> u8 {
        self.bytes[8]
    }
    #[inline(always)]
    pub fn set_d(&mut self, val: u8) {
        self.bytes[8] = val;
    }
    #[inline(always)]
    pub fn e(&self) -> u8 {
        self.bytes[9]
    }
    #[inline(always)]
    pub fn set_e(&mut self, val: u8) {
        self.bytes[9] = val;
    }

    #[inline(always)]
    pub fn hl(&self) -> u16 {
        u16::from_le_bytes([self.bytes[10], self.bytes[11]])
    }
    #[inline(always)]
    pub fn set_hl(&mut self, val: u16) {
        self.bytes[10..12].copy_from_slice(&val.to_le_bytes());
    }
    #[inline(always)]
    pub fn h(&self) -> u8 {
        self.bytes[10]
    }
    #[inline(always)]
    pub fn set_h(&mut self, val: u8) {
        self.bytes[10] = val;
    }
    #[inline(always)]
    pub fn l(&self) -> u8 {
        self.bytes[11]
    }
    #[inline(always)]
    pub fn set_l(&mut self, val: u8) {
        self.bytes[11] = val;
    }

    #[inline(always)]
    pub fn get_flag(&self, flag: u8) -> bool {
        self.bytes[5] & flag != 0
    }

    #[inline(always)]
    pub fn set_flag(&mut self, flag: u8, set: bool) {
        if set {
            self.bytes[5] |= flag;
        } else {
            self.bytes[5] &= !flag;
        }
        self.bytes[5] &= 0xF0;
    }

    #[inline(always)]
    pub fn set_zero(&mut self, val: u8) {
        self.set_flag(FLAG_ZERO, val == 0);
    }

    #[inline(always)]
    pub fn set_carry(&mut self, val: bool) {
        self.set_flag(FLAG_CARRY, val);
    }

    #[inline(always)]
    pub fn set_half_carry(&mut self, val: bool) {
        self.set_flag(FLAG_HALF_CARRY, val);
    }

    #[inline(always)]
    pub fn set_subtract(&mut self, val: bool) {
        self.set_flag(FLAG_SUBTRACT, val);
    }

    pub fn as_bytes(&self) -> &[u8; 12] {
        &self.bytes
    }

    pub fn from_bytes(bytes: &[u8; 12]) -> Self {
        Self { bytes: *bytes }
    }
}

impl Default for CpuLr35902 {
    fn default() -> Self {
        Self { bytes: [0; 12] }
    }
}
