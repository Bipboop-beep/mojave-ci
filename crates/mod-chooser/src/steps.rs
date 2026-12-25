//! Interactive FOMOD step and option prompts.

use std::io::BufRead;

use fomod::install::{PlanError, Session};
use mod_archive::{Entry, Limits};

use crate::ui::{ask, numbers, say, Out};
use crate::{confirm, Confirm, Places, Wanted};

/// The steps, one group at a time, until the player says yes to the summary (`Some`: what to
/// unpack, the choices made and the limits) or stops (`None`, already said).
pub(crate) fn ask_steps(
    input: &mut dyn BufRead,
    out: Out,
    places: &Places,
    session: &mut Session,
    entries: &[Entry],
    listing: &[String],
    prefix: &str,
) -> std::io::Result<Option<(Wanted, Vec<String>, Limits)>> {
    let stopped = |out: Out| say(out, "Stopped: nothing was installed.");
    let mut history: Vec<usize> = Vec::new();
    let mut step = session.next_step(None);
    let mut from_last = false;
    if step.is_none() {
        say(out, "This installer has no choices to make.")?;
    }
    loop {
        while let Some(index) = step {
            match ask_step(input, out, session, index, history.len() + 1, from_last)? {
                StepAnswer::Next => {
                    history.push(index);
                    step = session.next_step(Some(index));
                    from_last = false;
                }
                StepAnswer::Back => match history.pop() {
                    Some(previous) => {
                        step = Some(previous);
                        from_last = true;
                    }
                    None => {
                        say(
                            out,
                            "This is the first question: there is nothing before it.",
                        )?;
                        from_last = false;
                    }
                },
                StepAnswer::Stop => {
                    stopped(out)?;
                    return Ok(None);
                }
            }
        }
        let plan = match session.plan(listing, prefix) {
            Ok(plan) => plan,
            Err(PlanError::Choices(problems)) => {
                for (_, why) in &problems {
                    say(out, &format!("Not yet: {why}."))?;
                }
                step = problems.first().map(|(s, _)| *s);
                if let Some(s) = step {
                    history.retain(|&h| h < s);
                }
                from_last = false;
                continue;
            }
            Err(e) => {
                say(out, &format!("This mod can't be installed: {e}."))?;
                return Ok(None);
            }
        };
        if !plan.missing.is_empty() {
            say(
                out,
                &format!(
                    "\n{} files the installer names are not in the archive; the mod may still work.",
                    plan.missing.len()
                ),
            )?;
        }
        if !plan.refused.is_empty() {
            say(
                out,
                &format!(
                    "{} files would go outside the game's Data folder and are left out.",
                    plan.refused.len()
                ),
            )?;
        }
        let wanted: Wanted = plan
            .copies
            .into_iter()
            .map(|c| (c.source, c.destination))
            .collect();
        match confirm(input, out, places, entries, &wanted, true)? {
            Confirm::Yes(limits) => return Ok(Some((wanted, choices(session), limits))),
            Confirm::Refused => return Ok(None),
            Confirm::Stop => {
                stopped(out)?;
                return Ok(None);
            }
            Confirm::Back => {
                step = history.pop();
                from_last = true;
                if step.is_none() {
                    say(out, "This installer has no choices to go back to.")?;
                }
            }
        }
    }
}

enum StepAnswer {
    Next,
    Back,
    Stop,
}

/// The rule of a group, in words: what to type.
fn rule_text(kind: fomod::config::GroupType) -> &'static str {
    use fomod::config::GroupType as G;
    match kind {
        G::SelectExactlyOne => "Choose one: type its number and press Enter.",
        G::SelectAtMostOne => {
            "Choose one, or none: type its number, or 0 for none, and press Enter."
        }
        G::SelectAtLeastOne => {
            "Choose at least one: type their numbers with spaces between them (like 1 3) and press Enter."
        }
        G::SelectAny => {
            "Choose any: type their numbers with spaces between them (like 1 3), or 0 for none, and press Enter."
        }
        G::SelectAll => "All of these are installed: just press Enter.",
    }
}

