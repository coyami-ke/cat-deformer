use crate::{model::Project, ui::main_theme};
use gpui::{
    AppContext, Context, Corners, Entity, IntoElement, ParentElement, Render, Styled, div, px, rgba,
};
use gpui_kit::{
    base::StyledExt,
    component::{
        label,
        resizable::{h_resizable, resizable_panel, v_resizable},
    },
};

pub struct CatDeformer {
    pub project: Option<Project>,
}
impl CatDeformer {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self { project: None }
    }
}

impl Render for CatDeformer {
    fn render(
        &mut self,
        _window: &mut gpui::Window,
        _cx: &mut gpui::prelude::Context<Self>,
    ) -> impl gpui::prelude::IntoElement {
        let gap = px(main_theme::MARGIN_BETWEEN_PANELS);
        let radius = px(main_theme::PANEL_CORNER_RADIUS);
        let header_h = px(main_theme::PANEL_HEADER_HEIGHT);

        let make_header = |title: &str| {
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_start()
                .w_full()
                .h(header_h)
                .px(px(15.0))
                .bg(rgba(main_theme::PANEL_HEADER_BACKGROUND))
                .border_b_1()
                .border_color(rgba(main_theme::PANEL_BORDER))
                .corner_radii(Corners {
                    top_left: radius,
                    top_right: radius,
                    bottom_right: px(0.0),
                    bottom_left: px(0.0),
                })
                .child(
                    label::Label::new(title)
                        .text_align(gpui::TextAlign::Left)
                        .text_color(rgba(main_theme::TEXT_PRIMARY)),
                )
        };

        let make_panel = |title: &'static str| {
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .bg(rgba(main_theme::PANEL_BACKGROUND))
                .border_1()
                .border_color(rgba(main_theme::PANEL_BORDER))
                .corner_radii(Corners {
                    top_left: radius,
                    top_right: radius,
                    bottom_right: radius,
                    bottom_left: radius,
                })
                .shadow_md()
                .child(make_header(title))
                .child(div().flex_1().min_h_0().w_full())
        };

        div()
            .bg(rgba(main_theme::WINDOW_BACKGROUND))
            .size_full()
            .p(gap)
            .child(
                v_resizable("main-layout")
                    .child(
                        resizable_panel()
                            .size(px(main_theme::WINDOW_DEFAULT_HEIGHT / 1.75))
                            .child(
                                div().flex().size_full().pb(gap / 2.0).child(
                                    h_resizable("preview-properties")
                                        .child(
                                            resizable_panel()
                                                .size(px(main_theme::WINDOW_DEFAULT_WIDTH * 0.7))
                                                .child(
                                                    div().flex().size_full().pr(gap / 2.0).child(
                                                        make_panel("Preview").into_any_element(),
                                                    ),
                                                ),
                                        )
                                        .child(
                                            resizable_panel().child(
                                                div().flex().size_full().pl(gap / 2.0).child(
                                                    make_panel("Properties").into_any_element(),
                                                ),
                                            ),
                                        )
                                        .into_any_element(),
                                ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .size_full()
                            .pt(gap / 2.0)
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .flex_1()
                                    .min_w_0()
                                    .min_h_0()
                                    .bg(rgba(main_theme::PANEL_BACKGROUND))
                                    .border_1()
                                    .border_color(rgba(main_theme::PANEL_BORDER))
                                    .corner_radii(Corners {
                                        top_left: radius,
                                        top_right: radius,
                                        bottom_right: radius,
                                        bottom_left: radius,
                                    })
                                    .shadow_md()
                                    .child(make_header("Timeline")),
                            )
                            .into_any_element(),
                    ),
            )
    }
}
