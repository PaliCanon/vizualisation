//! `/robots.txt`: which crawlers may read the map, www's rule
//! (`www/src/lib/seo/robots.ts`, user, 2026-10-14). robots.txt asks, it
//! does not enforce: a bot that lies about its name is Cloudflare's to stop.

use crate::head::CANONICAL_BASE;

/// The search and answer bots, which bring readers: allowed. Search
/// engines, and the assistants that fetch a page to answer a question.
pub(crate) const ALLOWED_BOTS: [&str; 10] = [
    "Googlebot",
    "Bingbot",
    "DuckDuckBot",
    "Applebot",
    "OAI-SearchBot",
    "ChatGPT-User",
    "PerplexityBot",
    "Perplexity-User",
    "Claude-SearchBot",
    "Claude-User",
];

/// The bots that collect text to train models: refused.
/// `Google-Extended` and `Applebot-Extended` only opt a site out of
/// training: they do not affect Google Search or Apple's search.
pub(crate) const DISALLOWED_BOTS: [&str; 11] = [
    "GPTBot",
    "CCBot",
    "Google-Extended",
    "ClaudeBot",
    "anthropic-ai",
    "Bytespider",
    "Amazonbot",
    "meta-externalagent",
    "Applebot-Extended",
    "Diffbot",
    "cohere-ai",
];

/// One group: a `User-agent` line per agent, then `rule`.
fn group(agents: &[&str], rule: &str) -> String {
    let mut lines: Vec<String> = agents
        .iter()
        .map(|agent| format!("User-agent: {agent}"))
        .collect();
    lines.push(rule.to_owned());
    lines.join("\n") + "\n"
}

/// The text of `/robots.txt`, in www's shape: the search and answer bots
/// allowed, the training bots refused, everyone else allowed, then the
/// sitemap. Cloudflare's managed robots.txt prepends its own lines in
/// front of these.
pub(crate) fn robots_txt() -> String {
    [
        "# Search and answer bots: welcome.".to_owned(),
        group(&ALLOWED_BOTS, "Allow: /"),
        "# Bots that collect text to train models: no.".to_owned(),
        group(&DISALLOWED_BOTS, "Disallow: /"),
        "# Everyone else.".to_owned(),
        group(&["*"], "Allow: /"),
        format!("Sitemap: {CANONICAL_BASE}/sitemap.xml\n"),
    ]
    .join("\n")
}

#[cfg(test)]
mod tests {
    use super::{ALLOWED_BOTS, DISALLOWED_BOTS, robots_txt};
    use crate::head::CANONICAL_BASE;

    /// www's allowed bots (`www/src/lib/seo/robots.ts`), in its order.
    const WWW_ALLOWED: [&str; 10] = [
        "Googlebot",
        "Bingbot",
        "DuckDuckBot",
        "Applebot",
        "OAI-SearchBot",
        "ChatGPT-User",
        "PerplexityBot",
        "Perplexity-User",
        "Claude-SearchBot",
        "Claude-User",
    ];

    /// www's refused bots, in its order.
    const WWW_DISALLOWED: [&str; 11] = [
        "GPTBot",
        "CCBot",
        "Google-Extended",
        "ClaudeBot",
        "anthropic-ai",
        "Bytespider",
        "Amazonbot",
        "meta-externalagent",
        "Applebot-Extended",
        "Diffbot",
        "cohere-ai",
    ];

    /// The rule of `bot`'s group in `robots`: the first line after its
    /// `User-agent` line that names no other agent.
    fn rule_for<'a>(robots: &'a str, bot: &str) -> Option<&'a str> {
        let agent = format!("User-agent: {bot}");
        let mut lines = robots.lines().skip_while(|line| *line != agent);
        lines.next()?;
        lines.find(|line| !line.starts_with("User-agent: "))
    }

    #[test]
    fn the_bot_lists_are_www_s() {
        assert_eq!(ALLOWED_BOTS, WWW_ALLOWED);
        assert_eq!(DISALLOWED_BOTS, WWW_DISALLOWED);
    }

    #[test]
    fn the_user_agents_are_the_two_lists_then_everyone() {
        let robots = robots_txt();
        let agents: Vec<&str> = robots
            .lines()
            .filter_map(|line| line.strip_prefix("User-agent: "))
            .collect();
        let want: Vec<&str> = WWW_ALLOWED
            .iter()
            .chain(WWW_DISALLOWED.iter())
            .chain(["*"].iter())
            .copied()
            .collect();
        assert_eq!(agents, want, "{robots}");
    }

    #[test]
    fn googlebot_is_allowed_and_gptbot_refused() {
        let robots = robots_txt();
        assert_eq!(rule_for(&robots, "Googlebot"), Some("Allow: /"), "{robots}");
        assert_eq!(rule_for(&robots, "GPTBot"), Some("Disallow: /"), "{robots}");
    }

    #[test]
    fn applebot_is_allowed_and_applebot_extended_refused() {
        let robots = robots_txt();
        assert_eq!(rule_for(&robots, "Applebot"), Some("Allow: /"), "{robots}");
        assert_eq!(
            rule_for(&robots, "Applebot-Extended"),
            Some("Disallow: /"),
            "{robots}"
        );
    }

    #[test]
    fn no_bot_is_in_both_lists() {
        for bot in ALLOWED_BOTS {
            assert!(!DISALLOWED_BOTS.contains(&bot), "{bot:?} is in both lists");
        }
    }

    /// robots.txt ends with the sitemap, at the address the canonicals use.
    #[test]
    fn robots_names_the_sitemap() {
        assert_eq!(CANONICAL_BASE, "https://map.palicanon.app");
        let robots = robots_txt();
        let want = format!("Sitemap: {CANONICAL_BASE}/sitemap.xml");
        assert_eq!(robots.lines().last(), Some(want.as_str()), "{robots}");
    }
}
