//! joust's theme catalog and the widget styles built on top of it.
//!
//! Each [`ThemeId`] maps to an iced [`Theme`] (three custom palettes plus six
//! of iced's built-ins) and carries the extra colours iced does not model:
//! SQL syntax colours and chart colours.
//!
//! Views style every widget through the functions here rather than inline,
//! so the same kind of control looks the same everywhere.

use iced::border::Radius;
use iced::overlay::menu;
use iced::theme::palette;
use iced::widget::{
    button, container, pane_grid, pick_list, progress_bar, text, text_editor, text_input,
};
use iced::{Border, Color, Font, Padding, Shadow, Theme, Vector, color, font};
use serde::{Deserialize, Serialize};

/// Headings, labels and emphasis.
///
/// Bold rather than semibold: when the default sans-serif family is not
/// installed, cosmic-text's fallback only takes faces of the exact weight
/// asked for, and the common fallbacks (Noto Sans, DejaVu Sans, Liberation
/// Sans) ship regular and bold only, so semibold text landed on whatever
/// 600-weight face was installed, often a serif.
pub const BOLD: Font = Font {
    weight: font::Weight::Bold,
    ..Font::DEFAULT
};

/// Text size of an empty-state card's title.
pub const TITLE_SIZE: f32 = 20.0;
/// Text size of a dialog, screen or panel heading.
pub const HEADING_SIZE: f32 = 17.0;

/// Corner radius of controls: buttons, list rows, tabs, inputs, pick lists
/// and banners.
pub const RADIUS: f32 = 6.0;
/// Corner radius of badges and tooltips.
pub const BADGE_RADIUS: f32 = 4.0;
/// Corner radius of cards and dialogs.
pub const CARD_RADIUS: f32 = 8.0;

/// Every theme joust ships with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum ThemeId {
    #[default]
    JoustLight,
    JoustDark,
    LanceMidnight,
    Nord,
    Dracula,
    SolarizedLight,
    GruvboxDark,
    TokyoNight,
    CatppuccinMocha,
}

/// Colours used by the SQL highlighter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SyntaxColors {
    pub keyword: Color,
    pub function: Color,
    pub string: Color,
    pub number: Color,
    pub comment: Color,
    pub operator: Color,
}

impl ThemeId {
    pub const ALL: [ThemeId; 9] = [
        ThemeId::JoustLight,
        ThemeId::JoustDark,
        ThemeId::LanceMidnight,
        ThemeId::Nord,
        ThemeId::Dracula,
        ThemeId::SolarizedLight,
        ThemeId::GruvboxDark,
        ThemeId::TokyoNight,
        ThemeId::CatppuccinMocha,
    ];

