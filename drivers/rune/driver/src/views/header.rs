// SPDX-License-Identifier: AGPL-3.0-or-later

//! The bar across the top of every page (`lib/components/AppHeader.svelte`,
//! with `AppLogo.svelte`): onspot's navigation on the left (new session, the
//! five sections, light or dark), then the page's own title and controls.
//!
//! Each page draws its own bar, so Practice keeps it above the attempt stack
//! and puts its prompt and recording controls in it. Whenever the bar is
//! narrow (phones, or a window shared with the Feedback column), the
//! navigation folds into one menu at its end. On phones the bar sits at the
//! bottom of the screen, under the thumb, and a page can give it a second
//! row (`below`; Practice: the prompt above, every button below), which the
//! navigation menu then starts.
//!
//! Every page but Practice starts its heading with a Back key.

use std::sync::LazyLock;

use rune::{Color, El, Icon, TextStyle, col, el, icon, row, text};
use rune_kit::Placement;

use super::menu::{self, Menu, MenuRow, RowTone};
use crate::app::{NEW_SESSION, Screen, State};
use crate::desk::controls::{Key, KeyVariant};
use crate::desk::lucide;
use crate::desk::palette::{Appearance, mix, rgba};
use crate::theme::Theme;

/// From this window width down, the phone layout (`@media (max-width: 640px)`).
pub const PHONE_MAX_WIDTH: f32 = 640.0;

/// Below this width of its content, the bar folds its navigation into one
/// menu (`@container app-header (width < 900px)`).
const FOLD_BELOW: f32 = 900.0;

/// The band every part of a row is centred in (`--bar-band`); 40px on phones,
/// where Practice's round main action sets it.
const BAR_BAND: f32 = 48.0;
const PHONE_BAR_BAND: f32 = 40.0;

/// `--page-gutter`: the page's side margin, 12px on phones.
pub const PAGE_GUTTER: f32 = 28.0;
pub const PHONE_PAGE_GUTTER: f32 = 12.0;

/// The bar's vertical padding (`0.5rem`; `0.25rem` on phones).
const PADDING_Y: f32 = 8.0;
const PHONE_PADDING_Y: f32 = 4.0;

/// Between the parts of a row (`gap: 0.75rem`; `0.5rem` when narrow).
const ROW_GAP: f32 = 12.0;
const NARROW_ROW_GAP: f32 = 8.0;

/// Between the navigation's keys (`gap-1`), and around the rule after the logo (`mx-2`).
const NAV_GAP: f32 = 4.0;
const LOGO_RULE_MARGIN: f32 = 8.0;

/// Between the page's own controls (`gap-2`).
const ACTIONS_GAP: f32 = 8.0;

/// The second row (`.app-header-below`): its gap and the room above it.
const BELOW_GAP: f32 = 8.0;
const BELOW_MARGIN_TOP: f32 = 4.0;

/// The rules between the bar's groups (`--divider-height`).
const DIVIDER_HEIGHT: f32 = 20.0;

/// Every key in the bar (`.bar-key`: 32 x 32, no padding).
const BAR_KEY: f32 = 32.0;

/// The logo's width and height (`<AppLogo size={32}>`).
const LOGO_SIZE: f32 = 32.0;

/// The page's title when it has no richer heading (`text-base font-medium`).
const TITLE: TextStyle = TextStyle::new(16.0, 500.0).lh(24.0);

/// The navigation menu's key (`State::open_picker`) and its trigger's.
pub const NAVIGATION_MENU: &str = "navigation-menu";
const NAVIGATION_MENU_TRIGGER: &str = "navigation-menu-trigger";

/// The five sections, in the bar's order, with their icons.
const SECTIONS: [(Screen, &Icon); 5] = [
    (Screen::Practice, &lucide::MIC),
    (Screen::History, &lucide::HISTORY),
    (Screen::Insights, &lucide::BAR_CHART_3),
    (Screen::Settings, &lucide::SETTINGS_2),
    (Screen::About, &lucide::INFO),
];

/// onspot's mark, the v2 circle icon, drawn in one ink as the brand asks.
/// The light and dark files differ in the beam's strength, so each theme
/// draws its own (`static/app-icon-circle-*-tile.svg`, as AppLogo masks them).
static LOGO_LIGHT: LazyLock<Icon> = LazyLock::new(|| {
    logo_mask(
        "onspot-logo-light",
        include_str!("../../../../../static/app-icon-circle-light-tile.svg"),
    )
});
static LOGO_DARK: LazyLock<Icon> = LazyLock::new(|| {
    logo_mask(
        "onspot-logo-dark",
        include_str!("../../../../../static/app-icon-circle-dark-tile.svg"),
    )
});

