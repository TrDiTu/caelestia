//! Dashboard Tab 1 (`Dash.qml` & `dash/*.qml`) composed strictly from shared `crate::components::*`
//! and `theme.tokens.*` with zero inline custom components or hardcoded dimensions.

use caelestia_config::schema::ConfigRoot;
use iced_core::{Alignment, Element, Length};
use iced_wgpu::Renderer;
use iced_widget::{Column, column, container, row, stack};

use crate::components::{
    ButtonVariant, CircularProgressStyle, caelestia_logo, calendar_month_with_events,
    circular_progress_styled, cover_art, icon_button, material_icon, styled_rect, styled_text,
};
use crate::theme::UiTheme;

/// View model for Dashboard Tab 1 (`Dash`).
#[derive(Debug, Clone)]
pub struct DashState {
    pub weather_icon: String,
    pub weather_temp: String,
    pub weather_desc: String,
    pub username: String,
    pub uptime: String,
    pub hour: String,
    pub minute: String,
    pub second: String,
    pub am_pm: String,
    pub month_label: String,
    pub days_in_month: u8,
    pub prev_month_days: u8,
    pub first_weekday: u8,
    pub active_day: u8,
    pub today_day: Option<u8>,
    pub event_days: Vec<u8>,
    pub cpu_fraction: f32,
    pub mem_fraction: f32,
    pub disk_fraction: f32,
    pub media_title: String,
    pub media_artist: String,
    pub media_progress: f32,
    pub media_playing: bool,
    pub wave_phase: f32,
}

impl Default for DashState {
    fn default() -> Self {
        Self {
            weather_icon: "partly_cloudy_day".to_string(),
            weather_temp: "19°C".to_string(),
            weather_desc: "Partly cloudy".to_string(),
            username: "ladybug-me".to_string(),
            uptime: "up 12 hours, 49 minutes".to_string(),
            hour: "01".to_string(),
            minute: "15".to_string(),
            second: "00".to_string(),
            am_pm: "AM".to_string(),
            month_label: "November 2026".to_string(),
            days_in_month: 30,
            prev_month_days: 31,
            first_weekday: 0,
            active_day: 29,
            today_day: Some(29),
            event_days: vec![4, 12, 21],
            cpu_fraction: 0.24,
            mem_fraction: 0.58,
            disk_fraction: 0.41,
            media_title: "Dīda-zeb".to_string(),
            media_artist: "Wazir Patar".to_string(),
            media_progress: 0.42,
            media_playing: true,
            wave_phase: 0.0,
        }
    }
}

fn resource_ring<'a, M: 'a>(
    theme: &UiTheme,
    fraction: f32,
    icon_glyph: &'a str,
    fg_color: iced_core::Color,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let ring_size = theme.tokens.dashboard_resource_size;
    let stroke_w = theme.tokens.dashboard_media_progress_thickness;
    stack![
        circular_progress_styled(
            theme,
            fraction,
            ring_size,
            stroke_w,
            CircularProgressStyle {
                fg_color: Some(fg_color),
                ..CircularProgressStyle::default()
            },
        ),
        container(material_icon(
            theme,
            icon_glyph,
            theme.tokens.font_large,
            fg_color
        ))
        .width(Length::Fixed(ring_size))
        .height(Length::Fixed(ring_size))
        .align_x(iced_core::alignment::Horizontal::Center)
        .align_y(iced_core::alignment::Vertical::Center),
    ]
    .into()
}

fn weather_card<'a, M: Clone + 'a>(
    theme: &'a UiTheme,
    state: &'a DashState,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let t = &theme.tokens;
    let inner = container(
        row![
            material_icon(
                theme,
                &state.weather_icon,
                t.font_large * 2.5,
                theme.primary()
            ),
            column![
                styled_text(
                    theme,
                    &state.weather_temp,
                    t.font_large * 1.5,
                    theme.primary()
                ),
                styled_text(
                    theme,
                    &state.weather_desc,
                    t.font_body_small,
                    theme.on_surface_variant()
                ),
            ]
            .spacing(t.spacing_extra_small)
            .align_x(Alignment::Center),
        ]
        .spacing(t.spacing_medium)
        .align_y(Alignment::Center),
    )
    .padding(t.padding_large)
    .width(Length::Fill)
    .height(Length::Fill)
    .align_x(iced_core::alignment::Horizontal::Center)
    .align_y(iced_core::alignment::Vertical::Center);

    container(styled_rect(
        theme,
        inner,
        theme.surface_container(),
        t.rounding_extra_large * 1.5,
        0.0,
    ))
    .width(Length::Fixed(t.dashboard_weather_width))
    .height(Length::Fixed(t.osd_slider_height - t.spacing_small))
    .into()
}

