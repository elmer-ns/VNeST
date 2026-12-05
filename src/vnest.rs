use std::rc::Rc;

use iced::{
    Alignment, Background, Border, Color, Element,
    Length::{self, FillPortion},
    Padding, Pixels, Task, Vector,
    alignment::{Horizontal, Vertical},
    border::radius,
    widget::{
        Id, Space, button, checkbox, column, container, float, responsive, row, stack, text,
        text_input,
    },
};
use log::error;

use crate::{
    ACTIVE_INPUT_ID,
    style::{self, BOLD, CHECKBOX_ICON, CHECKBOX_SIZE, FONT, FONT_MEDIUM, FONT_SMALL},
};

const PAGE_PADDING: Padding = Padding {
    top: 16.0,
    right: 48.0,
    bottom: 16.0,
    left: 48.0,
};

#[derive(Debug, Clone)]
pub enum Message {
    TextChanged(String),
    HelpChanged(usize, String),
    SelectPhrase(Option<usize>),
    SelectHelp(Option<usize>),
    CreatePhraseHelp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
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

#[derive(PartialEq, Eq)]
pub struct VNeST<'a, S: AsRef<str>> {
    phrase_count: usize,
    extensions: &'a [S],
    help_count: usize,

    stage: Stage,

    verb: String,

    pass: usize,
    passes: Vec<Pass>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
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

impl<'a, S: AsRef<str>> VNeST<'a, S> {
    pub fn new(phrase_count: usize, extensions: &'a [S], help_count: usize) -> Self {
        Self {
            phrase_count,
            extensions,
            help_count,
            stage: Stage::InputVerb,
            verb: String::new(),
            pass: 0,
            passes: vec![Pass::new(phrase_count, extensions.len()); 2],
        }
    }

    pub fn lock_focus(&self) -> Option<Id> {
        match self.stage {
            Stage::CreatePhrasesHelp { .. } => None,
            _ => Some(ACTIVE_INPUT_ID),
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
                if *step + 1 < self.extensions.len() {
                    *step += 1;
                    true
                } else {
                    self.stage = Stage::Listen;
                    true
                }
            }
            Stage::Listen => {
                self.stage = Stage::GuessVerb { revealed: false };
                true
            }
            Stage::GuessVerb { revealed } => {
                if !*revealed {
                    *revealed = true;
                    true
                } else if self.pass == 0 {
                    self.pass += 1;
                    self.stage = Stage::CreatePhrases { row: 0, column: 0 };
                    true
                } else {
                    false
                }
            }
            Stage::CreatePhrasesHelp {
                row,
                column,
                help,
                selected_help,
            } => {
                let pass = &mut self.passes[self.pass];
                let phrase = &mut pass.phrases[*row];
                if *column == 0 {
                    phrase.subject = help[selected_help.unwrap()].clone();
                } else {
                    phrase.object = help[selected_help.unwrap()].clone();
                }

                self.stage = Stage::CreatePhrases {
                    row: *row,
                    column: *column,
                };
                self.next()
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
                } else if self.pass == 0 {
                    self.stage = Stage::InputVerb;
                } else {
                    self.pass -= 1;
                    self.stage = Stage::GuessVerb { revealed: true }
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
                    step: self.extensions.len() - 1,
                };
                true
            }
            Stage::GuessVerb { revealed } => {
                if *revealed {
                    *revealed = false
                } else {
                    self.stage = Stage::Listen
                }
                true
            }
            Stage::CreatePhrasesHelp { row, column, .. } => {
                self.stage = Stage::CreatePhrases {
                    row: *row,
                    column: *column,
                };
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
            Stage::CreatePhrasesHelp { selected_help, .. } => selected_help.is_some(),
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
            Message::HelpChanged(i, text) => {
                if let Stage::CreatePhrasesHelp { help, .. } = &mut self.stage {
                    help[i] = text;
                }
            }
            Message::SelectHelp(i) => {
                if let Stage::CreatePhrasesHelp { selected_help, .. } = &mut self.stage {
                    *selected_help = i;
                }
            }
            Message::SelectPhrase(new_phrase) => {
                let Pass {
                    selected_phrase, ..
                } = &mut self.passes[self.pass];

                *selected_phrase = new_phrase
            }
            Message::CreatePhraseHelp => {
                if let Stage::CreatePhrases { row, column } = self.stage {
                    self.stage = Stage::CreatePhrasesHelp {
                        row,
                        column,
                        help: vec![String::new(); self.help_count],
                        selected_help: None,
                    }
                }
            }
        };

        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        let text_changed: Rc<dyn Fn(String) -> Message> = Rc::new(Message::TextChanged);

