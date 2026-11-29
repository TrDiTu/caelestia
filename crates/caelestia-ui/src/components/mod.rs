//! Reusable Material 3 UI components grounded in [`crate::theme::UiTheme`].

pub mod buttons;
pub mod containers;
pub mod controls;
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
pub use controls::{
    circular_indicator, circular_progress, filled_slider, loading_indicator, m3_progress_bar,
    m3_slider, m3_spin_box, m3_switch, slider_row,
};
pub use effects::m3_shadow;
pub use filedialog::{
    FileDialogMetrics, file_dialog, file_dialog_buttons, file_dialog_contents,
    file_dialog_current_item, file_dialog_header, file_dialog_sidebar,
};
pub use images::{caching_icon, caching_image, fade_image};
pub use inputs::{m3_checkbox, m3_radio_button, m3_text_field, search_bar, text_field_base};
pub use menus::{
    app_stream_row, list_row, m3_menu, m3_menu_item, m3_scrollbar_style, m3_tooltip, pointer_area,
    toggle_row,
};
pub use motion::{AnimSpec, ColorAnim, SpringOffset, lazy_animated};
pub use primitives::{
    clipping_rect, material_icon, section_header, state_layer, styled_rect, styled_text,
};
pub use widgets::{calendar_month_slide, dock_item, extra_indicator};
