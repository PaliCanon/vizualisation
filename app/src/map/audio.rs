//! Which texts audio.palicanon.app has a recording of, and the address of its page.
//!
//! The list is committed (`audio_texts.txt`) and built into the binary: the map never asks
//! audio at run time, so a page never waits on another site, and CI never fetches. It is
//! written by hand by `scripts/audio_texts.py` from audio's `catalogue.json`: the texts of
//! the catalogue that are a node of `graph.json` or `graph-sim.json`.

use std::sync::LazyLock;

use crate::map::ui::encode_component;

/// Audio's page of a text, before its uid (`https://audio.palicanon.app/s/dn7`).
pub const AUDIO_TEXT_URL: &str = "https://audio.palicanon.app/s/";

/// The committed list: a `#` header, then one uid per line, sorted.
const LIST: &str = include_str!("audio_texts.txt");

/// The list's uids, its header skipped: every line not starting with `#`.
fn uids() -> impl Iterator<Item = &'static str> {
    LIST.lines().filter(|line| !line.starts_with('#'))
}

/// The uids, once, for the binary search.
static SORTED: LazyLock<Vec<&'static str>> = LazyLock::new(|| uids().collect());

/// Audio's page of `uid` when audio has a recording of it, else `None`.
pub fn recording(uid: &str) -> Option<String> {
    SORTED
        .binary_search(&uid)
        .ok()
        .map(|_| format!("{AUDIO_TEXT_URL}{}", encode_component(uid)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_recorded_text_links_to_its_page_on_audio() {
        assert_eq!(
            recording("dn7").as_deref(),
            Some("https://audio.palicanon.app/s/dn7")
        );
        assert_eq!(
            recording("sn12.72-81").as_deref(),
            Some("https://audio.palicanon.app/s/sn12.72-81")
        );
        let first_line = LIST.lines().next().expect("a header");
        for absent in ["ds1.1", "an1.17", "an4.106", "", first_line] {
            assert_eq!(recording(absent), None, "{absent:?} has no recording");
        }
    }

    #[test]
    fn the_list_is_sorted_unique_and_holds_4167_texts() {
        assert_eq!(uids().count(), 4167);
        let all: Vec<&str> = uids().collect();
        for pair in all.windows(2) {
            assert!(pair[0] < pair[1], "{} then {}", pair[0], pair[1]);
        }
        for uid in &all {
            assert!(!uid.is_empty() && !uid.contains(' '), "{uid:?}");
        }
    }

    #[test]
    fn the_header_names_its_source_and_dates() {
        let header: Vec<&str> = LIST.lines().filter(|line| line.starts_with('#')).collect();
        assert_eq!(header.len(), 4, "{header:?}");
        assert_eq!(
            header[0],
            "# The texts with a recording on audio.palicanon.app, written by scripts/audio_texts.py."
        );
        assert_eq!(
            header[1],
            "# source: https://media.palicanon.app/catalogue.json"
        );
        assert_eq!(header[2], "# generated_at: 2026-11-27T17:07:05Z");
        assert_eq!(header[3], "# read: 2026-12-12");
        let leading = LIST.lines().take_while(|line| line.starts_with('#'));
        assert_eq!(leading.count(), 4, "the header is the file's first lines");
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn every_listed_text_is_a_text_of_the_map() {
        use std::collections::HashSet;
        use std::path::Path;

        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../public");
        let data = crate::data::Data::load(&dir).expect("the committed data");
        let of = |graph: &map_formats::graph::Graph| -> HashSet<String> {
            graph.nodes.iter().map(|node| node.uid.clone()).collect()
        };
        let (parallels, sim) = (of(&data.parallels), of(&data.sim));
        for uid in uids() {
            assert!(
                parallels.contains(uid) || sim.contains(uid),
                "{uid} is no node of the map"
            );
        }
        assert_eq!(uids().filter(|uid| parallels.contains(*uid)).count(), 1391);
    }
}
