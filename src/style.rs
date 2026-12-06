use iced::{Background, Border, Color, Font, Pixels, Theme, font, widget};

use crate::vnest::TEXTBOX_BORDER;

pub const FONT: Font = Font {
    family: font::Family::Name("Noto Sans Mono"),
    ..Font::MONOSPACE
};
pub const BOLD: Font = Font {
    weight: font::Weight::Bold,
    ..FONT
};
pub const ITALIC: Font = Font {
    style: font::Style::Italic,
    ..FONT
};

pub const FONT_LARGE: f32 = 24.0;
pub const FONT_MEDIUM: f32 = 20.0;
pub const FONT_SMALL: f32 = 16.0;

pub const CHECKBOX_SIZE: f32 = 24.0;
pub const CHECKBOX_ICON: widget::checkbox::Icon<Font> = widget::checkbox::Icon {
    font: FONT,
    code_point: '×',
    size: Some(Pixels(CHECKBOX_SIZE * 1.25)),
    line_height: widget::text::LineHeight::Relative(1.25),
    shaping: widget::text::Shaping::Auto,
};

pub fn textbox(_theme: &Theme, _status: widget::text_input::Status) -> widget::text_input::Style {
    widget::text_input::Style {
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

pub fn checkbox<'a>(theme: &Theme, status: widget::checkbox::Status) -> widget::checkbox::Style {
    widget::checkbox::Style {
        ..widget::checkbox::primary(theme, status)
    }
}

pub fn button_primary(theme: &Theme, status: widget::button::Status) -> widget::button::Style {
    widget::button::Style {
        ..widget::button::primary(theme, status)
    }
}

pub fn button_secondary(theme: &Theme, status: widget::button::Status) -> widget::button::Style {
    widget::button::Style {
        ..widget::button::secondary(theme, status)
    }
}
