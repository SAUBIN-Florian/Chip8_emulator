#![allow(dead_code, unused_variables)]

mod chip8;

use glfw::{Action, Context, Key};
use glfw::fail_on_errors;


fn main() {
    let mut glfw = glfw::init(fail_on_errors!()).expect("Failed to initialize glfw...");

    let (mut window, events) = glfw.create_window(800, 600, "Chip8 Emulator", glfw::WindowMode::Windowed)
        .expect("Failed to create the main window...");

    window.make_current();
    window.set_key_polling(true);

    while !window.should_close() {
        window.swap_buffers();

        glfw.poll_events();
        for (_, event) in glfw::flush_messages(&events) {
            match event {
                glfw::WindowEvent::Key(Key::Escape, _, Action::Press, _) => window.set_should_close(true),
                _ => {},
            }
        }
    }
}
