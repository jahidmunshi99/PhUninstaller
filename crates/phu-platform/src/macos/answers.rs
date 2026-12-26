//! Reads what the programs of macOS answer. The examples in the tests follow the form of real
//! answers, with made-up names.

use phu_core::model::app::Signature;

/// Reads the answer of `codesign -dvv`, which it writes as messages.
pub fn signer(messages: &str) -> Signature {
    if messages.contains("code object is not signed at all") {
        return Signature::NotSigned;
    }
    let mut authorities = messages
        .lines()
        .filter_map(|line| line.strip_prefix("Authority="));
    match authorities.next() {
        Some(name) => Signature::Signed {
            by: person(name).to_owned(),
        },
        // Signed without a certificate, so it names nobody.
        None if messages.contains("Signature=adhoc") => Signature::NotSigned,
        None => Signature::Unknown,
    }
}

/// `Developer ID Application: Example Ltd (AB12CD34EF)` is `Example Ltd`.
fn person(authority: &str) -> &str {
    let name = match authority {
        "Apple Mac OS Application Signing" => return "Mac App Store",
        "Software Signing" => return "Apple",
        _ => authority
            .split_once(": ")
            .map_or(authority, |(_, name)| name),
    };
    match name.rsplit_once(" (") {
        Some((name, team)) if team.ends_with(')') => name,
        _ => name,
    }
}

/// The publisher in a signature. The name of the store is not one.
pub fn publisher(signature: &Signature) -> Option<String> {
    match signature {
        Signature::Signed { by } if by != "Mac App Store" => Some(by.clone()),
        _ => None,
    }
}

/// Reads the answer of `mdls -raw -name kMDItemDateAdded`: `2026-03-14 09:11:12 +0000`.
pub fn day_added(answer: &str) -> Option<String> {
    let day = answer.trim().split(' ').next()?;
    let has_form = day.len() == 10
        && day.bytes().enumerate().all(|(place, byte)| match place {
            4 | 7 => byte == b'-',
            _ => byte.is_ascii_digit(),
        });
    has_form.then(|| day.to_owned())
}

/// Reads the answer of `mdfind -0`. What is in the Trash is not installed.
pub fn apps(answer: &str) -> impl Iterator<Item = &str> {
    answer
        .split('\0')
        .filter(|path| path.starts_with('/') && !path.contains("/.Trash"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_authority_is_the_signer() {
        let messages = "Executable=/Applications/Example.app/Contents/MacOS/Example\n\
            Identifier=com.example.app\n\
            Authority=Developer ID Application: Example (Labs) Ltd (AB12CD34EF)\n\
            Authority=Developer ID Certification Authority\n\
            Authority=Apple Root CA\n";
        let signature = signer(messages);
        assert_eq!(
            signature,
            Signature::Signed {
                by: "Example (Labs) Ltd".into()
            }
        );
        assert_eq!(publisher(&signature).as_deref(), Some("Example (Labs) Ltd"));
    }

    #[test]
    fn the_store_is_not_a_publisher() {
        let signature = signer("Authority=Apple Mac OS Application Signing\n");
        assert_eq!(
            signature,
            Signature::Signed {
                by: "Mac App Store".into()
            }
        );
        assert_eq!(publisher(&signature), None);
    }

    #[test]
    fn unsigned_and_unclear_are_not_the_same() {
        assert_eq!(
            signer("/Applications/Example.app: code object is not signed at all\n"),
            Signature::NotSigned
        );
        assert_eq!(signer("Signature=adhoc\n"), Signature::NotSigned);
        assert_eq!(signer(""), Signature::Unknown);
    }

    #[test]
    fn apps_in_the_trash_do_not_count() {
        let answer =
            "/Applications/A b.app\0/Users/sam/.Trash/C.app\0/Volumes/X/.Trashes/501/D.app\0";
        assert_eq!(apps(answer).collect::<Vec<_>>(), ["/Applications/A b.app"]);
    }

    #[test]
    fn only_a_day_is_taken_as_a_day() {
        assert_eq!(
            day_added("2026-03-14 09:11:12 +0000"),
            Some("2026-03-14".into())
        );
        assert_eq!(day_added("(null)"), None);
        assert_eq!(day_added(""), None);
    }
}
