//! Skins: how the editor looks. A skin only changes colours, edges and the hardware
//! details (faceplate, screws, LCD readouts) – never sizes, layout or what colours mean
//! (green = running, yellow = changed, red = error, blue = info stay the same everywhere).

use nih_plug_egui::egui::{self, epaint, Color32, Pos2, Rect, Stroke};

/// One look since 1.3.0: Rack '02. The old "skin" line in ui.txt is still read (and ignored).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Skin {
    Rack,
}

impl Skin {
    pub fn key(self) -> &'static str {
        "rack"
    }
    pub fn from_key(_k: &str) -> Skin {
        Skin::Rack
    }
}

// ---- Rack '02 palette -------------------------------------------------------
/// amber of the LCD digits and the lit buttons
pub const AMBER: Color32 = Color32::from_rgb(0xF0, 0xB5, 0x3A);
/// burnt orange: the subscript 2, the edge under table headings
pub const ORANGE: Color32 = Color32::from_rgb(0xE2, 0x70, 0x1F);
/// cream of printed legends
pub const CREAM: Color32 = Color32::from_rgb(0xE9, 0xDC, 0xC0);
/// LCD glass
pub const LCD: Color32 = Color32::from_rgb(0x0B, 0x14, 0x10);
const PANEL: Color32 = Color32::from_rgb(0x1D, 0x22, 0x28);
const PANEL_DEEP: Color32 = Color32::from_rgb(0x16, 0x1A, 0x1F);
const STEEL_HI: Color32 = Color32::from_rgb(0x3D, 0x46, 0x52);
const STEEL_LO: Color32 = Color32::from_rgb(0x2A, 0x30, 0x39);

/// Switch skins: sets the egui colours once (call when the skin changes and at start)
pub fn apply(ctx: &egui::Context) {
    // always the dark look, whatever the system theme says – and set for both themes, or a
    // later switch of the system theme brings egui's blue default back
    ctx.options_mut(|o| o.theme_preference = egui::ThemePreference::Dark);
    ctx.all_styles_mut(|style| {
        // solid scroll bars beside the content (egui's floating ones lie over panel edges)
        style.spacing.scroll = egui::style::ScrollStyle::solid();
        style.spacing.scroll.bar_inner_margin = 6.0;
        let mut v = egui::Visuals::dark();
        // readable on a dark stage: brighter normal text
        v.widgets.noninteractive.fg_stroke.color = Color32::from_gray(185);
        v.widgets.inactive.fg_stroke.color = Color32::from_gray(200);
        {
            let r = egui::CornerRadius::same(3);
            v.panel_fill = PANEL;
            v.window_fill = Color32::from_rgb(0x23, 0x29, 0x31);
            v.window_stroke = Stroke::new(1.0, Color32::from_rgb(0x0E, 0x11, 0x14));
            v.faint_bg_color = Color32::from_rgb(0x20, 0x25, 0x2C);
            v.extreme_bg_color = Color32::from_rgb(0x0E, 0x11, 0x14);
            v.code_bg_color = LCD;
            v.widgets.noninteractive.bg_fill = PANEL_DEEP;
            v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0x30, 0x37, 0x40));
            v.widgets.noninteractive.fg_stroke.color = Color32::from_rgb(0xC9, 0xD0, 0xD8);
            v.widgets.inactive.bg_fill = Color32::from_rgb(0x3A, 0x42, 0x4D);
            v.widgets.inactive.weak_bg_fill = Color32::from_rgb(0x41, 0x4A, 0x56);
            v.widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0x14, 0x18, 0x1D));
            v.widgets.inactive.fg_stroke.color = Color32::from_rgb(0xE6, 0xEA, 0xEF);
            v.widgets.hovered.bg_fill = Color32::from_rgb(0x4D, 0x58, 0x66);
            v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x4D, 0x58, 0x66);
            v.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0x8A, 0x95, 0xA3));
            v.widgets.active.bg_fill = Color32::from_rgb(0x59, 0x66, 0x7A);
            v.widgets.active.weak_bg_fill = Color32::from_rgb(0x59, 0x66, 0x7A);
            v.widgets.active.bg_stroke = Stroke::new(1.0, AMBER);
            v.widgets.open.weak_bg_fill = Color32::from_rgb(0x2C, 0x33, 0x3C);
            for w in [
                &mut v.widgets.noninteractive,
                &mut v.widgets.inactive,
                &mut v.widgets.hovered,
                &mut v.widgets.active,
                &mut v.widgets.open,
            ] {
                w.corner_radius = r;
            }
            // selected things (tabs, radio, slider fill) glow amber like a lit key
            v.selection.bg_fill = Color32::from_rgb(0xB8, 0x5E, 0x1C);
            v.selection.stroke = Stroke::new(1.0, Color32::from_rgb(0xFF, 0xE3, 0xA3));
            v.hyperlink_color = AMBER;
            // faders: rectangular caps like on a desk
            v.handle_shape = egui::style::HandleShape::Rect { aspect_ratio: 0.55 };
            v.slider_trailing_fill = true;
        }
        style.visuals = v;
        if let Some(f) = style.text_styles.get_mut(&egui::TextStyle::Small) {
            f.size = f.size.max(11.0);
        }
    });
}