    /// Display name.
    pub fn name(self) -> &'static str {
        match self {
            ThemeId::JoustLight => "Joust Light",
            ThemeId::JoustDark => "Joust Dark",
            ThemeId::LanceMidnight => "Lance Midnight",
            ThemeId::Nord => "Nord",
            ThemeId::Dracula => "Dracula",
            ThemeId::SolarizedLight => "Solarized Light",
            ThemeId::GruvboxDark => "Gruvbox Dark",
            ThemeId::TokyoNight => "Tokyo Night",
            ThemeId::CatppuccinMocha => "Catppuccin Mocha",
        }
    }

    /// Whether the theme has a dark background.
    pub fn is_dark(self) -> bool {
        !matches!(self, ThemeId::JoustLight | ThemeId::SolarizedLight)
    }

    /// Builds the iced theme.
    pub fn to_theme(self) -> Theme {
        use iced::theme::Palette;
        match self {
            ThemeId::JoustLight => Theme::custom(
                self.name(),
                Palette {
                    background: color!(0xffffff),
                    text: color!(0x1f1f1f),
                    primary: color!(0xf2c200),
                    success: color!(0x2e9d5b),
                    warning: color!(0xd98e04),
                    danger: color!(0xd64545),
                },
            ),
            ThemeId::JoustDark => Theme::custom(
                self.name(),
                Palette {
                    background: color!(0x1b1b1d),
                    text: color!(0xe8e8e6),
                    primary: color!(0xffd84d),
                    success: color!(0x4cc38a),
                    warning: color!(0xf0a020),
                    danger: color!(0xf16a6a),
                },
            ),
            ThemeId::LanceMidnight => Theme::custom(
                self.name(),
                Palette {
                    background: color!(0x0e1022),
                    text: color!(0xe4e6f5),
                    primary: color!(0x8b7cf6),
                    success: color!(0x3dd68c),
                    warning: color!(0xf5b84c),
                    danger: color!(0xf2677e),
                },
            ),
            ThemeId::Nord => Theme::Nord,
            ThemeId::Dracula => Theme::Dracula,
            ThemeId::SolarizedLight => Theme::SolarizedLight,
            ThemeId::GruvboxDark => Theme::GruvboxDark,
            ThemeId::TokyoNight => Theme::TokyoNight,
            ThemeId::CatppuccinMocha => Theme::CatppuccinMocha,
        }
    }

    /// SQL syntax colours tuned for the theme's background.
    pub fn syntax(self) -> SyntaxColors {
        match self {
            ThemeId::JoustLight => SyntaxColors {
                keyword: color!(0x0b57d0),
                function: color!(0x8430ce),
                string: color!(0x1a7f37),
                number: color!(0xb35900),
                comment: color!(0x8a8a8a),
                operator: color!(0x5c5c5c),
            },
            ThemeId::JoustDark => SyntaxColors {
                keyword: color!(0xffd84d),
                function: color!(0x82aaff),
                string: color!(0x9ece6a),
                number: color!(0xff9e64),
                comment: color!(0x7a7a7a),
                operator: color!(0xb8b8b8),
            },
            ThemeId::LanceMidnight => SyntaxColors {
                keyword: color!(0xa99bff),
                function: color!(0x5ccfe6),
                string: color!(0x3dd68c),
                number: color!(0xf5b84c),
                comment: color!(0x6b6f99),
                operator: color!(0xb5b8d6),
            },
            ThemeId::Nord => SyntaxColors {
                keyword: color!(0x81a1c1),
                function: color!(0x88c0d0),
                string: color!(0xa3be8c),
                number: color!(0xb48ead),
                comment: color!(0x7b88a1),
                operator: color!(0xd8dee9),
            },
            ThemeId::Dracula => SyntaxColors {
                keyword: color!(0xff79c6),
                function: color!(0x50fa7b),
                string: color!(0xf1fa8c),
                number: color!(0xbd93f9),
                comment: color!(0x7c86b8),
                operator: color!(0xf8f8f2),
            },
            ThemeId::SolarizedLight => SyntaxColors {
                // Solarized's green and cyan, darkened to reach 3:1+
                // contrast on its light background (canonical: 2.97, 2.93).
                keyword: color!(0x6c7f00),
                function: color!(0x268bd2),
                string: color!(0x1f8079),
                number: color!(0xd33682),
                comment: color!(0x93a1a1),
                operator: color!(0x657b83),
            },
            ThemeId::GruvboxDark => SyntaxColors {
                keyword: color!(0xfb4934),
                function: color!(0xfabd2f),
                string: color!(0xb8bb26),
                number: color!(0xd3869b),
                comment: color!(0x928374),
                operator: color!(0xebdbb2),
            },
            ThemeId::TokyoNight => SyntaxColors {
                keyword: color!(0xbb9af7),
                function: color!(0x7aa2f7),
                string: color!(0x9ece6a),
                number: color!(0xff9e64),
                comment: color!(0x5f6996),
                operator: color!(0x89ddff),
            },
            ThemeId::CatppuccinMocha => SyntaxColors {
                keyword: color!(0xcba6f7),
                function: color!(0x89b4fa),
                string: color!(0xa6e3a1),
                number: color!(0xfab387),
                comment: color!(0x7f849c),
                operator: color!(0x94e2d5),
            },
        }
    }

    /// The single-series chart colour.
    ///
    /// Slot 1 of the validated reference categorical palette, stepped for the
    /// theme's mode; it clears 3:1 contrast on every theme surface above.
    pub fn series(self) -> Color {
        if self.is_dark() {
            color!(0x3987e5)
        } else {
            color!(0x2a78d6)
        }
    }
}

impl std::fmt::Display for ThemeId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// Linear blend of `a` towards `b` by `t` (0 = `a`, 1 = `b`).
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    Color {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}

/// Secondary text colour (labels, hints).
pub fn muted(theme: &Theme) -> Color {
    let palette = theme.extended_palette();
    mix(
        palette.background.base.text,
        palette.background.base.color,
        0.42,
    )
}

