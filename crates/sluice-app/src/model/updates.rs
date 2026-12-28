//! The search for a newer version and its download. The window shows what comes of it, and
//! the settings show it too.

use std::{fs, mem::Discriminant, path::PathBuf, sync::Arc, time::Duration};

use gpui_kit::{AppContext as _, AsyncApp, Context, Entity, EventEmitter, WeakEntity};
use sluice_core::{Release, Version, is_offered};
use sluice_remote::{Progress, UpdateError, load_installer};

use super::Catalog;
use crate::{services::UpdateServices, strings};

/// How often the progress of a download is drawn.
const DRAW_EVERY: Duration = Duration::from_millis(100);

/// Who wants to know about newer versions, which decides what is said about the answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Asked {
    /// Sluice at its start. It only speaks up about a version the user has not skipped.
    AtStart,
    /// The menu or the search, which show the answer in a dialog.
    FromMenu,
    /// The settings, which show it in place.
    FromSettings,
}

/// Why a newer version could not be loaded, as far as the user can tell them apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LoadProblem {
    Unreachable,
    NotVerified,
    NotSaved,
}

impl LoadProblem {
    fn of(error: &UpdateError) -> Self {
        match error {
            UpdateError::Signature | UpdateError::NotListed | UpdateError::Checksum => {
                Self::NotVerified
            }
            UpdateError::File(_) => Self::NotSaved,
            _ => Self::Unreachable,
        }
    }

    /// What the user is told.
    pub(crate) fn text(self) -> strings::Text {
        match self {
            Self::Unreachable => strings::LOAD_UNREACHABLE,
            Self::NotVerified => strings::LOAD_NOT_VERIFIED,
            Self::NotSaved => strings::LOAD_NOT_SAVED,
        }
    }
}

/// How far the updating has come.
pub(crate) enum Step {
    Idle,
    Checking,
    /// A search by hand found nothing newer.
    Current,
    CheckFailed,
    Found(Release),
    Loading(Release, Arc<Progress>),
    LoadFailed(Release, LoadProblem),
    /// The installer is verified and Sluice closes for it.
    Ready(Release, PathBuf),
}

/// The installer is verified; Sluice has to close so that it can run.
pub(crate) struct ReadyToInstall(pub(crate) PathBuf);

/// The updating of this Sluice.
pub(crate) struct Updates {
    services: UpdateServices,
    catalog: Entity<Catalog>,
    /// Where installers are loaded to.
    folder: PathBuf,
    step: Step,
    asked: Asked,
    /// Whether a dialog should show the step, once nothing else is in the way.
    wanted: bool,
    /// Counts searches and downloads, so that one that was given up no longer reports.
    round: u64,
}

impl EventEmitter<ReadyToInstall> for Updates {}

impl Updates {
    pub(crate) fn new(
        services: UpdateServices,
        catalog: Entity<Catalog>,
        data: &std::path::Path,
        cx: &mut Context<Self>,
    ) -> Self {
        let folder = data.join("updates");
        Self::clear_leftovers(folder.clone(), cx);
        Self {
            services,
            catalog,
            folder,
            step: Step::Idle,
            asked: Asked::AtStart,
            wanted: false,
            round: 0,
        }
    }

    /// Removes the installers of earlier times, such as the one that set up this Sluice.
    fn clear_leftovers(folder: PathBuf, cx: &mut Context<Self>) {
        cx.background_executor()
            .spawn(async move {
                if let Err(error) = fs::remove_dir_all(folder)
                    && error.kind() != std::io::ErrorKind::NotFound
                {
                    tracing::warn!(%error, "an old download stays");
                }
            })
            .detach();
    }

    pub(crate) fn step(&self) -> &Step {
        &self.step
    }

    /// The kind of the step, to notice that the dialog has turned into another.
    pub(crate) fn step_kind(&self) -> Discriminant<Step> {
        std::mem::discriminant(&self.step)
    }

    pub(crate) fn wanted(&self) -> bool {
        self.wanted
    }

    /// Whether Setup can replace this Sluice.
    pub(crate) fn installed(&self) -> bool {
        self.services.installer.is_installed()
    }

    /// Searches at the start, unless the settings say not to.
    pub(crate) fn check_at_start(&mut self, cx: &mut Context<Self>) {
        if !self.catalog.read(cx).settings().no_update_check {
            self.check(Asked::AtStart, cx);
        }
    }

    /// Searches for a newer version. One that is being loaded is shown instead.
    pub(crate) fn check(&mut self, asked: Asked, cx: &mut Context<Self>) {
        let by_menu = asked == Asked::FromMenu;
        match self.step {
            Step::Loading(..) | Step::Ready(..) => self.wanted |= by_menu,
            Step::Checking => {
                // The answer is for whoever asked last by hand.
                if asked != Asked::AtStart {
                    self.asked = asked;
                    self.wanted = by_menu;
                }
            }
            _ => {
                self.asked = asked;
                self.wanted = by_menu;
                self.step = Step::Checking;
                self.search(cx);
            }
        }
        cx.notify();
    }

