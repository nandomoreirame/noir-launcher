use std::path::Path;

use gtk4::{gdk, gdk_pixbuf::Pixbuf, IconTheme, Image};

const APP_ICON_SIZE: i32 = 28;
const FALLBACK_ICON: &str = "application-x-executable";

#[derive(Debug, PartialEq, Eq)]
enum IconSource<'a> {
    Theme(&'a str),
    File(&'a Path),
}

fn classify_icon(value: &str) -> IconSource<'_> {
    let path = Path::new(value);
    if path.is_absolute() {
        IconSource::File(path)
    } else {
        IconSource::Theme(value)
    }
}

pub fn app_icon(value: Option<&str>, display: &gdk::Display) -> Image {
    if let Some(value) = value {
        match classify_icon(value) {
            IconSource::Theme(name) if IconTheme::for_display(display).has_icon(name) => {
                return themed_icon(name);
            }
            IconSource::File(path) if path.is_file() => {
                if let Ok(pixbuf) =
                    Pixbuf::from_file_at_scale(path, APP_ICON_SIZE, APP_ICON_SIZE, true)
                {
                    return Image::from_paintable(Some(&gdk::Texture::for_pixbuf(&pixbuf)));
                }
            }
            _ => {}
        }
    }
    themed_icon(FALLBACK_ICON)
}

fn themed_icon(name: &str) -> Image {
    let image = Image::from_icon_name(name);
    image.set_pixel_size(APP_ICON_SIZE);
    image
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_theme_names_and_absolute_icon_paths() {
        assert_eq!(classify_icon("firefox"), IconSource::Theme("firefox"));
        let path = "/usr/share/pixmaps/x.png";
        assert_eq!(classify_icon(path), IconSource::File(Path::new(path)));
    }

    #[test]
    fn treats_relative_paths_as_theme_names() {
        assert_eq!(
            classify_icon("relative/icon.png"),
            IconSource::Theme("relative/icon.png")
        );
    }
}
