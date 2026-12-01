//! Small stateless building blocks shared by every pane.

use gpui::{
    AnimationExt, BoxShadow, Div, FontWeight, Hsla, Pixels, Rems, SharedString, Stateful, Svg,
    Window, div, point, prelude::*, px, rems, svg,
};

// ------------------------------------------------------------------ interface zoom
//
// The interface is laid out in design points: its size at 100%. Every window draws them
// through GPUI's rem (`apply_zoom` sets it to 16 design points at the zoom), so sizes made
// with `dp` grow and shrink with Settings › Appearance › Interface size. What arrives from
// the screen (pointer positions, measured bounds) is in screen points: `from_screen` turns
// it into design points, and `to_screen` turns design points into what takes only screen
// points (window sizes, scroll offsets, shadows).

/// The interface's scale, as `f32` bits (1.0 until the settings say otherwise).
static ZOOM: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0x3f80_0000);

/// The interface's scale (1 is its own size).
pub fn zoom() -> f32 {
    f32::from_bits(ZOOM.load(std::sync::atomic::Ordering::Relaxed))
}

/// Sets the scale every window draws at from its next frame.
pub fn set_zoom(zoom: f32) {
    ZOOM.store(zoom.to_bits(), std::sync::atomic::Ordering::Relaxed);
}

/// A size in design points: `n` points at 100%, scaled with the interface zoom.
pub fn dp(n: f32) -> Rems {
    rems(n / 16.)
}

/// Design points as screen points, for what takes only those.
pub fn to_screen(n: f32) -> Pixels {
    px(n * zoom())
}

/// Screen points (a pointer's position, measured bounds) as design points.
pub fn from_screen(p: Pixels) -> f32 {
    f32::from(p) / zoom()
}

/// Draws this window at the interface zoom: called first in each window's `render`.
pub fn apply_zoom(window: &mut Window) {
    window.set_rem_size(px(16. * zoom()));
}

use crate::theme::{MONO, Theme, Tone, c, gradient};

pub fn icon(name: &str, size: f32, color: Hsla) -> Svg {
    svg()
        .path(SharedString::from(format!("icons/{name}.svg")))
        .size(dp(size))
        .flex_none()
        .text_color(color)
}

/// A window's top bar with its 1pt bottom border. The 50pt above the border centre what is in
/// it on y = 25, the line of the traffic lights, with the same space above and below.
pub const TOP_BAR: f32 = 51.;

/// `TOP_BAR` in design points: the traffic lights don't zoom, so the bar they line up with
/// keeps its 51 screen points whatever the interface zoom.
pub fn top_bar() -> f32 {
    TOP_BAR / zoom()
}

pub fn mono(text: impl Into<SharedString>, color: Hsla) -> Div {
    div()
        .font_family(MONO)
        .font_weight(FontWeight::MEDIUM)
        .text_size(dp(11.))
        .line_height(dp(14.))
        .text_color(color)
        .flex_none()
        .child(text.into())
}

pub fn overline(text: impl Into<SharedString>, color: Hsla) -> Div {
    div()
        .font_family(MONO)
        .font_weight(FontWeight::MEDIUM)
        .text_size(dp(10.))
        .line_height(dp(12.))
        .text_color(color)
        .child(text.into())
}

pub fn meta(text: impl Into<SharedString>, color: Hsla) -> Div {
    div()
        .text_size(dp(12.))
        .line_height(dp(16.))
        .text_color(color)
        .child(text.into())
}

pub fn kbd(t: &Theme, key: &str) -> Div {
    div()
        .flex()
        .flex_none()
        .justify_center()
        .min_w(dp(18.))
        .px(dp(5.))
        .py(dp(2.))
        .rounded(dp(5.))
        .bg(t.kbd_bg)
        .border_1()
        .border_color(t.kbd_border)
        .child(mono(key.to_string(), t.text2))
}

