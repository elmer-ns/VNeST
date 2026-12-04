use std::rc::Rc;

use iced::{
    Alignment, Background, Border, Color, Element, Length, Padding, Pixels, Task, Theme, Vector,
    alignment::{Horizontal, Vertical},
    widget::{
        Space, checkbox, column, container, float, radio, responsive, row, stack, text, text_input,
    },
};
use log::error;

#[derive(Debug, Clone)]
pub enum Message {
    TextChanged(String),
    SelectPhrase(Option<usize>),
}

#[derive(Debug, Clone)]
struct Pass {
    phrases: Vec<Phrase>,
    selected_phrase: Option<usize>,
    extension: Vec<String>,
}

impl Pass {
    fn new(phrase_count: usize, extension_count: usize) -> Self {
        Self {
            phrases: vec![Phrase::new(); phrase_count],
            selected_phrase: None,
            extension: vec![String::new(); extension_count],
        }
    }
}

pub struct VNeST {
    phrase_count: usize,
    extension_count: usize,

    stage: Stage,

    verb: String,

    pass: usize,
    passes: Vec<Pass>,
}

#[derive(Debug, Clone)]
struct Phrase {
    subject: String,
    object: String,
}

impl Phrase {
    fn new() -> Self {
        Self {
            subject: String::new(),
            object: String::new(),
        }
    }
}

impl VNeST {
    pub fn new(phrase_count: usize, extension_count: usize) -> Self {
        Self {
            phrase_count,
            extension_count,
            stage: Stage::InputVerb,
            verb: String::new(),
            pass: 0,
            passes: vec![Pass::new(phrase_count, extension_count); 2],
        }
    }

    pub fn next(&mut self) -> bool {
        match &mut self.stage {
            Stage::InputVerb => {
                self.stage = Stage::CreatePhrases { row: 0, column: 0 };
                true
            }
            Stage::CreatePhrases { row, column } => {
                if *column == 0 {
                    *column = 1;
                    true
                } else if *row + 1 < self.phrase_count {
                    *row += 1;
                    *column = 0;
                    true
                } else {
                    self.stage = Stage::ReadPhrases { row: 0 };
                    true
                }
            }
            Stage::ReadPhrases { row } => {
                // NOTE: We are including the top row containing the verb and labels as row 0, which means phrase 0 is on row 1, unlike in the other stages
                if *row < self.phrase_count {
                    *row += 1;
                    true
                } else {
                    self.stage = Stage::SelectPhrase;
                    true
                }
            }
            Stage::SelectPhrase => {
                self.stage = Stage::ExtendPhrase { step: 0 };
                true
            }
            Stage::ExtendPhrase { step } => {
                if *step + 1 < self.extension_count {
                    *step += 1;
                    true
                } else {
                    self.stage = Stage::Listen;
                    true
                }
            }
            Stage::Listen => {
                self.stage = Stage::GuessVerb;
                true
            }
            Stage::GuessVerb => {
                if self.pass == 0 {
                    self.pass += 1;
                    self.stage = Stage::CreatePhrases { row: 0, column: 0 };
                    true
                } else {
                    false
                }
            }
        }
    }

    pub fn back(&mut self) -> bool {
        match &mut self.stage {
            Stage::InputVerb => false,
            Stage::CreatePhrases { row, column } => {
                if *column > 0 {
                    *column = 0;
                } else if *row > 0 {
                    *row -= 1;
                    *column = 1;
                } else {
                    self.stage = Stage::InputVerb;
                }
                true
            }
            Stage::ReadPhrases { row } => {
                if *row > 0 {
                    *row -= 1;
                } else {
                    self.stage = Stage::CreatePhrases {
                        row: self.phrase_count - 1,
                        column: 1,
                    };
                }
                true
            }
            Stage::SelectPhrase => {
                self.stage = Stage::ReadPhrases {
                    row: self.phrase_count - 1,
                };
                true
            }
            Stage::ExtendPhrase { step } => {
                if *step > 0 {
                    *step -= 1;
                } else {
                    self.stage = Stage::SelectPhrase;
                }
                true
            }
            Stage::Listen => {
                self.stage = Stage::ExtendPhrase {
                    step: self.extension_count - 1,
                };
                true
            }
            Stage::GuessVerb => {
                self.stage = Stage::Listen;
                true
            }
        }
    }

    pub fn can_go_back(&self) -> bool {
        true
    }

