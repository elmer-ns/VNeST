#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod about;
mod main_menu;
mod style;
mod vnest;

use iced::event::listen_with;
use iced::keyboard::Key;
use iced::keyboard::key::Named;
use iced::mouse::Button;
use iced::widget::operation::focus;
use iced::widget::{Id, Space, button, column, container, row};
use iced::{Element, Event, Length, Size, Subscription, Task, Theme};

use crate::about::About;
use crate::main_menu::MainMenu;
use crate::style::FONT;
use crate::vnest::VNeST;

const PHRASE_COUNT: usize = 3;
const EXTENSIONS: &'static [&'static str] = &["Var", "När", "Varför"];
const HELP_COUNT: usize = 4;

const ACTIVE_INPUT_ID: Id = Id::new("active_input");

#[cfg(not(target_arch = "wasm32"))]
fn main() -> iced::Result {
    run()
}

pub fn run() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .title("VNeST-S")
        .window(iced::window::Settings {
            size: Size::new(960.0, 540.0),
            min_size: Some(Size::new(720.0, 420.0)),
            ..Default::default()
        })
        .theme(App::theme)
        .default_font(FONT)
        .font(
            include_bytes!("../assets/Noto_Sans_Mono/NotoSansMono-VariableFont_wdth,wght.ttf")
                .as_slice(),
        )
        .subscription(App::subscription)
        .run()
}

#[derive(PartialEq, Eq)]
enum State<'a> {
    MainMenu(MainMenu),
    About(About),
    VNeST(VNeST<'a, &'a str>),
}

impl<'a> State<'a> {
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
            State::MainMenu(_) => {
                *self = State::VNeST(VNeST::new(PHRASE_COUNT, EXTENSIONS, HELP_COUNT))
            }
            State::About(_) => (),
            State::VNeST(vnest) => {
                if !vnest.next() {
                    *self = State::MainMenu(MainMenu);
                }
            }
        }
    }
}

struct App<'a> {
    state: State<'a>,
}

impl<'a> App<'a> {
    fn lock_focus(&self) -> Option<Id> {
        match self.state {
            State::MainMenu(..) => None,
            State::About(..) => None,
            State::VNeST(ref vnest) => vnest.lock_focus(),
        }
    }

    fn can_go_back(&self) -> bool {
        match self.state {
            State::MainMenu(..) => false,
            State::About(..) => true,
            State::VNeST(ref vnest) => vnest.can_go_back(),
        }
    }
    fn can_go_next(&self) -> bool {
        match self.state {
            State::MainMenu(..) => false,
            State::About(..) => false,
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
        let t = match message {
            Message::About => {
                self.state = State::About(About);
                Task::none()
            }
            Message::Start => {
                self.state = State::VNeST(VNeST::new(PHRASE_COUNT, EXTENSIONS, HELP_COUNT));
                Task::none()
            }
            Message::Back => {
                if self.can_go_back() {
                    self.state.back();
                }
                Task::none()
            }
            Message::Next => {
                if self.can_go_next() || matches!(self.state, State::MainMenu(_)) {
                    self.state.next();
                }
                Task::none()
            }
            Message::VNeST(message) => {
                if let State::VNeST(ref mut vnest) = self.state {
                    vnest.update(message).map(|message| Message::VNeST(message))
                } else {
                    unreachable!()
                }
            }
            // Do nothing, but this will make sure we restore focus to active input
            Message::MouseClicked => Task::none(),
            Message::LinkOpened(link) => {
                let _ = webbrowser::open(&link);
                Task::none()
            }
        };

        let mut tasks = vec![t];

        if let Some(id) = self.lock_focus() {
            tasks.push(focus(id));
        }

        Task::batch(tasks)
    }

    fn view(&self) -> Element<'_, Message> {
        let back_button: Element<'_, Message> = if self.can_go_back() {
            button("Tillbaka")
                .on_press(Message::Back)
                .style(style::button_secondary)
                .into()
        } else {
            Space::new().into()
        };
        let next_button: Element<'_, Message> = if self.can_go_next() {
            button("Nästa")
                .on_press(Message::Next)
                .style(style::button_secondary)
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

    fn subscription(&self) -> Subscription<Message> {
        listen_with(|event, _status, _id| match event {
            Event::Mouse(event) => match event {
                iced::mouse::Event::ButtonPressed(button) => match button {
                    Button::Left => Some(Message::MouseClicked),
                    _ => None,
                },
                _ => None,
            },
            Event::Keyboard(event) => match event {
                iced::keyboard::Event::KeyReleased { key, .. } => match key {
                    Key::Named(named) => match named {
                        Named::Enter | Named::ArrowDown => Some(Message::Next),
                        Named::Escape | Named::ArrowUp => Some(Message::Back),
                        _ => None,
                    },
                    _ => None,
                },
                _ => None,
            },
            _ => None,
        })
    }

    fn theme(&self) -> Theme {
        Theme::CatppuccinLatte
    }
}

#[derive(Debug, Clone)]
enum Message {
    About,

    Start,

    Next,
    Back,

    VNeST(vnest::Message),

    MouseClicked,

    LinkOpened(String),
}