pub fn avatar(tone: Tone, initials: &str, size: f32) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(dp(size))
        .rounded_full()
        .bg(tone.gradient())
        .border_1()
        .border_color(c(0xffffff, 0.18))
        .text_size(dp(size * 0.37))
        .line_height(dp(size * 0.5))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(gpui::white())
        .child(initials.to_string())
}

/// The hairline on an avatar's edge, as a ring to lay over a picture of `size` points
/// (the initials' circle has it as its border, `avatar`). A ring rather than a border on
/// the picture's own box, which would move the picture in by its width at the top and
/// left, off centre.
pub fn avatar_ring(size: f32) -> Div {
    div()
        .absolute()
        .top_0()
        .left_0()
        .size(dp(size))
        .rounded_full()
        .border_1()
        .border_color(c(0xffffff, 0.18))
}

pub fn pill(t: &Theme, label: &str, dot: Hsla) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(dp(6.))
        .pl(dp(7.))
        .pr(dp(9.))
        .py(dp(2.))
        .rounded_full()
        .bg(t.hover)
        .border_1()
        .border_color(t.border)
        .child(div().size(dp(6.)).rounded_full().bg(dot))
        .child(meta(label.to_string(), t.text2))
}

/// A thread's attached files, right after its subject: `pill`'s height, radius and border
/// with a paperclip, and no colour of its own (no dot, no count).
pub fn attachment_pill(t: &Theme) -> Div {
    div()
        // Half a point up, as `pill` beside the sender: GPUI sets Geist a little low in its
        // line, so centred on the line the paperclip read under the subject's capitals and
        // digits. The same in the list and search.
        .relative()
        .top(dp(-0.5))
        .flex()
        .flex_none()
        .items_center()
        .px(dp(6.))
        .py(dp(2.))
        .rounded_full()
        .bg(t.hover)
        .border_1()
        .border_color(t.border)
        // As tall as `pill`'s words, so both pills are one height.
        .child(
            div()
                .flex()
                .items_center()
                .h(dp(16.))
                .child(icon("clip", 12., t.text2)),
        )
}

/// How wide `attachment_pill` is, in points: its padding, paperclip and border, to make room
/// for it before the subject is cut.
pub const ATTACHMENT_PILL_WIDTH: f32 = 6. + 12. + 6. + 2.;

/// A square icon button. On hover the background lights up and the icon brightens; give it
/// an id and `.press(t)` for the pressed state.
pub fn icon_button(t: &Theme, name: &str) -> Div {
    let (hover, bright) = (t.hover, t.text);
    div()
        .group("icon-button")
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(dp(30.))
        .rounded(dp(8.))
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .child(icon(name, 16., t.text2).group_hover("icon-button", move |s| s.text_color(bright)))
}

/// The pressed look for anything clickable, so a click is felt the moment it lands.
pub trait Press {
    /// Icon buttons, rows and menu items: a firmer background while held.
    fn press(self, t: &Theme) -> Self;
    /// Text buttons (their own colours stay): dimmed a little while held.
    fn press_soft(self) -> Self;
}

impl Press for Stateful<Div> {
    fn press(self, t: &Theme) -> Self {
        let held = t.selected;
        self.active(move |s| s.bg(held))
    }

    fn press_soft(self) -> Self {
        self.active(|s| s.opacity(0.72))
    }
}

pub fn shadow(color: Hsla, y: f32, blur: f32, spread: f32) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(px(0.), to_screen(y)),
        blur_radius: to_screen(blur),
        spread_radius: to_screen(spread),
    }
}

pub enum ButtonKind {
    Primary,
    Secondary,
    Ghost,
}