/// Faint text colour (types, row numbers).
pub fn faint(theme: &Theme) -> Color {
    let palette = theme.extended_palette();
    mix(
        palette.background.base.text,
        palette.background.base.color,
        0.6,
    )
}

/// Hairline divider colour.
pub fn divider(theme: &Theme) -> Color {
    let palette = theme.extended_palette();
    mix(
        palette.background.base.text,
        palette.background.base.color,
        0.86,
    )
}

/// Background of chrome surfaces (sidebar, toolbars, headers).
pub fn chrome(theme: &Theme) -> Color {
    let palette = theme.extended_palette();
    mix(
        palette.background.base.color,
        palette.background.base.text,
        0.035,
    )
}

/// Background for hovered rows and list items.
pub fn hover(theme: &Theme) -> Color {
    let palette = theme.extended_palette();
    mix(
        palette.background.base.color,
        palette.background.base.text,
        0.07,
    )
}

/// Label colour of disabled buttons: [`muted`], or nearer the text colour
/// where the theme's own text contrast is low (Solarized Light), so it
/// keeps 3:1 on the disabled surface ([`chrome`]).
pub fn disabled_text(theme: &Theme) -> Color {
    let palette = theme.extended_palette();
    let (text, background) = (palette.background.base.text, palette.background.base.color);
    let surface = chrome(theme);
    [0.42, 0.32, 0.22, 0.12]
        .into_iter()
        .map(|amount| mix(text, background, amount))
        .find(|color| color.relative_contrast(surface) >= 3.0)
        .unwrap_or(text)
}

/// Background for pressed buttons and rows: a step past [`hover`].
pub fn pressed(theme: &Theme) -> Color {
    let palette = theme.extended_palette();
    mix(
        palette.background.base.color,
        palette.background.base.text,
        0.12,
    )
}

/// Background for selected rows and cells.
pub fn selection(theme: &Theme) -> Color {
    let palette = theme.extended_palette();
    Color {
        a: 0.22,
        ..palette.primary.base.color
    }
}

// ---------------------------------------------------------------------------
// Text styles
// ---------------------------------------------------------------------------

/// Secondary text (labels, hints).
pub fn muted_text(theme: &Theme) -> text::Style {
    text::Style {
        color: Some(muted(theme)),
    }
}

/// Faint text (types, row numbers, notes).
pub fn faint_text(theme: &Theme) -> text::Style {
    text::Style {
        color: Some(faint(theme)),
    }
}

/// A passed check.
pub fn success_text(theme: &Theme) -> text::Style {
    text::Style {
        color: Some(theme.extended_palette().success.base.color),
    }
}

/// A check that needs attention.
pub fn warning_text(theme: &Theme) -> text::Style {
    text::Style {
        color: Some(theme.extended_palette().warning.base.color),
    }
}

/// An inline error.
pub fn danger_text(theme: &Theme) -> text::Style {
    text::Style {
        color: Some(theme.extended_palette().danger.base.color),
    }
}

// ---------------------------------------------------------------------------
// Container styles
// ---------------------------------------------------------------------------

/// Main application background.
pub fn app(theme: &Theme) -> container::Style {
    let palette = theme.extended_palette();
    container::Style {
        background: Some(palette.background.base.color.into()),
        text_color: Some(palette.background.base.text),
        ..container::Style::default()
    }
}

/// Sidebar / toolbar chrome.
pub fn chrome_panel(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(chrome(theme).into()),
        ..app(theme)
    }
}

/// Top bar: chrome with a divider underneath.
pub fn top_bar(theme: &Theme) -> container::Style {
    container::Style {
        border: Border {
            color: divider(theme),
            width: 0.0,
            radius: Radius::default(),
        },
        ..chrome_panel(theme)
    }
}

/// A bordered card on the main background.
pub fn card(theme: &Theme) -> container::Style {
    let palette = theme.extended_palette();
    container::Style {
        background: Some(palette.background.base.color.into()),
        text_color: Some(palette.background.base.text),
        border: Border {
            color: divider(theme),
            width: 1.0,
            radius: CARD_RADIUS.into(),
        },
        ..container::Style::default()
    }
}

/// Card lifted slightly off the chrome background.
pub fn raised_card(theme: &Theme) -> container::Style {
    container::Style {
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.12),
            offset: Vector::new(0.0, 1.0),
            blur_radius: 4.0,
        },
        ..card(theme)
    }
}