/// What the logo file's `currentColor` stands for while it serves as a mask:
/// any opaque colour, since only how much of each pixel it covers counts.
const LOGO_MASK_INK: &str = "#000000";

/// A brand file as AppLogo uses it: a CSS mask over the text colour, so only
/// its coverage counts (its gradients fade the beam and the pool).
///
/// Rune draws a colour icon as its silhouette in the element's colour
/// (`icon_one_color`), which is the same thing. Fixing `currentColor` to one
/// colour makes the file a colour icon, so Rune's full SVG renderer draws it.
/// The monochrome subset would fill the gradient shapes solid and stop at
/// the file's `<title>` text.
fn logo_mask(name: &'static str, svg: &'static str) -> Icon {
    let resolved = svg.replace("currentColor", LOGO_MASK_INK);
    Icon::svg(name, Box::leak(resolved.into_boxed_str()))
}

/// Where the bar is drawn: how wide it is, and whether the window is a phone's.
#[derive(Clone, Copy, Debug)]
pub struct BarSpace {
    /// The bar's own width, in points.
    pub width: f32,
    /// A phone-wide window (`@media (max-width: 640px)`).
    pub phone: bool,
}

impl BarSpace {
    /// The bar across a page `width` points wide, in a window `window_width` wide.
    pub fn new(width: f32, window_width: f32) -> Self {
        Self {
            width,
            phone: window_width <= PHONE_MAX_WIDTH,
        }
    }

    /// `--page-gutter`.
    pub fn gutter(self) -> f32 {
        if self.phone {
            PHONE_PAGE_GUTTER
        } else {
            PAGE_GUTTER
        }
    }

    /// `--bar-band`.
    fn band(self) -> f32 {
        if self.phone { PHONE_BAR_BAND } else { BAR_BAND }
    }

    /// The navigation is folded into one menu: the bar's content box is under 900px.
    fn narrow(self) -> bool {
        self.width - 2.0 * self.gutter() < FOLD_BELOW
    }
}

/// The page's heading in the bar.
pub enum Heading {
    /// The page's name.
    Title(String),
    /// Richer content (Practice: the prompt and the session line).
    Content(El),
}

/// A page's bar being described; `build` draws it.
pub struct AppHeader {
    space: BarSpace,
    heading: Heading,
    actions: Option<El>,
    below: Option<El>,
}

impl AppHeader {
    pub fn new(space: BarSpace, heading: Heading) -> Self {
        Self {
            space,
            heading,
            actions: None,
            below: None,
        }
    }

    /// The page's own controls, at the end of the bar.
    pub fn actions(mut self, actions: El) -> Self {
        self.actions = Some(actions);
        self
    }

    /// A second row inside the bar, after the navigation menu (Practice on phones).
    pub fn below(mut self, below: El) -> Self {
        self.below = Some(below);
        self
    }

    pub fn build(self, state: &State, theme: &Theme) -> El {
        let space = self.space;
        let band = space.band();
        let narrow = space.narrow();

        let mut first_row = row()
            .key("app-header-row")
            .w_full()
            .items_start()
            .gap(if narrow { NARROW_ROW_GAP } else { ROW_GAP });
        if !narrow {
            first_row = first_row
                .child(navigation(state, theme, band))
                .child(divider(theme, "nav-divider", (band - DIVIDER_HEIGHT) / 2.0));
        }
        if state.screen != Screen::Practice {
            first_row = first_row.child(bar_band(band, "back-band").child(back_key(theme)));
        }
        first_row = first_row.child(heading(theme, self.heading, band));
        if let Some(actions) = self.actions {
            first_row = first_row.child(bar_band(band, "actions").gap(ACTIONS_GAP).child(actions));
        }
        if narrow && self.below.is_none() {
            first_row = first_row.child(bar_band(band, "app-menu").child(menu_key(theme)));
        }

        let mut bar = col().key("app-header").w_full().child(first_row);
        if let Some(below) = self.below {
            bar = bar.child(
                row()
                    .key("app-header-below")
                    .w_full()
                    .center_y()
                    .gap(BELOW_GAP)
                    .min_h(band)
                    .mt(BELOW_MARGIN_TOP)
                    .child(bar_band(band, "app-menu").child(menu_key(theme)))
                    .child(below),
            );
        }

        surface(theme, space, bar)
    }
}