pub fn button(t: &Theme, kind: ButtonKind, label: &str, key: Option<&str>) -> Div {
    let base = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(dp(8.))
        .pl(dp(14.))
        .pr(dp(if key.is_some() { 10. } else { 14. }))
        .py(dp(6.))
        .rounded(dp(9.))
        .cursor_pointer()
        .font_weight(FontWeight::SEMIBOLD);
    let (hover, strong, selected) = (t.hover, t.border_strong, t.selected);
    match kind {
        ButtonKind::Primary => base
            // Brighter on hover, eased in and out by `glow`.
            .bg(primary_fill(0.))
            .text_color(gpui::white())
            .child(label.to_string())
            .children(key.map(|k| {
                div()
                    .px(dp(5.))
                    .py(dp(2.))
                    .rounded(dp(5.))
                    .bg(c(0xffffff, 0.18))
                    .child(mono(k.to_string(), gpui::white()))
            })),
        ButtonKind::Secondary => base
            .bg(t.hover)
            .border_1()
            .border_color(t.border_strong)
            .hover(move |s| s.bg(selected).border_color(strong))
            .text_color(t.text)
            .child(label.to_string())
            .children(key.map(|k| kbd(t, k))),
        ButtonKind::Ghost => base
            .hover(move |s| s.bg(hover))
            .text_color(t.text)
            .child(label.to_string())
            .children(key.map(|k| kbd(t, k))),
    }
}

/// The primary button's gradient, from at rest (0) to hovered (1): brighter on hover,
/// inside the button. (A glow around it would spill onto whatever is behind.)
pub fn primary_fill(level: f32) -> gpui::Background {
    let mix = |rest: u32, hover: u32| {
        let (a, b) = (gpui::rgb(rest), gpui::rgb(hover));
        let lerp = |x: f32, y: f32| x + (y - x) * level;
        gpui::Hsla::from(gpui::Rgba {
            r: lerp(a.r, b.r),
            g: lerp(a.g, b.g),
            b: lerp(a.b, b.b),
            a: 1.,
        })
    };
    gradient(90., mix(0x8b7cff, 0xa397ff), mix(0xff7ab6, 0xff95c6))
}

/// Each primary button's glow, by key: whether the pointer is on it, and the fade toward
/// that (from `from`, since `since`).
#[derive(Clone, Copy, Default)]
struct Glow {
    hovered: bool,
    from: f32,
    since: Option<std::time::Instant>,
}

impl Glow {
    /// The glow's level now, 0 to 1, and whether it is still fading.
    fn level(&self) -> (f32, bool) {
        let to = if self.hovered { 1. } else { 0. };
        let Some(since) = self.since else {
            return (to, false);
        };
        let t = (since.elapsed().as_secs_f32() / GLOW_TIME.as_secs_f32()).min(1.);
        let eased = 1. - (1. - t).powi(3);
        (self.from + (to - self.from) * eased, t < 1.)
    }
}

thread_local! {
    static GLOWS: std::cell::RefCell<std::collections::HashMap<&'static str, Glow>> =
        Default::default();
}

const GLOW_TIME: std::time::Duration = std::time::Duration::from_millis(220);

/// Tells a primary button's glow whether the pointer is on it. For a button that has its
/// own hover listener (one per element); others use `glow`, which listens itself.
pub fn glow_hovered(key: &'static str, hovered: bool, window: &mut gpui::Window) {
    GLOWS.with_borrow_mut(|glows| {
        let glow = glows.entry(key).or_default();
        if glow.hovered != hovered {
            *glow = Glow {
                hovered,
                from: glow.level().0,
                since: Some(std::time::Instant::now()),
            };
        }
    });
    window.refresh();
}

/// A primary button whose glow brightens and fades over a moment instead of jumping, from
/// wherever it is when the pointer comes or goes. `key` names it for its whole life.
///
/// The fade is timed by the clock, not by an animation element: one keyed by the hover's
/// changes would give the button a new identity as the pointer arrives, and a click whose
/// press and release land on two identities is lost.
pub fn glow(button: Stateful<Div>, key: &'static str, listen: bool) -> Stateful<Div> {
    let now = GLOWS.with_borrow(|glows| glows.get(key).copied().unwrap_or_default());
    let (level, fading) = now.level();
    let button = if listen {
        button.on_hover(move |hovered, window, _| glow_hovered(key, *hovered, window))
    } else {
        button
    };
    // A button gone while hovered (Send closes the message) is not hovered when it is back:
    // whenever it is drawn, where the pointer really is wins.
    button.relative().bg(primary_fill(level)).child(
        gpui::canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                if now.hovered && !bounds.contains(&window.mouse_position()) {
                    // At rest at once: nobody saw it leave.
                    GLOWS.with_borrow_mut(|glows| {
                        glows.insert(key, Glow::default());
                    });
                    window.refresh();
                } else if fading {
                    window.request_animation_frame();
                }
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full(),
    )
}

