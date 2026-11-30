//! 简单的自绘 UI。每帧先完成布局，再 handle_input()，最后 draw()。
//! Rect 和鼠标使用同一套屏幕坐标；控件应互不重叠。

use macroquad::prelude::*;

/// 字体只在绘制时借用；组件本身不依赖业务 State。
#[derive(Clone, Copy)]
pub struct Style<'a> {
    pub font: Option<&'a Font>,
    pub font_size: u16,
    pub text: Color,
    pub background: Color,
    pub hover: Color,
    pub pressed: Color,
    pub border: Color,
    pub accent: Color,
}

impl Default for Style<'_> {
    fn default() -> Self {
        Self {
            font: None,
            font_size: 24,
            text: Color::from_rgba(190, 225, 198, 255),
            background: Color::from_rgba(18, 30, 24, 255),
            hover: Color::from_rgba(30, 53, 39, 255),
            pressed: Color::from_rgba(43, 75, 53, 255),
            border: Color::from_rgba(79, 112, 87, 255),
            accent: Color::from_rgba(145, 225, 160, 255),
        }
    }
}

/// 单行文字；position 是文字区域左上角，不是基线。
pub fn label(text: &str, position: Vec2, style: &Style<'_>) {
    if text.is_empty() {
        return;
    }
    let size = measure_text(text, style.font, style.font_size, 1.0);
    let space = 5.0;
    draw_rectangle(
        position.x - space,
        position.y - space,
        size.width + space * 2.0,
        size.height + space * 2.0,
        style.background,
    );
    // draw_rectangle_lines(
    //     position.x,
    //     position.y,
    //     size.width,
    //     size.height,
    //     1.0,
    //     style.border,
    // );
    draw_text_ex(
        text,
        position.x,
        position.y + size.offset_y,
        TextParams {
            font: style.font,
            font_size: style.font_size,
            color: style.text,
            ..Default::default()
        },
    );
}

// center_x=false 时左对齐；始终在 rect 内垂直居中。
fn text_in_rect(text: &str, rect: Rect, center_x: bool, style: &Style<'_>) {
    if text.is_empty() {
        return;
    }
    let size = measure_text(text, style.font, style.font_size, 1.0);
    let x = rect.x
        + if center_x {
            (rect.w - size.width) / 2.0
        } else {
            0.0
        };
    let y = rect.y + (rect.h - size.height) / 2.0 + size.offset_y;
    draw_text_ex(
        text,
        x,
        y,
        TextParams {
            font: style.font,
            font_size: style.font_size,
            color: style.text,
            ..Default::default()
        },
    );
}

fn dim(mut color: Color, enabled: bool) -> Color {
    if !enabled {
        color.a *= 0.4;
    }
    color
}

/// 仅共享点击判定，不做事件分发或焦点管理。
#[derive(Default)]
struct ClickState {
    hovered: bool,
    armed: bool,
}

impl ClickState {
    fn handle_input(&mut self, rect: Rect, enabled: bool) -> bool {
        if !enabled {
            *self = Self::default();
            return false;
        }
        let (x, y) = mouse_position();
        self.hovered = rect.w > 0.0 && rect.h > 0.0 && rect.contains(vec2(x, y));

        if is_mouse_button_pressed(MouseButton::Left) {
            self.armed = self.hovered;
        }
        let released = is_mouse_button_released(MouseButton::Left);
        let clicked = released && self.armed && self.hovered;

        // 即使 release 发生在控件外部，也必须清掉按下状态。
        if released || !is_mouse_button_down(MouseButton::Left) {
            self.armed = false;
        }
        clicked
    }

    fn background(&self, style: &Style<'_>, enabled: bool, selected: bool) -> Color {
        let color = if enabled && self.hovered && self.armed {
            style.pressed
        } else if (enabled && self.hovered) || selected {
            style.hover
        } else {
            style.background
        };
        dim(color, enabled)
    }
}

pub struct Button {
    pub text: String,
    pub rect: Rect,
    pub enabled: bool,
    input: ClickState,
}

impl Button {
    pub fn new(text: impl Into<String>, rect: Rect) -> Self {
        Self {
            text: text.into(),
            rect,
            enabled: true,
            input: ClickState::default(),
        }
    }

