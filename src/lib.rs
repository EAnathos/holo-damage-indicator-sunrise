//! Native Sunrise port of Holo Damage Indicator.
//!
//! Damage/heal observation, animation, text formatting, and settings live in
//! focused modules; Sunrise hooks at the edges read settings and feed the runtime.
use mod_api::{
    self, Config, ConfigFile, ConfigKind, ConfigLoadingEvent, ConfigReloadingEvent,
    GuiLayerDrawEvent, Hooks, HostSide, RegisterConfigsEvent, RegisterGuiLayersEvent, Registrar,
    RegistrationContext,
};

mod animation;
mod config;
mod formats;
mod indicator;
mod render;
mod rng;
mod runtime;
mod settings;
mod text;
mod tracker;

#[derive(Default)]
struct Mod;

#[mod_api::sunrise_mod]
impl Hooks for Mod {
    fn register(&self, registrar: &mut dyn Registrar, _context: &RegistrationContext) {
        settings::register(registrar);
    }

    fn register_configs(&self, _host: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        event.configs.push(Config::new(
            settings::MOD_ID,
            ConfigKind::Client,
            formats::default_config_text(),
        ));
    }

    fn config_loading(&self, _host: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        load_config(event.config);
    }

    fn config_reloading(&self, _host: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        load_config(event.config);
    }

    fn register_gui_layers(
        &self,
        context: &RegistrationContext,
        event: &mut RegisterGuiLayersEvent<'_>,
    ) {
        render::register_layer(context, event);
    }

    fn gui_layer_draw(&self, host: &dyn mod_api::ClientHost, event: &mut GuiLayerDrawEvent<'_>) {
        render::draw_layer(host, event);
    }
}

fn is_our_config(mod_id: &str, file: &str) -> bool {
    mod_id == settings::MOD_ID && file == format!("{}-client.toml", settings::MOD_ID)
}

fn load_config(config: &ConfigFile) {
    if is_our_config(&config.mod_id, &config.file) {
        formats::replace(&config.text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_own_client_config_is_accepted() {
        let file = format!("{}-client.toml", settings::MOD_ID);
        assert!(is_our_config(settings::MOD_ID, &file));
        assert!(!is_our_config("other_mod", &file));
        assert!(!is_our_config(settings::MOD_ID, "other-file.toml"));
    }
}
