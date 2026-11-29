//! Material 3 button primitives (`Wave 1` — 8 components).

use iced_core::{Alignment, Border, Color, Element, Padding};
use iced_wgpu::Renderer;
use iced_widget::{button, row, text};

use crate::components::primitives::material_icon;
use crate::theme::UiTheme;

/// Material 3 button visual variant (`TextButton.qml` / `ButtonBase.qml`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    Filled,
    Tonal,
    Outlined,
    Text,
}

fn button_colors(theme: &UiTheme, variant: ButtonVariant) -> (Option<Color>, Color, Option<Color>) {
    match variant {
        ButtonVariant::Filled => (Some(theme.primary()), theme.on_primary(), None),
        ButtonVariant::Tonal => (
            Some(theme.secondary_container()),
            theme.on_secondary_container(),
            None,
        ),
        ButtonVariant::Outlined => (None, theme.primary(), Some(theme.outline())),
        ButtonVariant::Text => (None, theme.primary(), None),
    }
}

/// Core M3 pill button wrapper (`ButtonBase.qml`).
pub fn button_base<'a, M: Clone + 'a>(
    theme: &UiTheme,
    variant: ButtonVariant,
    content: impl Into<Element<'a, M, iced_core::Theme, Renderer>>,
    on_press: Option<M>,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let (bg, fg, border_col) = button_colors(theme, variant);
    let full_r = theme.tokens.rounding_full;
    let pad = Padding::from([theme.tokens.padding_small, theme.tokens.padding_medium]);
    let mut btn = button(content).padding(pad).style(move |_t, status| {
        let mut effective_bg = bg;
        if matches!(status, button::Status::Hovered | button::Status::Pressed) {
            effective_bg = Some(bg.unwrap_or(Color { a: 0.08, ..fg }));
        }
        button::Style {
            background: effective_bg.map(Into::into),
            text_color: fg,
            border: Border {
                color: border_col.unwrap_or(Color::TRANSPARENT),
                width: if border_col.is_some() { 1.0 } else { 0.0 },
                radius: full_r.into(),
            },
            ..Default::default()
        }
    });
    if let Some(msg) = on_press {
        btn = btn.on_press(msg);
    }
    btn.into()
}

/// Text-only M3 pill button (`TextButton.qml`).
pub fn text_button<'a, M: Clone + 'a>(
    theme: &UiTheme,
    variant: ButtonVariant,
    label: &'a str,
    on_press: Option<M>,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let (_, fg, _) = button_colors(theme, variant);
    button_base(
        theme,
        variant,
        text(label)
            .font(theme.sans_font())
            .size(theme.body_size_px())
            .color(fg),
        on_press,
    )
}

/// Circular/pill Material icon button (`IconButton.qml`).
pub fn icon_button<'a, M: Clone + 'a>(
    theme: &UiTheme,
    variant: ButtonVariant,
    icon: &'a str,
    on_press: Option<M>,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let (_, fg, _) = button_colors(theme, variant);
    button_base(
        theme,
        variant,
        material_icon(theme, icon, theme.title_size_px(), fg),
        on_press,
    )
}

/// Icon + label pill button (`IconTextButton.qml`).
pub fn icon_text_button<'a, M: Clone + 'a>(
    theme: &UiTheme,
    variant: ButtonVariant,
    icon: &'a str,
    label: &'a str,
    on_press: Option<M>,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let (_, fg, _) = button_colors(theme, variant);
    let inner = row![
        material_icon(theme, icon, theme.body_size_px(), fg),
        text(label)
            .font(theme.sans_font())
            .size(theme.body_size_px())
            .color(fg),
    ]
    .spacing(theme.tokens.spacing_small)
    .align_y(Alignment::Center);
    button_base(theme, variant, inner, on_press)
}

/// Stateful toggle button (`ToggleButton.qml`).
pub fn toggle_button<'a, M: Clone + 'a>(
    theme: &UiTheme,
    checked: bool,
    label: &'a str,
    on_press: Option<M>,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let variant = if checked {
        ButtonVariant::Filled
    } else {
        ButtonVariant::Tonal
    };
    text_button(theme, variant, label, on_press)
}

/// Leading segment of a split button (`SplitButton.qml`).
pub fn split_button<'a, M: Clone + 'a>(
    theme: &UiTheme,
    label: &'a str,
    on_primary: Option<M>,
    on_menu: Option<M>,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    row![
        text_button(theme, ButtonVariant::Tonal, label, on_primary),
        icon_button(theme, ButtonVariant::Tonal, "arrow_drop_down", on_menu),
    ]
    .spacing(2.0)
    .align_y(Alignment::Center)
    .into()
}

/// Horizontal row of split buttons (`SplitButtonRow.qml`).
pub fn split_button_row<'a, M: 'a>(
    theme: &UiTheme,
    items: Vec<Element<'a, M, iced_core::Theme, Renderer>>,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    iced_widget::Row::with_children(items)
        .spacing(theme.tokens.spacing_small)
        .align_y(Alignment::Center)
        .into()
}

/// Reset-to-default icon button (`SettingResetButton.qml`).
pub fn setting_reset_button<'a, M: Clone + 'a>(
    theme: &UiTheme,
    on_reset: Option<M>,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    icon_button(theme, ButtonVariant::Text, "restart_alt", on_reset)
}
