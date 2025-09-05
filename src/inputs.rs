use glfw::{Action, Glfw, GlfwReceiver, Key, WindowEvent};

use crate::game::Input;

pub struct InputsConverter<'inputs> {
    glfw: &'inputs mut Glfw,
    events: &'inputs GlfwReceiver<(f64, WindowEvent)>,
}

impl<'inputs> InputsConverter<'inputs> {
    pub fn new(glfw: &'inputs mut Glfw, events: &'inputs GlfwReceiver<(f64, WindowEvent)>) -> Self {
        return Self { glfw, events };
    }

    pub fn get_inputs(&mut self) -> Vec<Input> {
        let mut inputs = vec![];
        self.glfw.poll_events();
        for (_, window_event) in glfw::flush_messages(&self.events) {
            let input = match window_event {
                WindowEvent::Key(Key::Escape, _, Action::Press, _) => Input::Back,
                WindowEvent::Key(Key::Enter, _, Action::Press, _) => Input::SelectPress,
                WindowEvent::Key(Key::Enter, _, Action::Release, _) => Input::SelectRelease,
                WindowEvent::Key(Key::Space, _, Action::Press, _) => Input::SelectPress,
                WindowEvent::Key(Key::Space, _, Action::Release, _) => Input::SelectRelease,
                WindowEvent::Key(Key::Up, _, Action::Press, _) => Input::Up,
                WindowEvent::Key(Key::Down, _, Action::Press, _) => Input::Down,
                _ => continue,
            };
            inputs.push(input);
        }
        return inputs;
    }
}
