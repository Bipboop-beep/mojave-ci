//! Keep the latest answer per folder and choose the stricter answer, preferring saved ties.

use super::Consent;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// The answers given in this launcher since it started, by MCI's own folder, saved or not.
static SESSION: Mutex<Vec<(PathBuf, Consent)>> = Mutex::new(Vec::new());

/// `answer` is this launcher's answer for MCI's own folder `own` from now on, whether or not
/// it can be kept.
pub fn set_session(own: &Path, answer: Consent) {
    if let Ok(mut all) = SESSION.lock() {
        all.retain(|(o, _)| o != own);
        all.push((own.to_path_buf(), answer));
    }
}

/// The answer given in this launcher for MCI's own folder `own` since it started, if any.
pub fn session(own: &Path) -> Option<Consent> {
    let all = SESSION.lock().ok()?;
    all.iter().find(|(o, _)| o == own).map(|&(_, a)| a)
}

/// The answer in force: the saved one, or the stricter of it and this launcher's answer
/// (`session`), so an answer that could not be saved never sends more than the saved one, and a
/// stricter one holds until MCI closes.
pub fn in_force(saved: Consent, session: Option<Consent>) -> Consent {
    let rank = |c: Consent| match c {
        Consent::Send => 2,
        Consent::Ask => 1,
        Consent::Never | Consent::Unanswered => 0,
    };
    match session {
        Some(s) if rank(s) < rank(saved) => s,
        _ => saved,
    }
}

#[cfg(test)]
mod tests {
    use super::{in_force, session, set_session, Consent};

    #[test]
    fn the_latest_answer_is_per_folder_and_saved_answers_win_ties() {
        let root = std::env::temp_dir().join(format!("mci-session-ties-{}", std::process::id()));
        let first = root.join("first");
        let second = root.join("second");
        set_session(&first, Consent::Ask);
        set_session(&second, Consent::Send);
        set_session(&first, Consent::Never);
        assert_eq!(session(&first), Some(Consent::Never));
        assert_eq!(session(&second), Some(Consent::Send));
        assert_eq!(
            in_force(Consent::Unanswered, Some(Consent::Never)),
            Consent::Unanswered
        );
        assert_eq!(
            in_force(Consent::Never, Some(Consent::Unanswered)),
            Consent::Never
        );
    }
}
