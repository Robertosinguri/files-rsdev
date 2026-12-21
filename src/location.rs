use std::io::ErrorKind;
use std::path::{self, Path, PathBuf};
use std::time::Instant;
use std::{fmt, fs};

use crate::config::{DesktopConfig, IconSizes};
use crate::fl;
use crate::item::{Item, folder_name, item_from_path};
use crate::mounter::MOUNTERS;
use crate::scan::{scan_desktop, scan_network, scan_path, scan_recents};
use crate::trash::{Trash, TrashExt};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AddressError {
    NotFound(PathBuf),
    PermissionDenied(PathBuf),
    Invalid(String),
}

impl AddressError {
    pub fn path(&self) -> Option<&PathBuf> {
        match self {
            Self::NotFound(path) | Self::PermissionDenied(path) => Some(path),
            Self::Invalid(_) => None,
        }
    }
}

fn address_error_for_path(path: PathBuf, err: std::io::Error) -> AddressError {
    match err.kind() {
        ErrorKind::NotFound => AddressError::NotFound(path),
        ErrorKind::PermissionDenied => AddressError::PermissionDenied(path),
        _ => AddressError::Invalid(err.to_string()),
    }
}

/// Checks that a local directory can be opened, so navigation failures can be
/// reported before leaving the current location.
pub fn check_directory_access(path: &Path) -> Result<(), AddressError> {
    fs::read_dir(path)
        .map(|_| ())
        .map_err(|err| address_error_for_path(path.to_path_buf(), err))
}

fn resolve_local_path(path: PathBuf) -> Result<Location, AddressError> {
    match fs::metadata(&path) {
        Ok(metadata) => {
            if metadata.is_dir() {
                check_directory_access(&path)?;
            }
            Ok(Location::Path(path).normalize())
        }
        Err(err) => Err(address_error_for_path(path, err)),
    }
}

/// Text shown in the address bar for a location.
pub fn address_text(location: &Location) -> String {
    match location {
        Location::Desktop(path, ..)
        | Location::Path(path)
        | Location::Search(SearchLocation::Path(path), ..) => {
            path.to_string_lossy().into_owned()
        }
        Location::Network(uri, ..) => uri.clone(),
        Location::Recents
        | Location::Search(SearchLocation::Recents, ..)
        | Location::Trash
        | Location::Search(SearchLocation::Trash, ..) => String::new(),
    }
}

#[derive(Clone, Debug)]
pub struct EditLocation {
    pub base: Location,
    pub text: String,
    pub completions: Option<Vec<(String, PathBuf)>>,
    pub selected: Option<usize>,
}

impl EditLocation {
    /// Absolute local path represented by the current input, without checking
    /// whether it exists. Used for completion and to keep the text stable while
    /// the user types relative or `~` paths.
    pub fn candidate_path(&self) -> Option<PathBuf> {
        let input = self.text.trim();
        if input.is_empty() {
            return None;
        }
        if let Ok(url) = url::Url::parse(input) {
            if url.scheme() == "file" {
                return url.to_file_path().ok();
            }
            return None;
        }
        let path = Location::expand_tilde(PathBuf::from(input));
        if path.is_absolute() {
            Some(path)
        } else {
            let base = self
                .base
                .path_opt()
                .cloned()
                .or_else(dirs::home_dir)
                .unwrap_or_default();
            Some(base.join(path))
        }
    }

    pub fn resolve(&self) -> Result<Location, AddressError> {
        let input = self.text.trim();
        if input.is_empty() {
            return Err(AddressError::Invalid(String::new()));
        }

        if let Ok(url) = url::Url::parse(input) {
            if url.scheme() == "file" {
                let path = url.to_file_path().map_err(|_| AddressError::Invalid(input.to_string()))?;
                return resolve_local_path(path);
            }
            if url.has_host() {
                let uri = input.to_string();
                if let Some((uri, display_name, path_opt)) = MOUNTERS
                    .values()
                    .find_map(|mounter| mounter.dir_info(&uri))
                {
                    return Ok(Location::Network(uri, display_name, path_opt).normalize());
                }
                return Ok(Location::Network(uri.clone(), uri, None).normalize());
            }
            return Err(AddressError::Invalid(input.to_string()));
        }

        let path = Location::expand_tilde(PathBuf::from(input));
        let path = if path.is_absolute() {
            path
        } else {
            let base = self
                .base
                .path_opt()
                .cloned()
                .or_else(dirs::home_dir)
                .unwrap_or_default();
            base.join(path)
        };
        resolve_local_path(path)
    }

    pub fn apply_completion(&mut self, index: usize) {
        if let Some((_, path)) = self.completions.as_ref().and_then(|c| c.get(index)) {
            self.text = path.to_string_lossy().into_owned();
            self.selected = Some(index);
        }
    }