/// Shapes are collected first and painted in one go: the faceplate has to go *behind* the
/// header, so it fills a placeholder that was added before the header was laid out.
pub type Shapes = Vec<egui::Shape>;

/// Vertical gradient as a mesh (egui widgets can't do gradients)
pub fn gradient(sh: &mut Shapes, rect: Rect, top: Color32, bottom: Color32) {
    let mut m = epaint::Mesh::default();
    m.colored_vertex(rect.left_top(), top);
    m.colored_vertex(rect.right_top(), top);
    m.colored_vertex(rect.left_bottom(), bottom);
    m.colored_vertex(rect.right_bottom(), bottom);
    m.add_triangle(0, 1, 2);
    m.add_triangle(1, 3, 2);
    sh.push(egui::Shape::mesh(m));
}

/// Horizontal gradient (left → right)
pub fn hgradient(sh: &mut Shapes, rect: Rect, left: Color32, right: Color32) {
    let mut m = epaint::Mesh::default();
    m.colored_vertex(rect.left_top(), left);
    m.colored_vertex(rect.right_top(), right);
    m.colored_vertex(rect.left_bottom(), left);
    m.colored_vertex(rect.right_bottom(), right);
    m.add_triangle(0, 1, 2);
    m.add_triangle(1, 3, 2);
    sh.push(egui::Shape::mesh(m));
}

fn hline(sh: &mut Shapes, x: (f32, f32), y: f32, w: f32, c: Color32) {
    sh.push(egui::Shape::line_segment([Pos2::new(x.0, y), Pos2::new(x.1, y)], Stroke::new(w, c)));
}

/// Sunk edge: dark on top, light at the bottom – LCD windows and panels sit inside the plate
pub fn inset(painter: &egui::Painter, rect: Rect) {
    let mut sh = Shapes::new();
    hline(&mut sh, (rect.left(), rect.right()), rect.top() + 0.5, 1.0, Color32::from_black_alpha(160));
    hline(&mut sh, (rect.left(), rect.right()), rect.bottom() - 0.5, 1.0, Color32::from_white_alpha(18));
    painter.extend(sh);
}

/// The faceplate behind the header: brushed blue-grey steel with a light top edge,
/// fine brushing lines and four screws in the corners
pub fn faceplate(sh: &mut Shapes, rect: Rect) {
    gradient(sh, rect, STEEL_HI, STEEL_LO);
    hline(sh, (rect.left(), rect.right()), rect.top() + 0.5, 1.0, Color32::from_rgb(0x6B, 0x76, 0x86));
    hline(sh, (rect.left(), rect.right()), rect.bottom() - 0.5, 1.0, Color32::from_rgb(0x1A, 0x1F, 0x25));
}

