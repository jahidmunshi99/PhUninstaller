//! Reads an appcast, the list of versions that many Mac apps ask with the updater Sparkle.
//! <https://sparkle-project.github.io/documentation/publishing/>

use std::cmp::Ordering;

use phu_core::features::versions::compare;
use quick_xml::Reader;
use quick_xml::events::{BytesRef, BytesStart, Event};

/// One version in the list.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Release {
    /// The version that counts, to compare with `CFBundleVersion`.
    pub build: String,
    /// The version to show.
    pub shown: Option<String>,
    /// Its page.
    pub page: Option<String>,
    channel: Option<String>,
    from_system: Option<String>,
    to_system: Option<String>,
    from_build: Option<String>,
    for_system: Option<String>,
}

/// Finds the newest version that is for everybody and runs on this version of macOS. `None` if the
/// list has none or cannot be read.
pub fn newest(appcast: &str, build: &str, system: &str) -> Option<Release> {
    let is_newer = |a: &str, b: &str| compare(a, b) == Ordering::Greater;
    let too_new = |least: &Option<String>, here: &str| {
        least.as_deref().is_some_and(|least| is_newer(least, here))
    };
    read(appcast)?
        .into_iter()
        .filter(|it| !it.build.is_empty() && it.channel.is_none())
        .filter(|it| it.for_system.as_deref().is_none_or(|it| it == "macos"))
        .filter(|it| !too_new(&it.from_system, system) && !too_new(&it.from_build, build))
        .filter(|it| {
            it.to_system
                .as_deref()
                .is_none_or(|most| !is_newer(system, most))
        })
        .max_by(|a, b| compare(&a.build, &b.build))
}

/// Reads every item. `None` if it is no XML.
fn read(appcast: &str) -> Option<Vec<Release>> {
    let mut reader = Reader::from_str(appcast);
    let mut releases = Vec::new();
    let mut item: Option<Release> = None;
    let mut path: Vec<String> = Vec::new();
    let mut text = String::new();
    loop {
        match reader.read_event().ok()? {
            Event::Start(tag) => {
                let name = name_of(&tag);
                if name == "item" {
                    item = Some(Release::default());
                } else if let Some(item) = &mut item {
                    read_file(item, &path, &tag);
                }
                path.push(name);
                text.clear();
            }
            Event::Empty(tag) => {
                if let Some(item) = &mut item {
                    read_file(item, &path, &tag);
                }
            }
            Event::Text(part) => text.push_str(&part),
            Event::CData(part) => text.push_str(&part),
            Event::GeneralRef(part) => text.push(character(&part)?),
            Event::End(_) => {
                let name = path.pop()?;
                if name == "item" {
                    releases.extend(item.take());
                } else if path.last().is_some_and(|it| it == "item")
                    && let Some(item) = &mut item
                {
                    set(item, &name, text.trim());
                }
                text.clear();
            }
            Event::Eof => return path.is_empty().then_some(releases),
            _ => {}
        }
    }
}

fn name_of(tag: &BytesStart) -> String {
    tag.name().as_ref().to_owned()
}

fn character(part: &BytesRef) -> Option<char> {
    match part.resolve_char_ref().ok()? {
        Some(character) => Some(character),
        None => match &**part {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            // Another one says nothing that is needed here.
            _ => Some(' '),
        },
    }
}

/// Older lists have the versions on the file. Files in `sparkle:deltas` are only parts.
fn read_file(item: &mut Release, path: &[String], tag: &BytesStart) {
    if name_of(tag) != "enclosure" || path.last().is_none_or(|it| it != "item") {
        return;
    }
    for attribute in tag.attributes().flatten() {
        let name = attribute.key.as_ref().to_owned();
        let value = attribute.value.into_owned();
        match &*name {
            "sparkle:version" if item.build.is_empty() => item.build = value,
            "sparkle:shortVersionString" if item.shown.is_none() => item.shown = Some(value),
            "sparkle:os" => item.for_system = Some(value),
            _ => {}
        }
    }
}

fn set(item: &mut Release, name: &str, text: &str) {
    if text.is_empty() {
        return;
    }
    let text = text.to_owned();
    match name {
        "sparkle:version" => item.build = text,
        "sparkle:shortVersionString" => item.shown = Some(text),
        "sparkle:channel" => item.channel = Some(text),
        "sparkle:minimumSystemVersion" => item.from_system = Some(text),
        "sparkle:maximumSystemVersion" => item.to_system = Some(text),
        "sparkle:minimumUpdateVersion" => item.from_build = Some(text),
        "link" => item.page = Some(text),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(items: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="utf-8"?>
            <rss version="2.0" xmlns:sparkle="http://www.andymatuschak.org/xml-namespaces/sparkle">
            <channel><title>Harbor &amp; Notes</title><link>https://example.com</link>{items}</channel></rss>"#
        )
    }

    #[test]
    fn the_newest_version_for_everybody_is_found() {
        let list = list(
            r#"<item><title>2.0</title>
                 <link>https://example.com/a?b=1&amp;c=2</link>
                 <sparkle:version>200</sparkle:version>
                 <sparkle:shortVersionString><![CDATA[2.0]]></sparkle:shortVersionString>
                 <enclosure url="https://example.com/2.zip" sparkle:version="1" />
                 <sparkle:deltas><enclosure sparkle:version="999" /></sparkle:deltas></item>
               <item><enclosure url="x" sparkle:version="150" sparkle:shortVersionString="1.5"/></item>
               <item><sparkle:version>300</sparkle:version><sparkle:channel>beta</sparkle:channel></item>
               <item><sparkle:version>400</sparkle:version>
                 <sparkle:minimumSystemVersion>27.0</sparkle:minimumSystemVersion></item>
               <item><sparkle:version>401</sparkle:version>
                 <sparkle:maximumSystemVersion>14.9</sparkle:maximumSystemVersion></item>
               <item><sparkle:version>402</sparkle:version>
                 <sparkle:minimumUpdateVersion>190</sparkle:minimumUpdateVersion></item>
               <item><enclosure sparkle:version="500" sparkle:os="windows"/></item>
               <item><title>Without a version</title></item>"#,
        );
        let found = newest(&list, "100", "15.2").unwrap();
        assert_eq!(found.build, "200");
        assert_eq!(found.shown.as_deref(), Some("2.0"));
        assert_eq!(found.page.as_deref(), Some("https://example.com/a?b=1&c=2"));
        assert_eq!(newest(&list, "195", "15.2").unwrap().build, "402");
        assert_eq!(newest(&list, "100", "27.0").unwrap().build, "400");
    }

    #[test]
    fn what_is_no_list_says_nothing() {
        for text in ["", "<html><p>Not found</html>", "{}", &list("<item>")] {
            assert_eq!(newest(text, "1", "15.0"), None, "{text}");
        }
    }
}