/// Builds the tooltip for a button. Pass an empty `key` when there is no shortcut.
pub fn tip(
    dark: bool,
    label: impl Into<SharedString>,
    key: impl Into<SharedString>,
) -> impl Fn(&mut gpui::Window, &mut gpui::App) -> gpui::AnyView + 'static {
    let (label, key) = (label.into(), key.into());
    move |window, cx| crate::tooltip::build(dark, label.clone(), key.clone(), window, cx)
}

// ------------------------------------------------------------------ loading line

/// Whether a loading line shows, and for how long. A load that is over quickly never shows
/// it (`SHOW_AFTER`), and one that shows stays a moment at least (`SHOWN_FOR`), so a fast
/// load does not flicker it on and off. Once the load is over, the bar finishes the pass it
/// is on, out past the right edge, and only then does the line go.
#[derive(Default)]
pub struct LoadingLine {
    /// Loading since then (whether shown yet or not).
    since: Option<std::time::Instant>,
    /// Shown since then; the bar's first pass began then too. Its position is worked out
    /// from this, never from an animation's own state, so nothing (a redraw, the line
    /// moving in the tree) sends it back to the start before it has crossed the line.
    shown: Option<std::time::Instant>,
    /// The load is over: the line goes then, when the bar's pass ends.
    until: Option<std::time::Instant>,
    /// Waits this long before it shows, when longer than `SHOW_AFTER` (`patient`).
    show_after: Option<std::time::Duration>,
}

/// How long a load runs before its line shows.
const SHOW_AFTER: std::time::Duration = std::time::Duration::from_millis(150);
/// How long a line that showed stays, however soon the load is over.
const SHOWN_FOR: std::time::Duration = std::time::Duration::from_millis(600);
/// How long the strip under the bar takes to fade in, and out at the end of the last pass.
const LINE_FADE: std::time::Duration = std::time::Duration::from_millis(250);
/// One pass of the bar, from wholly off the left edge to wholly off the right one.
const PASS: std::time::Duration = std::time::Duration::from_millis(1400);
/// The bar's width, as a share of the line's.
const BAR: f32 = 0.45;
/// How far past each edge a pass starts and ends, so the bar's slow start and end happen
/// out of sight and what shows of it moves evenly.
const PAST_EDGE: f32 = 0.15;

impl LoadingLine {
    /// A line that shows only for a load that takes a while (`after`): one where a quick
    /// switch (an account, a tab) should never flash it.
    pub fn patient(after: std::time::Duration) -> Self {
        LoadingLine {
            show_after: Some(after),
            ..Default::default()
        }
    }

    /// Whether it is showing (the bar is on the line).
    pub fn showing(&self) -> bool {
        self.shown.is_some()
    }

    /// Called each frame with whether something is loading now. True while a frame is
    /// wanted for the line to change (to show, or to stop showing) on its own. While the
    /// line shows, its animation asks for the frames.
    pub fn update(&mut self, loading: bool) -> bool {
        let now = std::time::Instant::now();
        if loading {
            // Back before the line went: it goes on, the bar on the same pass.
            self.until = None;
            let since = *self.since.get_or_insert(now);
            if self.shown.is_none() && since.elapsed() >= self.show_after.unwrap_or(SHOW_AFTER) {
                self.shown = Some(now);
            }
            return self.shown.is_none();
        }
        self.since = None;
        let Some(shown) = self.shown else {
            return false;
        };
        let until = match self.until {
            Some(until) => until,
            None if now.saturating_duration_since(shown) < SHOWN_FOR => return true,
            None => *self.until.insert(Self::pass_end(shown, now)),
        };
        if now >= until {
            self.shown = None;
            self.until = None;
        }
        false
    }