        match self.stage {
            Stage::InputVerb => {
                let mut v = column![textbox_row(
                    vec![
                        (1, Some(("Vem", None, None))),
                        (
                            1,
                            Some((
                                &self.verb,
                                Some(text_changed.clone()),
                                Some(ACTIVE_INPUT_ID)
                            ))
                        ),
                        (1, Some(("Vad", None, None)))
                    ],
                    None
                )];

                for _ in 0..self.phrase_count {
                    v = v.push(Space::new().height(Length::Fill))
                }

                container(v.spacing(24.0)).padding(PAGE_PADDING).into()
            }
            Stage::CreatePhrases { row, column } => {
                let mut v = column![textbox_row(
                    vec![
                        (1, Some(("Vem", None, None))),
                        (1, Some((&self.verb, None, None))),
                        (1, Some(("Vad", None, None)))
                    ],
                    None
                )];

                let pass = &self.passes[self.pass];
                let phrases = &pass.phrases;

                for i in 0..self.phrase_count {
                    if row >= i
                        && let Some(Phrase { subject, object }) = phrases.get(i)
                    {
                        let current_row = i == row;

                        v = v.push(textbox_row(
                            vec![
                                (
                                    1,
                                    Some((
                                        subject,
                                        if current_row && column == 0 {
                                            Some(text_changed.clone())
                                        } else {
                                            None
                                        },
                                        if current_row && column == 0 {
                                            Some(ACTIVE_INPUT_ID)
                                        } else {
                                            None
                                        },
                                    )),
                                ),
                                (1, None),
                                (
                                    1,
                                    Some((
                                        object,
                                        if current_row && column == 1 {
                                            Some(text_changed.clone())
                                        } else {
                                            None
                                        },
                                        if current_row && column == 1 {
                                            Some(ACTIVE_INPUT_ID)
                                        } else {
                                            None
                                        },
                                    )),
                                ),
                            ],
                            None,
                        ))
                    } else {
                        v = v.push(Space::new().height(Length::Fill))
                    }
                }

                let help_button = if self.pass == 0 {
                    float(
                        button(
                            text("?")
                                .align_x(Horizontal::Center)
                                .align_y(Vertical::Center)
                                .font(BOLD),
                        )
                        .on_press(Message::CreatePhraseHelp)
                        .width(Length::Fixed(32.0))
                        .height(Length::Fixed(32.0))
                        .style(|_, _| button::Style {
                            background: Some(Background::Color(Color::from_rgb8(180, 180, 180))),
                            text_color: Color::from_rgb8(110, 110, 110),
                            border: Border {
                                color: Color::from_rgb8(110, 110, 110),
                                width: 2.0,
                                radius: radius(16.0),
                            },
                            ..Default::default()
                        }),
                    )
                    .translate(|_, _| Vector { x: -48.0, y: -16.0 })
                    .into()
                } else {
                    Into::<Element<'_, Message>>::into(Space::new())
                };

                container(
                    stack!(
                        v.spacing(24.0),
                        container(help_button)
                            .align_left(Length::Fill)
                            .align_top(Length::Fill)
                    )
                    .width(Length::Fill)
                    .height(Length::Fill),
                )
                .padding(PAGE_PADDING)
                .into()
            }
            Stage::ReadPhrases { row } => {
                let mut v = column![textbox_row(
                    vec![
                        (1, Some(("Vem", None, None))),
                        (
                            1,
                            if row == 0 {
                                Some((&self.verb, None, None))
                            } else {
                                None
                            }
                        ),
                        (1, Some(("Vad", None, None)))
                    ],
                    None
                )];

                let pass = &self.passes[self.pass];
                let phrases = &pass.phrases;

                for i in 0..self.phrase_count {
                    if let Some(Phrase { subject, object }) = phrases.get(i) {
                        let current_row = i + 1 == row;

                        v = v.push(textbox_row(
                            vec![
                                (1, Some((subject, None, None))),
                                (
                                    1,
                                    if current_row {
                                        Some((&self.verb, None, None))
                                    } else {
                                        None
                                    },
                                ),
                                (1, Some((object, None, None))),
                            ],
                            None,
                        ));
                    } else {
                        v = v.push(Space::new().height(Length::Fill));
                    }
                }

                container(v.spacing(24.0)).padding(PAGE_PADDING).into()
            }
            Stage::SelectPhrase => {
                let mut v = column![textbox_row(
                    vec![
                        (1, Some(("Vem", None, None))),
                        (1, None),
                        (1, Some(("Vad", None, None)))
                    ],
                    None
                )];

                let pass = &self.passes[self.pass];
                let phrases = &pass.phrases;
                let selected_phrase = pass.selected_phrase;

                for i in 0..self.phrase_count {
                    if let Some(Phrase { subject, object }) = phrases.get(i) {
                        v = v.push(stack!(
                            textbox_row(
                                vec![
                                    (1, Some((subject, None, None))),
                                    (1, Some((&self.verb, None, None))),
                                    (1, Some((object, None, None))),
                                ],
                                None
                            ),
                            container(
                                float(
                                    text!("{}", i + 1)
                                        .font(BOLD)
                                        .size(FONT_SMALL)
                                        .width(CHECKBOX_SIZE)
                                        .align_x(Alignment::End)
                                )
                                .translate(|_, _| Vector::new(-(CHECKBOX_SIZE + 12.0), 0.0))
                            )
                            .center_y(Length::Fill)
                            .align_left(Length::Fill),
                            container(
                                float(
                                    checkbox(selected_phrase == Some(i))
                                        .on_toggle(move |selected| {
                                            Message::SelectPhrase(if selected {
                                                Some(i)
                                            } else {
                                                None
                                            })
                                        })
                                        .style(style::checkbox)
                                        .icon(CHECKBOX_ICON)
                                        .width(Pixels(CHECKBOX_SIZE))
                                        .size(Pixels(CHECKBOX_SIZE))
                                )
                                .translate(|_, _| Vector::new(CHECKBOX_SIZE + 12.0, 0.0))
                            )
                            .center_y(Length::Fill)
                            .align_right(Length::Fill)
                        ));
                    } else {
                        v = v.push(Space::new().height(Length::Fill));
                    }
                }

                container(v.spacing(24.0)).padding(PAGE_PADDING).into()
            }
            Stage::ExtendPhrase { step } => {
                let pass = &self.passes[self.pass];
                let Phrase { subject, object } = &pass.phrases[pass.selected_phrase.unwrap()];

                let mut v = column![textbox_row(
                    vec![
                        (1, Some((subject, None, None))),
                        (1, Some((&self.verb, None, None))),
                        (1, Some((object, None, None)))
                    ],
                    None
                ),];

                let extensions = &pass.extension;

                for i in 0..self.extensions.len() {
                    if i <= step
                        && let Some(extension) = extensions.get(i)
                    {
                        v = v.push(textbox_row(
                            vec![
                                (1, Some((&self.extensions[i].as_ref(), None, None))),
                                (
                                    2,
                                    Some((
                                        extension,
                                        if i == step {
                                            Some(text_changed.clone())
                                        } else {
                                            None
                                        },
                                        if i == step {
                                            Some(ACTIVE_INPUT_ID)
                                        } else {
                                            None
                                        },
                                    )),
                                ),
                            ],
                            Some(3),
                        ));
                    } else {
                        v = v.push(Space::new().height(Length::Fill));
                    }
                }

                container(v.spacing(24.0)).padding(PAGE_PADDING).into()
            }
            Stage::Listen => Space::new().into(),
            Stage::GuessVerb { revealed } => column![
                Space::new().height(Length::FillPortion(1)),
                textbox_row(
                    vec![
                        (1, None),
                        (
                            1,
                            Some((if revealed { &self.verb } else { "?" }, None, None))
                        ),
                        (1, None),
                    ],
                    None
                ),
                Space::new().height(FillPortion(1))
            ]
            .spacing(24.0)
            .padding(PAGE_PADDING)
            .into(),
            Stage::CreatePhrasesHelp {
                ref help,
                selected_help,
                ..
            } => {
                let mut v = column![];

                for (i, help) in help.iter().enumerate() {
                    v = v.push(
                        row!(
                            text!("{}", i + 1).size(FONT_SMALL).font(BOLD),
                            textbox_row(
                                vec![(
                                    1,
                                    Some((
                                        help,
                                        Some(Rc::new(move |help| Message::HelpChanged(i, help))),
                                        None
                                    ))
                                )],
                                None
                            ),
                            checkbox(selected_help == Some(i))
                                .on_toggle(move |selected| {
                                    if selected {
                                        Message::SelectHelp(Some(i))
                                    } else {
                                        Message::SelectHelp(None)
                                    }
                                })
                                .style(style::checkbox)
                                .icon(CHECKBOX_ICON)
                                .width(Pixels(CHECKBOX_SIZE))
                                .size(Pixels(CHECKBOX_SIZE))
                        )
                        .align_y(Vertical::Center)
                        .spacing(TEXTBOX_SPACING),
                    );
                }

                v.spacing(24.0).padding(PAGE_PADDING).into()
            }
        }
    }
}