/// The 70s stripes under the faceplate: cream, mustard, orange, rust, brown
pub fn stripes(sh: &mut Shapes, rect: Rect) {
    let cols = [
        CREAM,
        AMBER,
        ORANGE,
        Color32::from_rgb(0xA3, 0x47, 0x1C),
        Color32::from_rgb(0x5B, 0x2D, 0x14),
    ];
    let h = rect.height() / cols.len() as f32;
    for (i, c) in cols.iter().enumerate() {
        let r = Rect::from_min_max(
            Pos2::new(rect.left(), rect.top() + i as f32 * h),
            Pos2::new(rect.right(), rect.top() + (i + 1) as f32 * h),
        );
        sh.push(egui::Shape::rect_filled(r, 0.0, *c));
    }
}

// ---- 2000s keys: every button gets its gloss ------------------------------------

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()), f(a.a(), b.a()))
}

/// Points around a rounded rectangle (clockwise from the top-left corner)
fn rounded_poly(r: Rect, rad: f32) -> Vec<Pos2> {
    let rad = rad.min(r.width() / 2.0).min(r.height() / 2.0).max(0.0);
    let corners = [
        (Pos2::new(r.left() + rad, r.top() + rad), std::f32::consts::PI),
        (Pos2::new(r.right() - rad, r.top() + rad), 1.5 * std::f32::consts::PI),
        (Pos2::new(r.right() - rad, r.bottom() - rad), 0.0),
        (Pos2::new(r.left() + rad, r.bottom() - rad), 0.5 * std::f32::consts::PI),
    ];
    let mut pts = Vec::with_capacity(4 * 7);
    for (c, a0) in corners {
        for k in 0..7 {
            let a = a0 + k as f32 / 6.0 * std::f32::consts::FRAC_PI_2;
            pts.push(Pos2::new(c.x + rad * a.cos(), c.y + rad * a.sin()));
        }
    }
    pts
}

