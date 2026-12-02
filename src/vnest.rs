use iced::{
    Element, Task,
    widget::{column, row, text_input},
};

#[derive(Debug, Clone)]
pub enum Message {
    VerbChanged(String),
}

pub struct VNeST {
    second_pass: bool,
    stage: Stage,

    verb: String,
    phrases: Vec<(String, String)>,
}

struct Phrase {
    subject: String,
    object: String,
}

impl VNeST {
    pub fn new() -> Self {
        Self {
            second_pass: false,
            stage: Stage::CreatePhrases {
                verb: true,
                subject: false,
                row: 0,
                selected_phrase: None,
            },
            verb: String::new(),
            phrases: Vec::from_fn(3, |_| (String::new(), String::new())),
        }
    }

    pub fn next(&mut self) -> bool {
        self.stage = match self.stage {
            Stage::CreatePhrases {
                mut verb,
                mut subject,
                mut row,
                mut selected_phrase,
            } => 'arm: {
                if verb {
                    verb = false;
                    subject = true;

                    if self.phrases.len() == 0 {
                        return false;
                    }
                } else if subject {
                    subject = false;
                } else {
                    if row + 1 >= self.phrases.len() {
                        break 'arm Stage::ReadPhrases {
                            selected_phrase,
                            row: 0,
                        };
                    }

                    row += 1;
                    subject = true;
                }

                Stage::CreatePhrases {
                    verb,
                    subject,
                    row,
                    selected_phrase,
                }
            }
            Stage::ReadPhrases {
                selected_phrase,
                mut row,
            } => 'arm: {
                if row + 1 >= self.phrases.len() {
                    break 'arm Stage::SelectPhrase { selected_phrase };
                }

                row += 1;

                Stage::ReadPhrases {
                    selected_phrase,
                    row,
                }
            }
            Stage::SelectPhrase { selected_phrase } => Stage::ExtendPhrase {
                selected_phrase: selected_phrase.unwrap(),
            },
            Stage::ExtendPhrase { selected_phrase } => todo!(),
            Stage::Listen => todo!(),
            Stage::GuessVerb => todo!(),
        };

        true
    }

    pub fn back(&mut self) -> bool {
        self.stage = match self.stage {
            Stage::CreatePhrases {
                mut verb,
                mut subject,
                mut row,
                selected_phrase,
            } => {
                if verb {
                    return false;
                } else if !subject {
                    subject = true;
                } else if row == 0 {
                    verb = true;
                } else {
                    row -= 1;
                }
                Stage::CreatePhrases {
                    verb,
                    subject,
                    row,
                    selected_phrase,
                }
            }
            Stage::ReadPhrases {
                selected_phrase,
                row,
            } => todo!(),
            Stage::SelectPhrase { selected_phrase } => todo!(),
            Stage::ExtendPhrase { selected_phrase } => todo!(),
            Stage::Listen => todo!(),
            Stage::GuessVerb => todo!(),
        };

        true
    }

    pub fn can_go_back(&self) -> bool {
        true
    }

    pub fn can_go_next(&self) -> bool {
        match self.stage {
            Stage::CreatePhrases {
                verb,
                subject,
                row,
                selected_phrase,
            } => true,
            Stage::ReadPhrases {
                selected_phrase,
                row,
            } => true,
            Stage::SelectPhrase { selected_phrase } => selected_phrase.is_some(),
            Stage::ExtendPhrase { selected_phrase } => todo!(),
            Stage::Listen => todo!(),
            Stage::GuessVerb => todo!(),
        }
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        match self.stage {
            Stage::CreatePhrases {
                verb,
                subject,
                row,
                selected_phrase,
            } => {
                let column = column![phrase_input(
                    "Vem",
                    "",
                    "Vad",
                    None,
                    Some(Box::new(|verb| Message::VerbChanged(verb))),
                    None
                )];

                column.into()
            }
            Stage::ReadPhrases {
                selected_phrase,
                row,
            } => todo!(),
            Stage::SelectPhrase { selected_phrase } => todo!(),
            Stage::ExtendPhrase { selected_phrase } => todo!(),
            Stage::Listen => todo!(),
            Stage::GuessVerb => todo!(),
        }
    }
}

fn phrase_input<'a>(
    subject: &str,
    verb: &str,
    object: &str,
    subject_changed: Option<Box<dyn Fn(String) -> Message + 'a>>,
    verb_changed: Option<Box<dyn Fn(String) -> Message + 'a>>,
    object_changed: Option<Box<dyn Fn(String) -> Message + 'a>>,
) -> Element<'a, Message> {
    row![
        text_input("", subject).on_input_maybe(subject_changed),
        text_input("", verb).on_input_maybe(verb_changed),
        text_input("", object).on_input_maybe(object_changed)
    ]
    .into()
}

pub enum Stage {
    CreatePhrases {
        verb: bool,
        subject: bool,
        row: usize,
        selected_phrase: Option<usize>,
    },
    ReadPhrases {
        selected_phrase: Option<usize>,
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