    fn search(&mut self, cx: &mut Context<Self>) {
        self.round += 1;
        let round = self.round;
        let latest = self.services.releases.latest();
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let answer = latest.await;
            this.update(cx, |this, cx| {
                if this.round == round {
                    this.answered(answer, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    fn answered(&mut self, answer: Result<Release, UpdateError>, cx: &mut Context<Self>) {
        let by_hand = self.asked != Asked::AtStart;
        match answer {
            Ok(release) if self.offers(&release, by_hand, cx) => {
                self.wanted = self.asked != Asked::FromSettings;
                self.step = Step::Found(release);
            }
            Ok(_) if by_hand => self.step = Step::Current,
            Ok(_) => self.step = Step::Idle,
            Err(error) => {
                tracing::warn!(%error, "the search for a newer version failed");
                self.step = if by_hand {
                    Step::CheckFailed
                } else {
                    Step::Idle
                };
            }
        }
        cx.notify();
    }

    fn offers(&self, release: &Release, by_hand: bool, cx: &Context<Self>) -> bool {
        let Some(current) = Version::parse(env!("CARGO_PKG_VERSION")) else {
            return false;
        };
        let skipped = self.catalog.read(cx).settings().skipped_update.as_deref();
        is_offered(release.version, current, skipped, by_hand)
    }

    /// Brings up the dialog about what was found.
    pub(crate) fn show(&mut self, cx: &mut Context<Self>) {
        self.wanted = true;
        cx.notify();
    }

    /// Puts the dialog away. What was found stays, so that the settings can show it.
    pub(crate) fn dismiss(&mut self, cx: &mut Context<Self>) {
        self.wanted = false;
        match std::mem::replace(&mut self.step, Step::Idle) {
            Step::Checking => self.round += 1,
            Step::LoadFailed(release, _) => self.step = Step::Found(release),
            other => self.step = other,
        }
        cx.notify();
    }

    /// Never offers this version again on its own.
    pub(crate) fn skip(&mut self, cx: &mut Context<Self>) {
        if let Step::Found(release) = &self.step {
            let version = release.version.to_string();
            self.catalog.update(cx, |catalog, cx| {
                catalog.change_settings(
                    |settings| settings.skipped_update = Some(version.clone()),
                    cx,
                );
            });
        }
        self.step = Step::Idle;
        self.wanted = false;
        cx.notify();
    }

    /// Loads and checks the version that was found, or opens its page if this Sluice cannot
    /// replace itself.
    pub(crate) fn install(&mut self, cx: &mut Context<Self>) {
        let release = match &self.step {
            Step::Found(release) | Step::LoadFailed(release, _) => release.clone(),
            _ => return,
        };
        if !self.installed() {
            cx.open_url(&release.page());
            return self.dismiss(cx);
        }
        self.round += 1;
        let progress = Arc::<Progress>::default();
        self.step = Step::Loading(release.clone(), progress.clone());
        self.wanted = true;
        self.load(release, progress, cx);
        Self::draw_while_loading(self.round, cx);
        cx.notify();
    }

    fn load(&self, release: Release, progress: Arc<Progress>, cx: &mut Context<Self>) {
        let round = self.round;
        // A folder of its own, so that a download that was given up cannot spoil this one.
        let folder = self.folder.join(format!("{}-{round}", std::process::id()));
        let releases = self.services.releases.clone();
        let key = self.services.key.clone();
        let loading = cx.background_spawn(load_installer(
            releases,
            release.clone(),
            folder,
            key,
            progress,
        ));
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let loaded = loading.await;
            this.update(cx, |this, cx| {
                if this.round == round {
                    this.loaded(release, loaded, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    fn loaded(
        &mut self,
        release: Release,
        loaded: Result<PathBuf, UpdateError>,
        cx: &mut Context<Self>,
    ) {
        match loaded {
            Ok(setup) => {
                // Closed first, so that a question of quitting is not behind this dialog.
                self.wanted = false;
                self.step = Step::Ready(release, setup.clone());
                cx.emit(ReadyToInstall(setup));
            }
            Err(error) => {
                tracing::error!(%error, "the newer version was not loaded");
                self.step = Step::LoadFailed(release, LoadProblem::of(&error));
            }
        }
        cx.notify();
    }

    fn draw_while_loading(round: u64, cx: &mut Context<Self>) {
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            loop {
                cx.background_executor().timer(DRAW_EVERY).await;
                let going = this.update(cx, |this, cx| {
                    cx.notify();
                    this.round == round && matches!(this.step, Step::Loading(..))
                });
                if !matches!(going, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
    }

    /// Stops the download. The version stays found.
    pub(crate) fn cancel(&mut self, cx: &mut Context<Self>) {
        if let Step::Loading(release, progress) = &self.step {
            progress.cancel();
            self.step = Step::Found(release.clone());
            self.round += 1;
            self.wanted = false;
            cx.notify();
        }
    }

    /// The user would rather keep Sluice open than update it now.
    pub(crate) fn drop_ready(&mut self, cx: &mut Context<Self>) {
        if let Step::Ready(release, setup) = &self.step {
            if let Err(error) = fs::remove_file(setup) {
                tracing::warn!(%error, "the download stays");
            }
            self.step = Step::Found(release.clone());
            cx.notify();
        }
    }

    /// Hands the verified installer over, to be started once Sluice has ended.
    pub(crate) fn hand_over(&self, setup: PathBuf) {
        self.services.start_at_the_end(setup);
    }
}
