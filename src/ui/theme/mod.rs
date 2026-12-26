// theme module exports

// split palette definition and preset list submodules
pub mod palette;
pub mod presets;

// re-export theme types and helpers cleanly
pub use palette::ThemePalette;
#[allow(unused_imports)]
pub use presets::{themeByName, theme_presets};

// temporary compatibility alias while views are migrated in phase 5
#[allow(unused_imports)]
pub use presets::themeByName as by_name;
pub use presets::theme_presets as THEMES;