/// A rounded rectangle whose colour depends on the place (fan from the middle)
fn shaded(r: Rect, rad: f32, col: impl Fn(f32, f32) -> Color32) -> egui::Shape {
    let at = |q: Pos2| col((q.x - r.left()) / r.width().max(1.0), (q.y - r.top()) / r.height().max(1.0));
    let mut m = epaint::Mesh::default();
    let c = r.center();
    m.colored_vertex(c, at(c));
    let pts = rounded_poly(r, rad);
    for q in &pts {
        m.colored_vertex(*q, at(*q));
    }
    let n = pts.len() as u32;
    for i in 0..n {
        m.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    egui::Shape::mesh(m)
}

/// Corner radius of every key – fill, light, sheen and rim all use this one shape
pub const KEY_RADIUS: f32 = 5.0;

/// A key, drawn from one shape: the fill (crisp, antialiased), light from the top left across the
/// face, a soft sheen in the upper left, and the rim on top. All layers share the same corner.
pub fn key_face(painter: &egui::Painter, rect: Rect, base: Color32, pressed: bool) {
    painter.extend(key_shapes(rect, base, pressed));
}

/// The shapes of a key (see `key_face`) – to paint now or to slot in behind a widget
pub fn key_shapes(rect: Rect, base: Color32, pressed: bool) -> Vec<egui::Shape> {
    let mut out = Vec::with_capacity(8);
    let r = KEY_RADIUS.min(rect.height() / 2.0);
    if !pressed {
        out.push(egui::Shape::rect_filled(rect.translate(egui::vec2(0.0, 1.5)), r, Color32::from_black_alpha(60)));
    }
    out.push(egui::Shape::rect_filled(rect, r, base));
    // light across the face – inside the rim, so the edge of the mesh hides under the bevel
    let face = rect.shrink(1.0);
    let fr = r - 1.0;
    // gentle light: small keys with fine text must stay calm, not shine
    let lit = mix(base, Color32::WHITE, 0.08);
    let dim = mix(base, Color32::BLACK, 0.12);
    out.push(shaded(face, fr, |tx, ty| {
        let t = (0.7 * ty + 0.3 * tx).clamp(0.0, 1.0);
        mix(lit, dim, if pressed { 1.0 - t } else { t })
    }));
    if !pressed {
        // a soft sheen in the upper left, gone toward the middle
        out.push(shaded(face, fr, |tx, ty| {
            // a grey sheen, not a white one
            let a = (1.0 - (0.8 * ty + 0.35 * tx) / 0.6).max(0.0) * 0.06;
            Color32::from_rgba_unmultiplied(200, 204, 210, (a * 255.0) as u8)
        }));
    }
    // bevel: light along the left and top, shade along the right and bottom (same corners)
    let pts = rounded_poly(face.shrink(0.5), (fr - 0.5).max(0.0));
    let q = pts.len() / 4; // points per corner: TL, TR, BR, BL
    // only a hint of an edge: a light line would glare, a dark one sinks into the dark panel
    let (hi, lo) = if pressed { (Color32::from_black_alpha(30), Color32::from_white_alpha(8)) } else { (Color32::from_white_alpha(14), Color32::from_black_alpha(28)) };
    let mut light = vec![pts[4 * q - 1]];
    light.extend_from_slice(&pts[0..2 * q]);
    let mut shade = vec![pts[2 * q - 1]];
    shade.extend_from_slice(&pts[2 * q..4 * q]);
    out.push(egui::Shape::line(light, Stroke::new(1.0, hi)));
    out.push(egui::Shape::line(shade, Stroke::new(1.0, lo)));
    out.push(egui::Shape::rect_stroke(rect, r, Stroke::new(1.0, KEY_EDGE), egui::StrokeKind::Inside));
    out
}

/// A number field the user types or drags in: a dark input well like the text fields, so
/// "type here" never looks like "press here"
pub fn field<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.scope(|ui| {
        let well = ui.visuals().extreme_bg_color;
        let w = &mut ui.visuals_mut().widgets;
        for (v, edge) in [
            (&mut w.inactive, Color32::from_gray(62)),
            (&mut w.hovered, AMBER.gamma_multiply(0.7)),
            (&mut w.active, AMBER),
            (&mut w.open, AMBER),
        ] {
            v.bg_fill = well;
            v.weak_bg_fill = well;
            v.bg_stroke = Stroke::new(1.0, edge);
            v.fg_stroke.color = Color32::from_rgb(0xF6, 0xF7, 0xF9);
            v.corner_radius = egui::CornerRadius::same(3);
            v.expansion = 0.0;
        }
        add(ui)
    })
    .inner
}

/// Drop-down arrow: always pointing down (egui turns it up when the list opens above)
pub fn combo_icon(ui: &egui::Ui, rect: Rect, visuals: &egui::style::WidgetVisuals, _open: bool, _dir: egui::AboveOrBelow) {
    let r = Rect::from_center_size(rect.center(), egui::vec2(rect.width() * 0.7, rect.height() * 0.45));
    ui.painter().add(egui::Shape::convex_polygon(
        vec![r.left_top(), r.right_top(), r.center_bottom()],
        visuals.fg_stroke.color,
        Stroke::NONE,
    ));
}

