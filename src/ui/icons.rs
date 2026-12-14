use super::theme::{ACCENT, ACCENT_DARK, ERROR, MUTED};
use eframe::egui::{
    Button, Color32, Pos2, Response, Role, Shape, Stroke, StrokeKind, Ui, WidgetInfo, vec2,
};

pub const BUTTON_SIZE: f32 = 34.0;
pub const BUTTON_GAP: f32 = 6.0;
pub const ROW_ACTIONS_WIDTH: f32 = BUTTON_SIZE * 3.0 + BUTTON_GAP * 2.0;

#[derive(Clone, Copy)]
pub enum Icon {
    Edit,
    Delete,
    Execute,
    Sending,
    Clear,
    Tray,
}

pub fn button(ui: &mut Ui, icon: Icon, label: &str, enabled: bool) -> Response {
    let primary = matches!(icon, Icon::Execute | Icon::Sending);
    let mut button = Button::new("").min_size(vec2(BUTTON_SIZE, BUTTON_SIZE));
    if primary {
        button = button.fill(ACCENT).stroke(Stroke::NONE);
    }
    let response = ui.add_enabled(enabled, button);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, response.enabled(), label));

    let color = if !response.enabled() {
        if primary { ACCENT_DARK } else { MUTED }
    } else if primary {
        ACCENT_DARK
    } else if matches!(icon, Icon::Delete) && response.hovered() {
        ERROR
    } else {
        ui.style().interact(&response).fg_stroke.color
    };
    if response.has_focus() {
        let focus = if primary { ACCENT_DARK } else { ACCENT };
        ui.painter().rect_stroke(
            response.rect.shrink(1.0),
            7.0,
            Stroke::new(1.4, focus),
            StrokeKind::Inside,
        );
    }
    draw(ui, icon, response.rect.center(), color);
    response.on_hover_text(label).on_disabled_hover_text(label)
}

fn draw(ui: &Ui, icon: Icon, center: Pos2, color: Color32) {
    let painter = ui.painter();
    let p = |x, y| center + vec2(x, y);
    let stroke = Stroke::new(1.6, color);
    let line = |points: &[(f32, f32)]| {
        painter.add(Shape::line(
            points.iter().map(|&(x, y)| p(x, y)).collect(),
            stroke,
        ));
    };
    match icon {
        Icon::Edit => {
            line(&[
                (-6.7, 3.8),
                (-6.7, 7.0),
                (-3.4, 7.0),
                (7.4, -3.8),
                (7.4, -5.0),
                (5.0, -7.4),
                (3.8, -7.4),
                (-6.7, 3.8),
            ]);
            line(&[(1.8, -5.4), (5.4, -1.8)]);
        }
        Icon::Delete => {
            line(&[(-7.1, -4.4), (7.1, -4.4)]);
            line(&[(-2.7, -4.4), (-2.7, -7.0), (2.7, -7.0), (2.7, -4.4)]);
            line(&[
                (-5.4, -4.4),
                (-4.6, 6.0),
                (-3.7, 7.0),
                (3.7, 7.0),
                (4.6, 6.0),
                (5.4, -4.4),
            ]);
            line(&[(-1.8, -1.7), (-1.8, 4.0)]);
            line(&[(1.8, -1.7), (1.8, 4.0)]);
        }
        Icon::Execute => {
            painter.add(Shape::convex_polygon(
                vec![p(-4.5, -7.0), p(7.2, 0.0), p(-4.5, 7.0)],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Sending => {
            for x in [-5.0, 0.0, 5.0] {
                painter.circle_filled(p(x, 0.0), 1.3, color);
            }
        }
        Icon::Clear => {
            line(&[(-4.1, -4.1), (4.1, 4.1)]);
            line(&[(-4.1, 4.1), (4.1, -4.1)]);
        }
        Icon::Tray => {
            line(&[(0.0, -7.0), (0.0, 2.0)]);
            line(&[(-3.4, -1.4), (0.0, 2.0), (3.4, -1.4)]);
            line(&[
                (-7.0, 0.0),
                (-7.0, 5.7),
                (-5.7, 7.0),
                (5.7, 7.0),
                (7.0, 5.7),
                (7.0, 0.0),
            ]);
        }
    }
}
