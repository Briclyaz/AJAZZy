use eframe::egui::{self, Color32, RichText};

use crate::theme::{bold_family, ink, ink_2, mono_bold_family, semibold_family};

pub mod capture;
pub mod he;
pub mod hid_keys;
pub mod keys;
pub mod lighting;
pub mod perkey;
pub mod profiles;
pub mod settings;

/// Semibold UI text (`Inter SemiBold` when registered by `theme`).
pub fn text_semibold(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).family(semibold_family()).size(size)
}

/// Bold UI text (`Inter Bold` when registered by `theme`).
pub fn text_bold(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).family(bold_family()).size(size)
}

/// Crisp monospace readout text.
pub fn text_mono(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).monospace().size(size)
}

/// Bold monospace readout text (`JetBrains Mono` when registered by `theme`).
pub fn text_mono_bold(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).family(mono_bold_family()).size(size)
}

/// Primary card title (`15.5pt` semibold).
pub fn card_heading(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.label(text_semibold(text, 15.5).color(ink()))
}

/// Sub-section heading inside a card (`14.5pt` semibold).
pub fn section_heading(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.label(text_semibold(text, 14.5).color(ink()))
}

/// Secondary micro-heading / form field label (`12.5pt` semibold `ink_2()`).
pub fn field_label(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.label(text_semibold(text, 12.5).color(ink_2()))
}

/// Wrapped secondary description / helper note (`12.5pt` `ink_2()`).
pub fn muted_note(ui: &mut egui::Ui, text: &str) -> egui::Response {
    muted_note_color(ui, text, ink_2())
}

/// Wrapped helper note with explicit color (`12.5pt`).
pub fn muted_note_color(ui: &mut egui::Ui, text: &str, color: Color32) -> egui::Response {
    ui.add(egui::Label::new(RichText::new(text).size(12.5).color(color)).wrap())
}
