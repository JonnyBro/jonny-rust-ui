//! Shared look for a family of gpui apps. Start with `theme::install`.

rust_i18n::i18n!("locales", fallback = "en");

pub mod appearance;
pub mod badge;
pub mod page;
pub mod settings;
pub mod shell;
pub mod table;
pub mod theme;
