use std::collections::HashMap;

/// One IRC v3 line: `@tags :prefix COMMAND params :trailing`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IrcLine {
    pub tags: HashMap<String, String>,
    pub prefix: String,
    pub command: String,
    pub params: Vec<String>,
    pub trailing: String,
}

impl IrcLine {
    pub fn parse(line: &str) -> Option<Self> {
        let mut rest = line.trim_end_matches(['\r', '\n']);
        let mut parsed = Self::default();
        if let Some(tagged) = rest.strip_prefix('@') {
            let (tags, after) = tagged.split_once(' ')?;
            parsed.tags = tags
                .split(';')
                .filter_map(|pair| pair.split_once('='))
                .map(|(k, v)| (k.to_string(), unescape(v)))
                .collect();
            rest = after;
        }
        if let Some(prefixed) = rest.strip_prefix(':') {
            let (prefix, after) = prefixed.split_once(' ')?;
            parsed.prefix = prefix.to_string();
            rest = after;
        }
        let (head, trailing) = rest.split_once(" :").unwrap_or((rest, ""));
        let mut words = head.split(' ').filter(|w| !w.is_empty());
        parsed.command = words.next()?.to_string();
        parsed.params = words.map(str::to_string).collect();
        parsed.trailing = trailing.to_string();
        Some(parsed)
    }

    pub fn tag(&self, key: &str) -> Option<&str> {
        self.tags
            .get(key)
            .map(String::as_str)
            .filter(|v| !v.is_empty())
    }

    /// Nick from `nick!user@host`.
    pub fn nick(&self) -> &str {
        self.prefix.split('!').next().unwrap_or_default()
    }
}

/// IRC v3 tag value escapes.
fn unescape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('s') => out.push(' '),
            Some(':') => out.push(';'),
            Some('r') => out.push('\r'),
            Some('n') => out.push('\n'),
            Some(other) => out.push(other),
            None => {}
        }
    }
    out
}