fn user_card<'a, M: Clone + 'a>(
    theme: &'a UiTheme,
    state: &'a DashState,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let t = &theme.tokens;
    let inner = container(
        row![
            cover_art(theme, t.dashboard_resource_size, "person"),
            column![
                row![
                    caelestia_logo(theme, t.font_large * 1.3),
                    styled_text(theme, &state.username, t.font_large, theme.on_surface()),
                ]
                .spacing(t.spacing_small)
                .align_y(Alignment::Center),
                styled_text(
                    theme,
                    &state.uptime,
                    t.font_body_small,
                    theme.on_surface_variant()
                ),
            ]
            .spacing(t.spacing_extra_small),
        ]
        .spacing(t.spacing_medium)
        .align_y(Alignment::Center),
    )
    .padding(t.padding_large)
    .width(Length::Fill)
    .height(Length::Fill)
    .align_y(iced_core::alignment::Vertical::Center);

    container(styled_rect(
        theme,
        inner,
        theme.surface_container(),
        t.rounding_extra_large,
        0.0,
    ))
    .width(Length::Fill)
    .height(Length::Fixed(t.osd_slider_height - t.spacing_small))
    .into()
}

fn datetime_card<'a, M: Clone + 'a>(
    theme: &'a UiTheme,
    config: &ConfigRoot,
    state: &'a DashState,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let t = &theme.tokens;
    let mut col = Column::new()
        .push(styled_text(
            theme,
            &state.hour,
            t.font_large * 1.5,
            theme.on_surface(),
        ))
        .push(styled_text(theme, "•••", t.font_small, theme.primary()))
        .push(styled_text(
            theme,
            &state.minute,
            t.font_large * 1.5,
            theme.primary(),
        ))
        .spacing(t.spacing_extra_small)
        .align_x(Alignment::Center);

    if config.dashboard.show_clock_seconds {
        col = col
            .push(styled_text(theme, "•••", t.font_small, theme.primary()))
            .push(styled_text(
                theme,
                &state.second,
                t.font_large * 1.5,
                theme.on_surface(),
            ));
    }
    if config.services.use_twelve_hour_clock {
        col = col.push(styled_text(
            theme,
            &state.am_pm,
            t.font_title_medium,
            theme.primary(),
        ));
    }

    let inner = container(col)
        .padding(t.padding_large)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(iced_core::alignment::Horizontal::Center)
        .align_y(iced_core::alignment::Vertical::Center);

    container(styled_rect(
        theme,
        inner,
        theme.surface_container(),
        t.rounding_large,
        0.0,
    ))
    .width(Length::Fixed(t.dashboard_datetime_width))
    .height(Length::Fill)
    .into()
}

