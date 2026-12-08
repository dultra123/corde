//! What a site's `robots.txt` asks of a program like Corde (RFC 9309), asked before its
//! page is read.
//!
//! Corde reads two public pages on a timer: that makes it a robot, however small. A site
//! that says robots are not welcome on a page is taken at its word — the page is not read,
//! and the « Courses » page says so. The same rules are in the phone application
//! (`packages/ui/src/races/robots.ts`), tried against the same examples.

/// The name Corde answers to in a `robots.txt`: the product of its `User-Agent`.
pub const AGENT: &str = "corde";

/// What asking for `robots.txt` gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RobotsAnswer {
    /// The file.
    Rules(String),
    /// The site has none (a 4xx answer): nothing is asked of robots.
    Absent,
    /// The site could not say (5xx, no answer, an answer that is not a file): until it
    /// can, the page is not read.
    Unreachable(String),
}

impl RobotsAnswer {
    /// `true` when the page at `path` may be read by Corde.
    pub fn allows(&self, path: &str) -> bool {
        match self {
            RobotsAnswer::Rules(text) => allows(text, AGENT, path),
            RobotsAnswer::Absent => true,
            RobotsAnswer::Unreachable(_) => false,
        }
    }
}

/// The product token of a `User-agent:` value: `Corde/1.0 (+…)` → `corde`.
fn token(value: &str) -> String {
    value
        .chars()
        .take_while(|c| c.is_ascii_alphabetic() || *c == '_' || *c == '-' || *c == '*')
        .collect::<String>()
        .to_ascii_lowercase()
}

/// `true` when `pattern` (a path with `*` for anything and a final `$` for the end)
/// matches the start of `path`.
fn matches(pattern: &str, path: &str) -> bool {
    let (pattern, anchored) = match pattern.strip_suffix('$') {
        Some(p) => (p, true),
        None => (pattern, false),
    };
    let mut parts = pattern.split('*');
    let first = parts.next().unwrap_or("");
    let Some(mut rest) = path.strip_prefix(first) else {
        return false;
    };
    let mut parts: Vec<&str> = parts.collect();
    if parts.is_empty() {
        return !anchored || rest.is_empty();
    }
    let last = if anchored { parts.pop() } else { None };
    for part in parts {
        match rest.find(part) {
            Some(i) => rest = &rest[i + part.len()..],
            None => return false,
        }
    }
    last.is_none_or(|l| rest.ends_with(l))
}

/// `true` when `robots` lets the robot named `agent` read `path` (the path and query of
/// the page, starting with `/`).
///
/// The rules of the groups naming `agent` apply, or those of the `*` groups when none
/// does. The longest rule that matches the path decides; `Allow` wins a tie; no rule, or
/// no group, lets the page be read.
pub fn allows(robots: &str, agent: &str, path: &str) -> bool {
    struct Group {
        agents: Vec<String>,
        rules: Vec<(bool, String)>,
    }
    let mut groups: Vec<Group> = Vec::new();
    // A `User-agent` line after rules starts another group; several in a row share one.
    let mut in_rules = true;
    // Some sites start the file with a byte-order mark: it is not part of the first line.
    for raw in robots.trim_start_matches('\u{feff}').lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim();
        match key.trim().to_ascii_lowercase().as_str() {
            "user-agent" => {
                if in_rules {
                    groups.push(Group {
                        agents: Vec::new(),
                        rules: Vec::new(),
                    });
                    in_rules = false;
                }
                if let Some(g) = groups.last_mut() {
                    g.agents.push(token(value));
                }
            }
            key @ ("allow" | "disallow") => {
                in_rules = true;
                // Rules before any group belong to nobody; an empty one forbids nothing.
                if let (Some(g), false) = (groups.last_mut(), value.is_empty()) {
                    g.rules.push((key == "allow", value.to_string()));
                }
            }
            // Sitemap, Crawl-delay…: not rules, and they do not end a group.
            _ => {}
        }
    }
    let agent = agent.to_ascii_lowercase();
    let named = |name: &str| {
        groups
            .iter()
            .filter(|g| g.agents.iter().any(|a| a == name))
            .flat_map(|g| g.rules.iter())
            .collect::<Vec<_>>()
    };
    let has = |name: &str| groups.iter().any(|g| g.agents.iter().any(|a| a == name));
    let rules = if has(&agent) {
        named(&agent)
    } else {
        named("*")
    };
    let mut best: Option<(usize, bool)> = None;
    for (allow, pattern) in rules {
        if !matches(pattern, path) {
            continue;
        }
        let len = pattern.len();
        if best.is_none_or(|(l, a)| len > l || (len == l && *allow && !a)) {
            best = Some((len, *allow));
        }
    }
    best.is_none_or(|(_, allow)| allow)
}