    pub fn select(&mut self, forwards: bool) {
        let Some(completions) = &self.completions else {
            self.selected = None;
            return;
        };
        if completions.is_empty() {
            self.selected = None;
            return;
        }
        let mut selected = if forwards {
            self.selected.and_then(|x| x.checked_add(1)).unwrap_or(0)
        } else {
            self.selected
                .and_then(|x| x.checked_sub(1))
                .unwrap_or(completions.len() - 1)
        };
        if selected >= completions.len() {
            selected = 0;
        }
        let only = completions.len() == 1;
        let path = completions[selected].1.clone();
        self.selected = (!only).then_some(selected);
        self.text = path.to_string_lossy().into_owned();
    }
}

impl From<Location> for EditLocation {
    fn from(location: Location) -> Self {
        Self {
            text: address_text(&location),
            base: location,
            completions: None,
            selected: None,
        }
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Location {
    Desktop(PathBuf, String, DesktopConfig),
    Network(String, String, Option<PathBuf>),
    Path(PathBuf),
    Recents,
    Search(SearchLocation, String, bool, Instant),
    Trash,
}

impl std::fmt::Display for Location {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Desktop(path, display, ..) => {
                write!(f, "{} on display {display}", path.display())
            }
            Self::Network(uri, ..) => write!(f, "{uri}"),
            Self::Path(path) => write!(f, "{}", path.display()),
            Self::Recents => write!(f, "recents"),
            Self::Search(location, term, ..) => {
                write!(f, "search {} for {}", location, term)
            }
            Self::Trash => write!(f, "trash"),
        }
    }
}

impl Location {
    pub fn normalize(&self) -> Self {
        if let Location::Network(uri, ..) = self {
            if !uri.ends_with('/') {
                let mut uri = uri.clone();
                uri.push('/');
                self.with_uri(uri)
            } else {
                self.clone()
            }
        } else if let Some(mut path) = self.path_opt().cloned() {
            // Canonicalize path, if possible
            if let Ok(canonical) = fs::canonicalize(&path) {
                path = canonical;
            }
            // Add trailing slash if location is a directory
            if path.is_dir() {
                path.push("");
            }
            self.with_path(path)
        } else {
            self.clone()
        }
    }

    pub fn ancestors(&self) -> Vec<(Self, String)> {
        self.path_opt().map_or_else(Default::default, |path| {
            path.ancestors()
                .scan(false, |found_home, ancestor| {
                    (!*found_home).then(|| {
                        let (name, is_home) = folder_name(ancestor);
                        *found_home = is_home;
                        (self.with_path(ancestor.to_path_buf()), name)
                    })
                })
                .collect()
        })
    }

    pub const fn path_opt(&self) -> Option<&PathBuf> {
        match self {
            Self::Desktop(path, ..) => Some(path),
            Self::Path(path) => Some(path),
            Self::Search(SearchLocation::Path(path), ..) => Some(path),
            Self::Network(_, _, path) => path.as_ref(),
            _ => None,
        }
    }

    pub(crate) fn into_path_opt(self) -> Option<PathBuf> {
        match self {
            Self::Desktop(path, ..) => Some(path),
            Self::Path(path) => Some(path),
            Self::Search(SearchLocation::Path(path), ..) => Some(path),
            Self::Network(_, _, path) => path,
            _ => None,
        }
    }

    pub fn with_path(&self, path: PathBuf) -> Self {
        let path = Self::expand_tilde(path);
        match self {
            Self::Desktop(_, display, desktop_config) => {
                Self::Desktop(path, display.clone(), *desktop_config)
            }
            Self::Path(..) => Self::Path(path),
            Self::Search(SearchLocation::Path(_), term, show_hidden, time) => Self::Search(
                SearchLocation::Path(path),
                term.clone(),
                *show_hidden,
                *time,
            ),

            other => other.clone(),
        }
    }

    pub fn with_uri(&self, uri: String) -> Self {
        if let Self::Network(_, name, path) = self {
            Self::Network(uri, name.clone(), path.clone())
        } else {
            self.clone()
        }
    }

    pub fn scan(&self, sizes: IconSizes) -> (Option<Box<Item>>, Vec<Item>) {
        let items = match self {
            Self::Desktop(path, display, desktop_config) => {
                scan_desktop(path, display, *desktop_config, sizes)
            }
            Self::Path(path) => scan_path(path, sizes),
            Self::Search(..) => {
                // Search is done incrementally
                Vec::new()
            }
            Self::Trash => Trash::scan(sizes),
            Self::Recents => scan_recents(sizes),
            Self::Network(uri, _, _) => scan_network(uri, sizes),
        };
        let parent_item_opt = match self.path_opt() {
            Some(path) => match item_from_path(path, sizes) {
                Ok(item) => Some(Box::new(item)),
                Err(err) => {
                    log::warn!("failed to get item for {}: {}", path.display(), err);
                    None
                }
            },
            //TODO: support other locations?
            None => None,
        };
        (parent_item_opt, items)
    }