/// One step, group by group, from its first group (or its last, coming back to it): b goes back
/// one group, and from the first group to the step before.
fn ask_step(
    input: &mut dyn BufRead,
    out: Out,
    session: &mut Session,
    index: usize,
    number: usize,
    from_last: bool,
) -> std::io::Result<StepAnswer> {
    use fomod::config::GroupType as G;
    let view = session.view(index);
    let title = if view.name.is_empty() {
        "Choices".to_owned()
    } else {
        view.name.clone()
    };
    say(out, &format!("\nStep {number}: {title}"))?;
    let mut group = if from_last {
        view.groups.len().saturating_sub(1)
    } else {
        0
    };
    while group < view.groups.len() {
        let current = session.view(index).groups[group].clone();
        say(out, &format!("\n  {}", current.name))?;
        for (i, option) in current.options.iter().enumerate() {
            let mark = if option.selected { "[x]" } else { "[ ]" };
            let tag = match option.kind {
                fomod::config::PluginType::Required => "  (needed)",
                fomod::config::PluginType::Recommended => "  (recommended)",
                fomod::config::PluginType::NotUsable => "  (can't be chosen here)",
                _ => "",
            };
            say(out, &format!("    {}) {mark} {}{tag}", i + 1, option.name))?;
        }
        let question = format!(
            "{}\nEnter alone keeps the ones marked [x].\n?1 = read about option 1, b = back, q = stop.",
            rule_text(current.kind)
        );
        let Some(answer) = ask(input, out, &question)? else {
            return Ok(StepAnswer::Stop);
        };
        let lower = answer.to_lowercase();
        if lower == "q" || lower == "quit" || lower == "stop" {
            return Ok(StepAnswer::Stop);
        }
        if lower == "b" || lower == "back" {
            if group == 0 {
                return Ok(StepAnswer::Back);
            }
            group -= 1;
            continue;
        }
        if let Some(n) = answer.strip_prefix('?') {
            match numbers(n.trim(), current.options.len()) {
                Ok(p) if p.len() == 1 => {
                    let option = &current.options[p[0]];
                    let text = if option.description.trim().is_empty() {
                        "(no description)"
                    } else {
                        option.description.trim()
                    };
                    say(out, &format!("\n  {}:", option.name))?;
                    for paragraph in text.lines() {
                        say(out, &format!("    {}", paragraph.trim()))?;
                    }
                }
                _ => say(
                    out,
                    &format!(
                        "Type ? and one number from 1 to {}, like ?1.",
                        current.options.len()
                    ),
                )?,
            }
            continue;
        }
        let chosen = if answer.is_empty() {
            Ok(session.chosen(index, group))
        } else if answer == "0" {
            Ok(vec![])
        } else {
            numbers(&answer, current.options.len())
        };
        match chosen {
            Err(why) => say(out, &why)?,
            Ok(chosen)
                if chosen.len() > 1
                    && matches!(current.kind, G::SelectExactlyOne | G::SelectAtMostOne) =>
            {
                say(out, "Only one can be chosen here: type one number.")?
            }
            Ok(chosen) => match session.choose(index, group, &chosen) {
                Ok(()) => group += 1,
                Err(why) => say(out, &format!("Not that: {why}."))?,
            },
        }
    }
    Ok(StepAnswer::Next)
}

/// The choices made, `Step / Group / Option` each, for the record.
fn choices(session: &Session) -> Vec<String> {
    let mut out = Vec::new();
    let mut step = session.next_step(None);
    while let Some(i) = step {
        let view = session.view(i);
        for group in &view.groups {
            for option in group.options.iter().filter(|o| o.selected) {
                out.push(format!("{} / {} / {}", view.name, group.name, option.name));
            }
        }
        step = session.next_step(Some(i));
    }
    out
}