    /// When the pass the bar is on at `now` ends, with the bar wholly past the right edge.
    fn pass_end(origin: std::time::Instant, now: std::time::Instant) -> std::time::Instant {
        let passes = now.saturating_duration_since(origin).as_nanos() / PASS.as_nanos() + 1;
        origin + PASS * passes as u32
    }

    /// The bar's left edge at `now`, as a share of the line's width: it goes one way only,
    /// from past the left edge to past the right one, and a pass starts again only once
    /// the last one has wholly left the line.
    fn bar_left(origin: std::time::Instant, now: std::time::Instant) -> f32 {
        let pass = PASS.as_secs_f32();
        let p = (now.saturating_duration_since(origin).as_secs_f32() % pass) / pass;
        let eased = 0.5 - 0.5 * (std::f32::consts::PI * p).cos();
        let (from, to) = (-BAR - PAST_EDGE, 1. + PAST_EDGE);
        from + (to - from) * eased
    }

    /// The strip under the bar: it fades in as the line shows, and out as the last pass
    /// ends (the bar is past the edge by then).
    fn strip_opacity(
        shown: std::time::Instant,
        until: Option<std::time::Instant>,
        now: std::time::Instant,
    ) -> f32 {
        let fade = LINE_FADE.as_secs_f32();
        let fade_in = (now.saturating_duration_since(shown).as_secs_f32() / fade).min(1.);
        let fade_out = until.map_or(1., |at| {
            (at.saturating_duration_since(now).as_secs_f32() / fade).min(1.)
        });
        fade_in.min(fade_out)
    }

    /// The thin line under a toolbar: a bar glides along it, from one edge to the other,
    /// while something loads. Its 2pt strip is always there, so nothing below it moves.
    /// `id` names its animation.
    pub fn view(&self, t: &Theme, id: &'static str) -> Div {
        self.drawn(Some(t.border), id)
    }

    /// The bar alone, over a line drawn by what holds it (the Inbox zero horizon).
    pub fn bar_only(&self, id: &'static str) -> Div {
        self.drawn(None, id)
    }

    fn drawn(&self, strip: Option<Hsla>, id: &'static str) -> Div {
        let line = div().relative().flex_none().h(dp(2.)).overflow_hidden();
        let Some(shown) = self.shown else {
            return line;
        };
        let until = self.until;
        let border = strip.unwrap_or(gpui::transparent_black());
        line.child(div().absolute().inset_0().with_animation(
            id,
            // Only asks for a frame each time: where the bar is and how much the strip
            // shows come from the clock.
            gpui::Animation::new(PASS).repeat(),
            move |line, _| {
                let now = std::time::Instant::now();
                line.child(
                    div()
                        .absolute()
                        .inset_0()
                        .bg(border)
                        .opacity(Self::strip_opacity(shown, until, now)),
                )
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .h_full()
                        .w(gpui::relative(BAR))
                        .rounded_full()
                        .bg(gradient(90., c(0x8b7cff, 0.), c(0xff7ab6, 1.)))
                        .left(gpui::relative(Self::bar_left(shown, now))),
                )
            },
        ))
    }
}

