//! Choose the consent screen, initial highlight and return path from the previous answer.

use super::{Consent, Kind, Screen, BACK, CRASH_ROW};

/// The crash reports screens' entries. The first screen says what a report holds (Choose, the
/// example, and Not now from the start screen or Back from Settings); the second asks (the
/// three answers, Back). Two screens, so that in the launcher's own plain look every line and
/// every choice shows at once.
pub const CHOOSE_REPORTS: &str = "Choose what happens to them";
pub const SHOW_REPORT: &str = "Show me what a report contains";
pub const NOT_NOW: &str = "Not now";
pub const SEND_REPORTS: &str = "Send them automatically";
pub const ASK_REPORTS: &str = "Ask me each time";
pub const NEVER_REPORTS: &str = "Never send them";

/// The first crash reports screen's entries (`from_settings`: Back instead of Not now).
pub fn about_entries(from_settings: bool) -> Vec<String> {
    let last = if from_settings { BACK } else { NOT_NOW };
    [CHOOSE_REPORTS, SHOW_REPORT, last]
        .map(String::from)
        .to_vec()
}

/// The question's entries.
pub fn question_entries() -> Vec<String> {
    [SEND_REPORTS, ASK_REPORTS, NEVER_REPORTS, BACK]
        .map(String::from)
        .to_vec()
}

/// The first crash reports screen's text: what a report holds and what is taken out of it; at the
/// first start (`in_force`: none) that nothing is sent before an answer and what Not now does,
/// from Settings the answer in force.
pub fn about_text(in_force: Option<Consent>) -> Vec<String> {
    let mut text: Vec<String> = vec![
        "When the game stops or crashes, MCI writes a report: your system and card, settings, mods, where the game stopped, its log's end, and an F12 report's note and place from that run.".into(),
        "Your user name and folders are taken out; no saves or pictures.".into(),
    ];
    text.push(match in_force {
        None => "Nothing is sent until you choose. Not now asks at the next start.".into(),
        Some(answer) => format!("Now: {}.", answer.label()),
    });
    text
}

/// The question: where reports go, that a report sent includes where the player was in the game
/// and an F12 report's note, that nothing is sent before an answer, and, where this copy of
/// MCI cannot send (`can_send`), that it cannot.
pub fn question_text(can_send: bool) -> Vec<String> {
    let mut text = vec![
        "Send crash reports to Sentry (sentry.io), the crash-report service MCI's developers use? The report includes where you were and your F12 note. Settings can change this.".into(),
        "Nothing is sent until you choose.".into(),
    ];
    if !can_send {
        text.push("This copy cannot send yet.".into());
    }
    text
}

/// The question's screen, opened on "Never send them": quick presses of Enter through the
/// screens never choose sending.
pub fn question_screen(can_send: bool) -> Screen {
    let entries = question_entries();
    let highlighted = entries.iter().position(|e| e == NEVER_REPORTS).unwrap_or(0);
    Screen {
        title: format!("-{CRASH_ROW}-"),
        welcome: question_text(can_send),
        entries,
        highlighted,
        ..Default::default()
    }
}

/// Where the crash reports screens stand in the window: shown at this start yet, and opened from
/// Settings (Back returns there, and an answer there is written at once).
#[derive(Debug, Default)]
pub struct ConsentFlow {
    asked: bool,
    from_settings: bool,
}

impl ConsentFlow {
    /// What the start screen shows ([`start_kind`]); the screens count as shown at this start
    /// when they open there.
    pub fn at_start(&mut self, refused: bool, answer: Consent) -> Kind {
        let kind = start_kind(refused, answer, self.asked);
        if kind == Kind::Consent {
            self.asked = true;
            self.from_settings = false;
        }
        kind
    }

    /// The screens opened from Settings' row.
    pub fn open_in_settings(&mut self) {
        self.from_settings = true;
    }

    /// Whether the screens were opened from Settings.
    pub fn in_settings(&self) -> bool {
        self.from_settings
    }

    /// Whether an answer given now is written at once ([`keeps_at_once`]).
    pub fn answer_now(&self) -> bool {
        keeps_at_once(self.from_settings)
    }

    /// The screens left: whether to Settings (else the start screen).
    pub fn close(&mut self) -> bool {
        std::mem::take(&mut self.from_settings)
    }
}

/// Whether the crash reports screens open at the start screen: not answered yet, and not asked
/// already since the launcher started ("Not now" asks again at the next start).
pub fn asks_consent(answer: Consent, asked: bool) -> bool {
    answer == Consent::Unanswered && !asked
}

/// What the start screen shows: the refusal where MCI may not write in its own folder, else
/// the crash reports screens while unanswered and not yet asked in this start, else itself.
pub fn start_kind(refused: bool, answer: Consent, asked: bool) -> Kind {
    if refused {
        Kind::Refused
    } else if asks_consent(answer, asked) {
        Kind::Consent
    } else {
        Kind::Start
    }
}

/// Whether an answer is written into the launcher's own file at once: on Windows the first
/// start's answer waits for Play's first-write checks (the package gets nothing before, as the
/// intro's note waits); an answer from Settings is written at once, as Settings' other rows are.
pub fn keeps_at_once(from_settings: bool) -> bool {
    from_settings || cfg!(not(windows))
}

#[cfg(test)]
mod tests {
    use super::{question_screen, Consent, ConsentFlow, Kind};

    /// The window's state for the screens: at the start screen they open once a start and are
    /// not from Settings; from Settings an answer is written at once and Back returns there;
    /// leaving clears it.
    #[test]
    fn the_crash_reports_flow_opens_once_and_knows_where_from() {
        let mut flow = ConsentFlow::default();
        assert_eq!(flow.at_start(false, Consent::Unanswered), Kind::Consent);
        assert!(!flow.in_settings());
        assert_eq!(flow.answer_now(), cfg!(not(windows)));
        assert!(!flow.close());
        // Not twice in one start.
        assert_eq!(flow.at_start(false, Consent::Unanswered), Kind::Start);
        assert_eq!(flow.at_start(true, Consent::Unanswered), Kind::Refused);
        // From Settings.
        flow.open_in_settings();
        assert!(flow.in_settings());
        assert!(
            flow.answer_now(),
            "an answer from Settings is written at once"
        );
        assert!(flow.close(), "back to Settings");
        assert!(!flow.in_settings());
        assert!(!flow.close());
        // A new start, answered: the start screen.
        let mut fresh = ConsentFlow::default();
        assert_eq!(fresh.at_start(false, Consent::Never), Kind::Start);
        assert_eq!(fresh.at_start(false, Consent::Unanswered), Kind::Consent);
    }

    #[test]
    fn refusal_leaves_the_question_pending_and_never_is_highlighted() {
        let mut flow = ConsentFlow::default();
        assert_eq!(flow.at_start(true, Consent::Unanswered), Kind::Refused);
        assert_eq!(flow.at_start(false, Consent::Unanswered), Kind::Consent);
        assert_eq!(flow.at_start(false, Consent::Unanswered), Kind::Start);
        for available in [true, false] {
            let question = question_screen(available);
            assert_eq!(
                question.entries,
                [
                    "Send them automatically",
                    "Ask me each time",
                    "Never send them",
                    "Back"
                ]
            );
            assert_eq!(question.highlighted, 2);
        }
    }
}