/// A dialog: a card floating over the window.
pub fn dialog(theme: &Theme) -> container::Style {
    container::Style {
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.25),
            offset: Vector::new(0.0, 8.0),
            blur_radius: 28.0,
        },
        ..card(theme)
    }
}

/// The dimmed window behind a dialog.
pub fn backdrop(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Color::from_rgba(0.0, 0.0, 0.0, 0.45).into()),
        ..container::Style::default()
    }
}

/// Small rounded pill (type badges, counters).
pub fn badge(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(hover(theme).into()),
        text_color: Some(muted(theme)),
        border: Border {
            radius: BADGE_RADIUS.into(),
            ..Border::default()
        },
        ..container::Style::default()
    }
}

/// Accent-tinted pill (index badges, vector columns).
pub fn accent_badge(theme: &Theme) -> container::Style {
    let palette = theme.extended_palette();
    container::Style {
        background: Some(selection(theme).into()),
        text_color: Some(palette.background.base.text),
        border: Border {
            radius: BADGE_RADIUS.into(),
            ..Border::default()
        },
        ..container::Style::default()
    }
}

/// A round status dot of `color` (in a square container).
pub fn dot(color: Color) -> container::Style {
    container::Style {
        background: Some(color.into()),
        border: Border {
            radius: Radius::new(f32::MAX),
            ..Border::default()
        },
        ..container::Style::default()
    }
}

/// A small square legend swatch of `color`.
pub fn swatch(color: Color) -> container::Style {
    container::Style {
        background: Some(color.into()),
        border: Border {
            radius: 2.0.into(),
            ..Border::default()
        },
        ..container::Style::default()
    }
}

/// Banner for errors.
pub fn error_banner(theme: &Theme) -> container::Style {
    let palette = theme.extended_palette();
    container::Style {
        background: Some(
            Color {
                a: 0.14,
                ..palette.danger.base.color
            }
            .into(),
        ),
        text_color: Some(palette.background.base.text),
        border: Border {
            color: palette.danger.base.color,
            width: 1.0,
            radius: RADIUS.into(),
        },
        ..container::Style::default()
    }
}

/// Banner for informational notes.
pub fn info_banner(theme: &Theme) -> container::Style {
    let palette = theme.extended_palette();
    container::Style {
        background: Some(
            Color {
                a: 0.12,
                ..palette.success.base.color
            }
            .into(),
        ),
        text_color: Some(palette.background.base.text),
        border: Border {
            color: Color {
                a: 0.6,
                ..palette.success.base.color
            },
            width: 1.0,
            radius: RADIUS.into(),
        },
        ..container::Style::default()
    }
}

/// Floating tooltip body.
pub fn tooltip(theme: &Theme) -> container::Style {
    let palette = theme.extended_palette();
    container::Style {
        background: Some(palette.background.base.text.into()),
        text_color: Some(palette.background.base.color),
        border: Border {
            radius: BADGE_RADIUS.into(),
            ..Border::default()
        },
        ..container::Style::default()
    }
}

/// A 1px divider line (use in a container with fixed height/width).
pub fn rule(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(divider(theme).into()),
        ..container::Style::default()
    }
}

/// Behind the workspace's panes: their 1px spacing shows it as dividers.
pub fn pane_gaps(theme: &Theme) -> container::Style {
    rule(theme)
}

/// The workspace's resizable panes: accent split lines while dragging.
pub fn panes(theme: &Theme) -> pane_grid::Style {
    let accent = theme.extended_palette().primary.base.color;
    pane_grid::Style {
        hovered_region: pane_grid::Highlight {
            background: hover(theme).into(),
            border: Border::default(),
        },
        picked_split: pane_grid::Line {
            color: accent,
            width: 2.0,
        },
        hovered_split: pane_grid::Line {
            color: accent,
            width: 2.0,
        },
    }
}

/// A thin progress bar filled with `bar` (job progress, value shares).
pub fn meter(theme: &Theme, bar: Color) -> progress_bar::Style {
    progress_bar::Style {
        background: divider(theme).into(),
        bar: bar.into(),
        border: Border {
            radius: Radius::new(f32::MAX),
            ..Border::default()
        },
    }
}

// ---------------------------------------------------------------------------
// Button styles
// ---------------------------------------------------------------------------
//
// A text button takes one of four roles (primary, secondary, ghost, danger)
// and one of the `ButtonSize`s, so buttons side by side share their font,
// height, radius and padding and differ only in colour. Rows and toggles
// that stay selected use `list_item`; result and dialog tabs use `tab`.
// Disabled buttons of every role look alike: no accent, muted text.

