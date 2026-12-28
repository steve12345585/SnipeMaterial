use craft_behavior::value::EditEvents;
use craft_theme::Srgba;
use snipematerial_engine::geom::view::Background;
use snipematerial_engine::image::{linear_to_srgb, srgb_to_linear};
use serde_json::{Value, json};

use crate::SnipeMaterialApp;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum ColorTarget {
    Ambient,
    Point1,
    Point2,
    CameraBackground,
}

impl ColorTarget {
    pub(super) const ALL: [Self; 4] = [Self::Ambient, Self::Point1, Self::Point2, Self::CameraBackground];

    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Ambient => "ambient",
            Self::Point1 => "light1",
            Self::Point2 => "light2",
            Self::CameraBackground => "backgroundColor",
        }
    }

    pub(super) fn read(self, app: &SnipeMaterialApp) -> (bool, Srgba) {
        let view = &app.session.view3d;
        let (enabled, color, alpha) = match self {
            Self::CameraBackground => (view.background == Background::Color, view.background_color, view.background_alpha),
            Self::Ambient => (view.ambient.enabled, view.ambient.color, view.ambient.alpha),
            Self::Point1 | Self::Point2 => {
                let point = view.lights[usize::from(self == Self::Point2)];
                (point.enabled, point.color, point.alpha)
            }
        };
        (enabled, Srgba::from_rgb_array(color.map(linear_to_srgb)).with_alpha(alpha))
    }

    fn params(self, color: Srgba) -> Value {
        let rgb = color.to_rgb_array().map(srgb_to_linear);
        if self == Self::CameraBackground {
            json!({"backgroundColor": rgb, "backgroundAlpha": color.a})
        } else {
            json!({self.key(): {"color": rgb, "alpha": color.a}})
        }
    }

    pub(super) fn edits(self, app: &mut SnipeMaterialApp, events: EditEvents<Srgba>) {
        crate::edit_commit::send(app, &events, "view.3d", |c| self.params(*c));
    }

    pub(super) fn set(self, app: &mut SnipeMaterialApp, color: Srgba) {
        app.run("view.3d", self.params(color));
    }
}