fn calendar_card<'a, M: Clone + 'a>(
    theme: &'a UiTheme,
    state: &'a DashState,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let t = &theme.tokens;
    let inner = container(calendar_month_with_events(
        theme,
        &state.month_label,
        state.days_in_month,
        state.prev_month_days,
        state.first_weekday,
        state.active_day,
        state.today_day,
        &state.event_days,
    ))
    .padding(t.padding_medium)
    .width(Length::Fill)
    .height(Length::Fill)
    .align_x(iced_core::alignment::Horizontal::Center)
    .align_y(iced_core::alignment::Vertical::Center);

    container(styled_rect(
        theme,
        inner,
        theme.surface_container(),
        t.rounding_extra_large,
        0.0,
    ))
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn resources_card<'a, M: Clone + 'a>(
    theme: &'a UiTheme,
    config: &ConfigRoot,
    state: &'a DashState,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let t = &theme.tokens;
    let perf = &config.dashboard.performance;
    let mut col = Column::new()
        .spacing(t.spacing_medium)
        .align_x(Alignment::Center);
    if perf.show_cpu {
        col = col.push(resource_ring(
            theme,
            state.cpu_fraction,
            "memory",
            theme.primary(),
        ));
    }
    if perf.show_memory {
        col = col.push(resource_ring(
            theme,
            state.mem_fraction,
            "memory_alt",
            theme.tertiary(),
        ));
    }
    if perf.show_storage {
        col = col.push(resource_ring(
            theme,
            state.disk_fraction,
            "hard_disk",
            theme.secondary(),
        ));
    }

    let inner = container(col)
        .padding(t.padding_large)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(iced_core::alignment::Horizontal::Center)
        .align_y(iced_core::alignment::Vertical::Center);

    container(styled_rect(
        theme,
        inner,
        theme.surface_container(),
        t.rounding_large,
        0.0,
    ))
    .width(Length::Fixed(
        t.dashboard_resource_size + t.padding_large * 2.0,
    ))
    .height(Length::Fill)
    .into()
}

fn media_card<'a, M: Clone + 'a>(
    theme: &'a UiTheme,
    state: &'a DashState,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let t = &theme.tokens;
    let play_icon = if state.media_playing {
        "pause"
    } else {
        "play_arrow"
    };
    let ring_size = t.dashboard_media_width - t.padding_large * 2.0;
    let cover_size = ring_size - t.padding_large * 2.0;
    let inner = container(
        column![
            stack![
                circular_progress_styled(
                    theme,
                    state.media_progress,
                    ring_size,
                    t.dashboard_media_progress_thickness,
                    CircularProgressStyle {
                        start_angle_deg: -90.0 - t.dashboard_media_progress_sweep * 0.5,
                        sweep_angle_deg: t.dashboard_media_progress_sweep,
                        wavy: state.media_playing,
                        wave_phase: state.wave_phase,
                        has_end_indicator: false,
                        ..CircularProgressStyle::default()
                    },
                ),
                container(cover_art(theme, cover_size, "music_note"))
                    .width(Length::Fixed(ring_size))
                    .height(Length::Fixed(ring_size))
                    .align_x(iced_core::alignment::Horizontal::Center)
                    .align_y(iced_core::alignment::Vertical::Center),
            ],
            styled_text(
                theme,
                &state.media_title,
                t.font_title_medium,
                theme.primary()
            ),
            styled_text(
                theme,
                &state.media_artist,
                t.font_body_small,
                theme.on_surface_variant()
            ),
            row![
                icon_button(theme, ButtonVariant::Tonal, "skip_previous", None),
                icon_button(theme, ButtonVariant::Filled, play_icon, None),
                icon_button(theme, ButtonVariant::Tonal, "skip_next", None),
            ]
            .spacing(t.spacing_small)
            .align_y(Alignment::Center),
        ]
        .spacing(t.spacing_medium)
        .align_x(Alignment::Center),
    )
    .padding(t.padding_large)
    .width(Length::Fill)
    .height(Length::Fill)
    .align_x(iced_core::alignment::Horizontal::Center)
    .align_y(iced_core::alignment::Vertical::Center);

    container(styled_rect(
        theme,
        inner,
        theme.surface_container(),
        t.rounding_extra_large * 2.0,
        0.0,
    ))
    .width(Length::Fixed(t.dashboard_media_width))
    .height(Length::Fill)
    .into()
}

/// Renders Dashboard Tab 1 (`Dash.qml` 2-row x 6-column Bento layout) driven by `ConfigRoot`.
#[must_use]
pub fn dash_view_with_config<'a, M: Clone + 'a>(
    theme: &'a UiTheme,
    config: &ConfigRoot,
    state: &'a DashState,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let gap = theme.tokens.spacing_medium;
    let top_row = row![weather_card(theme, state), user_card(theme, state)].spacing(gap);
    let bottom_row = row![
        datetime_card(theme, config, state),
        calendar_card(theme, state),
        resources_card(theme, config, state),
    ]
    .spacing(gap)
    .height(Length::Fill);
    let left_block = column![top_row, bottom_row]
        .spacing(gap)
        .width(Length::Fill)
        .height(Length::Fill);

    row![left_block, media_card(theme, state)]
        .spacing(gap)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/// Renders Dashboard Tab 1 using default [`ConfigRoot`] settings.
#[must_use]
pub fn dash_view<'a, M: Clone + 'a>(
    theme: &'a UiTheme,
    state: &'a DashState,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    dash_view_with_config(theme, &ConfigRoot::default(), state)
}