/// Give an egui widget (drop-down, menu) the key look: its own flat frame is switched
/// off and a key is slid in behind it – same shape, light and rim as every other key
pub fn keyed<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let behind = ui.painter().add(egui::Shape::Noop);
    let r = ui.scope(|ui| {
        let w = &mut ui.visuals_mut().widgets;
        for v in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
            v.bg_fill = Color32::TRANSPARENT;
            v.weak_bg_fill = Color32::TRANSPARENT;
            v.bg_stroke = Stroke::NONE;
            v.fg_stroke.color = Color32::from_rgb(0xF6, 0xF7, 0xF9);
        }
        // the label keeps clear of the rounded corners, like on the keys
        ui.spacing_mut().button_padding.x += KEY_RADIUS;
        add(ui)
    });
    let rect = r.response.rect;
    let hover = ui.rect_contains_pointer(rect);
    let down = hover && ui.input(|i| i.pointer.primary_down());
    let base = if hover && ui.is_enabled() { mix(KEY, Color32::WHITE, 0.10) } else { KEY };
    ui.painter().set(behind, egui::Shape::Vec(key_shapes(rect, base, down)));
    r.inner
}

/// Base colour of a normal key and of a lit (selected) key
pub const KEY: Color32 = Color32::from_rgb(0x4A, 0x54, 0x62);
pub const KEY_LIT: Color32 = Color32::from_rgb(0xE8, 0x8A, 0x2C);
const KEY_EDGE: Color32 = Color32::from_rgb(0x12, 0x16, 0x1B);

/// A push button drawn as a glossy key. Same builder calls as `egui::Button` where we use them.
pub struct Key {
    text: egui::WidgetText,
    fill: Option<Color32>,
    frame: bool,
    selected: bool,
    small: bool,
    min_size: egui::Vec2,
    chunky: bool,
    lcd: Option<Color32>,
}

/// The font of the keys: Fira Sans SemiBold (SIL OFL 1.1) – thicker than the light body text,
/// so the labels read at a glance
pub const KEY_FONT: &str = "keys";

/// Key labels: a dark halo all round and a black shadow down-right (the light comes from the
/// top left), then the text – readable on every key colour
pub fn key_text(p: &egui::Painter, galley: std::sync::Arc<egui::Galley>, pos: Pos2, col: Color32, shadow: Color32) {
    if shadow.a() > 0 {
        let halo = Color32::from_rgba_unmultiplied(shadow.r(), shadow.g(), shadow.b(), shadow.a() / 3);
        for d in [egui::vec2(-1.0, 0.0), egui::vec2(0.0, -1.0), egui::vec2(1.0, 0.0), egui::vec2(0.0, 1.0)] {
            p.galley_with_override_text_color(pos + d, galley.clone(), halo);
        }
        p.galley_with_override_text_color(pos + egui::vec2(1.0, 1.0), galley.clone(), shadow);
    }
    p.galley_with_override_text_color(pos, galley, col);
}

/// Lay out a key label in the key font (an explicit size on the RichText stays). No style copy:
/// the key font is only the fallback, so this costs no more than a normal button.
fn key_galley(ui: &egui::Ui, text: egui::WidgetText, size: f32, own_font: bool) -> std::sync::Arc<egui::Galley> {
    let font = if own_font {
        egui::FontSelection::Style(egui::TextStyle::Body)
    } else {
        egui::FontSelection::FontId(egui::FontId::new(size, egui::FontFamily::Name(KEY_FONT.into())))
    };
    let mut job = text.into_layout_job(ui.style(), font, egui::Align::Center);
    job.wrap.max_width = f32::INFINITY;
    ui.fonts(|f| f.layout_job(job))
}

impl Key {
    pub fn new(text: impl Into<egui::WidgetText>) -> Self {
        Self { text: text.into(), fill: None, frame: true, selected: false, small: false, min_size: egui::Vec2::ZERO, chunky: false, lcd: None }
    }
    pub fn fill(mut self, c: impl Into<Color32>) -> Self {
        self.fill = Some(c.into());
        self
    }
    pub fn frame(mut self, f: bool) -> Self {
        self.frame = f;
        self
    }
    pub fn selected(mut self, s: bool) -> Self {
        self.selected = s;
        self
    }
    /// a big key, easy to hit (the tabs)
    pub fn chunky(mut self) -> Self {
        self.chunky = true;
        self
    }
    /// a little LCD window instead of a key (status displays): the digits light in `col`
    pub fn lcd(mut self, col: Color32) -> Self {
        self.lcd = Some(col);
        self
    }
    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }
    pub fn min_size(mut self, s: egui::Vec2) -> Self {
        self.min_size = s;
        self
    }
}

