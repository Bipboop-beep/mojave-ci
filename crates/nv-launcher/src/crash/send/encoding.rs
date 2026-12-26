//! Encode a report and attachment for the supplied destination, identifier and time.

use super::{Dsn, Report};

/// `text` as a JSON string, quotes included.
pub fn json(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn json_list(items: &[String]) -> String {
    let items: Vec<String> = items.iter().map(|i| json(i)).collect();
    format!("[{}]", items.join(","))
}

/// The release the event names: MCI's version (`BUILD.txt`'s first line's last word) and its
/// commit's first 12 digits: `mojave-ci@2026-11-16.1+0123456789ab`.
pub fn release(report: &Report) -> String {
    let field = |k: &str| {
        report
            .build
            .iter()
            .find(|(n, _)| *n == k)
            .map(|(_, v)| v.as_str())
    };
    let version = field("mojave-ci")
        .filter(|l| l.starts_with("mojave-ci "))
        .and_then(|l| l.split_whitespace().last())
        .unwrap_or("source");
    match field("Commit") {
        Some(c) => format!("mojave-ci@{version}+{}", c.get(..12).unwrap_or(c)),
        None => format!("mojave-ci@{version}"),
    }
}

/// The event: the stop as its exception (the service's title for the group), level fatal, the
/// release, tags to sort by, the system as contexts, the settings, mods and an F12 report made
/// in the run (its folder, its place, the player's note when there is one) as extra data, and
/// the fingerprint that groups the same crash. No user, no IP address, no server name.
pub fn event_json(report: &Report, id: &str) -> String {
    let system = |k: &str| {
        report
            .system
            .iter()
            .find(|(n, _)| *n == k)
            .map(|(_, v)| v.as_str())
            .unwrap_or("")
    };
    let kind = report
        .fingerprint
        .first()
        .map(String::as_str)
        .unwrap_or("exit");
    let what = report.ending.plain(report.status);
    let value = report.ending.line().unwrap_or(&what);
    let secs = report
        .when
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let context: Vec<String> = report
        .system
        .iter()
        .map(|(k, v)| format!("{}:{}", json(k), json(v)))
        .collect();
    let mut extra = vec![
        format!("\"what happened\":{}", json(&what)),
        format!("\"settings\":{}", json_list(&report.settings)),
        format!("\"mods\":{}", json_list(&report.mods)),
    ];
    if let Some(f12) = &report.f12 {
        extra.push(format!(
            "\"F12 report\":{}",
            json(&format!("reports/{}", f12.folder))
        ));
        if let Some(place) = &f12.place {
            extra.push(format!("\"F12 place\":{}", json(place)));
        }
        if let Some(note) = &f12.note {
            extra.push(format!("\"F12 note\":{}", json(note)));
        }
    }
    let parts = [
        format!("\"event_id\":{}", json(id)),
        format!("\"timestamp\":{secs}"),
        "\"platform\":\"native\",\"level\":\"fatal\",\"logger\":\"nv-launcher\"".to_string(),
        format!("\"release\":{}", json(&release(report))),
        format!(
            "\"exception\":{{\"values\":[{{\"type\":{},\"value\":{},\"mechanism\":{{\"type\":\"mojave-ci\",\"handled\":false}}}}]}}",
            json(kind),
            json(value)
        ),
        format!(
            "\"tags\":{{\"os\":{},\"renderer\":{},\"kind\":{},\"profile\":{}}}",
            json(system("System")),
            json(system("Renderer")),
            json(kind),
            json(report.profile)
        ),
        format!(
            "\"contexts\":{{\"os\":{{\"type\":\"os\",\"name\":{}}},\"gpu\":{{\"type\":\"gpu\",\"name\":{}}},\"system\":{{{}}}}}",
            json(system("System")),
            json(system("Graphics card")),
            context.join(",")
        ),
        format!("\"extra\":{{{}}}", extra.join(",")),
        format!("\"fingerprint\":{}", json_list(&report.fingerprint)),
    ];
    format!("{{{}}}", parts.join(","))
}

/// The envelope of `report` for `dsn`: its header, the event, and the log as `log.txt` (as kept
/// on this PC, every line whole), each item's length in bytes in its header.
pub fn envelope(report: &Report, dsn: &Dsn, id: &str, sent_at: &str) -> Vec<u8> {
    let event = event_json(report, id);
    let mut log = report.log.join("\n");
    log.push('\n');
    let mut out = format!(
        "{{\"event_id\":{},\"dsn\":{},\"sent_at\":{}}}\n",
        json(id),
        json(&dsn.dsn),
        json(sent_at)
    );
    out.push_str(&format!(
        "{{\"type\":\"event\",\"length\":{},\"content_type\":\"application/json\"}}\n{event}\n",
        event.len()
    ));
    out.push_str(&format!(
        "{{\"type\":\"attachment\",\"length\":{},\"content_type\":\"text/plain\",\"filename\":\"log.txt\"}}\n{log}\n",
        log.len()
    ));
    out.into_bytes()
}

#[cfg(test)]
mod tests {
    use super::{envelope, json, Dsn, Report};

    #[test]
    fn json_strings_are_escaped() {
        assert_eq!(json("a\"b\\c\nd\te\u{1}"), "\"a\\\"b\\\\c\\nd\\te\\u0001\"");
        assert_eq!(json("caf\u{e9}"), "\"caf\u{e9}\"");
    }

    #[test]
    fn the_complete_envelope_counts_utf8_bytes_and_frames_an_empty_log() {
        let report = Report {
            ending: crate::crash::Ending::Exit(3),
            status: Some(3),
            when: std::time::UNIX_EPOCH - std::time::Duration::from_secs(1),
            build: vec![("Commit", "abc".into())],
            profile: "game",
            system: vec![],
            fingerprint: vec![],
            settings: vec![],
            mods: vec![],
            log: vec![],
            f12: Some(crate::crash::F12 {
                folder: "9".into(),
                place: None,
                note: Some("é\r\u{1f}".into()),
            }),
        };
        let dsn = Dsn::parse("https://test@example.org/1").unwrap();
        let expected = concat!(
            r#"{"event_id":"id","dsn":"https://test@example.org/1","sent_at":"now"}"#,
            "\n",
            r#"{"type":"event","length":546,"content_type":"application/json"}"#,
            "\n",
            r#"{"event_id":"id","timestamp":0,"platform":"native","level":"fatal","logger":"nv-launcher","release":"mojave-ci@source+abc","exception":{"values":[{"type":"exit","value":"The game ended with status 3","mechanism":{"type":"mojave-ci","handled":false}}]},"tags":{"os":"","renderer":"","kind":"exit","profile":"game"},"contexts":{"os":{"type":"os","name":""},"gpu":{"type":"gpu","name":""},"system":{}},"extra":{"what happened":"The game ended with status 3","settings":[],"mods":[],"F12 report":"reports/9","F12 note":"é\r\u001f"},"fingerprint":[]}"#,
            "\n",
            r#"{"type":"attachment","length":1,"content_type":"text/plain","filename":"log.txt"}"#,
            "\n\n\n"
        );
        assert_eq!(envelope(&report, &dsn, "id", "now"), expected.as_bytes());
    }
}