/// The examples the phone application is tried against too
/// (`packages/ui/src/races/robots.test.ts`): `(robots.txt, path, allowed)`.
#[cfg(test)]
pub const EXAMPLES: &[(&str, &str, bool)] = &[
    // No file content, no group, no rule: nothing is asked.
    ("", "/", true),
    ("Sitemap: https://example.org/sitemap.xml\n", "/schedule", true),
    ("User-agent: *\nDisallow:\n", "/", true),
    // Everything closed to every robot.
    ("User-agent: *\nDisallow: /\n", "/", false),
    ("User-agent: *\nDisallow: /\n", "/schedule", false),
    ("user-agent:*\ndisallow:/\n", "/", false),
    ("User-agent: * # everyone\nDisallow: / # all of it\n", "/schedule", false),
    // Closed to others only.
    ("User-agent: GPTBot\nDisallow: /\n", "/", true),
    (
        "User-agent: GPTBot\nUser-agent: ClaudeBot\nDisallow: /\n\nUser-agent: *\nDisallow: /admin\n",
        "/schedule",
        true,
    ),
    // A group for Corde replaces the group for everyone, whichever is more open.
    ("User-agent: *\nDisallow: /\n\nUser-agent: Corde\nAllow: /\n", "/", true),
    ("User-agent: *\nAllow: /\n\nUser-agent: corde\nDisallow: /\n", "/", false),
    ("User-agent: Corde/1.0\nDisallow: /schedule\n", "/schedule", false),
    ("User-agent: Corde\nDisallow: /private\n\nUser-agent: *\nDisallow: /\n", "/", true),
    // Two groups for the same robot add up.
    ("User-agent: *\nDisallow: /a\n\nUser-agent: *\nDisallow: /schedule\n", "/schedule", false),
    // The longest rule decides; Allow wins a tie.
    ("User-agent: *\nDisallow: /\nAllow: /schedule\n", "/schedule", true),
    ("User-agent: *\nDisallow: /\nAllow: /schedule\n", "/", false),
    ("User-agent: *\nAllow: /\nDisallow: /schedule\n", "/schedule", false),
    ("User-agent: *\nDisallow: /schedule\nAllow: /schedule\n", "/schedule", true),
    // A rule is the start of a path.
    ("User-agent: *\nDisallow: /sched\n", "/schedule", false),
    ("User-agent: *\nDisallow: /schedule/\n", "/schedule", true),
    ("User-agent: *\nDisallow: /events\n", "/", true),
    // `*` is anything, `$` the end.
    ("User-agent: *\nDisallow: /*?\n", "/", true),
    ("User-agent: *\nDisallow: /*?\n", "/?week=2", false),
    ("User-agent: *\nDisallow: /$\n", "/", false),
    ("User-agent: *\nDisallow: /$\n", "/schedule", true),
    ("User-agent: *\nDisallow: /*.json$\n", "/data/races.json", false),
    ("User-agent: *\nDisallow: /*.json$\n", "/data/races.json5", true),
    ("User-agent: *\nDisallow: *\n", "/schedule", false),
    ("User-agent: *\nDisallow: /a*c*e\n", "/abcde/f", false),
    ("User-agent: *\nDisallow: /a*c*e$\n", "/abcde/f", true),
    ("User-agent: *\nDisallow: /a*c*f$\n", "/abcde/f", false),
    ("User-agent: *\nDisallow: /a*c*e$\n", "/abcde", false),
    // Rules before any group belong to nobody; Windows line ends; other records.
    ("Disallow: /\n", "/", true),
    ("User-agent: *\r\nCrawl-delay: 10\r\nDisallow: /\r\n", "/", false),
    ("User-agent: *\nSitemap: https://example.org/s.xml\nDisallow: /\n", "/", false),
    // A byte-order mark before the first line.
    ("\u{feff}User-agent: *\nDisallow: /\n", "/", false),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rules_of_a_site_are_followed() {
        for (i, (robots, path, allowed)) in EXAMPLES.iter().enumerate() {
            assert_eq!(
                allows(robots, AGENT, path),
                *allowed,
                "example {i}: {robots:?} for {path}"
            );
        }
    }

    #[test]
    fn a_site_that_cannot_say_is_not_read() {
        assert!(RobotsAnswer::Absent.allows("/"));
        assert!(!RobotsAnswer::Unreachable("503".into()).allows("/"));
        assert!(RobotsAnswer::Rules("User-agent: *\nDisallow: /x\n".into()).allows("/"));
        assert!(!RobotsAnswer::Rules("User-agent: *\nDisallow: /\n".into()).allows("/"));
    }

    #[test]
    fn a_huge_or_odd_file_is_only_text() {
        let big = "User-agent: *\nDisallow: /nothing\n".repeat(20_000);
        assert!(allows(&big, AGENT, "/"));
        assert!(allows("\u{feff}<html>not a robots file</html>", AGENT, "/"));
        assert!(allows("Disallow /\nUser-agent *\n::::\n", AGENT, "/"));
        // Bytes that are not ASCII never split a rule in the middle of a character.
        assert!(!allows("User-agent: *\nDisallow: /é*è\n", AGENT, "/élève"));
        assert!(allows("User-agent: *\nDisallow: /é*è$\n", AGENT, "/élève"));
    }
}
