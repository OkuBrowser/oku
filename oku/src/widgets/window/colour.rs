use super::Window;
use crate::{DEFAULT_STYLESHEET, config::enums::Palette};
use gtk::subclass::prelude::*;
#[cfg(feature = "browser")]
use std::hash::{Hash, Hasher};
#[cfg(feature = "browser")]
use webkit2gtk::prelude::WebViewExt;

impl Window {
    pub fn update_color(
        &self,
        #[cfg(feature = "browser")] web_view: Option<&webkit2gtk::WebView>,
        style_manager: &libadwaita::StyleManager,
    ) {
        let imp = self.imp();

        let config = imp.config.imp();
        cfg_select! {
            feature = "browser" => {
                if !config.colour_per_domain() {
                    imp.style_provider
                        .borrow()
                        .load_from_string(DEFAULT_STYLESHEET);
                    if config.palette() != Palette::None {
                        self.update_from_palette(web_view, style_manager, &config.palette());
                    } else if let Some(web_view) = web_view {
                        web_view.set_background_color(if style_manager.is_dark() {
                            &gdk::RGBA::BLACK
                        } else {
                            &gdk::RGBA::WHITE
                        });
                    }
                } else if let Some(web_view) = web_view {
                    self.update_domain_color(web_view, style_manager);
                }
            }
            _ => {
                imp.style_provider
                    .borrow()
                    .load_from_string(DEFAULT_STYLESHEET);
                if config.palette() != Palette::None {
                    self.update_from_palette(style_manager, &config.palette());
                }
            }
        }
    }

    pub fn update_from_palette(
        &self,
        #[cfg(feature = "browser")] web_view: Option<&webkit2gtk::WebView>,
        style_manager: &libadwaita::StyleManager,
        palette_colour: &Palette,
    ) {
        let imp = self.imp();

        let hue = palette_colour.hue();
        let colour_accent_name = match palette_colour {
            Palette::Blue => "blue",
            Palette::Brown => "orange",
            Palette::Green => "green",
            Palette::Orange => "orange",
            Palette::Purple => "purple",
            Palette::Red => "red",
            Palette::Yellow => "yellow",
            Palette::None => "",
        };
        let stylesheet = format!(
            "
            :root {{
                --accent-bg-color: var(--accent-{colour_accent_name});
                --accent-color: oklab(from var(--accent-bg-color) var(--standalone-color-oklab));
                --view-bg-color: hsl({hue}, 100%, 99%);
                --view-fg-color: hsl({hue}, 100%, 12%);
                --window-bg-color: hsl({hue}, 100%, 99%);
                --window-fg-color: hsl({hue}, 100%, 12%);
                --dialog-bg-color: hsl({hue}, 100%, 99%);
                --dialog-fg-color: hsl({hue}, 100%, 12%);
                --popover-bg-color: hsl({hue}, 100%, 99%);
                --popover-fg-color: hsl({hue}, 100%, 12%);
                --card-bg-color: hsl({hue}, 100%, 99%);
                --card-fg-color: hsl({hue}, 100%, 12%);
                --headerbar-bg-color: hsl({hue}, 100%, 96%);
                --headerbar-fg-color: hsl({hue}, 100%, 12%);
                --sidebar-bg-color: hsl({hue}, 100%, 96%);
                --sidebar-fg-color: hsl({hue}, 100%, 12%);
            }}

            @media (prefers-color-scheme: dark) {{
                :root {{
                    --view-bg-color: hsl({hue}, 100%, 12%);
                    --view-fg-color: hsl({hue}, 100%, 98%);
                    --window-bg-color: hsl({hue}, 100%, 14%);
                    --window-fg-color: hsl({hue}, 100%, 98%);
                    --dialog-bg-color: hsl({hue}, 100%, 22%);
                    --dialog-fg-color: hsl({hue}, 100%, 98%);
                    --popover-bg-color: hsl({hue}, 100%, 22%);
                    --popover-fg-color: hsl({hue}, 100%, 98%);
                    --card-bg-color: hsl({hue}, 100%, 8%);
                    --card-fg-color: hsl({hue}, 100%, 98%);
                    --headerbar-bg-color: hsl({hue}, 100%, 19%);
                    --headerbar-fg-color: hsl({hue}, 100%, 98%);
                    --sidebar-bg-color: hsl({hue}, 100%, 19%);
                    --sidebar-fg-color: hsl({hue}, 100%, 98%);
                }}
            }}
                "
        );

        cfg_select! {
            feature = "browser" => {
                let is_dark = style_manager.is_dark();
                let rgba = gdk::RGBA::parse(if is_dark {
                    format!("hsl({hue}, 20%, 8%)")
                } else {
                    format!("hsl({hue}, 100%, 99%)")
                })
                .unwrap_or(if is_dark {
                    gdk::RGBA::BLACK
                } else {
                    gdk::RGBA::WHITE
                });

                if let Some(web_view) = web_view {
                    web_view.set_background_color(&rgba);
                }
            }
            _ => ()
        }

        imp.style_provider
            .borrow()
            .set_prefers_color_scheme(match style_manager.color_scheme() {
                libadwaita::ColorScheme::Default => gtk::InterfaceColorScheme::Default,
                libadwaita::ColorScheme::ForceDark => gtk::InterfaceColorScheme::Dark,
                libadwaita::ColorScheme::ForceLight => gtk::InterfaceColorScheme::Light,
                libadwaita::ColorScheme::PreferDark => gtk::InterfaceColorScheme::Dark,
                libadwaita::ColorScheme::PreferLight => gtk::InterfaceColorScheme::Light,
                _ => gtk::InterfaceColorScheme::Unsupported,
            });

        imp.style_provider
            .borrow()
            .load_from_string(&format!("{DEFAULT_STYLESHEET}{stylesheet}"));
    }