    /// 内部按下、内部松开时返回 true；持续按住不会重复触发。
    pub fn handle_input(&mut self) -> bool {
        self.input.handle_input(self.rect, self.enabled)
    }

    pub fn draw(&self, style: &Style<'_>) {
        self.draw_selected(style, false);
    }

    fn draw_selected(&self, style: &Style<'_>, selected: bool) {
        let r = self.rect;
        if r.w <= 0.0 || r.h <= 0.0 {
            return;
        }
        let border = if selected { style.accent } else { style.border };
        draw_rectangle(
            r.x,
            r.y,
            r.w,
            r.h,
            self.input.background(style, self.enabled, selected),
        );
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, dim(border, self.enabled));
        let text_style = Style {
            text: dim(style.text, self.enabled),
            ..*style
        };
        text_in_rect(&self.text, r, true, &text_style);
    }
}

pub struct Checkbox<T> {
    pub name: String,
    pub value: T,
    pub checked: bool,
    pub rect: Rect,
    pub enabled: bool,

    input: ClickState,
}

impl<T> Checkbox<T> {
    pub fn new(name: impl Into<String>, value: T, checked: bool, rect: Rect) -> Self {
        Self {
            name: name.into(),
            value,
            checked,
            rect,
            enabled: true,
            input: ClickState::default(),
        }
    }

    pub fn layout(&mut self, rect: Rect) {
        self.rect = rect;
    }

    /// 勾选状态发生变化时返回 true。
    pub fn handle_input(&mut self) -> bool {
        if self.input.handle_input(self.rect, self.enabled) {
            self.checked = !self.checked;
            return true;
        }

        false
    }

    /// 返回选中的业务值。
    pub fn selected(&self) -> Option<&T> {
        self.checked.then_some(&self.value)
    }

    pub fn draw(&self, style: &Style<'_>) {
        let r = self.rect;

        if r.w <= 0.0 || r.h <= 0.0 {
            return;
        }

        // 复选框尺寸
        let side = (style.font_size as f32).min(r.h).min(r.w);

        // 复选框位置，垂直居中
        let x = r.x;
        let y = r.y + (r.h - side) / 2.0;

        // 背景颜色
        let background = self.input.background(style, self.enabled, false);

        // 边框颜色
        let border = if self.checked {
            style.accent
        } else {
            style.border
        };

        // 绘制背景
        draw_rectangle(x, y, side, side, background);

        // 绘制边框
        draw_rectangle_lines(x, y, side, side, 1.0, dim(border, self.enabled));

        // 绘制勾选标记
        if self.checked {
            let color = dim(style.accent, self.enabled);

            draw_line(
                x + side * 0.2,
                y + side * 0.5,
                x + side * 0.43,
                y + side * 0.73,
                2.0,
                color,
            );

            draw_line(
                x + side * 0.43,
                y + side * 0.73,
                x + side * 0.8,
                y + side * 0.25,
                2.0,
                color,
            );
        }

        // 文字区域
        let text_rect = Rect::new(x + side + 10.0, r.y, (r.w - side - 10.0).max(0.0), r.h);

        let text_style = Style {
            text: dim(style.text, self.enabled),
            ..*style
        };

        // 绘制文字
        text_in_rect(&self.name, text_rect, false, &text_style);
    }
}

/// 可滚动的下拉单选框；T 是选项对应的业务值。
pub struct Selector<T> {
    options: Vec<(String, T)>,
    selected: Option<usize>,
    pub rect: Rect,
    enabled: bool,
    open: bool,
    first: usize,
    header: ClickState,
    pressed_item: Option<usize>,
}

impl<T> Selector<T> {
    const MAX_VISIBLE: usize = 6;

    pub fn new<S: Into<String>>(options: impl IntoIterator<Item = (S, T)>, rect: Rect) -> Self {
        let options: Vec<(String, T)> = options
            .into_iter()
            .map(|(text, value)| (text.into(), value))
            .collect();
        let selected = if options.is_empty() { None } else { Some(0) };
        Self {
            options,
            selected,
            rect,
            enabled: true,
            open: false,
            first: 0,
            header: ClickState::default(),
            pressed_item: None,
        }
    }

    pub fn layout(&mut self, rect: Rect) {
        self.rect = rect;
    }