/// What went wrong, in a soft rose box with an alert icon (the Add account sheet, Settings ›
/// Privacy & Security › Contacts). It opens over a moment (its height and opacity) so what
/// holds it grows smoothly instead of jumping.
pub fn error_callout(t: &crate::theme::Theme, error: &SharedString) -> gpui::AnyElement {
    let callout = div()
        .flex()
        .items_start()
        .gap(dp(10.))
        .px(dp(12.))
        .py(dp(10.))
        .rounded(dp(10.))
        .bg(t.rose.opacity(0.1))
        .border_1()
        .border_color(t.rose.opacity(0.3))
        .child(div().pt(dp(1.)).child(icon("alert", 15., t.rose)))
        .child(
            div()
                .flex_1()
                .min_w(dp(0.))
                .text_size(dp(12.5))
                .line_height(dp(18.))
                .text_color(t.text)
                .child(error.clone()),
        );
    if crate::system::reduces_motion() {
        return callout.into_any_element();
    }
    // Each new message opens again (keyed by its text).
    let key = {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        error.hash(&mut hasher);
        hasher.finish() as usize
    };
    div()
        .overflow_hidden()
        .child(callout)
        .with_animation(
            ("error-callout", key),
            gpui::Animation::new(std::time::Duration::from_millis(280))
                .with_easing(gpui::ease_out_quint()),
            // Taller than any message, so the box is never cut once open.
            |d, delta| d.max_h(dp(160. * delta)).opacity(delta),
        )
        .into_any_element()
}

#[cfg(test)]
mod loading_line_tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn a_load_over_at_once_never_shows_its_line() {
        let mut line = LoadingLine::default();
        // Loading, not shown yet: a frame is wanted for it to show later.
        assert!(line.update(true));
        assert!(line.shown.is_none());
        assert!(!line.update(false));
        assert!(line.shown.is_none() && line.until.is_none());
    }

    #[test]
    fn a_line_that_showed_stays_a_moment_then_ends_with_its_pass() {
        let mut line = LoadingLine {
            since: Some(Instant::now() - SHOW_AFTER),
            ..Default::default()
        };
        assert!(!line.update(true));
        assert!(line.shown.is_some());
        // Done at once: it stays its moment.
        assert!(line.update(false));
        assert!(line.until.is_none());
        // Past its moment: it stays until the pass it is on is over, not a moment less.
        let start = Instant::now() - SHOWN_FOR;
        line.shown = Some(start);
        line.update(false);
        let until = line.until.expect("ending");
        assert!(line.shown.is_some());
        assert_eq!(until, start + PASS);
        // Once the pass is over, the line goes.
        line.until = Some(Instant::now() - Duration::from_millis(1));
        line.update(false);
        assert!(line.shown.is_none() && line.until.is_none());
    }

    #[test]
    fn the_line_ends_only_when_the_bar_is_past_the_right_edge() {
        let origin = Instant::now();
        for ms in [0u64, 300, 700, 1399, 1400, 2100, 5000] {
            let now = origin + Duration::from_millis(ms);
            let end = LoadingLine::pass_end(origin, now);
            assert!(end > now, "ends before {ms}ms");
            assert!(end - now <= PASS);
            // Just before the end the bar is wholly past the right edge.
            assert!(LoadingLine::bar_left(origin, end - Duration::from_millis(1)) >= 1.);
        }
    }

    #[test]
    fn the_bar_crosses_the_whole_line_one_way_before_it_starts_again() {
        let origin = Instant::now();
        let at = |ms: u64| LoadingLine::bar_left(origin, origin + Duration::from_millis(ms));
        let pass = PASS.as_millis() as u64;
        // A pass starts with the bar wholly off the left edge ...
        assert!(at(0) + BAR <= 0.);
        // ... only ever moves right ...
        let mut last = at(0);
        for ms in (10..pass).step_by(10) {
            let left = at(ms);
            assert!(left >= last, "went back at {ms}ms");
            last = left;
        }
        // ... and has wholly left the right edge before the next one starts.
        assert!(at(pass - 1) >= 1.);
        assert!(at(pass) + BAR <= 0.);
    }

    #[test]
    fn a_load_back_before_the_line_ends_keeps_the_bar_going() {
        let start = Instant::now() - SHOWN_FOR;
        let mut line = LoadingLine {
            shown: Some(start),
            ..Default::default()
        };
        line.update(false);
        assert!(line.until.is_some());
        line.update(true);
        assert!(line.until.is_none());
        assert_eq!(line.shown, Some(start));
    }
}