pub const TEXTBOX_BORDER: f32 = 2.0;
pub const TEXTBOX_LINE_HEIGHT: f32 = TEXTBOX_FONT_SIZE * 1.1;
pub const TEXTBOX_FONT_SIZE: f32 = FONT_MEDIUM;
pub const TEXTBOX_SPACING: f32 = 24.0;

fn textbox_row<'a>(
    boxes: Vec<(
        u16,
        Option<(&'a str, Option<Rc<dyn Fn(String) -> Message>>, Option<Id>)>,
    )>,
    fixed_columns: Option<usize>,
) -> Element<'a, Message> {
    let grid_columns = fixed_columns.unwrap_or_else(|| boxes.len());

    responsive(move |size| {
        let pad_y = ((size.height - TEXTBOX_LINE_HEIGHT) / 2.0 - TEXTBOX_BORDER).max(0.0);
        let pad = Padding {
            top: pad_y,
            right: 8.0,
            bottom: pad_y,
            left: 8.0,
        };

        let col_w = ((size.width - TEXTBOX_SPACING * (grid_columns - 1) as f32)
            / grid_columns as f32)
            .max(0.0);
        let span_w = |span: u16| {
            Length::Fixed(col_w * span as f32 + TEXTBOX_SPACING * span.saturating_sub(1) as f32)
        };

        let hook =
            |c: &Option<Rc<dyn Fn(String) -> Message>>| c.clone().map(|f| move |s: String| f(s));

        let boxes = boxes.iter().map(|(span, bx)| {
            (
                *span,
                bx.as_ref().map(|(text, cb, id)| (*text, hook(cb), id)),
            )
        });

        let mut row = row![];

        for (span, bx) in boxes {
            row = match bx {
                Some((text, cb, id)) => row.push({
                    let mut t = text_input("", text)
                        .on_input_maybe(cb)
                        .width(span_w(span))
                        .font(BOLD)
                        .size(Pixels(TEXTBOX_FONT_SIZE))
                        .line_height(Pixels(TEXTBOX_LINE_HEIGHT))
                        .padding(pad)
                        .align_x(Horizontal::Center)
                        .style(style::textbox);
                    if let Some(id) = id {
                        t = t.id(id.clone())
                    }
                    t
                }),
                None => row.push(Space::new().width(span_w(span))),
            }
        }

        row.spacing(TEXTBOX_SPACING)
            .width(Length::Fill)
            .height(Length::FillPortion(1))
            .into()
    })
    .into()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stage {
    InputVerb,
    CreatePhrases {
        row: usize,
        column: usize,
    },
    ReadPhrases {
        row: usize,
    },
    SelectPhrase,
    ExtendPhrase {
        step: usize,
    },
    Listen,
    GuessVerb {
        revealed: bool,
    },

    CreatePhrasesHelp {
        row: usize,
        column: usize,
        help: Vec<String>,
        selected_help: Option<usize>,
    },
}
