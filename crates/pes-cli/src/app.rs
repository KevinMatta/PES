use anyhow::Result;
use pes_assets::Bundle;
use pes_plugin::Plugins;
use pes_standards::Registry;

/// Everything loaded once per invocation.
pub struct App {
    pub bundle: Bundle,
    pub registry: Registry,
    pub plugins: Plugins,
}

impl App {
    pub fn load() -> Result<Self> {
        let bundle = Bundle::load_with_packs()?;
        let registry = Registry::from_bundle(&bundle)?;
        let plugins = Plugins::load_all(&bundle)?;
        Ok(App { bundle, registry, plugins })
    }

    pub fn env(&self) -> pes_runner::Env<'_> {
        pes_runner::Env { bundle: &self.bundle, registry: &self.registry, plugins: &self.plugins }
    }
}
