use iced::{Element, widget::text};

use crate::Message;

#[derive(PartialEq, Eq)]
pub struct About;

impl About {
    pub fn view(&self) -> Element<'_, Message> {
        text("about").into()
    }
}
