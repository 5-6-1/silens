//! The configuration popup's parameter rows: tick switches and value steppers.

use super::Glyph;
use crate::*;

impl App {
    /// Draw the active configuration's non-typography parameters.
    ///
    /// Every row looks the same: label, a − value + stepper, nothing else. A slider at this
    /// width drew as a bare slot with the number parked far away. A switch on/off parameter is
    /// a tick row, the same one the 视图 menu uses: an `egui::Checkbox` was invisible in this
    /// theme because its inactive box painted with transparent fill and stroke.
    pub(super) fn parameter_rows(
        &mut self, ui: &mut egui::Ui, parameters: Vec<crate::configure::Parameter>,
    ) {
        let (flags, knobs): (Vec<_>, Vec<_>) =
            parameters.into_iter().partition(|parameter| parameter.is_switch());
        for parameter in flags {
            let on = self
                .active_value(parameter.key)
                .unwrap_or_else(|| parameter.number_default().unwrap_or(0.0))
                >= 0.5;
            // A large file is guarded read-only until its whole text arrives: say so in the
            // row, with the load's progress, instead of a plain tick.
            let guarded = parameter.key == configure::READONLY_PARAMETER.key
                && self
                    .state
                    .get(self.active)
                    .is_some_and(|state| state.file.forced_read_only == ForcedReadOnly::Large);
            let label = if guarded {
                let forced = i18n::t("readonly-forced");
                match self.active_load() {
                    Some((fraction, _)) => {
                        format!("{forced} · {:.0}%", f64::from(fraction) * 100.0)
                    }
                    None => forced,
                }
            } else {
                i18n::t(parameter.label)
            };
            if Self::menu_row_icon(ui, on.then_some(Glyph::Check), &label, "") {
                let value = if on { 0.0 } else { 1.0 };
                self.set_parameter(parameter.key, value);
                self.persist();
                self.refresh_instance();
            }
        }
        if knobs.is_empty() {
            return;
        }
        egui::Grid::new("config-parameters").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
            for parameter in knobs {
                let mut value = self
                    .active_value(parameter.key)
                    .unwrap_or_else(|| parameter.number_default().unwrap_or(0.0));
                ui.label(egui::RichText::new(i18n::t(parameter.label)).size(12.0));
                let changed = Self::stepper(
                    ui,
                    &mut value,
                    parameter.min,
                    parameter.max,
                    parameter.step(),
                    parameter.decimals(),
                );
                ui.end_row();
                if changed {
                    self.set_parameter(parameter.key, value);
                    self.persist();
                    self.refresh_instance();
                }
            }
        });
    }
}
