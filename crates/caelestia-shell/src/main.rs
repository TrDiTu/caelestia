//! Main Caelestia KDE Wayland shell daemon binary.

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
