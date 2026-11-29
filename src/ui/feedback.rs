//! Persistent, actionable Android error UI. Technical details stay in the log.

use egui::{RichText, Ui};

use super::{Action, App, LibTab, Page, widgets};
use crate::theme::{self, icon};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Kind {
    Connection,
    Account,
    Storage,
    Downloads,
    Other,
}

#[derive(Clone, Copy)]
pub(super) struct Problem {
    pub kind: Kind,
    pub title: &'static str,
    pub message: &'static str,
    pub playback: bool,
}

/// Some older backends stringify errors before sending them. This also catches
/// connection failures when Android still reports a validated network (DNS/VPN).
pub(super) fn connection_error(message: &str) -> bool {
    let text = message.to_ascii_lowercase();
    [
        "error sending request", "error trying to connect", "dns error",
        "failed to lookup address", "network is unreachable", "network unreachable",
        "client error (connect)", "tcp connect", "connection reset",
        "connection refused", "connection closed", "connection aborted",
        "timed out", "timeout", "lost the connection", "download stopped early",
        "isn't downloaded", "not downloaded",
    ].iter().any(|part| text.contains(part))
}

impl Problem {
    pub fn from_error(message: &str, online: bool) -> Self {
        let text = message.to_ascii_lowercase();
        let (kind, title, detail) = if ["no space left", "disk full", "storage full", "permission denied", "read-only file"]
            .iter().any(|part| text.contains(part))
        {
            (Kind::Storage, "Couldn't save the file", "Check that your phone has free storage and try again. Already downloaded music is still available.")
        } else if text.contains("premium") {
            (Kind::Account, "This song needs Premium", "Choose another song, or sign in with a YouTube Music Premium account.")
        } else if text.contains("sign-in expired") || text.contains("sign in") || text.contains("sign-in") || text.contains("age-restricted") {
            (Kind::Account, "Check your account", "This action needs a valid sign-in or access to this song. Check your account in Settings.")
        } else if text.contains("decode:") || text.contains("audio device") {
            (Kind::Other, "Couldn't play this song", "Try another song or restart playback. If this is a saved song, you may need to download it again.")
        } else if !online || connection_error(message) {
            (Kind::Connection, if online { "Can't connect right now" } else { "You're offline" },
                "Your downloaded songs and saved lyrics still work. Open Downloads, or retry when your connection is back.")
        } else {
            (Kind::Other, "Couldn't complete that action", "Try again in a moment. Your downloaded music is still available.")
        };
        Self { kind, title, message: detail, playback: false }
    }
}

impl App {
    pub(super) fn show_error(&mut self, message: impl Into<String>) {
        let message = message.into();
        log::warn!("app: {message}");
        if cfg!(target_os = "android") {
            self.problem = Some(Problem::from_error(&message, crate::network::online()));
            // Do not leave a technical toast visible underneath the new banner.
            self.toast = None;
        } else {
            self.toast(message);
        }
    }
}

pub(super) fn banner(app: &mut App, ui: &mut Ui) {
    let Some(problem) = app.problem else { return };
    let mut retry = false;
    let mut downloads = false;
    let mut dismiss = false;
    egui::Frame::new().fill(theme::panel(0.85)).corner_radius(12.0).inner_margin(12.0).show(ui, |ui| {
        ui.set_max_width(ui.available_width());
        ui.label(RichText::new(problem.title).font(theme::semibold(15.0)).color(theme::text()));
        ui.add_space(4.0);
        ui.label(RichText::new(problem.message).color(theme::text_dim()));
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            if problem.kind == Kind::Connection {
                downloads = widgets::pill(ui, "Downloads", Some(icon::DOWNLOAD), false).clicked();
            }
            if problem.kind == Kind::Downloads {
                downloads = widgets::pill(ui, "Downloads", Some(icon::DOWNLOAD), false).clicked();
            }
            if problem.kind == Kind::Account && widgets::pill(ui, "Settings", Some(icon::SETTINGS), false).clicked() {
                dismiss = true;
                app.np_open = false;
                app.actions.push(Action::Go(Page::Settings));
            }
            if crate::network::online() && matches!(problem.kind, Kind::Connection | Kind::Other) {
                retry = widgets::pill(ui, "Try again", None, false).clicked();
            }
            dismiss |= widgets::pill(ui, "Dismiss", None, false).clicked();
        });
    });
    ui.add_space(10.0);
    if dismiss || downloads || retry {
        app.problem = None;
    }
    if downloads {
        app.np_open = false;
        app.actions.push(Action::Go(Page::Library(LibTab::Downloads)));
    } else if retry {
        if problem.playback {
            app.play_current();
        } else {
            app.refresh();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stringified_requests_get_connection_ui_even_if_os_says_online() {
        let p = Problem::from_error("Loading home failed: error sending request for url (https://music.youtube.com/youtubei/v1/browse)", true);
        assert_eq!(p.kind, Kind::Connection);
        assert!(!p.message.contains("https://"));
        assert!(!p.message.contains("error sending request"));
        assert_eq!(p.title, "Can't connect right now");
    }

    #[test]
    fn offline_does_not_hide_storage_or_account_failures() {
        assert_eq!(Problem::from_error("No space left on device", false).kind, Kind::Storage);
        assert_eq!(Problem::from_error("Your sign-in expired", false).kind, Kind::Account);
        assert_eq!(Problem::from_error("This song needs Premium", false).kind, Kind::Account);
        assert_eq!(Problem::from_error("decode: invalid audio data", false).kind, Kind::Other);
        assert_eq!(Problem::from_error("network unavailable", false).kind, Kind::Connection);
    }

    #[test]
    fn recovery_and_audio_connection_errors_are_recognized() {
        assert!(connection_error("Lost the connection while playing"));
        assert!(connection_error("stream: connection reset by peer"));
        assert!(!connection_error("Downloaded song"));
        assert!(!connection_error("Disk full"));
    }
}
