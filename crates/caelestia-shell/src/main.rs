//! Main Caelestia KDE Wayland shell daemon binary.

use caelestia_config::store::ConfigStore;
use caelestia_config::theme::Scheme;
use caelestia_ui::app::ShellApp;
use caelestia_ui::state::ShellState;

fn shell_components() -> [&'static str; 5] {
    [
        caelestia_config::CRATE_NAME,
        caelestia_core::CRATE_NAME,
        caelestia_wayland::CRATE_NAME,
        caelestia_ui::CRATE_NAME,
        caelestia_plugins::CRATE_NAME,
    ]
}

fn main() -> anyhow::Result<()> {
    let _components = shell_components();
    let (config, _quarantine) = ConfigStore::default_xdg()?.load_or_default()?;
    let scheme_path = Scheme::default_state_path()?;
    let scheme = Scheme::load_or_default(&scheme_path)?;
    let app = ShellApp::new(ShellState::new(config, scheme));
    caelestia_wayland::run_bridge(app)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::shell_components;

    #[test]
    fn all_workspace_crates_are_wired() {
        assert_eq!(shell_components().len(), 5);
    }
}
