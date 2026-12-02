#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod about;
mod main_menu;
mod vnest;

use iced::widget::{Space, button, column, container, row, text};
use iced::{Element, Font, Length, Task, Theme, font};

use crate::about::About;
use crate::main_menu::MainMenu;
use crate::vnest::VNeST;

const BOLD: Font = Font {
    weight: font::Weight::Bold,
    ..FONT
};

const FONT: Font = Font::MONOSPACE;

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .theme(App::theme)
        .default_font(FONT)
        .run()
}

enum State {
    MainMenu(MainMenu),
    About(About),
    VNeST(VNeST),
}

impl State {
    pub fn back(&mut self) {
        match self {
            State::MainMenu(_) => (),
            State::About(_) => *self = State::MainMenu(MainMenu),
            State::VNeST(vnest) => {
                if !vnest.back() {
                    *self = State::MainMenu(MainMenu);
                }
            }
        }
    }
    pub fn next(&mut self) {
        match self {
            State::MainMenu(_) => (),
            State::About(_) => (),
            State::VNeST(vnest) => {
                if !vnest.next() {
                    *self = State::MainMenu(MainMenu);
                }
            }
        }
    }
}

struct App {
    state: State,
}

impl App {
    fn can_go_back(&self) -> bool {
        match self.state {
            State::MainMenu(_) => false,
            State::About(_) => true,
            State::VNeST(ref vnest) => vnest.can_go_back(),
        }
    }
    fn can_go_next(&self) -> bool {
        match self.state {
            State::MainMenu(_) => false,
            State::About(_) => false,
            State::VNeST(ref vnest) => vnest.can_go_next(),
        }
    }

    fn new() -> (Self, Task<Message>) {
        (
            Self {
                state: State::MainMenu(MainMenu),
            },
            Task::none(),
        )
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::About => {
                self.state = State::About(About);
                Task::none()
            }
            Message::Start => {
                self.state = State::VNeST(VNeST::new());
                Task::none()
            }
            Message::Back => {
                self.state.back();
                Task::none()
            }
            Message::Next => {
                self.state.next();
                Task::none()
            }
            Message::VNeST(message) => {
                if let State::VNeST(ref mut vnest) = self.state {
                    vnest.update(message).map(|message| Message::VNeST(message))
                } else {
                    unreachable!()
                }
            }
            _ => todo!(),
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let back_button: Element<'_, Message> = if self.can_go_back() {
            button("Tillbaka")
                .on_press(Message::Back)
                .style(button::secondary)
                .into()
        } else {
            Space::new().into()
        };
        let next_button: Element<'_, Message> = if self.can_go_next() {
            button("Nästa")
                .on_press(Message::Next)
                .style(button::secondary)
                .into()
        } else {
            Space::new().into()
        };

        column![
            container(match self.state {
                State::MainMenu(ref main_menu) => main_menu.view(),
                State::About(ref about) => about.view(),
                State::VNeST(ref vnest) => vnest.view().map(|vnest| Message::VNeST(vnest)),
            })
            .width(Length::Fill)
            .height(Length::Fill),
            row![back_button, Space::new().width(Length::Fill), next_button]
                .width(Length::Fill)
                .height(Length::Shrink)
        ]
        .padding(16)
        .into()
    }

    fn theme(&self) -> Theme {
        Theme::Light
    }
}

#[derive(Debug, Clone)]
enum Message {
    MainMenu,
    About,

    Start,

    Next,
    Back,

    VNeST(vnest::Message),
}