/// Text size and padding of a text button, whatever its role.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonSize {
    /// Top bar, toolbars, dialogs and empty-state cards.
    Regular,
    /// Actions inside panels: result headers, the inspector, job details.
    Compact,
    /// Per-row actions in the sidebar and on dashboard tiles.
    Mini,
}

impl ButtonSize {
    pub fn text(self) -> f32 {
        match self {
            ButtonSize::Regular => 13.0,
            ButtonSize::Compact => 12.0,
            ButtonSize::Mini => 11.0,
        }
    }

    pub fn padding(self) -> Padding {
        match self {
            ButtonSize::Regular => Padding::from([6, 14]),
            ButtonSize::Compact => Padding::from([4, 10]),
            ButtonSize::Mini => Padding::from([1, 6]),
        }
    }
}

/// Filled accent button: a view's main action (Run, Open, Connect).
pub fn primary_button(theme: &Theme, status: button::Status) -> button::Style {
    filled(theme.extended_palette().primary.base, theme, status)
}

/// Outlined neutral button: every other action.
pub fn secondary_button(theme: &Theme, status: button::Status) -> button::Style {
    let palette = theme.extended_palette();
    button::Style {
        background: Some(
            match status {
                button::Status::Hovered => hover(theme),
                button::Status::Pressed => pressed(theme),
                _ => palette.background.base.color,
            }
            .into(),
        ),
        text_color: palette.background.base.text,
        border: outline(theme),
        ..button::Style::default()
    }
    .with_disabled(status, theme)
}

/// Borderless button that only shows a background on hover (glyph
/// buttons, column names, recent paths).
pub fn ghost_button(theme: &Theme, status: button::Status) -> button::Style {
    let palette = theme.extended_palette();
    button::Style {
        background: match status {
            button::Status::Hovered => Some(hover(theme).into()),
            button::Status::Pressed => Some(pressed(theme).into()),
            _ => None,
        },
        text_color: palette.background.base.text,
        border: Border {
            radius: RADIUS.into(),
            ..Border::default()
        },
        ..button::Style::default()
    }
    .with_disabled(status, theme)
}

/// Filled danger button: confirms something destructive.
pub fn danger_button(theme: &Theme, status: button::Status) -> button::Style {
    filled(theme.extended_palette().danger.base, theme, status)
}

/// A list row (sidebar items, segmented toggles); `selected` keeps it
/// highlighted.
pub fn list_item(selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        let palette = theme.extended_palette();
        let background = if selected {
            Some(selection(theme).into())
        } else {
            match status {
                button::Status::Hovered => Some(hover(theme).into()),
                button::Status::Pressed => Some(pressed(theme).into()),
                _ => None,
            }
        };
        button::Style {
            background,
            text_color: palette.background.base.text,
            border: Border {
                radius: RADIUS.into(),
                ..Border::default()
            },
            ..button::Style::default()
        }
        .with_disabled(status, theme)
    }
}

/// Tab header; the active tab gets an accent underline via its container.
pub fn tab(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        let palette = theme.extended_palette();
        let text_color = if active {
            palette.background.base.text
        } else {
            muted(theme)
        };
        button::Style {
            background: match status {
                button::Status::Hovered if !active => Some(hover(theme).into()),
                button::Status::Pressed if !active => Some(pressed(theme).into()),
                _ => None,
            },
            text_color,
            border: Border {
                radius: RADIUS.into(),
                ..Border::default()
            },
            ..button::Style::default()
        }
    }
}

/// Accent underline shown beneath the active tab.
pub fn tab_indicator(active: bool) -> impl Fn(&Theme) -> container::Style {
    move |theme| container::Style {
        background: active.then(|| theme.extended_palette().primary.base.color.into()),
        border: Border {
            radius: 1.0.into(),
            ..Border::default()
        },
        ..container::Style::default()
    }
}

/// A button filled with `pair`'s colour. Hover and press move the fill
/// away from the label's colour, so the label only gains contrast.
fn filled(pair: palette::Pair, theme: &Theme, status: button::Status) -> button::Style {
    let label = label_on(pair);
    let away = if label.relative_luminance() < 0.5 {
        Color::WHITE
    } else {
        Color::BLACK
    };
    let background = match status {
        button::Status::Hovered => mix(pair.color, away, 0.12),
        button::Status::Pressed => mix(pair.color, away, 0.24),
        _ => pair.color,
    };
    button::Style {
        background: Some(background.into()),
        text_color: label,
        border: Border {
            radius: RADIUS.into(),
            ..Border::default()
        },
        ..button::Style::default()
    }
    .with_disabled(status, theme)
}

