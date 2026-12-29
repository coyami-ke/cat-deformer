use std::str::FromStr;

use gpui::{
    AppContext, Bounds, Point, SharedString, Size, WindowBounds, WindowOptions, px, rgba, size,
};
use gpui_kit::component::Theme;

use crate::{
    model::{Project, project},
    ui::{CatDeformer, main_theme},
};

mod eval;
mod model;
mod ui;

fn main() {
    let path_to_png = r"C:\Users\user\AppData\Roaming\TUFHelper\Levels\Plum - R 3042\Star.png";
    let path_to_adofai =
        r"C:\Users\user\AppData\Roaming\TUFHelper\Levels\Plum - R 3042\main.adofai";

    let project = Project::new(
        String::from_str(path_to_adofai).unwrap(),
        String::from_str(path_to_png).unwrap(),
    );
    _ = project.unwrap().save();

    gpui_kit::application().run(move |cx| {
        gpui_kit::init(cx);

        let bounds = Bounds::centered(
            None,
            size(
                px(main_theme::WINDOW_DEFAULT_WIDTH),
                px(main_theme::WINDOW_DEFAULT_HEIGHT),
            ),
            cx,
        );

        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(gpui::TitlebarOptions {
                title: Some(SharedString::from("Cat Deformer")),
                appears_transparent: false,
                traffic_light_position: Some(Point {
                    x: px(12.0),
                    y: px(12.0),
                }),
            }),
            window_min_size: Some(Size::new(px(800.0), px(500.0))),
            app_id: Some("CatDeformer".to_string()),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, |_, cx| cx.new(CatDeformer::new));

        cx.activate(true);
    });
}