    pub fn selected(&self) -> Option<&T> {
        self.options.get(self.selected?).map(|(_, value)| value)
    }

    pub fn selected_index(&self) -> Option<usize> {
        self.selected
    }

    pub fn select(&mut self, index: usize) -> bool {
        if index >= self.options.len() || self.selected == Some(index) {
            return false;
        }
        self.selected = Some(index);
        true
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn close(&mut self) {
        self.open = false;
        self.pressed_item = None;
        self.header = ClickState::default();
    }

    pub fn options(&self) -> &Vec<(String, T)> {
        &self.options
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if !enabled {
            self.close();
        }
    }

    // 每项与主控件等高；只绘制完整可见的行。
    fn popup(&self) -> (Rect, usize) {
        let r = self.rect;
        if r.w <= 0.0 || r.h <= 0.0 {
            return (Rect::default(), 0);
        }
        let wanted = self.options.len().min(Self::MAX_VISIBLE);
        let below = ((screen_height() - r.y - r.h).max(0.0) / r.h) as usize;
        let above = (r.y.max(0.0) / r.h) as usize;
        let upward = below < wanted && above > below;
        let rows = wanted.min(if upward { above } else { below });
        let height = rows as f32 * r.h;
        let y = if upward { r.y - height } else { r.y + r.h };
        (Rect::new(r.x, y, r.w, height), rows)
    }

    fn first_visible(&self, rows: usize) -> usize {
        self.first.min(self.options.len().saturating_sub(rows))
    }

    fn item_at(&self, mouse: Vec2, popup: Rect, rows: usize) -> Option<usize> {
        if rows == 0 || !popup.contains(mouse) {
            return None;
        }
        // 右侧窄条是滚动位置指示器，不参与选项点击。
        if self.options.len() > rows && mouse.x >= popup.x + popup.w - 10.0 {
            return None;
        }
        let row = ((mouse.y - popup.y) / self.rect.h) as usize;
        if row >= rows {
            return None;
        }
        Some(self.first_visible(rows) + row)
    }

    /// 只有选项发生改变时返回 true；打开、关闭不算改变。
    pub fn handle_input(&mut self) -> bool {
        if !self.enabled || self.options.is_empty() {
            self.close();
            return false;
        }

        let (popup, rows) = self.popup();
        if self.open && (rows == 0 || is_key_pressed(KeyCode::Escape)) {
            self.close();
            return false;
        }

        if self.header.handle_input(self.rect, true) {
            if self.open {
                self.close();
            } else if rows > 0 {
                self.open = true;
                // 展开时定位到当前选项所在的可见范围。
                self.first = self
                    .selected
                    .unwrap_or(0)
                    .min(self.options.len().saturating_sub(rows));
            }
            return false;
        }
        if !self.open {
            return false;
        }

        let (x, y) = mouse_position();
        let mouse = vec2(x, y);
        self.first = self.first_visible(rows);

        if popup.contains(mouse) {
            let (_, wheel) = mouse_wheel();
            if wheel > 0.0 {
                self.first = self.first.saturating_sub(1);
                self.pressed_item = None;
            } else if wheel < 0.0 {
                self.first = (self.first + 1).min(self.options.len() - rows);
                self.pressed_item = None;
            }
        }

        let hovered = self.item_at(mouse, popup, rows);
        if is_mouse_button_pressed(MouseButton::Left) {
            if !popup.contains(mouse) && !self.rect.contains(mouse) {
                self.close();
                return false;
            }
            self.pressed_item = hovered;
        }
        if is_mouse_button_released(MouseButton::Left) {
            let pressed = self.pressed_item.take();
            if let Some(index) = pressed {
                if hovered == Some(index) {
                    let changed = self.select(index);
                    self.close();
                    return changed;
                }
            }
        } else if !is_mouse_button_down(MouseButton::Left) {
            self.pressed_item = None;
        }
        false
    }

    pub fn draw(&self, style: &Style<'_>) {
        let r = self.rect;
        if r.w <= 0.0 || r.h <= 0.0 {
            return;
        }
        let enabled = self.enabled && !self.options.is_empty();
        let border = if self.open {
            style.accent
        } else {
            style.border
        };
        draw_rectangle(
            r.x,
            r.y,
            r.w,
            r.h,
            self.header.background(style, enabled, false),
        );
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, dim(border, enabled));

        let text = self
            .selected
            .and_then(|i| self.options.get(i))
            .map(|(text, _)| text.as_str())
            .unwrap_or("-");
        let text_style = Style {
            text: dim(style.text, enabled),
            ..*style
        };
        text_in_rect(
            text,
            Rect::new(r.x + 10.0, r.y, (r.w - 36.0).max(0.0), r.h),
            false,
            &text_style,
        );

        // 用线段绘制箭头，不依赖字体中的特殊字符。
        let cx = r.x + r.w - 16.0;
        let cy = r.y + r.h / 2.0;
        let dy = if self.open { -4.0 } else { 4.0 };
        let arrow = dim(style.accent, enabled);
        draw_line(cx - 5.0, cy - dy, cx, cy + dy, 2.0, arrow);
        draw_line(cx, cy + dy, cx + 5.0, cy - dy, 2.0, arrow);

        if !self.open {
            return;
        }
        let (popup, rows) = self.popup();
        if rows == 0 {
            return;
        }
        let first = self.first_visible(rows);
        let (mx, my) = mouse_position();
        let hovered = self.item_at(vec2(mx, my), popup, rows);
        let scrolling = self.options.len() > rows;
        let width = (popup.w - if scrolling { 10.0 } else { 0.0 }).max(0.0);

        // 不透明的弹层背景，避免下面的文字透出来。
        let mut background = style.background;
        background.a = 1.0;
        draw_rectangle(popup.x, popup.y, popup.w, popup.h, background);

        for row in 0..rows {
            let index = first + row;
            let selected = self.selected == Some(index);
            let item = Rect::new(popup.x, popup.y + row as f32 * r.h, width, r.h);
            let fill = if hovered == Some(index) && self.pressed_item == Some(index) {
                style.pressed
            } else if hovered == Some(index) || selected {
                style.hover
            } else {
                background
            };
            draw_rectangle(item.x, item.y, item.w, item.h, fill);
            let item_style = Style {
                text: if selected { style.accent } else { style.text },
                ..*style
            };
            text_in_rect(
                &self.options[index].0,
                Rect::new(item.x + 10.0, item.y, (item.w - 20.0).max(0.0), item.h),
                false,
                &item_style,
            );
        }

        if scrolling {
            let track = popup.h;
            let thumb = track * rows as f32 / self.options.len() as f32;
            let progress = first as f32 / (self.options.len() - rows) as f32;
            draw_rectangle(
                popup.x + popup.w - 6.0,
                popup.y + (track - thumb) * progress,
                3.0,
                thumb,
                style.accent,
            );
        }
        draw_rectangle_lines(popup.x, popup.y, popup.w, popup.h, 1.0, style.border);
    }
}

