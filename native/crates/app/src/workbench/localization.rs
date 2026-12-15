//! Display language: Lite RSCode's UI is English only, so Configure Display Language explains that instead of
//! offering language packs. Clear Display Language Preference still removes a stale argv.json `locale`.

use std::path::PathBuf;

use exthost::language_packs;
use gpui::{Context, PromptLevel, Window};

use super::Workbench;
use crate::commands::Outcome;
use crate::dialog;
use crate::nls::localize_key;
use crate::notifications::{Notification, Severity};

impl Workbench {
    pub(super) fn register_localization_commands(&mut self) {
        self.commands.register("workbench.action.configureLocale", |workbench, _, _, _| {
            workbench.notify(Notification::new(Severity::Info, "Lite RSCode's user interface is English only."));
            Outcome::done()
        });
        self.commands.register("workbench.action.clearLocalePreference", |workbench, _, window, cx| {
            if let Err(error) = workbench.write_locale(None) {
                return Outcome::error(error.to_string());
            }
            if language_packs::nls().language != "en" {
                workbench.confirm_restart("English", window, cx);
            }
            Outcome::done()
        });
    }

    fn user_data(&self) -> PathBuf {
        self.settings.lock().unwrap().user_home().parent().expect("the user home is <user data>/User").to_path_buf()
    }

    /// `LanguagePacksCache.update` after an install or uninstall changed the installed extensions.
    pub(super) fn sync_language_packs(&self) {
        let user_data = self.user_data();
        let packs = language_packs::language_packs_from(&self.extensions_viewlet.installed);
        if packs != language_packs::read_language_packs(&user_data)
            && let Err(error) = language_packs::update_language_packs(&user_data, &self.extensions_viewlet.installed)
        {
            eprintln!("[localization] writing languagepacks.json: {error:#}");
        }
    }

    /// `clearLocalePreference`: the dialog restarts into English; argv.json already lost its `locale`.
    fn confirm_restart(&mut self, language: &str, window: &mut Window, cx: &mut Context<Self>) {
        let answer = self.restart_dialog(language, window, cx);
        cx.spawn_in(window, async move |workbench, cx| {
            if answer.await.map(|(index, _)| index) == Ok(0) {
                let _ = workbench.update(cx, |_, cx| relaunch(cx));
            }
        })
        .detach();
    }

    /// `showRestartDialog`.
    fn restart_dialog(&self, language: &str, window: &mut Window, cx: &mut Context<Self>) -> futures::channel::oneshot::Receiver<(usize, bool)> {
        let (message, detail) = restart_dialog_text(language);
        let restart = localize_key(Some("vs/workbench/services/localization/electron-browser/localeService#restart"), "&&Restart");
        let cancel = localize_key(Some("vs/platform/dialogs/common/dialogs#cancelButton"), "Cancel");
        dialog::show_message_box(window, crate::dialog::InTests::Confirm, PromptLevel::Info, &message, Some(&detail), &[&restart, &cancel], None, cx)
    }

    /// `writeLocaleValue` into argv.json.
    fn write_locale(&self, locale: Option<&str>) -> std::io::Result<()> {
        let home = crate::home_dir().unwrap_or_default();
        let argv_file = crate::output::log_levels::argv_file(&home);
        let configuration = self.settings.lock().unwrap().configuration.clone();
        crate::nls::write_argv_locale(&argv_file, locale, |content| config::service::formatting_options(content, &configuration, &argv_file))
    }
}

fn restart_dialog_text(language: &str) -> (String, String) {
    let product = crate::product::name_long();
    let message = localize_key(Some("vs/workbench/services/localization/electron-browser/localeService#restartDisplayLanguageMessage1"), "Restart {0} to switch to {1}?")
        .replace("{0}", product).replace("{1}", language);
    let detail = localize_key(Some("vs/workbench/services/localization/electron-browser/localeService#restartDisplayLanguageDetail1"), "To change the display language to {0}, {1} needs to restart.")
        .replace("{1}", product).replace("{0}", language);
    (message, detail)
}

/// `hostService.restart`: the same binary, arguments and working folder start once this process has exited.
// Not gpui's `App::restart`: it relaunches with `open`, which loses the working folder of an unbundled binary.
#[cfg(unix)]
fn relaunch(cx: &mut Context<Workbench>) {
    use std::os::unix::process::CommandExt as _;
    let script = r#"while kill -0 "$0" 2>/dev/null; do sleep 0.1; done; cd "$1"; shift; exec "$@""#;
    let exe = std::env::current_exe().expect("the running binary");
    let cwd = std::env::current_dir().expect("the working folder");
    let spawned = std::process::Command::new("/bin/sh")
        .arg("-c")
        .arg(script)
        .arg(std::process::id().to_string())
        .arg(cwd)
        .arg(exe)
        .args(std::env::args_os().skip(1))
        .process_group(0)
        .spawn();
    match spawned {
        Ok(_) => cx.quit(),
        Err(error) => eprintln!("[localization] restarting: {error}"),
    }
}

// shortcut: the new process starts before this one exits; wait for it once single instance runs on Windows (port/ledger.md M24 row app/src/launch.rs:5).
#[cfg(windows)]
fn relaunch(cx: &mut Context<Workbench>) {
    let exe = std::env::current_exe().expect("the running binary");
    match std::process::Command::new(exe).args(std::env::args_os().skip(1)).spawn() {
        Ok(_) => cx.quit(),
        Err(error) => eprintln!("[localization] restarting: {error}"),
    }
}

#[cfg(test)]
mod tests;