/// A label colour for `pair`'s fill: its own text colour when that reaches
/// 4.5:1 (WCAG AA), else black or white, whichever reads better. iced's
/// palette settles for less on mid-tone fills such as Joust Light's red.
fn label_on(pair: palette::Pair) -> Color {
    let black = Color::BLACK.relative_contrast(pair.color);
    let white = Color::WHITE.relative_contrast(pair.color);
    if pair.text.relative_contrast(pair.color) >= 4.5 {
        pair.text
    } else if black >= white {
        Color::BLACK
    } else {
        Color::WHITE
    }
}

/// The 1px outline of secondary buttons, inputs and pick lists.
fn outline(theme: &Theme) -> Border {
    Border {
        color: divider(theme),
        width: 1.0,
        radius: RADIUS.into(),
    }
}

trait WithDisabled {
    fn with_disabled(self, status: button::Status, theme: &Theme) -> Self;
}

impl WithDisabled for button::Style {
    /// Any role, disabled: a neutral outlined surface (none for buttons
    /// without one) and [`disabled_text`], so it reads as unavailable but
    /// stays legible.
    fn with_disabled(self, status: button::Status, theme: &Theme) -> Self {
        if status != button::Status::Disabled {
            return self;
        }
        let surface = self.background.is_some();
        button::Style {
            background: surface.then(|| chrome(theme).into()),
            text_color: disabled_text(theme),
            border: if surface { outline(theme) } else { self.border },
            ..self
        }
    }
}

// ---------------------------------------------------------------------------
// Input styles
// ---------------------------------------------------------------------------

/// SQL editor: flush with the main background, no border.
pub fn editor(theme: &Theme, status: text_editor::Status) -> text_editor::Style {
    let palette = theme.extended_palette();
    let default = text_editor::default(theme, status);
    text_editor::Style {
        background: palette.background.base.color.into(),
        border: Border {
            width: 0.0,
            ..default.border
        },
        placeholder: faint(theme),
        selection: selection(theme),
        ..default
    }
}

/// Text inputs.
pub fn input(theme: &Theme, status: text_input::Status) -> text_input::Style {
    let palette = theme.extended_palette();
    let default = text_input::default(theme, status);
    let border_color = match status {
        text_input::Status::Focused { .. } => palette.primary.base.color,
        _ => divider(theme),
    };
    text_input::Style {
        background: palette.background.base.color.into(),
        border: Border {
            color: border_color,
            ..outline(theme)
        },
        placeholder: faint(theme),
        selection: selection(theme),
        ..default
    }
}

/// Pick lists: outlined like secondary buttons.
pub fn picker(theme: &Theme, status: pick_list::Status) -> pick_list::Style {
    let palette = theme.extended_palette();
    let default = pick_list::default(theme, status);
    pick_list::Style {
        background: match status {
            pick_list::Status::Hovered | pick_list::Status::Opened { .. } => hover(theme).into(),
            _ => palette.background.base.color.into(),
        },
        border: outline(theme),
        placeholder_color: faint(theme),
        ..default
    }
}