    /// Adapted from Geopard (<https://github.com/ranfdev/Geopard>)
    #[cfg(feature = "browser")]
    pub fn update_domain_color(
        &self,
        web_view: &webkit2gtk::WebView,
        style_manager: &libadwaita::StyleManager,
    ) {
        let imp = self.imp();

        let url = web_view.uri().unwrap_or("about:blank".into());
        let parsed_url = url::Url::parse(&url);
        let domain = parsed_url
            .as_ref()
            .map(|u| u.domain())
            .ok()
            .flatten()
            .unwrap_or(&url)
            .to_string();

        let hash = {
            let mut s = std::collections::hash_map::DefaultHasher::new();
            domain.hash(&mut s);
            s.finish()
        };

        let hue = hash % 360;
        let is_dark = style_manager.is_dark();
        let stylesheet = format!(
            "
            :root {{
                --view-bg-color: hsl({hue}, 100%, 99%);
                --view-fg-color: hsl({hue}, 100%, 12%);
                --window-bg-color: hsl({hue}, 100%, 99%);
                --window-fg-color: hsl({hue}, 100%, 12%);
                --dialog-bg-color: hsl({hue}, 100%, 99%);
                --dialog-fg-color: hsl({hue}, 100%, 12%);
                --popover-bg-color: hsl({hue}, 100%, 99%);
                --popover-fg-color: hsl({hue}, 100%, 12%);
                --card-bg-color: hsl({hue}, 100%, 99%);
                --card-fg-color: hsl({hue}, 100%, 12%);
                --headerbar-bg-color: hsl({hue}, 100%, 96%);
                --headerbar-fg-color: hsl({hue}, 100%, 12%);
                --sidebar-bg-color: hsl({hue}, 100%, 96%);
                --sidebar-fg-color: hsl({hue}, 100%, 12%);
            }}

            @media (prefers-color-scheme: dark) {{
                :root {{
                    --view-bg-color: hsl({hue}, 100%, 12%);
                    --view-fg-color: hsl({hue}, 100%, 98%);
                    --window-bg-color: hsl({hue}, 100%, 14%);
                    --window-fg-color: hsl({hue}, 100%, 98%);
                    --dialog-bg-color: hsl({hue}, 100%, 22%);
                    --dialog-fg-color: hsl({hue}, 100%, 98%);
                    --popover-bg-color: hsl({hue}, 100%, 22%);
                    --popover-fg-color: hsl({hue}, 100%, 98%);
                    --card-bg-color: hsl({hue}, 100%, 8%);
                    --card-fg-color: hsl({hue}, 100%, 98%);
                    --headerbar-bg-color: hsl({hue}, 100%, 19%);
                    --headerbar-fg-color: hsl({hue}, 100%, 98%);
                    --sidebar-bg-color: hsl({hue}, 100%, 19%);
                    --sidebar-fg-color: hsl({hue}, 100%, 98%);
                }}
            }}
                "
        );
        let rgba = gdk::RGBA::parse(if is_dark {
            format!("hsl({hue}, 20%, 8%)")
        } else {
            format!("hsl({hue}, 100%, 99%)")
        })
        .unwrap_or(if is_dark {
            gdk::RGBA::BLACK
        } else {
            gdk::RGBA::WHITE
        });
        web_view.set_background_color(&rgba);

        imp.style_provider
            .borrow()
            .set_prefers_color_scheme(match style_manager.color_scheme() {
                libadwaita::ColorScheme::Default => gtk::InterfaceColorScheme::Default,
                libadwaita::ColorScheme::ForceDark => gtk::InterfaceColorScheme::Dark,
                libadwaita::ColorScheme::ForceLight => gtk::InterfaceColorScheme::Light,
                libadwaita::ColorScheme::PreferDark => gtk::InterfaceColorScheme::Dark,
                libadwaita::ColorScheme::PreferLight => gtk::InterfaceColorScheme::Light,
                _ => gtk::InterfaceColorScheme::Unsupported,
            });

        imp.style_provider
            .borrow()
            .load_from_string(&format!("{DEFAULT_STYLESHEET}{stylesheet}"));
    }
}