    pub fn title(&self) -> String {
        match self {
            Self::Desktop(path, _, _) => {
                let (name, _) = folder_name(path);
                name
            }
            Self::Path(path) => {
                let (name, _) = folder_name(path);
                name
            }
            Self::Search(location, term, ..) => {
                let name = match location {
                    SearchLocation::Path(path) => folder_name(path).0,
                    SearchLocation::Trash => fl!("trash"),
                    SearchLocation::Recents => fl!("recents"),
                };

                //TODO: translate
                format!("Search \"{term}\": {name}")
            }
            Self::Trash => {
                fl!("trash")
            }
            Self::Recents => {
                fl!("recents")
            }
            Self::Network(display_name, ..) => display_name.clone(),
        }
    }

    /// Expand a path that starts with "~" with the
    /// user's home directory
    pub fn expand_tilde(path: PathBuf) -> PathBuf {
        let mut components = path.components();
        match components.next() {
            Some(path::Component::Normal(os_str)) if os_str == "~" => {
                if let Some(home) = dirs::home_dir() {
                    home.join(components.as_path())
                } else {
                    path
                }
            }
            _ => path,
        }
    }

    pub fn is_trash(&self) -> bool {
        matches!(
            self,
            Location::Trash | Location::Search(SearchLocation::Trash, ..)
        )
    }

    pub fn is_recents(&self) -> bool {
        matches!(
            self,
            Location::Recents | Location::Search(SearchLocation::Recents, ..)
        )
    }

    /// Returns true if this location supports paste operations (not Trash)
    pub fn supports_paste(&self) -> bool {
        matches!(
            self,
            Self::Desktop(..)
                | Self::Path(..)
                | Self::Search(..)
                | Self::Recents
                | Self::Network(_, _, Some(_))
        )
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum SearchLocation {
    Path(PathBuf),
    Recents,
    Trash,
}

impl std::fmt::Display for SearchLocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Path(path) => write!(f, "{}", path.display()),
            Self::Recents => write!(f, "recents"),
            Self::Trash => write!(f, "trash"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edit(base: &Location, text: &str) -> EditLocation {
        EditLocation {
            base: base.clone(),
            text: text.to_string(),
            completions: None,
            selected: None,
        }
    }

    fn temp_dir() -> std::io::Result<tempfile::TempDir> {
        tempfile::tempdir()
    }

    #[test]
    fn resolves_absolute_and_relative_paths() -> std::io::Result<()> {
        let temp = temp_dir()?;
        let child = temp.path().join("child");
        fs::create_dir(&child)?;
        let base = Location::Path(temp.path().to_path_buf());

        let expected = fs::canonicalize(&child)?;
        let absolute = edit(&base, child.to_str().unwrap()).resolve().unwrap();
        let relative = edit(&base, "child").resolve().unwrap();
        assert_eq!(
            absolute.path_opt().and_then(|path| fs::canonicalize(path).ok()),
            Some(expected.clone())
        );
        assert_eq!(
            relative.path_opt().and_then(|path| fs::canonicalize(path).ok()),
            Some(expected)
        );
        Ok(())
    }

    #[test]
    fn resolves_tilde_against_home() -> std::io::Result<()> {
        let temp = temp_dir()?;
        let base = Location::Path(temp.path().to_path_buf());
        if let Some(home) = dirs::home_dir() {
            let resolved = edit(&base, "~").resolve().unwrap();
            let expected = Location::Path(home).normalize();
            assert_eq!(
                resolved.path_opt().map(PathBuf::as_path),
                expected.path_opt().map(PathBuf::as_path)
            );
        }
        Ok(())
    }

    #[test]
    fn resolves_file_url_with_encoded_space() -> std::io::Result<()> {
        let temp = temp_dir()?;
        let folder = temp.path().join("with space");
        fs::create_dir(&folder)?;
        let url = url::Url::from_file_path(&folder).unwrap();
        let base = Location::Path(temp.path().to_path_buf());
        let resolved = edit(&base, url.as_str()).resolve().unwrap();
        assert_eq!(
            resolved
                .path_opt()
                .and_then(|path| fs::canonicalize(path).ok()),
            Some(fs::canonicalize(&folder)?)
        );
        Ok(())
    }

    #[test]
    fn reports_missing_path() -> std::io::Result<()> {
        let temp = temp_dir()?;
        let missing = temp.path().join("missing");
        let base = Location::Path(temp.path().to_path_buf());
        let err = edit(&base, missing.to_str().unwrap()).resolve().unwrap_err();
        assert!(matches!(err, AddressError::NotFound(_)));
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn reports_permission_denied_for_locked_directory() -> std::io::Result<()> {
        use std::os::unix::fs::PermissionsExt;

        if crate::elevate::is_root() {
            return Ok(());
        }

        let temp = temp_dir()?;
        let locked = temp.path().join("locked");
        fs::create_dir(&locked)?;
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o000))?;
        let base = Location::Path(temp.path().to_path_buf());
        let result = edit(&base, locked.to_str().unwrap()).resolve();
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o755))?;
        assert!(matches!(result, Err(AddressError::PermissionDenied(_))));
        Ok(())
    }
}