    pub fn can_go_next(&self) -> bool {
        match self.stage {
            Stage::InputVerb { .. } => true,
            Stage::CreatePhrases { .. } => true,
            Stage::ReadPhrases { .. } => true,
            Stage::SelectPhrase { .. } => self.passes[self.pass].selected_phrase.is_some(),
            Stage::ExtendPhrase { .. } => true,
            Stage::Listen { .. } => true,
            Stage::GuessVerb { .. } => true,
        }
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::TextChanged(text) => {
                let Pass {
                    phrases, extension, ..
                } = &mut self.passes[self.pass];
                match self.stage {
                    Stage::InputVerb => self.verb = text,
                    Stage::CreatePhrases { row, column } => {
                        if column == 0 {
                            phrases[row].subject = text;
                        } else {
                            phrases[row].object = text
                        }
                    }
                    Stage::ExtendPhrase { step } => extension[step] = text,
                    _ => error!(
                        "Text input during invalid stage ({} in '{:?}' stage)",
                        text, self.stage
                    ),
                };
            }
            Message::SelectPhrase(new_phrase) => {
                let Pass {
                    selected_phrase, ..
                } = &mut self.passes[self.pass];

                *selected_phrase = new_phrase
            }
        }
        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        match self.stage {
            Stage::InputVerb => {
                let mut v = column![phrase_input(
                    Some("Vem"),
                    Some(&self.verb),
                    Some("Vad"),
                    None,
                    Some(Box::new(|verb| Message::TextChanged(verb))),
                    None,
                )];

                for _ in 0..self.phrase_count {
                    v = v.push(Space::new().height(Length::Fill))
                }

                container(v.spacing(24.0))
                    .padding(Padding {
                        top: 16.0,
                        right: 48.0,
                        bottom: 16.0,
                        left: 48.0,
                    })
                    .into()
            }
            Stage::CreatePhrases { row, column } => {
                let mut v = column![phrase_input(
                    Some("Vem"),
                    Some(&self.verb),
                    Some("Vad"),
                    None,
                    None,
                    None,
                )];

                let pass = &self.passes[self.pass];
                let phrases = &pass.phrases;

                for i in 0..self.phrase_count {
                    if row >= i
                        && let Some(Phrase { subject, object }) = phrases.get(i)
                    {
                        let current_row = i == row;

                        v = v.push(phrase_input(
                            Some(subject),
                            None,
                            Some(object),
                            if current_row && column == 0 {
                                Some(Box::new(move |subject| Message::TextChanged(subject)))
                            } else {
                                None
                            },
                            None,
                            if current_row && column == 1 {
                                Some(Box::new(move |object| Message::TextChanged(object)))
                            } else {
                                None
                            },
                        ))
                    } else {
                        v = v.push(Space::new().height(Length::Fill))
                    }
                }

                container(v.spacing(24.0))
                    .padding(Padding {
                        top: 16.0,
                        right: 48.0,
                        bottom: 16.0,
                        left: 48.0,
                    })
                    .into()
            }
            Stage::ReadPhrases { row } => {
                let mut v = column![phrase_input(
                    Some("Vem"),
                    if row == 0 { Some(&self.verb) } else { None },
                    Some("Vad"),
                    None,
                    None,
                    None,
                )];

                let pass = &self.passes[self.pass];
                let phrases = &pass.phrases;

                for i in 0..self.phrase_count {
                    if let Some(Phrase { subject, object }) = phrases.get(i) {
                        let current_row = i + 1 == row;

                        v = v.push(phrase_input(
                            Some(subject),
                            if current_row { Some(&self.verb) } else { None },
                            Some(object),
                            None,
                            None,
                            None,
                        ));
                    } else {
                        v = v.push(Space::new().height(Length::Fill));
                        error!(
                            "Accessing phrase out of bounds (index={i}, length={})",
                            phrases.len()
                        );
                    }
                }

                container(v.spacing(24.0))
                    .padding(Padding {
                        top: 16.0,
                        right: 48.0,
                        bottom: 16.0,
                        left: 48.0,
                    })
                    .into()
            }
            Stage::SelectPhrase => {
                let mut v = column![phrase_input(
                    Some("Vem"),
                    None,
                    Some("Vad"),
                    None,
                    None,
                    None,
                )];

                let pass = &self.passes[self.pass];
                let phrases = &pass.phrases;
                let selected_phrase = pass.selected_phrase;

                for i in 0..self.phrase_count {
                    if let Some(Phrase { subject, object }) = phrases.get(i) {
                        v = v.push(stack!(
                            phrase_input(
                                Some(subject),
                                Some(&self.verb),
                                Some(object),
                                None,
                                None,
                                None,
                            ),
                            container(
                                float(text!("{}", i + 1)).translate(|_, _| Vector::new(-20.0, 0.0))
                            )
                            .center_y(Length::Fill)
                            .width(Length::Fill),
                            container(
                                float(checkbox(selected_phrase == Some(i)).on_toggle(
                                    move |selected| {
                                        Message::SelectPhrase(if selected { Some(i) } else { None })
                                    }
                                ))
                                .translate(|_, _| Vector::new(20.0, 0.0))
                            )
                            .center_y(Length::Fill)
                            .width(Length::Fill)
                            .align_x(Horizontal::Right),
                        ));
                    } else {
                        v = v.push(Space::new().height(Length::Fill));
                        error!(
                            "Accessing phrase out of bounds (index={i}, length={})",
                            phrases.len()
                        );
                    }
                }

                container(v.spacing(24.0))
                    .padding(Padding {
                        top: 16.0,
                        right: 48.0,
                        bottom: 16.0,
                        left: 48.0,
                    })
                    .into()
            }
            Stage::ExtendPhrase { step } => todo!(),
            Stage::Listen => todo!(),
            Stage::GuessVerb => todo!(),
        }
    }
}

