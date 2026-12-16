use egui::*;
use std::{ops::RangeInclusive, path::PathBuf};

#[cfg(feature = "frost")]
mod frost;
#[cfg(feature = "frost")]
pub use frost::enable_frost;

const TINT: Color32 = Color32::from_rgba_unmultiplied_const(31, 35, 46, 172);

pub const BG: Color32 = Color32::from_rgb(23, 24, 29);
pub const INK: Color32 = Color32::from_rgb(235, 237, 244);
pub const MUTED: Color32 = Color32::from_rgb(166, 173, 189);
pub const ACCENT: Color32 = Color32::from_rgb(255, 151, 95);
const PRIMARY_FILL: Color32 = Color32::from_rgb(217, 128, 80);
pub const ACCENT_INK: Color32 = Color32::from_rgb(32, 23, 18);
pub const LINE: Color32 = Color32::from_rgba_premultiplied(36, 36, 36, 36);
pub const RADIUS: u8 = 5;
pub const CONTROL: f32 = 28.;
pub const GAP: f32 = 6.;
pub const SIDEBAR: f32 = 200.;
pub const TOP_BAR: f32 = 48.;

pub fn configure(ctx: &Context) {
    let windows = PathBuf::from(std::env::var_os("WINDIR").unwrap_or_else(|| "C:/Windows".into()));
    for path in [
        windows.join("Fonts/msyh.ttc"),
        windows.join("Fonts/simhei.ttf"),
        PathBuf::from("/System/Library/Fonts/PingFang.ttc"),
        PathBuf::from("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc"),
        PathBuf::from("/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc"),
    ] {
        if let Ok(data) = std::fs::read(path) {
            let mut fonts = FontDefinitions::default();
            fonts
                .font_data
                .insert("cjk".into(), FontData::from_owned(data).into());
            for family in [FontFamily::Proportional, FontFamily::Monospace] {
                fonts.families.entry(family).or_default().push("cjk".into());
            }
            ctx.set_fonts(fonts);
            break;
        }
    }
    ctx.set_theme(ThemePreference::Dark);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = Vec2::splat(GAP);
        s.spacing.button_padding = vec2(10., 5.);
        s.spacing.interact_size.y = CONTROL;
        s.spacing.scroll = style::ScrollStyle {
            floating_width: 3.,
            bar_width: 5.,
            handle_min_length: 24.,
            foreground_color: true,
            dormant_handle_opacity: 0.32,
            active_handle_opacity: 0.5,
            interact_handle_opacity: 0.8,
            dormant_background_opacity: 0.,
            active_background_opacity: 0.,
            interact_background_opacity: 0.,
            ..style::ScrollStyle::floating()
        };
        let v = &mut s.visuals;
        v.panel_fill = BG;
        v.window_corner_radius = RADIUS.into();
        v.menu_corner_radius = RADIUS.into();
        v.extreme_bg_color = Color32::from_rgba_unmultiplied(12, 14, 20, 107);
        v.selection.bg_fill = Color32::from_rgba_unmultiplied(255, 151, 95, 38);
        v.selection.stroke = Stroke::new(1.0_f32, ACCENT);
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, LINE);
        v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, LINE);
        v.widgets.hovered.weak_bg_fill = Color32::from_white_alpha(20);
        v.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT);
        for w in [
            &mut v.widgets.noninteractive,
            &mut v.widgets.inactive,
            &mut v.widgets.hovered,
            &mut v.widgets.active,
            &mut v.widgets.open,
        ] {
            w.fg_stroke.color = INK;
            w.corner_radius = RADIUS.into();
            w.expansion = 0.;
        }
    });
}

pub fn backdrop(ui: &Ui) {
    let r = ui.max_rect();
    let mut mesh = Mesh::default();
    mesh.colored_vertex(r.left_top(), Color32::from_rgb(52, 53, 66));
    mesh.colored_vertex(r.right_top(), Color32::from_rgb(40, 51, 68));
    mesh.colored_vertex(r.left_bottom(), BG);
    mesh.colored_vertex(r.right_bottom(), Color32::from_rgb(19, 21, 28));
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);
    ui.painter().add(mesh);
}

pub fn glass() -> Frame {
    Frame::new()
        .inner_margin(9)
        .corner_radius(RADIUS)
        .fill(TINT)
        .stroke(Stroke::new(1.0_f32, Color32::from_white_alpha(44)))
        .shadow(epaint::Shadow {
            offset: [0, 3],
            blur: 14,
            spread: 0,
            color: Color32::from_black_alpha(48),
        })
}

pub fn search<'a>(query: &'a mut String, hint: &'a str) -> TextEdit<'a> {
    TextEdit::singleline(query)
        .hint_text(hint)
        .margin(Margin::symmetric(8, 4))
        .vertical_align(Align::Center)
        .min_size(vec2(0., CONTROL))
        .desired_width(f32::INFINITY)
}

pub fn primary(text: impl Into<RichText>) -> Button<'static> {
    Button::new(text.into().color(ACCENT_INK).strong())
        .fill(PRIMARY_FILL)
        .stroke(Stroke::NONE)
}

pub fn scroll(id: impl std::hash::Hash) -> ScrollArea {
    ScrollArea::vertical().id_salt(id).auto_shrink([false; 2])
}

/// Horizontal slider with a 10-point thumb and full-height hit target.
pub fn slider(ui: &mut Ui, value: &mut f32, range: RangeInclusive<f32>) -> Response {
    const RADIUS: f32 = 5.;
    let size = vec2(ui.spacing().slider_width, CONTROL);
    let (rect, mut response) = ui.allocate_exact_size(size, Sense::click_and_drag());
    let x = rect.shrink(RADIUS).x_range();
    let old = *value;
    if let Some(p) = response.interact_pointer_pos() {
        response.request_focus();
        *value = remap_clamp(p.x, x, range.clone());
    }
    if response.has_focus() {
        ui.memory_mut(|m| {
            m.set_focus_lock_filter(
                response.id,
                EventFilter {
                    horizontal_arrows: true,
                    ..Default::default()
                },
            )
        });
        ui.input(|i| {
            let delta =
                i.num_presses(Key::ArrowRight) as f32 - i.num_presses(Key::ArrowLeft) as f32;
            *value += delta * (range.end() - range.start()) / 100.;
            if i.key_pressed(Key::Home) {
                *value = *range.start();
            }
            if i.key_pressed(Key::End) {
                *value = *range.end();
            }
        });
    }
    *value = value.clamp(*range.start(), *range.end());
    if *value != old {
        response.mark_changed();
    }
    response.widget_info(|| WidgetInfo::slider(ui.is_enabled(), *value as f64, ""));
    let y = rect.center().y;
    let thumb = pos2(remap_clamp(*value, range, x), y);
    let p = ui.painter();
    p.hline(x, y, Stroke::new(3.0_f32, LINE));
    p.hline(x.min..=thumb.x, y, Stroke::new(3.0_f32, ACCENT));
    if response.has_focus() || response.hovered() {
        p.circle_filled(thumb, 9., ui.visuals().selection.bg_fill);
    }
    p.circle_filled(thumb, RADIUS, ACCENT);
    response
}
