//! Mark addresses and account identifiers while retaining path flags on adjacent text.

use super::{same, Unit};

fn is_email_char(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '.' | '_' | '%' | '+' | '-')
}

/// An e-mail address starting at `text[i]`: where it ends.
fn email_at(text: &[char], i: usize) -> Option<usize> {
    if i > 0 && is_email_char(text[i - 1]) {
        return None;
    }
    let local = text[i..].iter().take_while(|&&c| is_email_char(c)).count();
    if local == 0 || text.get(i + local) != Some(&'@') {
        return None;
    }
    let from = i + local + 1;
    let mut end = from
        + text[from..]
            .iter()
            .take_while(|&&c| c.is_alphanumeric() || c == '.' || c == '-')
            .count();
    while end > from && text[end - 1] == '.' {
        end -= 1;
    }
    let domain: String = text[from..end].iter().collect();
    let tld = domain.rsplit('.').next().unwrap_or("");
    (domain.contains('.') && tld.len() >= 2 && tld.chars().all(char::is_alphabetic)).then_some(end)
}

/// An IPv4 address (four numbers 0 to 255) starting at `text[i]`: where it ends.
fn ipv4_at(text: &[char], i: usize) -> Option<usize> {
    let joined = |c: char| c.is_alphanumeric() || c == '.' || c == '_';
    if i > 0 && joined(text[i - 1]) {
        return None;
    }
    // A version is no address: the whole word right before it (`version 1.3.250.0`, `driver:
    // 31.0.101.5`; `v1.0.0.1` is joined, above). Not `server 10.0.0.5`.
    let mut k = i;
    while k > 0 && matches!(text[k - 1], ' ' | ':' | '=') {
        k -= 1;
    }
    let word_start = k - text[..k]
        .iter()
        .rev()
        .take_while(|c| c.is_alphabetic())
        .count();
    let word: String = text[word_start..k]
        .iter()
        .collect::<String>()
        .to_lowercase();
    if ["version", "ver", "driver", "build", "v"].contains(&word.as_str()) {
        return None;
    }
    ipv4_from(text, i)
}

/// Four numbers 0 to 255 joined by `.` at `text[i..]`, not part of a longer number: where they
/// end.
pub(super) fn ipv4_from(text: &[char], i: usize) -> Option<usize> {
    let mut k = i;
    for n in 0..4 {
        if n > 0 {
            if text.get(k) != Some(&'.') {
                return None;
            }
            k += 1;
        }
        let digits = text[k..]
            .iter()
            .take(4)
            .take_while(|c| c.is_ascii_digit())
            .count();
        let number: String = text[k..k + digits].iter().collect();
        if !(1..=3).contains(&digits) || number.parse::<u32>().ok()? > 255 {
            return None;
        }
        k += digits;
    }
    let after_joined = text.get(k).is_some_and(|&c| {
        c.is_alphanumeric()
            || c == '_'
            || (c == '.' && text.get(k + 1).is_some_and(char::is_ascii_digit))
    });
    (!after_joined).then_some(k)
}

/// An IPv6 address starting at `text[i]` (hex groups of at most four digits with `::`, or all
/// eight): where it ends. Times (`12:34:56`) and Rust paths (`a::b`) are not.
fn ipv6_at(text: &[char], i: usize) -> Option<usize> {
    let joined = |c: char| c.is_alphanumeric() || c == '_' || c == ':' || c == '.';
    if i > 0 && joined(text[i - 1]) {
        return None;
    }
    let n = text[i..]
        .iter()
        .take_while(|&&c| c.is_ascii_hexdigit() || c == ':')
        .count();
    let end = i + n;
    if text
        .get(end)
        .is_some_and(|&c| c.is_alphanumeric() || c == '_')
    {
        return None;
    }
    let run: String = text[i..end].iter().collect();
    let groups: Vec<&str> = run.split(':').collect();
    let fits = groups.iter().all(|g| g.len() <= 4)
        && run.chars().any(|c| c.is_ascii_hexdigit())
        && !run.contains(":::")
        && (run.contains("::") || groups.len() == 8);
    // Code, not an address: two names of hex letters (`face::add`, `d3d9::d3d9`), unless the first
    // is an address's own start: link-local `fe80`-`febf`, unique local `fc`/`fd`, multicast `ff`,
    // or a global `2xxx`/`3xxx` (`fe80::beef` is an address).
    let named: Vec<&&str> = groups.iter().filter(|g| !g.is_empty()).collect();
    let address_start = |g: &str| {
        let g = g.to_ascii_lowercase();
        g.len() == 4
            && (["fe8", "fe9", "fea", "feb"]
                .iter()
                .any(|p| g.starts_with(p))
                || ["fc", "fd", "ff"].iter().any(|p| g.starts_with(p))
                || g.starts_with(['2', '3']))
    };
    let code = named.len() == 2
        && !address_start(named[0])
        && named
            .iter()
            .all(|g| g.chars().any(|c| c.is_ascii_alphabetic()));
    if !fits || n < 3 || code {
        return None;
    }
    // An IPv4 address at its end (`::ffff:192.168.1.20`).
    if text.get(end) == Some(&'.') {
        let last = i + run.rfind(':').map_or(0, |p| p + 1);
        if let Some(v4) = ipv4_from(text, last) {
            return Some(v4);
        }
    }
    Some(end)
}