const TEXTBOX_BORDER: f32 = 2.0;

fn style_textbox<'a>(
    theme: &Theme,
    status: iced::widget::text_input::Status,
) -> iced::widget::text_input::Style {
    text_input::Style {
        background: Background::Color(Color::TRANSPARENT),
        border: Border::default()
            .color(Color::from_rgb8(0, 123, 167))
            .rounded(5)
            .width(TEXTBOX_BORDER),
        icon: Color::TRANSPARENT,
        placeholder: Color::BLACK,
        value: Color::BLACK,
        selection: Color::from_rgb8(180, 184, 247),
    }
}

fn phrase_input<'a>(
    subject: Option<&'a str>,
    verb: Option<&'a str>,
    object: Option<&'a str>,
    subject_changed: Option<Box<dyn Fn(String) -> Message + 'a>>,
    verb_changed: Option<Box<dyn Fn(String) -> Message + 'a>>,
    object_changed: Option<Box<dyn Fn(String) -> Message + 'a>>,
) -> Element<'a, Message> {
    const LINE_HEIGHT: f32 = 20.0;
    const FONT_SIZE: f32 = 16.0;

    let subject_changed: Option<Rc<dyn Fn(String) -> Message>> = subject_changed.map(Rc::from);
    let verb_changed: Option<Rc<dyn Fn(String) -> Message>> = verb_changed.map(Rc::from);
    let object_changed: Option<Rc<dyn Fn(String) -> Message>> = object_changed.map(Rc::from);

    responsive(move |size| {
        let pad_y = ((size.height - LINE_HEIGHT) / 2.0 - TEXTBOX_BORDER).max(0.0);
        let pad = Padding {
            top: pad_y,
            right: 8.0,
            bottom: pad_y,
            left: 8.0,
        };

        let hook =
            |c: &Option<Rc<dyn Fn(String) -> Message>>| c.clone().map(|f| move |s: String| f(s));

        row![
            if let Some(subject) = subject {
                text_input("", subject)
                    .on_input_maybe(hook(&subject_changed))
                    .size(Pixels(FONT_SIZE))
                    .line_height(Pixels(LINE_HEIGHT))
                    .padding(pad)
                    .align_x(Horizontal::Center)
                    .style(style_textbox)
                    .into()
            } else {
                Into::<Element<'a, Message>>::into(Space::new().width(Length::Fill))
            },
            if let Some(verb) = verb {
                text_input("", verb)
                    .on_input_maybe(hook(&verb_changed))
                    .size(Pixels(FONT_SIZE))
                    .line_height(Pixels(LINE_HEIGHT))
                    .padding(pad)
                    .align_x(Horizontal::Center)
                    .style(style_textbox)
                    .into()
            } else {
                Into::<Element<'a, Message>>::into(Space::new().width(Length::Fill))
            },
            if let Some(object) = object {
                text_input("", object)
                    .on_input_maybe(hook(&object_changed))
                    .size(Pixels(FONT_SIZE))
                    .line_height(Pixels(LINE_HEIGHT))
                    .padding(pad)
                    .align_x(Horizontal::Center)
                    .style(style_textbox)
                    .into()
            } else {
                Into::<Element<'a, Message>>::into(Space::new().width(Length::Fill))
            }
        ]
        .spacing(32.0)
        .width(Length::Fill)
        .into()
    })
    .into()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    InputVerb,
    CreatePhrases { row: usize, column: usize },
    ReadPhrases { row: usize },
    SelectPhrase,
    ExtendPhrase { step: usize },
    Listen,
    GuessVerb,
}