pub fn draw_round_line(from: Vec2, to: Vec2, thickness: f32, color: Color) {
    draw_line(from.x, from.y, to.x, to.y, thickness, color);
    let radius = thickness / 2.0;
    draw_circle(from.x, from.y, radius, color);
    draw_circle(to.x, to.y, radius, color);
}

pub fn catmull_rom(p0: Vec2, p1: Vec2, p2: Vec2, p3: Vec2, t: f32) -> Vec2 {
    let t2 = t * t;
    let t3 = t2 * t;
    0.5 * (2.0 * p1
        + (p2 - p0) * t
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
        + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3)
}

pub fn draw_smooth_line(points: &[Vec2], thickness: f32, color: Color) {
    if points.len() < 2 {
        return;
    }

    const SEGMENTS: usize = 16;

    for i in 0..points.len() - 1 {
        let p0 = points[i.saturating_sub(1)];
        let p1 = points[i];
        let p2 = points[i + 1];
        let p3 = points[(i + 2).min(points.len() - 1)];

        let mut prev = p1;

        for j in 1..=SEGMENTS {
            let t = j as f32 / SEGMENTS as f32;
            let pos = catmull_rom(p0, p1, p2, p3, t);

            if prev.distance_squared(pos) > 0.000001 {
                draw_line(prev.x, prev.y, pos.x, pos.y, thickness, color);

                // 消除相邻线段之间的连接缝隙
                draw_circle(pos.x, pos.y, thickness / 2.0, color);
            }

            prev = pos;
        }
    }
}
