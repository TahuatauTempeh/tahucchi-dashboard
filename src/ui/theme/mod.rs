// theme module exports

// split palette definition and preset list submodules
pub mod palette;
pub mod presets;

// re-export theme types and helpers cleanly
pub use palette::ThemePalette;
pub use presets::{themeByName, theme_presets};
