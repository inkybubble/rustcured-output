//! Cleans a text before the model reads it.
//!
//! Texts copied from web pages often hold HTML entities, such as `&#039;` for
//! an apostrophe in "I&#039;ve been". The model and the person reading the
//! answers both read them badly, so `clean` turns them back into characters.

/// The text with its HTML entities decoded and the spaces at both ends removed.
///
/// Decodes numeric entities, such as `&#39;` and `&#x27;`, and the named ones
/// `&amp;`, `&quot;`, `&apos;`, `&lt;`, `&gt;` and `&nbsp;`. Anything else
/// that starts with `&`, such as a lone `&` or `&unknown;`, stays as it is.
/// Each entity is decoded once, so `&amp;lt;` becomes `&lt;`, not `<`.
pub fn clean(text: &str) -> String {
    let mut cleaned = String::new();
    let mut rest = text;
    while let Some(start) = rest.find('&') {
        cleaned.push_str(&rest[..start]);
        let from_ampersand = &rest[start..];
        match entity(from_ampersand) {
            Some((character, length)) => {
                cleaned.push(character);
                rest = &from_ampersand[length..];
            }
            None => {
                // Not an entity: keep the `&` and look for the next one after it.
                cleaned.push('&');
                rest = &from_ampersand[1..];
            }
        }
    }
    cleaned.push_str(rest);
    // Trimming last also removes a `&nbsp;` at either end.
    cleaned.trim().to_string()
}

/// The character that the entity at the start of `text` stands for, and the
/// entity's length in bytes. `None` if `text` doesn't start with an entity.
/// `text` starts with `&`.
fn entity(text: &str) -> Option<(char, usize)> {
    let end = text.find(';')?;
    let name = &text[1..end];
    let character = match name {
        "amp" => '&',
        "quot" => '"',
        "apos" => '\'',
        "lt" => '<',
        "gt" => '>',
        "nbsp" => '\u{a0}',
        _ => numeric(name)?,
    };
    Some((character, end + 1))
}

/// The character of a numeric entity, from its name without the `&` and `;`:
/// `#39` in decimal or `#x27` in hex. `None` if the number isn't a character.
fn numeric(name: &str) -> Option<char> {
    let number = name.strip_prefix('#')?;
    let (digits, radix) = match number.strip_prefix(['x', 'X']) {
        Some(hex) => (hex, 16),
        None => (number, 10),
    };
    // from_str_radix would also accept a leading `+`, which an entity can't have.
    if digits.is_empty() || !digits.chars().all(|c| c.is_digit(radix)) {
        return None;
    }
    let code = u32::from_str_radix(digits, radix).ok()?;
    char::from_u32(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_numeric_entities() {
        assert_eq!(clean("I&#039;ve been"), "I've been");
        assert_eq!(clean("I&#39;ve been"), "I've been");
        assert_eq!(clean("I&#x27;ve been"), "I've been");
        assert_eq!(clean("I&#X27;ve been"), "I've been");
        assert_eq!(clean("caf&#233; &#x2192; done"), "café → done");
    }

    #[test]
    fn decodes_named_entities() {
        assert_eq!(
            clean("&quot;A&quot; &amp; &apos;B&apos; &lt;3 &gt;"),
            "\"A\" & 'B' <3 >"
        );
        assert_eq!(clean("5&nbsp;stars"), "5\u{a0}stars");
    }

    #[test]
    fn keeps_what_isnt_an_entity() {
        assert_eq!(clean("AT&T"), "AT&T");
        assert_eq!(clean("salt & pepper; mostly"), "salt & pepper; mostly");
        assert_eq!(clean("&unknown; and &;"), "&unknown; and &;");
        assert_eq!(clean("a lone & at the end &"), "a lone & at the end &");
        // A number that isn't a character, an empty number and a signed one.
        assert_eq!(
            clean("&#55296; &#x110000; &#; &#x; &#+39;"),
            "&#55296; &#x110000; &#; &#x; &#+39;"
        );
    }

    #[test]
    fn decodes_each_entity_once() {
        assert_eq!(clean("&amp;lt;"), "&lt;");
        assert_eq!(clean("&&amp;"), "&&");
    }

    #[test]
    fn trims_both_ends() {
        assert_eq!(clean("  It worked.  "), "It worked.");
        assert_eq!(clean("&nbsp;It worked.&nbsp;"), "It worked.");
    }
}