/// A Steam account's number written out at `text[i]`: a Steam64 id (`7656119` and ten more
/// digits, as every account's is), not part of a longer word or number: where it ends.
fn steam_id_at(text: &[char], i: usize) -> Option<usize> {
    let joined = |c: &char| c.is_alphanumeric() || *c == '_';
    let end = i + 17;
    let digits = text.get(i..end)?;
    let id = digits.iter().all(char::is_ascii_digit)
        && digits.starts_with(&['7', '6', '5', '6', '1', '1', '9'])
        && !(i > 0 && joined(&text[i - 1]))
        && !text.get(end).is_some_and(joined);
    id.then_some(end)
}

/// A Steam profile's address at `text[i]`, `steamcommunity.com/profiles/<number>` or
/// `steamcommunity.com/id/<name>` (any case): where its account part starts and ends.
fn steam_profile_at(text: &[char], i: usize) -> Option<(usize, usize)> {
    let from = ["steamcommunity.com/profiles/", "steamcommunity.com/id/"]
        .iter()
        .find_map(|lead| {
            let from = i + lead.len();
            let at = text.get(i..from)?;
            at.iter()
                .zip(lead.chars())
                .all(|(&c, l)| same(c, l))
                .then_some(from)
        })?;
    let n = text[from..]
        .iter()
        .take_while(|&&c| c.is_alphanumeric() || c == '_' || c == '-')
        .count();
    (n > 0).then_some((from, from + n))
}

/// E-mail and network addresses and Steam accounts in a run.
pub(super) fn addresses(text: &[char], in_path: &[bool], _: Option<char>) -> Vec<Unit> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < text.len() {
        if let Some((from, end)) = steam_profile_at(text, i) {
            out.extend((i..from).map(|k| Unit::Char(text[k], in_path[k])));
            out.push(Unit::Mark("<id>"));
            i = end;
        } else if let Some(end) = email_at(text, i) {
            out.push(Unit::Mark("<e-mail>"));
            i = end;
        } else if let Some(end) = steam_id_at(text, i) {
            out.push(Unit::Mark("<id>"));
            i = end;
        } else if let Some(end) = ipv4_at(text, i).or_else(|| ipv6_at(text, i)) {
            out.push(Unit::Mark("<ip>"));
            i = end;
        } else {
            out.push(Unit::Char(text[i], in_path[i]));
            i += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{addresses, ipv4_from, Unit};

    #[test]
    fn ipv4_octets_and_joined_suffixes_preserve_path_flags() {
        let raw = |s: &str| ipv4_from(&s.chars().collect::<Vec<_>>(), 0);
        assert_eq!(raw("1.2.3.255!"), Some(9));
        for text in ["1.2.3.256", "1.2.3.255.1", "1.2.3.255_"] {
            assert_eq!(raw(text), None);
        }
        let text: Vec<_> = "[1.2.3.255]".chars().collect();
        let mut flags = vec![false; text.len()];
        flags[0] = true;
        assert_eq!(
            addresses(&text, &flags, None),
            [
                Unit::Char('[', true),
                Unit::Mark("<ip>"),
                Unit::Char(']', false)
            ]
        );
        let text = "1.2.3.255 1.2.3.256 1.2.3.255.1 1.2.3.255_ build = 1.2.3.255";
        let scrubber = crate::crash::scrub::Scrubber::new(&crate::crash::scrub::Known::default());
        assert_eq!(
            scrubber.text(text),
            "<ip> 1.2.3.256 1.2.3.255.1 1.2.3.255_ build = 1.2.3.255"
        );
    }
}
