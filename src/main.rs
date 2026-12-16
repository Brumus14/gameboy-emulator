use std::{
    thread::sleep,
    time::{Duration, Instant},
};

use crate::{
    core::{cartridge::Cartridge, debug::Debug, gameboy::Gameboy, timer::Timer},
    frontend::Frontend,
};

mod core;
mod frontend;

const FRAME_DURATION: Duration = Duration::from_micros(16740);

enum CycleState {
    Unpaused,
    Paused,
    Restarted,
    Step(usize),
}

fn main() {
    let mut gameboy = Gameboy::new();

    let cartridge = Cartridge::from_file("./res/rom/Tetris.gb").unwrap();

    // let cartridge =
    //     Cartridge::from_file("./res/rom/tests/blargg/cpu_instrs/individual/01-special.gb").unwrap();

    // let cartridge =
    //     Cartridge::from_file("./res/rom/tests/mealybug-tearoom-tests/ppu/m2_win_en_toggle.gb")
    //         .unwrap();

    gameboy.load_cartridge(cartridge);
    gameboy.start();

    let mut cycle_state = CycleState::Paused;

    let next_opcode_address = gameboy.get_pc().wrapping_sub(1);
    let next_opcode_bytes = gameboy.get_memory_bytes::<3>(next_opcode_address);

    let mut frontend = Frontend::new(
        gameboy.get_pixels(),
        next_opcode_bytes,
        next_opcode_address,
        &gameboy.get_registers(),
    );

    let mut frame_rendered = false;
    let mut frame_render_time = Instant::now();

    while !frontend.should_close() {
        let commands = frontend.update();

        for command in commands {
            match command {
                frontend::Command::UpdateJoypad(state) => {
                    gameboy.update_joypad_state(state);
                }
                frontend::Command::Pause => cycle_state = CycleState::Paused,
                frontend::Command::Unpause => cycle_state = CycleState::Unpaused,
                frontend::Command::TogglePause => {
                    if let CycleState::Paused = cycle_state {
                        cycle_state = CycleState::Unpaused;
                    } else {
                        cycle_state = CycleState::Paused;
                    }
                }
                frontend::Command::Restart => {
                    cycle_state = CycleState::Restarted;
                }
                frontend::Command::Step(s) => match cycle_state {
                    CycleState::Paused => cycle_state = CycleState::Step(s),
                    CycleState::Step(current_steps) => {
                        cycle_state = CycleState::Step(current_steps + s)
                    }
                    _ => (),
                },
            }
        }

        match cycle_state {
            CycleState::Unpaused => {
                let mut pc = 0;

                while !gameboy.frame_ready() || frame_rendered {
                    if !gameboy.frame_ready() && frame_rendered {
                        frame_rendered = false;
                    }

                    pc = gameboy.get_pc().wrapping_sub(1);
                    while !gameboy.cycle() {}

                    // let opcode = gameboy.get_next_opcode();
                    //
                    // if gameboy.get_next_opcode().1 & 0xF000 >= 0x8000 {
                    // if opcode.1 == 0xCE65 {
                    // if gameboy.get_next_opcode().0[0] == 0b00000001
                    //     && gameboy.get_next_opcode().0[1] == 0
                    //     && gameboy.get_next_opcode().0[2] == 0x12 {
                    //     cycle_state = CycleState::Paused;
                    //     break;
                    // }
                }

                let registers = gameboy.get_registers();
                frontend.trace_opcode(pc, gameboy.get_memory_bytes::<3>(pc));
                let next_pc = registers.pc.wrapping_sub(1);
                frontend.trace_next_opcode(next_pc, gameboy.get_memory_bytes::<3>(next_pc));
                frontend.trace_registers(&registers);
                frontend.set_pixels(gameboy.get_pixels());

                let duration = Instant::now() - frame_render_time;

                if duration < FRAME_DURATION {
                    sleep(FRAME_DURATION - duration);
                }

                frame_rendered = true;
                frame_render_time = Instant::now();
            }
            CycleState::Restarted => {
                gameboy.reset();

                let next_opcode_address = gameboy.get_registers().pc;
                let next_opcode_bytes = gameboy.get_memory_bytes::<3>(next_opcode_address);

                frontend.initialise(
                    gameboy.get_pixels(),
                    next_opcode_bytes,
                    next_opcode_address,
                    &gameboy.get_registers(),
                );

                gameboy.start();

                cycle_state = CycleState::Paused;
            }
            CycleState::Step(ref mut remaining_steps) => {
                let mut previous_pc = 0;

                while *remaining_steps > 0 && (!gameboy.frame_ready() || frame_rendered) {
                    if !gameboy.frame_ready() && frame_rendered {
                        frame_rendered = false;
                    }

                    previous_pc = gameboy.get_pc().wrapping_sub(1);
                    while !gameboy.cycle() {}

                    *remaining_steps -= 1;
                }

                let registers = gameboy.get_registers();
                frontend.trace_opcode(previous_pc, gameboy.get_memory_bytes::<3>(previous_pc));
                let next_pc = registers.pc.wrapping_sub(1);
                frontend.trace_next_opcode(next_pc, gameboy.get_memory_bytes::<3>(next_pc));
                frontend.trace_registers(&registers);

                if gameboy.frame_ready() {
                    frontend.set_pixels(gameboy.get_pixels());
                    frame_rendered = true;
                }

                if *remaining_steps == 0 {
                    cycle_state = CycleState::Paused;
                }
            }
            _ => (),
        }

        frontend.render();
    }
}
