use std::sync::OnceLock;

use eframe::egui::{self, Color32, FontFamily, RichText};

use crate::theme::{INK, INK_2};

pub mod capture;
pub mod he;
pub mod hid_keys;
pub mod keys;
pub mod lighting;
pub mod perkey;
pub mod profiles;
pub mod settings;

fn cached_family(slot: &OnceLock<FontFamily>, name: &'static str) -> FontFamily {
    slot.get_or_init(|| FontFamily::Name(name.into())).clone()
}

/// Semibold UI text (`Segoe UI Semibold` when registered by `theme`).
pub fn text_semibold(text: impl Into<String>, size: f32) -> RichText {
    static FAM: OnceLock<FontFamily> = OnceLock::new();
    RichText::new(text).family(cached_family(&FAM, "semibold")).size(size)
}

/// Bold UI text (`Segoe UI Bold` when registered by `theme`).
pub fn text_bold(text: impl Into<String>, size: f32) -> RichText {
    static FAM: OnceLock<FontFamily> = OnceLock::new();
    RichText::new(text).family(cached_family(&FAM, "bold")).size(size)
}

/// Crisp monospace readout text.
pub fn text_mono(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).monospace().size(size)
}

/// Bold monospace readout text (`Consolas Bold` when registered by `theme`).
pub fn text_mono_bold(text: impl Into<String>, size: f32) -> RichText {
    static FAM: OnceLock<FontFamily> = OnceLock::new();
    RichText::new(text).family(cached_family(&FAM, "mono_bold")).size(size)
}

/// Primary card title (`15.5pt` semibold).
pub fn card_heading(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.label(text_semibold(text, 15.5).color(INK))
}

/// Sub-section heading inside a card (`14.5pt` semibold).
pub fn section_heading(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.label(text_semibold(text, 14.5).color(INK))
}

/// Secondary micro-heading / form field label (`12.5pt` semibold `INK_2`).
pub fn field_label(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.label(text_semibold(text, 12.5).color(INK_2))
}

/// Wrapped secondary description / helper note (`12.5pt` `INK_2`).
pub fn muted_note(ui: &mut egui::Ui, text: &str) -> egui::Response {
    muted_note_color(ui, text, INK_2)
}

/// Wrapped helper note with explicit color (`12.5pt`).
pub fn muted_note_color(ui: &mut egui::Ui, text: &str, color: Color32) -> egui::Response {
    ui.add(egui::Label::new(RichText::new(text).size(12.5).color(color)).wrap())
}
