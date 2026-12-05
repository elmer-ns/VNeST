use iced::{
    Alignment, Element, Font, Length,
    alignment::Horizontal,
    widget::{Space, column, container, responsive, rich_text, span, text},
};

use crate::{
    Message,
    style::{BOLD, FONT_LARGE, FONT_MEDIUM, ITALIC},
};

#[derive(PartialEq, Eq)]
pub struct About;

impl About {
    pub fn view(&self) -> Element<'_, Message> {
        responsive(|size| {
            container(column![
                Space::new().height(Length::FillPortion(1)),
                text("Om").font(BOLD).size(FONT_LARGE),
                Space::new().height(Length::FillPortion(2)),
                rich_text![span::<'_, (), Font>("Av: ").font(BOLD), "Elmer Nolgren Saldert"].size(FONT_MEDIUM).align_x(Alignment::Center),
                rich_text![span("Källkod: ").font(BOLD), span("github.com/elmer-ns/VNeST").link("https://github.com/elmer-ns/VNeST".to_string())].size(FONT_MEDIUM).align_x(Alignment::Center).on_link_click(|link| Message::LinkOpened(link)),
                Space::new().height(Length::FillPortion(2)),
                rich_text![span("Baserat på:\n").font(BOLD), "Edmonds, L. A. (2014). Tutorial for Verb Network Strengthening Treatment (VNeST): Detailed description of the treatment protocol with corresponding theoretical rationale. ", span("SIG 2 Perspectives on Neurophysiology and Neurogenic Speech and Language Disorders, 24(3), 78–88. ").font(ITALIC), span("https://doi.org/10.1044/nnsld24.3.78").link("https://doi.org/10.1044/nnsld24.3.78".to_string())].on_link_click(|link| Message::LinkOpened(link)).size(FONT_MEDIUM).align_x(Alignment::Center),
                Space::new().height(Length::FillPortion(1)),
            ]
            .align_x(Horizontal::Center)
            .width(Length::Fixed(size.width * 0.75))).center(Length::Fill)
            .into()
        })
        .into()
    }
}