/// The navigation menu, mounted into the root's overlays while it is open.
/// It opens below the bar's end on a desktop, above the second row's start on
/// a phone.
pub fn navigation_menu(state: &State, theme: &Theme, space: BarSpace, layer: &mut Vec<El>) {
    let placement = if space.phone {
        Placement::TopStart
    } else {
        Placement::BottomEnd
    };
    let theme_row = appearance_switch(theme);
    let sections = SECTIONS
        .iter()
        .enumerate()
        .map(|(index, &(screen, glyph))| {
            let mut section = MenuRow::new(
                format!("menu-{}", screen.key()),
                screen.title(),
                move |state: &mut State, _| state.show(screen),
            )
            .icon(glyph);
            if state.screen == screen {
                section = section.tone(RowTone::Primary);
            }
            if index == SECTIONS.len() - 1 {
                section = section.divider_bottom();
            }
            section
        });

    Menu::new(NAVIGATION_MENU, NAVIGATION_MENU_TRIGGER)
        .placement(placement)
        .row(
            MenuRow::new("menu-new-session", "New session", |state: &mut State, _| {
                start_new_session(state)
            })
            .icon(&lucide::PLUS)
            .divider_bottom(),
        )
        .rows(sections)
        .row(
            MenuRow::new(
                "menu-appearance",
                theme_row.label,
                move |state: &mut State, _| state.device.set_appearance(theme_row.switch_to),
            )
            .icon(theme_row.icon),
        )
        .build(state, theme, layer);
}

/// A strip cut from the desk's own paper, quiet next to the page: transparent,
/// a hairline seam on its lower edge and a highlight under it (on phones the
/// bar is at the bottom, its seam on top).
fn surface(theme: &Theme, space: BarSpace, bar: El) -> El {
    let palette = &theme.palette;
    let gutter = space.gutter();
    let dark = theme.is_dark();

    let (padding_top, padding_bottom) = if space.phone {
        (PHONE_PADDING_Y, PHONE_PADDING_Y)
    } else {
        (PADDING_Y, PADDING_Y)
    };
    let bar = bar.pt(padding_top).pb(padding_bottom).px(gutter);

    // `box-shadow: 0 1px 0 color-mix(in srgb, white 40%, transparent)`;
    // at night `rgba(255, 245, 225, 0.07)` (0.06 on phones).
    let highlight = match (dark, space.phone) {
        (false, _) => mix(Color::TRANSPARENT, Color::WHITE, 0.4),
        (true, false) => rgba(255, 245, 225, 0.07),
        (true, true) => rgba(255, 245, 225, 0.06),
    };
    let seam = line("seam", palette.border);
    let glint = line("highlight", highlight);
    let bar = if space.phone {
        bar.pt(padding_top + 1.0)
            .child(seam.pin(Some(0.0), Some(0.0), Some(0.0), None))
            .child(glint.pin(Some(0.0), Some(-1.0), Some(0.0), None))
    } else {
        bar.pb(padding_bottom + 1.0)
            .child(seam.pin(Some(0.0), None, Some(0.0), Some(0.0)))
            .child(glint.pin(Some(0.0), None, Some(0.0), Some(-1.0)))
    };

    // At night the bar's own top edge catches a little light too
    // (`inset 0 1px 0 rgba(255, 245, 225, 0.04)`).
    if dark && !space.phone {
        bar.child(line("top-light", rgba(255, 245, 225, 0.04)).pin(
            Some(0.0),
            Some(0.0),
            Some(0.0),
            None,
        ))
    } else {
        bar
    }
}

/// A one-point line across the bar.
fn line(key: &'static str, color: Color) -> El {
    el().key(key).h(1.0).fill(color).a11y_hidden()
}

/// A part of the row centred in the band (`.bar-band`).
fn bar_band(band: f32, key: &'static str) -> El {
    row().key(key).h(band).center_y()
}

/// The rule between the bar's groups (`.nav-divider`).
fn divider(theme: &Theme, key: &'static str, margin_y: f32) -> El {
    el().key(key)
        .w(1.0)
        .h(DIVIDER_HEIGHT)
        .mt(margin_y)
        .mb(margin_y)
        .fill(theme.palette.border)
        .a11y_hidden()
}