impl egui::Widget for Key {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let pad = if !self.frame {
            // a bare sign (▸, ×): no key around it, so no room for one either
            egui::vec2(2.0, 1.0)
        } else if self.small {
            egui::vec2(10.0, 4.0)
        } else if self.chunky {
            egui::vec2(14.0, 4.0)
        } else {
            // room on both sides: the label never sits on the rounded edge
            ui.spacing().button_padding + egui::vec2(7.0, 3.0)
        };
        let body = ui.style().text_styles.get(&egui::TextStyle::Body).map(|f| f.size).unwrap_or(14.0);
        let size_pt = if self.small { body - 1.5 } else { body - 1.0 };
        let galley = key_galley(ui, self.text, size_pt, self.lcd.is_some());
        let mut size = galley.size() + 2.0 * pad;
        // small keys too stay big enough to read and hit
        size.y = size.y.max(if self.small { 24.0 } else { ui.spacing().interact_size.y });
        // a given height is exact (the drawer handle is slimmer than a key)
        if self.min_size.y > 0.0 {
            size.y = self.min_size.y.max(galley.size().y);
        }
        if self.frame {
            size.x = size.x.max(size.y * 1.4);
        }
        let size = size.max(self.min_size);
        let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
        if ui.is_rect_visible(rect) {
            let enabled = ui.is_enabled();
            // egui fades everything in a switched-off area to mush; the key draws its own
            // switched-off look instead, so the label stays crisp and readable
            let mut painter = ui.painter().clone();
            painter.set_opacity(1.0);
            let p = &painter;
            let pos = rect.center() - galley.size() / 2.0;
            if let Some(col) = self.lcd {
                // a status window: sunk in, dark glass, lit digits
                p.rect_filled(rect, 3.0, LCD);
                inset(p, rect);
                if resp.hovered() {
                    p.rect_stroke(rect, 3.0, Stroke::new(1.0, col.gamma_multiply(0.6)), egui::StrokeKind::Inside);
                }
                p.galley_with_override_text_color(pos, galley, col);
                return resp;
            }
            // pressed shows on every key, lit ones too (they sink in like the others)
            let pressed = resp.is_pointer_button_down_on() && ui.is_enabled();
            // bright text with a dark halo and a shadow – readable at a glance and from the side
            let mut text_col = Color32::from_rgb(0xF6, 0xF7, 0xF9);
            let mut shadow = Color32::from_black_alpha(255);
            if self.frame {
                let mut base = match (self.selected, self.fill) {
                    (true, Some(f)) => mix(f, Color32::WHITE, 0.12),
                    (true, None) => KEY_LIT,
                    (false, f) => f.unwrap_or(KEY),
                };
                if resp.hovered() && enabled {
                    base = mix(base, Color32::WHITE, 0.10);
                }
                if !enabled {
                    // switched off: the same key, only darker – the label still clearly legible
                    base = mix(base, Color32::from_rgb(0x1D, 0x22, 0x28), 0.45);
                    text_col = Color32::from_gray(150);
                    shadow = Color32::from_black_alpha(150);
                }
                key_face(p, rect, base, pressed);
                if self.selected && self.fill.is_none() {
                    // lit amber key: dark text, engraved (light line under it)
                    text_col = Color32::from_rgb(0x24, 0x12, 0x04);
                    shadow = Color32::TRANSPARENT;
                    p.galley_with_override_text_color(pos + egui::vec2(0.0, 1.0), galley.clone(), Color32::from_white_alpha(80));
                }
            } else {
                // a key without a frame (▸, ×): only the sign lights up on hover
                text_col = if resp.hovered() && enabled { AMBER } else { ui.visuals().widgets.inactive.fg_stroke.color };
                shadow = Color32::TRANSPARENT;
            }
            if !enabled && !self.frame {
                text_col = Color32::from_gray(120);
            }
            let pos = pos + if pressed && self.frame { egui::vec2(0.0, 1.0) } else { egui::Vec2::ZERO };
            key_text(p, galley, pos, text_col, shadow);
        }
        resp
    }
}

