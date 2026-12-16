use std::time::Instant;

use crate::core::{
    bus::Bus, cartridge::Cartridge, cpu::Cpu, joypad::JoypadState, registers::Registers,
};

pub struct Gameboy {
    cpu: Cpu,
    bus: Bus,
    lcd_enabled: bool,
    cycle_count: u64,
}

impl Gameboy {
    pub fn new() -> Self {
        Self {
            cpu: Cpu::new(),
            bus: Bus::new(),
            lcd_enabled: true,
            cycle_count: 0,
        }
    }

    // TODO: Change this name?
    pub fn reset(&mut self) {
        let cartridge = self.bus.cartridge.take();

        self.cpu = Cpu::new();
        self.bus = Bus::new();
        self.lcd_enabled = true;
        self.cycle_count = 0;

        self.bus.cartridge = cartridge;
    }

    pub fn start(&mut self) {
        self.cpu.start(&mut self.bus);
    }

    pub fn load_cartridge(&mut self, cartridge: Cartridge) {
        self.bus.cartridge = Some(cartridge);
    }

    pub fn unload_cartridge(&mut self) {
        self.bus.cartridge = None;
    }

    // Returns true if instruction completed
    pub fn cycle(&mut self) -> bool {
        self.bus.cycle();
        let instruction_completed = self.cpu.cycle(&mut self.bus);

        for _ in 0..4 {
            let timer_interrupt = self.bus.timer.cycle();

            if timer_interrupt {
                self.bus.interrupts.flag |= 1 << 2;
            }

            let graphics_interrupt = self.bus.graphics.cycle();

            if graphics_interrupt {
                self.bus.interrupts.flag |= 1;
            }
        }

        self.lcd_enabled = self.bus.graphics.lcdc() >> 7 == 1;

        // TODO: Is this a good idea to use this? maybe just cycle until instruction executed
        instruction_completed
    }

    pub fn get_pixels(&self) -> Option<[u8; 144 * 160]> {
        if self.lcd_enabled {
            Some(self.bus.graphics.pixels())
        } else {
            None
        }
    }

    pub fn get_registers(&self) -> Registers {
        self.cpu.registers()
    }

    pub fn get_pc(&self) -> u16 {
        self.cpu.pc()
    }

    pub fn get_memory_bytes<const N: usize>(&mut self, start: u16) -> [u8; N] {
        self.cpu.get_memory_bytes::<N>(&mut self.bus, start)
    }

    pub fn frame_ready(&self) -> bool {
        self.bus.graphics.get_mode() == 1
    }

    pub fn update_joypad_state(&mut self, state: JoypadState) {
        self.bus.joypad.state = state;
    }
}