/// A pick list's open menu: a raised card whose option under the cursor
/// is highlighted like a selected row.
pub fn menu(theme: &Theme) -> menu::Style {
    let palette = theme.extended_palette();
    let card = raised_card(theme);
    menu::Style {
        background: palette.background.base.color.into(),
        border: outline(theme),
        text_color: palette.background.base.text,
        selected_text_color: palette.background.base.text,
        selected_background: selection(theme).into(),
        shadow: card.shadow,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::Background;

    #[test]
    fn at_least_five_distinct_themes() {
        let names: std::collections::HashSet<_> = ThemeId::ALL.iter().map(|t| t.name()).collect();
        assert!(names.len() >= 5);
        assert_eq!(names.len(), ThemeId::ALL.len());
    }

    #[test]
    fn theme_names_round_trip_through_iced() {
        for id in ThemeId::ALL {
            assert_eq!(id.to_theme().to_string(), id.name());
        }
    }

    /// WCAG contrast ratio between two colours.
    fn contrast(a: Color, b: Color) -> f32 {
        let luminance = |c: Color| {
            let channel = |v: f32| {
                if v <= 0.039_28 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * channel(c.r) + 0.7152 * channel(c.g) + 0.0722 * channel(c.b)
        };
        let (hi, lo) = {
            let (x, y) = (luminance(a), luminance(b));
            (x.max(y), x.min(y))
        };
        (hi + 0.05) / (lo + 0.05)
    }

    #[test]
    fn syntax_colours_are_distinct_and_readable() {
        for id in ThemeId::ALL {
            let background = id.to_theme().extended_palette().background.base.color;
            let colors = id.syntax();
            let tokens = [
                ("keyword", colors.keyword),
                ("function", colors.function),
                ("string", colors.string),
                ("number", colors.number),
                ("operator", colors.operator),
                ("comment", colors.comment),
            ];
            for (i, (name, color)) in tokens.iter().enumerate() {
                // Comments may recede, but everything must stay legible.
                let minimum = if *name == "comment" { 2.0 } else { 3.0 };
                let ratio = contrast(*color, background);
                assert!(ratio >= minimum, "{id} {name}: contrast {ratio:.2}");
                for (other, other_color) in &tokens[i + 1..] {
                    assert_ne!(color, other_color, "{id}: {name} = {other}");
                }
            }
            assert!(contrast(id.series(), background) >= 2.0, "{id} series");
        }
    }

    type ButtonStyle = fn(&Theme, button::Status) -> button::Style;

    /// The four button roles.
    const ROLES: [(&str, ButtonStyle); 4] = [
        ("primary", primary_button),
        ("secondary", secondary_button),
        ("ghost", ghost_button),
        ("danger", danger_button),
    ];

    /// A style's background as drawn over the theme's background.
    fn backdrop_of(style: &button::Style, theme: &Theme) -> Color {
        let base = theme.extended_palette().background.base.color;
        match style.background {
            Some(Background::Color(color)) => mix(base, Color { a: 1.0, ..color }, color.a),
            _ => base,
        }
    }

    #[test]
    fn interactive_styles_react_to_state() {
        use button::Status;
        for id in ThemeId::ALL {
            let theme = id.to_theme();
            let palette = theme.extended_palette();
            for (role, style) in ROLES {
                let active = style(&theme, Status::Active);
                let hovered = style(&theme, Status::Hovered);
                let pressed = style(&theme, Status::Pressed);
                assert_ne!(hovered.background, active.background, "{id} {role}");
                assert_ne!(pressed.background, hovered.background, "{id} {role}");
                assert_ne!(pressed.background, active.background, "{id} {role}");
                assert_eq!(hovered.border.radius, active.border.radius, "{id} {role}");
                assert_eq!(active.border.radius, RADIUS.into(), "{id} {role}");
                let disabled = style(&theme, Status::Disabled);
                assert_eq!(disabled.text_color, disabled_text(&theme), "{id} {role}");
                assert!(
                    disabled.background.is_none()
                        || disabled.background == Some(chrome(&theme).into()),
                    "{id} {role}: disabled buttons drop the accent"
                );
            }
            let unselected = list_item(false);
            assert_ne!(
                unselected(&theme, Status::Hovered).background,
                unselected(&theme, Status::Active).background
            );
            assert_ne!(
                unselected(&theme, Status::Pressed).background,
                unselected(&theme, Status::Hovered).background
            );
            assert_eq!(
                unselected(&theme, Status::Disabled).text_color,
                disabled_text(&theme)
            );
            let selected = list_item(true);
            assert_eq!(
                selected(&theme, Status::Hovered).background,
                selected(&theme, Status::Active).background,
                "selection wins over hover"
            );
            assert!(tab(true)(&theme, Status::Hovered).background.is_none());
            assert!(tab(false)(&theme, Status::Hovered).background.is_some());
            assert_ne!(
                tab(false)(&theme, Status::Pressed).background,
                tab(false)(&theme, Status::Hovered).background
            );
            assert!(tab_indicator(true)(&theme).background.is_some());
            assert!(tab_indicator(false)(&theme).background.is_none());

            let focused = input(&theme, text_input::Status::Focused { is_hovered: false });
            assert_eq!(focused.border.color, palette.primary.base.color);
            assert_eq!(
                input(&theme, text_input::Status::Active).border.color,
                divider(&theme)
            );
            let opened = picker(&theme, pick_list::Status::Opened { is_hovered: true });
            assert_eq!(opened.background, hover(&theme).into());
            assert_eq!(
                picker(&theme, pick_list::Status::Active).background,
                palette.background.base.color.into()
            );
            assert_eq!(
                picker(&theme, pick_list::Status::Active).border,
                secondary_button(&theme, Status::Active).border,
                "pick lists are outlined like secondary buttons"
            );
            assert_eq!(menu(&theme).selected_background, selection(&theme).into());
            let editor = editor(&theme, text_editor::Status::Focused { is_hovered: false });
            assert_eq!(editor.border.width, 0.0);

            assert_eq!(error_banner(&theme).border.color, palette.danger.base.color);
            assert_eq!(
                dot(palette.success.base.color).background,
                Some(palette.success.base.color.into())
            );
            assert!(swatch(id.series()).background.is_some());
            assert!(pane_gaps(&theme).background.is_some());
            assert_eq!(panes(&theme).picked_split.color, palette.primary.base.color);
            assert_eq!(meter(&theme, id.series()).bar, id.series().into());
            for style in [
                muted_text,
                faint_text,
                success_text,
                warning_text,
                danger_text,
            ] {
                assert!(style(&theme).color.is_some(), "{id}");
            }
            for style in [
                app,
                chrome_panel,
                top_bar,
                card,
                raised_card,
                badge,
                accent_badge,
                info_banner,
                tooltip,
                rule,
            ] {
                assert!(style(&theme).background.is_some(), "{id}");
            }
        }
    }

    /// Every button role keeps its label readable in every state of every
    /// theme: enabled labels at 4.5:1 (WCAG AA), disabled ones at 3:1.
    #[test]
    fn button_labels_are_readable() {
        use button::Status;
        for id in ThemeId::ALL {
            let theme = id.to_theme();
            let mut styles: Vec<(String, button::Style, Status)> = Vec::new();
            for status in [
                Status::Active,
                Status::Hovered,
                Status::Pressed,
                Status::Disabled,
            ] {
                for (role, style) in ROLES {
                    styles.push((role.to_string(), style(&theme, status), status));
                }
                for selected in [false, true] {
                    styles.push((
                        format!("list item (selected: {selected})"),
                        list_item(selected)(&theme, status),
                        status,
                    ));
                }
            }
            for (role, style, status) in styles {
                let minimum = if status == Status::Disabled { 3.0 } else { 4.5 };
                let ratio = contrast(style.text_color, backdrop_of(&style, &theme));
                assert!(
                    ratio >= minimum,
                    "{id} {role} {status:?}: contrast {ratio:.2}"
                );
            }
            // Over the chrome panels most buttons sit on, too.
            let chrome = chrome(&theme);
            let disabled = secondary_button(&theme, Status::Disabled);
            assert!(contrast(disabled.text_color, chrome) >= 3.0, "{id}");
        }
    }

    #[test]
    fn filled_labels_fall_back_to_black_or_white() {
        let readable = palette::Pair::new(color!(0x1b1b1d), color!(0xe8e8e6));
        assert_eq!(label_on(readable), readable.text);
        let dark = palette::Pair {
            color: color!(0x303030),
            text: color!(0x404040),
        };
        assert_eq!(label_on(dark), Color::WHITE);
        let light = palette::Pair {
            color: color!(0xd0d0d0),
            text: color!(0xc0c0c0),
        };
        assert_eq!(label_on(light), Color::BLACK);
    }

    #[test]
    fn button_sizes_share_padding_and_text() {
        for size in [ButtonSize::Regular, ButtonSize::Compact, ButtonSize::Mini] {
            let padding = size.padding();
            assert_eq!(padding.top, padding.bottom);
            assert!(padding.left > padding.top, "{size:?} is wider than tall");
            assert!(size.text() >= 11.0);
        }
        assert!(ButtonSize::Regular.text() > ButtonSize::Compact.text());
        assert!(ButtonSize::Compact.text() > ButtonSize::Mini.text());
        assert_eq!(
            BOLD.family,
            Font::DEFAULT.family,
            "headings stay in the UI face"
        );
        assert_eq!(BOLD.weight, font::Weight::Bold);
    }

    #[test]
    fn dark_flag_matches_palette() {
        for id in ThemeId::ALL {
            assert_eq!(
                id.to_theme().extended_palette().is_dark,
                id.is_dark(),
                "{id}"
            );
        }
    }
}
