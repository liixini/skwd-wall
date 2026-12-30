#[cfg(test)]
use std::cell::RefCell;

const REVEAL: &str = "reveal";
const COPY_IMAGE: &str = "copy-image";
const COPY_PATH: &str = "copy-path";
const COPY_TEXT: &str = "copy-text";
const PASTE_TEXT: &str = "paste-text";
const CHOOSE_FILE: &str = "choose-file";
const CHOOSE_FOLDER: &str = "choose-folder";
const SAVE_FILE: &str = "save-file";
const HELM_IMPORT: &str = "helm-import";
const HELM_EXPORT: &str = "helm-export";
const LENS_REMOVAL: &str = "lens-removal";
const SDDM_CHOICES: &str = "sddm-choices";
const SDDM_SETUP: &str = "sddm-setup";
const OPEN_LINK: &str = "open-link";
const TRANSITION_PREVIEW: &str = "transition-preview";
const DAEMON_SPAWN: &str = "daemon-spawn";

pub const INTERCEPTED: &str = "handed off inside a test";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Handoff {
    Reveal,
    CopyImage,
    CopyPath,
    CopyText,
    PasteText,
    ChooseFile,
    ChooseFolder,
    SaveFile,
    HelmImport,
    HelmExport,
    LensRemoval,
    SddmChoices,
    SddmSetup,
    OpenLink,
    TransitionPreview,
    DaemonSpawn,
}

impl Handoff {
    pub const fn key(self) -> &'static str {
        match self {
            Self::Reveal => REVEAL,
            Self::CopyImage => COPY_IMAGE,
            Self::CopyPath => COPY_PATH,
            Self::CopyText => COPY_TEXT,
            Self::PasteText => PASTE_TEXT,
            Self::ChooseFile => CHOOSE_FILE,
            Self::ChooseFolder => CHOOSE_FOLDER,
            Self::SaveFile => SAVE_FILE,
            Self::HelmImport => HELM_IMPORT,
            Self::HelmExport => HELM_EXPORT,
            Self::LensRemoval => LENS_REMOVAL,
            Self::SddmChoices => SDDM_CHOICES,
            Self::SddmSetup => SDDM_SETUP,
            Self::OpenLink => OPEN_LINK,
            Self::TransitionPreview => TRANSITION_PREVIEW,
            Self::DaemonSpawn => DAEMON_SPAWN,
        }
    }
}

#[cfg(test)]
thread_local! {
    static HANDED: RefCell<Vec<Handoff>> = const { RefCell::new(Vec::new()) };
}

#[cfg(not(test))]
pub const fn intercepted(_handoff: Handoff) -> bool {
    false
}

#[cfg(test)]
pub fn intercepted(handoff: Handoff) -> bool {
    HANDED.with_borrow_mut(|handed| handed.push(handoff));
    true
}

#[cfg(test)]
pub fn take() -> Vec<Handoff> {
    HANDED.take()
}
