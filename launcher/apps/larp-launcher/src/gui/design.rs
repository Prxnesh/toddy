use larp_ui::theme::{Rgba, vd};

// Toddy: kinetic orange on black and white. Near-black surfaces,
// electric orange (#ff4d00) accents, pure-white text -- extremely
// high contrast in a dark room. Token names stay identical, so
// handlers, hit rects and navigation are unaffected and no new GPU
// passes are introduced. Contrast floors are pinned by
// `text_stays_readable_on_every_surface_and_tag` in polish_tests.rs.
pub(super) const WHITE: Rgba = Rgba::hex(0xffffff);
pub(super) const SUB: Rgba = Rgba::hex(0xffe9d6);
pub(super) const MUTED: Rgba = Rgba::hex(0xc7b299);
pub(super) const SLIDER_TRACK: Rgba = Rgba::hex(0x4a3325);
pub(super) const MOD_ON: Rgba = Rgba::hex(0xff4d00);
pub(super) const MOD_TAG: Rgba = Rgba::hex(0xffb08a);
pub(super) const CYAN: Rgba = Rgba::hex(0xff4d00);
pub(super) const GREEN: Rgba = Rgba::hex(0x4ade80);
pub(super) const PINK: Rgba = Rgba::hex(0xff5c73);
pub(super) const AMBER: Rgba = Rgba::hex(0xffb300);
pub(super) const DARK: Rgba = Rgba::hex(0x000000);

pub(super) const BASE: Rgba = Rgba::hex(0x000000);
pub(super) const PANEL: Rgba = Rgba::hex(0x0a0a0a);
pub(super) const RAISED: Rgba = Rgba::hex(0x171717);
pub(super) const HOVER: Rgba = Rgba::hex(0x262626);
pub(super) const LINE: Rgba = Rgba::hex(0x404040);
pub(super) const SELECTED: Rgba = Rgba::hex(0x2a0e00);
pub(super) const INFO: Rgba = Rgba::hex(0x141414);
pub(super) const CAUTION: Rgba = Rgba::hex(0x1a0d02);
pub(super) const ALERT: Rgba = Rgba::hex(0x2e0505);

pub(super) const DISABLED_FILL: Rgba = Rgba::hex(0x0a0a0a);
pub(super) const DISABLED_LINE: Rgba = Rgba::hex(0x262626);
pub(super) const DISABLED_TEXT: Rgba = Rgba::hex(0x8a8378);

pub(super) const BRONZE: Rgba = Rgba::hex(0xe09a5a);
pub(super) const SILVER: Rgba = Rgba::hex(0xf2f2f2);
pub(super) const GOLD: Rgba = Rgba::hex(0xffb300);

pub(super) const GRAD: [Rgba; 3] = [
    Rgba::hex(0xff4d00),
    Rgba::hex(0xff7a00),
    Rgba::hex(0xffb300),
];

pub(super) const RADIUS_SM: f32 = 10.;
pub(super) const RADIUS_MD: f32 = 14.;
pub(super) const RADIUS_LG: f32 = 20.;
pub(super) const ROUND: f32 = vd::RADIUS_PILL;

pub(super) const BTN_SM: f32 = 30.;
pub(super) const BTN_MD: f32 = 40.;
pub(super) const BTN_LG: f32 = 56.;

pub(super) const MODS_ROW_H: f32 = 60.;
pub(super) const MODS_ROW_STRIDE: f32 = MODS_ROW_H + 5.;
pub(super) const TOOL_TILE_H: f32 = 68.;
pub(super) const TOOL_ROW_H: f32 = 44.;
pub(super) const SETUP_DETAIL_H: f32 = 104.;
pub(super) const SETUP_CHECK_H: f32 = 70.;
pub(super) const SCROLL_FADE_H: f32 = 20.;
pub(super) const SCROLL_THUMB_MIN: f32 = 24.;
pub(super) const SLIDER_RING: f32 = 26.;
pub(super) const SCROLL_WIDTH: f32 = 5.;
pub(super) const TOAST_GAP: f32 = 20.;
pub(super) const HEADER_H: f32 = 80.;

pub(super) fn button_radius(_height: f32) -> f32 {
    // Sharp corners on every button/CTA (matches the flat bars and chips);
    // panels and toggle pills keep their own radii.
    2.
}

pub(super) mod font {
    use larp_ui::text::Weight;
    use larp_ui::theme::TypeToken;

    const fn token(size: f32, line: f32, face: Weight) -> TypeToken {
        TypeToken { size, line, face }
    }

    // Heavy display face for wordmarks/headings, mono for labels and
    // values, Inter for body copy -- the launcher's three-voice type
    // system. Sizes are unchanged from the previous scale.
    pub(crate) const DISPLAY: TypeToken = token(44., 56., Weight::Display);
    pub(crate) const TITLE: TypeToken = token(28., 36., Weight::Display);
    pub(crate) const HEADING: TypeToken = token(20., 28., Weight::Display);
    pub(crate) const BODY: TypeToken = token(17.5, 24., Weight::Semibold);
    pub(crate) const LABEL: TypeToken = token(16., 22., Weight::MonoBold);
    pub(crate) const CAPTION: TypeToken = token(14.5, 20., Weight::Semibold);

    pub(crate) const BODY_REG: TypeToken = TypeToken {
        size: 16.5,
        face: Weight::Regular,
        ..BODY
    };
    pub(crate) const LABEL_REG: TypeToken = TypeToken {
        size: 15.,
        face: Weight::Mono,
        ..LABEL
    };
    pub(crate) const CAPTION_REG: TypeToken = TypeToken {
        face: Weight::Regular,
        ..CAPTION
    };
}
