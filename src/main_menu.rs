use iced::{
    Element, Length,
    alignment::Horizontal,
    widget::{button, center_y, column, row, text},
};

use crate::{BOLD, Message};

#[derive(PartialEq, Eq)]
pub struct MainMenu;

impl MainMenu {
    pub fn view(&self) -> Element<'_, Message> {
        center_y(
            column![
                text("Verb - Nätverksstärkande Träning (VNeST-S)")
                    .size(28)
                    .font(BOLD)
                    .center(),
                text("Verb Network Strengthening Treatment - svensk version")
                    .size(24)
                    .center(),
                row![
                    button(text("Starta"))
                        .on_press(Message::Start)
                        .style(button::primary),
                    button(text("Om"))
                        .on_press(Message::About)
                        .style(button::secondary)
                ]
                .spacing(16)
            ]
            .width(Length::Fill)
            .height(Length::Shrink)
            .align_x(Horizontal::Center)
            .spacing(16),
        )
        .into()
    }
}
