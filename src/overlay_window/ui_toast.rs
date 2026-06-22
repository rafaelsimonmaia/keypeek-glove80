use super::OverlayApp;
use eframe::egui;

impl OverlayApp {
    pub(super) fn show_toast(&mut self, message: String, duration: std::time::Duration) {
        self.ui.toast = Some(super::state::Toast {
            message,
            until: std::time::Instant::now() + duration,
        });
        self.ui_wake.request_repaint();
    }

    pub(super) fn draw_toast(&mut self, ctx: &egui::Context) {
        let Some(toast) = self.ui.toast.as_ref() else {
            return;
        };

        if std::time::Instant::now() >= toast.until {
            self.ui.toast = None;
            return;
        }

        let message = toast.message.clone();
        let remaining = toast.until.saturating_duration_since(std::time::Instant::now());
        ctx.request_repaint_after(remaining.min(std::time::Duration::from_millis(250)));

        egui::Area::new(egui::Id::new("keypeek_toast"))
            .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-16.0, 16.0))
            .interactable(false)
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style())
                    .fill(egui::Color32::from_black_alpha(210))
                    .inner_margin(egui::Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new(message).color(egui::Color32::WHITE));
                    });
            });
    }
}
