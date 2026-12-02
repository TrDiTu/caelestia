//! `ShellApp` implementing [`caelestia_wayland::ShellProgram`] over [`ShellState`].

use caelestia_wayland::{
    BridgeCommand, BridgeHandle, Element, LayerSurfaceSpec, PointerEventSnapshot, Renderer,
    ShellProgram, SurfaceId,
};
use iced_core::Length;
use iced_widget::{Space, column, container, row, stack};

use crate::components::{blob_group_layer, styled_rect};
use crate::drawers::DrawerId;
use crate::state::{PanelKind, ShellMsg, ShellState};
use crate::surfaces::dashboard::dashboard_view_with_config;

pub struct ShellApp {
    pub state: ShellState,
    handle: Option<BridgeHandle<ShellMsg>>,
}

impl ShellApp {
    #[must_use]
    pub const fn new(state: ShellState) -> Self {
        Self {
            state,
            handle: None,
        }
    }

    #[must_use]
    pub fn bridge_handle(&self) -> Option<&BridgeHandle<ShellMsg>> {
        self.handle.as_ref()
    }
}

impl ShellProgram for ShellApp {
    type Message = ShellMsg;
    type Theme = iced_core::Theme;

    fn boot(&mut self) -> Vec<LayerSurfaceSpec> {
        self.state.boot_specs()
    }

    fn on_boot(&mut self, handle: BridgeHandle<Self::Message>) {
        self.handle = Some(handle);
    }

    fn update(&mut self, msg: Self::Message) -> Vec<BridgeCommand> {
        self.state.update(msg)
    }

    fn theme(&self, _surface: SurfaceId) -> Self::Theme {
        self.state.theme.to_iced_theme()
    }

    fn on_pointer_event(
        &mut self,
        surface: SurfaceId,
        event: &PointerEventSnapshot,
    ) -> Vec<BridgeCommand> {
        if surface != PanelKind::Drawers.surface_id() {
            return Vec::new();
        }
        let screen = "default".to_string();
        let msg = match *event {
            PointerEventSnapshot::Motion { pos } => ShellMsg::PointerMotion { screen, pos },
            PointerEventSnapshot::Press { pos, button } => ShellMsg::PointerPress {
                screen,
                pos,
                button,
            },
            PointerEventSnapshot::Release { pos, button } => ShellMsg::PointerRelease {
                screen,
                pos,
                button,
            },
            PointerEventSnapshot::Leave => ShellMsg::PointerLeave { screen },
        };
        self.state.update(msg)
    }

    fn on_output_changed(
        &mut self,
        output_name: &str,
        width: u32,
        height: u32,
        scale: i32,
    ) -> Vec<BridgeCommand> {
        let mut cmds = self.state.update(ShellMsg::OutputConfigured {
            screen: "default".to_string(),
            width: width as f32,
            height: height as f32,
            scale,
        });
        if output_name != "default" {
            cmds.extend(self.state.update(ShellMsg::OutputConfigured {
                screen: output_name.to_string(),
                width: width as f32,
                height: height as f32,
                scale,
            }));
        }
        cmds
    }

    fn on_frame(&mut self, surface: SurfaceId, now: std::time::Instant) -> Vec<BridgeCommand> {
        if surface == PanelKind::Drawers.surface_id() {
            return self.state.tick_animations(now);
        }
        Vec::new()
    }

    fn view(&self, surface: SurfaceId) -> Element<'_, Self::Message, Self::Theme, Renderer> {
        if surface == PanelKind::Drawers.surface_id() {
            let backdrop = blob_group_layer(self.state.drawers_blob_uniforms("default"));
            let Some(st) = self
                .state
                .drawer_registry
                .state("default", DrawerId::Dashboard)
            else {
                return backdrop;
            };
            if !st.region.visible || !st.region.is_open() {
                return backdrop;
            }
            let ctx = self.state.screen_ctx_for("default");
            let content = dashboard_view_with_config(
                &self.state.theme,
                &self.state.config,
                &self.state.dashboard,
                ShellMsg::SelectDashboardTab,
            );
            let x = (ctx.left_margin + st.region.x).max(0.0);
            let y = ctx.top_margin + st.region.y;
            let visible_h = (st.region.height + y.min(0.0)).max(0.0);
            let card = container(content)
                .width(Length::Fixed(st.region.width))
                .height(Length::Fixed(visible_h))
                .align_y(iced_core::alignment::Vertical::Bottom)
                .clip(true);
            let overlay = column![
                Space::new().height(Length::Fixed(y.max(0.0))),
                row![Space::new().width(Length::Fixed(x)), card],
            ]
            .width(Length::Fill)
            .height(Length::Fill);

            return stack![backdrop, overlay]
                .width(Length::Fill)
                .height(Length::Fill)
                .into();
        }
        if surface == PanelKind::Dashboard.surface_id() {
            let content = dashboard_view_with_config(
                &self.state.theme,
                &self.state.config,
                &self.state.dashboard,
                ShellMsg::SelectDashboardTab,
            );
            return styled_rect(
                &self.state.theme,
                content,
                self.state.theme.surface(),
                self.state.theme.tokens.rounding_large,
                0.0,
            );
        }
        Space::new().into()
    }
}
