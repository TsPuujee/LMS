/// A `%term%` pattern for `ILIKE`, where `%`, `_` and `\` in the term match
/// only themselves.
pub fn like_pattern(term: &str) -> String {
    let escaped = term.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_");

    format!("%{escaped}%")
}