/// The navigation: the logo, New session, the five sections and light or dark.
/// The sections are the bar's only raised keys, so a raised key always means
/// "go there"; New session and the theme are actions, drawn flat.
fn navigation(state: &State, theme: &Theme, band: f32) -> El {
    let logo: &'static Icon = match theme.appearance {
        Appearance::Light => &LOGO_LIGHT,
        Appearance::Dark => &LOGO_DARK,
    };

    let mut nav = bar_band(band, "app-nav")
        .gap(NAV_GAP)
        .role("navigation")
        .label("Primary navigation")
        .child(
            icon(logo, LOGO_SIZE)
                .key("app-logo")
                .color(theme.palette.foreground)
                .icon_one_color()
                .role("img")
                .label("onspot"),
        )
        .child(
            divider(theme, "logo-divider", 0.0)
                .ml(LOGO_RULE_MARGIN)
                .mr(LOGO_RULE_MARGIN),
        )
        .child(new_session_key(theme));
    for &(screen, glyph) in &SECTIONS {
        nav = nav.child(section_key(state, theme, screen, glyph));
    }
    nav.child(appearance_key(theme))
}

/// One of the bar's keys: 32 x 32 (the touch floor under a finger), muted
/// ink that turns to the page's ink under the pointer.
fn bar_key(theme: &Theme, variant: KeyVariant, glyph: &'static Icon, name: &str) -> Key {
    Key::new(variant)
        .icon(glyph)
        .size(BAR_KEY, BAR_KEY)
        .touch_target()
        .ink(theme.palette.muted_foreground)
        .hover_ink(theme.palette.foreground)
        .accessible_name(name)
        .help(name)
}

fn new_session_key(theme: &Theme) -> El {
    bar_key(theme, KeyVariant::Text, &lucide::PLUS, "New session")
        .build(theme, start_new_session)
        .key("new-session")
}

/// A section's key, latched down with the accent's ink and edge on its own page.
fn section_key(state: &State, theme: &Theme, screen: Screen, glyph: &'static Icon) -> El {
    let current = state.screen == screen && state.boot_error.is_none();
    let mut key = bar_key(theme, KeyVariant::Key, glyph, screen.title()).on(current);
    if current {
        key = key.steady_ink(theme.palette.primary);
    }
    key.build(theme, move |state: &mut State| state.show(screen))
        .key(screen.key())
}

/// The light or dark switch: the device's own preference, kept beside the database.
fn appearance_key(theme: &Theme) -> El {
    let switch = appearance_switch(theme);
    bar_key(theme, KeyVariant::Text, switch.icon, switch.label)
        .accessible_name(format!("Switch to {}", switch.label.to_lowercase()))
        .build(theme, move |state: &mut State| {
            state.device.set_appearance(switch.switch_to)
        })
        .key("appearance")
}

/// What the light or dark switch offers from the current appearance.
#[derive(Clone, Copy)]
struct AppearanceSwitch {
    label: &'static str,
    icon: &'static Icon,
    switch_to: Appearance,
}

fn appearance_switch(theme: &Theme) -> AppearanceSwitch {
    match theme.appearance {
        Appearance::Light => AppearanceSwitch {
            label: "Dark appearance",
            icon: &lucide::MOON,
            switch_to: Appearance::Dark,
        },
        Appearance::Dark => AppearanceSwitch {
            label: "Light appearance",
            icon: &lucide::SUN,
            switch_to: Appearance::Light,
        },
    }
}

/// Back: onspot keeps no page history yet, so it returns to Practice, as
/// Svelte's Back does when there is no previous page.
fn back_key(theme: &Theme) -> El {
    bar_key(theme, KeyVariant::Text, &lucide::ARROW_LEFT, "Back")
        .build(theme, |state: &mut State| state.show(Screen::Practice))
        .key("back")
}

/// The navigation folded into one menu, raised like the section keys it folds away.
fn menu_key(theme: &Theme) -> El {
    bar_key(
        theme,
        KeyVariant::Key,
        &lucide::MENU,
        "Open navigation menu",
    )
    .build(theme, |state: &mut State| {
        menu::toggle(state, NAVIGATION_MENU)
    })
    .key(NAVIGATION_MENU_TRIGGER)
}

/// The page's heading, filling the row's middle (`.app-heading`).
fn heading(theme: &Theme, heading: Heading, band: f32) -> El {
    let content = match heading {
        Heading::Title(title) => text(title)
            .key("title")
            .font(TITLE)
            .color(theme.palette.foreground)
            .max_lines(1)
            .role("heading"),
        Heading::Content(content) => content,
    };
    col()
        .key("app-heading")
        .grow(1.0)
        .min_w(0.0)
        .min_h(band)
        .justify_center()
        .child(content)
}

/// Starts a fresh session and shows it (the bar's New session).
fn start_new_session(state: &mut State) {
    state.practice_command(NEW_SESSION);
    state.show(Screen::Practice);
}
