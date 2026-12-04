use std::rc::Rc;

use iced::{
    Background, Border, Color, Element, Length, Padding, Pixels, Task, Theme,
    alignment::Horizontal,
    widget::{Space, column, container, responsive, row, text_input},
};
use log::error;

#[derive(Debug, Clone)]
pub enum Message {
    SubjectChanged(usize, String),
    VerbChanged(String),
    ObjectChanged(usize, String),
}

pub struct VNeST {
    second_pass: bool,
    history: Vec<Stage>,
    history_index: usize,

    config: Config,
}

struct Config {
    phrase_count: usize,
}

#[derive(Debug, Clone)]
struct Phrase {
    subject: String,
    object: String,
}

impl VNeST {
    pub fn new() -> Self {
        Self {
            second_pass: false,
            history: vec![Stage::InputVerb {
                verb: String::new(),
            }],
            history_index: 0,
            config: Config { phrase_count: 3 },
        }
    }

    fn stage(&self) -> &Stage {
        self.history.get(self.history_index).unwrap()
    }

    pub fn next(&mut self) -> bool {
        let history_len = self.history.len();
        if self.history_index + 1 == history_len {
            let stage = self.history.get_mut(self.history_index).unwrap();
            let next = stage.next(&self.config);

            match next {
                Ok(next) => {
                    self.history.push(next);
                    self.history_index += 1;
                    true
                }
                Err(no_next_stage) => match no_next_stage {
                    NoNextStage::Step => true,
                    NoNextStage::Done => false,
                    NoNextStage::Error => panic!(),
                },
            }
        } else if self.history_index > history_len {
            unreachable!()
        } else {
            self.history_index += 1;
            true
        }
    }

    pub fn back(&mut self) -> bool {
        match self
            .history
            .get_mut(self.history_index)
            .unwrap()
            .back(&self.config)
        {
            BackResult::Step => true,
            BackResult::Error => panic!(),
            BackResult::Back => {
                if self.history_index == 0 {
                    false
                } else {
                    self.history_index -= 1;
                    true
                }
            }
        }
    }

    pub fn can_go_back(&self) -> bool {
        true
    }

    pub fn can_go_next(&self) -> bool {
        let stage = self.history.get(self.history_index).unwrap();
        match stage {
            Stage::InputVerb { .. } => true,
            Stage::CreatePhrases { .. } => true,
            Stage::ReadPhrases { .. } => true,
            Stage::SelectPhrase { selected_phrase } => selected_phrase.is_some(),
            Stage::ExtendPhrase { selected_phrase } => todo!(),
            Stage::Listen => todo!(),
            Stage::GuessVerb => todo!(),
        }
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::SubjectChanged(i, subject) => {
                if let Some(Stage::CreatePhrases {
                    verb,
                    phrases,
                    row,
                    column,
                }) = self.history.get_mut(self.history_index)
                {
                    if let Some(phrase) = phrases.get_mut(i) {
                        phrase.subject = subject;
                    } else {
                        error!("Attempting to set subject value out of bounds");
                    }
                }
            }
            Message::VerbChanged(new_verb) => {
                if let Some(Stage::InputVerb { verb }) = self.history.get_mut(self.history_index) {
                    *verb = new_verb
                }
            }
            Message::ObjectChanged(i, object) => {
                if let Some(Stage::CreatePhrases {
                    verb,
                    phrases,
                    row,
                    column,
                }) = self.history.get_mut(self.history_index)
                {
                    if let Some(phrase) = phrases.get_mut(i) {
                        phrase.object = object;
                    } else {
                        error!("Attempting to set object value out of bounds");
                    }
                }
            }
        }
        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        let stage = self.history.get(self.history_index).unwrap();
        match stage {
            Stage::InputVerb { verb } => {
                let mut v = column![phrase_input(
                    Some("Vem"),
                    Some(verb),
                    Some("Vad"),
                    None,
                    Some(Box::new(|verb| Message::VerbChanged(verb))),
                    None,
                )];

                for _ in 0..self.config.phrase_count {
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
            Stage::CreatePhrases {
                verb,
                row,
                phrases,
                column,
            } => {
                let mut v = column![phrase_input(
                    Some("Vem"),
                    Some(verb),
                    Some("Vad"),
                    None,
                    None,
                    None,
                )];

                for i in 0..self.config.phrase_count {
                    if *row >= i
                        && let Some(Phrase { subject, object }) = phrases.get(i)
                    {
                        let current_row = i == *row;

                        v = v.push(phrase_input(
                            Some(subject),
                            None,
                            Some(object),
                            if current_row && *column == 0 {
                                Some(Box::new(move |subject| Message::SubjectChanged(i, subject)))
                            } else {
                                None
                            },
                            None,
                            if current_row && *column == 1 {
                                Some(Box::new(move |object| Message::ObjectChanged(i, object)))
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
            Stage::ReadPhrases { row } => todo!(),
            Stage::SelectPhrase { selected_phrase } => todo!(),
            Stage::ExtendPhrase { selected_phrase } => todo!(),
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

pub enum Stage {
    InputVerb {
        verb: String,
    },
    CreatePhrases {
        verb: String,
        phrases: Vec<Phrase>,
        row: usize,
        column: usize,
    },
    ReadPhrases {
        row: usize,
    },
    SelectPhrase {
        selected_phrase: Option<usize>,
    },
    ExtendPhrase {
        selected_phrase: usize,
    },
    Listen,
    GuessVerb,
}

enum NoNextStage {
    Step,
    Done,
    Error,
}

impl Stage {
    pub fn next(self: &mut Self, config: &Config) -> Result<Self, NoNextStage> {
        match self {
            Stage::InputVerb { verb } => Ok(Stage::CreatePhrases {
                verb: verb.to_string(),
                phrases: vec![
                    Phrase {
                        subject: String::new(),
                        object: String::new(),
                    };
                    config.phrase_count
                ],
                row: 0,
                column: 0,
            }),
            Stage::CreatePhrases {
                verb,
                phrases,
                row,
                column,
            } => {
                if *column == 0 {
                    *column = 1;
                    Err(NoNextStage::Step)
                } else if *column == 1 {
                    *column = 0;
                    *row += 1;

                    if *row >= config.phrase_count {
                        Ok(Stage::ReadPhrases { row: 0 })
                    } else {
                        Err(NoNextStage::Step)
                    }
                } else {
                    unreachable!()
                }
            }
            Stage::ReadPhrases { row } => todo!(),
            Stage::SelectPhrase { selected_phrase } => todo!(),
            Stage::ExtendPhrase { selected_phrase } => todo!(),
            Stage::Listen => todo!(),
            Stage::GuessVerb => todo!(),
        }
    }

    pub fn back(self: &mut Self, config: &Config) -> BackResult {
        match self {
            Stage::InputVerb { .. } => BackResult::Back,
            Stage::CreatePhrases {
                verb,
                phrases,
                row,
                column,
            } => {
                if *column == 0 {
                    if *row == 0 {
                        return BackResult::Back;
                    } else {
                        *row -= 1;
                        *column = 1;
                        return BackResult::Step;
                    }
                } else {
                    *column = 0;
                    return BackResult::Step;
                }
            }
            Stage::ReadPhrases { row } => todo!(),
            Stage::SelectPhrase { selected_phrase } => todo!(),
            Stage::ExtendPhrase { selected_phrase } => todo!(),
            Stage::Listen => todo!(),
            Stage::GuessVerb => todo!(),
        }
    }
}

enum BackResult {
    Step,
    Error,
    Back,
}
