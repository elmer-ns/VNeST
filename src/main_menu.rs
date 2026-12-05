use iced::{
    Element, Length,
    alignment::Horizontal,
    widget::{button, center_y, column, row, text},
};

use crate::{
    Message,
    style::{self, BOLD, FONT_LARGE, FONT_MEDIUM, FONT_SMALL},
};

#[derive(PartialEq, Eq)]
pub struct MainMenu;

impl MainMenu {
    pub fn view(&self) -> Element<'_, Message> {
        center_y(
            column![
                text("Verb - Nätverksstärkande Träning (VNeST-S)")
                    .size(FONT_LARGE)
                    .font(BOLD)
                    .center(),
                text("Verb Network Strengthening Treatment - svensk version")
                    .size(FONT_MEDIUM)
                    .center(),
                row![
                    button(text("Starta").size(FONT_SMALL))
                        .on_press(Message::Start)
                        .style(style::button_primary),
                    button(text("Om").size(FONT_SMALL))
                        .on_press(Message::About)
                        .style(style::button_secondary)
                ]
                .spacing(48.0)
            ]
            .width(Length::Fill)
            .height(Length::Shrink)
            .align_x(Horizontal::Center)
            .spacing(16),
        )
        .into()
    }
}