/// An either/or switch: one key cut into segments – round at the outer ends, a shared bar
/// between them, exactly one segment lit. Mirror-symmetric for two options.
pub fn switch<T: PartialEq + Copy>(ui: &mut egui::Ui, value: &mut T, options: &[(T, &str)]) -> bool {
    segmented(ui, value, options, false)
}

pub fn segmented<T: PartialEq + Copy>(ui: &mut egui::Ui, value: &mut T, options: &[(T, &str)], small: bool) -> bool {
    let body = ui.style().text_styles.get(&egui::TextStyle::Body).map(|f| f.size).unwrap_or(14.0);
    let size_pt = if small { body - 1.5 } else { body - 0.5 };
    let galleys: Vec<_> = options.iter().map(|(_, l)| key_galley(ui, (*l).into(), size_pt, false)).collect();
    let h = if small { 24.0 } else { ui.spacing().interact_size.y.max(26.0) };
    let pad = if small { 10.0 } else { 14.0 };
    // all segments as wide as the widest: symmetric
    let seg_w = galleys.iter().map(|g| g.size().x).fold(0.0, f32::max) + 2.0 * pad;
    let seg_w = seg_w.max(h * 1.3);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(seg_w * options.len() as f32, h), egui::Sense::hover());
    let mut changed = false;
    // the whole key once, unlit – the light falls across all segments alike
    key_face(ui.painter(), rect, KEY, false);
    for (i, ((v, _), galley)) in options.iter().zip(galleys).enumerate() {
        let seg = Rect::from_min_size(rect.min + egui::vec2(seg_w * i as f32, 0.0), egui::vec2(seg_w, h));
        let resp = ui.interact(seg, ui.id().with(("seg", i, rect.min.x as i32, rect.min.y as i32)), egui::Sense::click());
        let on = *value == *v;
        let clip = ui.painter().with_clip_rect(seg.intersect(ui.clip_rect()));
        let down = resp.is_pointer_button_down_on();
        if on {
            // the lit segment: the same key in amber, cut out of the whole shape (a touch
            // darker while held, so a press shows here too)
            key_face(&clip, rect, if down { mix(KEY_LIT, Color32::BLACK, 0.15) } else { KEY_LIT }, true);
        } else if down {
            key_face(&clip, rect, KEY, true);
        } else if resp.hovered() {
            clip.rect_filled(rect.shrink(1.5), KEY_RADIUS - 1.5, Color32::from_white_alpha(16));
        }
        if i > 0 {
            // the shared bar: a dark groove with a light edge
            let x = seg.left();
            let y = rect.y_range().shrink(2.0);
            ui.painter().vline(x - 0.5, y, Stroke::new(1.5, KEY_EDGE));
            ui.painter().vline(x + 1.0, y, Stroke::new(1.0, Color32::from_white_alpha(28)));
        }
        let pos = seg.center() - galley.size() / 2.0;
        if on {
            ui.painter().galley_with_override_text_color(pos + egui::vec2(0.0, 1.0), galley.clone(), Color32::from_white_alpha(80));
            ui.painter().galley_with_override_text_color(pos, galley, Color32::from_rgb(0x24, 0x12, 0x04));
        } else {
            key_text(ui.painter(), galley, pos, Color32::from_rgb(0xF6, 0xF7, 0xF9), Color32::from_black_alpha(255));
        }
        if resp.clicked() && !on {
            *value = *v;
            changed = true;
        }
    }
    changed
}
