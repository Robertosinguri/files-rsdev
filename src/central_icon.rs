// SPDX-License-Identifier: GPL-3.0-only

use cosmic::widget::icon;
use rustc_hash::FxHashMap;
use std::borrow::Cow;
use std::sync::LazyLock;

include!(concat!(env!("OUT_DIR"), "/central_icons.rs"));

static ICONS_BY_NAME: LazyLock<FxHashMap<&'static str, &'static IconData>> =
    LazyLock::new(|| ICONS.iter().map(|icon| (icon.name, icon)).collect());

static ALIASES_BY_NAME: LazyLock<FxHashMap<&'static str, &'static str>> =
    LazyLock::new(|| ALIASES.iter().copied().collect());

fn icon_data(name: &str, requested_size: u16) -> Option<(u16, &'static [u8])> {
    let name = ALIASES_BY_NAME.get(name).copied().unwrap_or(name);
    let icon = ICONS_BY_NAME.get(name)?;
    icon.sizes
        .iter()
        .find(|entry| entry.0 >= requested_size)
        .or_else(|| icon.sizes.last())
        .copied()
}

pub(crate) fn handle(name: &str, requested_size: u16) -> Option<icon::Handle> {
    let (_, bytes) = icon_data(name, requested_size)?;
    Some(icon::from_svg_bytes(Cow::Borrowed(bytes)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_smallest_size_at_least_requested() {
        assert_eq!(icon_data("folder", 16).map(|(size, _)| size), Some(16));
        assert_eq!(icon_data("folder", 17).map(|(size, _)| size), Some(22));
        assert_eq!(icon_data("folder", 20).map(|(size, _)| size), Some(22));
        assert_eq!(icon_data("folder", 64).map(|(size, _)| size), Some(64));
    }

    #[test]
    fn falls_back_to_largest_size_above_64() {
        for requested in [65, 128, u16::MAX] {
            assert_eq!(
                icon_data("folder", requested).map(|(size, _)| size),
                Some(64)
            );
        }
    }

    #[test]
    fn resolves_aliases_to_canonical_icon() {
        for (alias, target) in [
            ("folder-templates", "folder-template"),
            ("folder-downloads", "folder-download"),
            ("inode-directory", "folder"),
            ("text-plain", "text-x-generic"),
            ("application-x-gzpdf", "application-pdf"),
            ("x-content-blank-cd", "media-optical"),
        ] {
            let alias_data = icon_data(alias, 48).unwrap();
            let target_data = icon_data(target, 48).unwrap();
            assert_eq!(alias_data, target_data, "{alias} -> {target}");
        }
    }

    #[test]
    fn all_aliases_resolve_to_included_icons() {
        for &(alias, target) in ALIASES {
            assert!(icon_data(alias, 64).is_some(), "missing alias {alias}");
            assert!(icon_data(target, 64).is_some(), "missing target {target}");
        }
    }

    #[test]
    fn all_icons_have_every_size() {
        for icon in ICONS {
            assert_eq!(
                icon.sizes
                    .iter()
                    .map(|(size, _)| *size)
                    .collect::<Vec<_>>(),
                [16u16, 22, 24, 32, 48, 64],
                "unexpected sizes for {}",
                icon.name
            );
        }
    }

    #[test]
    fn rejects_unknown_names() {
        assert!(handle("files-rsdev-not-embedded", 64).is_none());
    }
}
