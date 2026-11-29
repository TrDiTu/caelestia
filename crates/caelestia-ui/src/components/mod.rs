//! Reusable Material 3 UI components grounded in [`crate::theme::UiTheme`].

pub mod buttons;
pub mod containers;
pub mod effects;
pub mod filedialog;
pub mod images;
pub mod inputs;
pub mod menus;
pub mod motion;
pub mod primitives;
pub mod widgets;

pub use buttons::{
    ButtonVariant, button_base, icon_button, icon_text_button, setting_reset_button, split_button,
    split_button_row, text_button, toggle_button,
};
pub use containers::{styled_list, styled_scrollable};
pub use effects::m3_shadow;
pub use filedialog::{
    FileDialogMetrics, file_dialog, file_dialog_buttons, file_dialog_contents,
    file_dialog_current_item, file_dialog_header, file_dialog_sidebar,
};
pub use images::{caching_icon, caching_image, fade_image};
pub use inputs::{m3_checkbox, m3_radio_button, search_bar, text_field_base};
pub use menus::{list_row, m3_menu_item, m3_scrollbar_style, m3_tooltip, pointer_area};
pub use motion::{AnimSpec, ColorAnim, SpringOffset, lazy_animated};
pub use primitives::{material_icon, section_header, styled_rect, styled_text};
pub use widgets::{calendar_month_slide, dock_item, extra_indicator};
