use std::{
    cell::Cell,
    path::{Path, PathBuf},
    rc::Rc,
    str::FromStr,
    sync::Arc,
};

use crate::{
    model::{DEFAULT_KEYFRAME_RADIUS, PinPoint, Project},
    ui::main_theme,
};
use glam::Vec2;
use gpui::{
    Action, AppContext, Background, Context, Corners, Hsla, ImageSource, InteractiveElement,
    IntoElement, KeyBinding, ParentElement, Pixels, Render, RenderImage,
    StatefulInteractiveElement, Styled, StyledImage, actions, div, img, px, rgba,
};
use gpui_kit::{
    base::StyledExt,
    component::{
        button::{Button, ButtonVariants},
        label,
        menu::DropdownMenu,
        resizable::{h_resizable, resizable_panel, v_resizable},
    },
    prelude::FluentBuilder,
};
use image::{Frame, RgbaImage};
use rfd::FileDialog;

actions!(cat_deformer, [CreateProject, OpenProject, SaveProject]);

#[derive(Clone, PartialEq, Action)]
#[action(namespace = cat_deformer, no_json)]
pub struct StubAction;
pub struct CatDeformer {
    pub project: Option<Project>,
    pub cached_image: Option<Arc<RenderImage>>,
    pub image_bounds: Rc<Cell<Option<gpui::Bounds<gpui::Pixels>>>>,
}
impl CatDeformer {
    pub fn screen_to_image_coords(
        click_x: f32,
        click_y: f32,
        bounds: gpui::Bounds<gpui::Pixels>,
        img_w: f32,
        img_h: f32,
    ) -> Option<(f32, f32)> {
        let box_w: f32 = bounds.size.width.into();
        let box_h: f32 = bounds.size.height.into();
        let origin_x: f32 = bounds.origin.x.into();
        let origin_y: f32 = bounds.origin.y.into();

        if img_w <= 0.0 || img_h <= 0.0 || box_w <= 0.0 || box_h <= 0.0 {
            return None;
        }

        let scale = (box_w / img_w).min(box_h / img_h);
        let fitted_w = img_w * scale;
        let fitted_h = img_h * scale;
        let pad_x = (box_w - fitted_w) * 0.5;
        let pad_y = (box_h - fitted_h) * 0.5;

        let local_x = click_x - origin_x - pad_x;
        let local_y = click_y - origin_y - pad_y;

        if local_x < 0.0 || local_y < 0.0 || local_x > fitted_w || local_y > fitted_h {
            return None;
        }

        Some(((local_x / fitted_w) * img_w, (local_y / fitted_h) * img_h))
    }
    pub fn next_pin_id(pins: &[PinPoint]) -> u32 {
        pins.iter()
            .map(|p| p.id)
            .max()
            .map_or(0, |max_id| max_id.saturating_add(1))
    }
    pub fn add_pin_point(&mut self, x: f32, y: f32) {
        let Some(project) = self.project.as_mut() else {
            return;
        };

        let id = Self::next_pin_id(&project.mesh.pin_points);
        project.mesh.pin_points.push(PinPoint::new(
            id,
            Vec2::new(x, y),
            Vec2::new(x, y),
            DEFAULT_KEYFRAME_RADIUS,
        ));
    }
    pub fn sync_cached_image(&mut self) {
        self.cached_image = self.project.as_ref().and_then(|project| {
            let rgba = RgbaImage::from_raw(
                project.image.width,
                project.image.height,
                project.image.rgba.as_ref().to_vec(),
            )?;
            let frame = Frame::new(rgba);
            Some(Arc::new(RenderImage::new([frame])))
        });
    }
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            project: None,
            cached_image: None,
            image_bounds: Rc::new(Cell::new(None)),
        }
    }
    pub fn save_project(&mut self, cx: &mut Context<Self>) {
        match &self.project {
            Some(wrapped_project) => {
                let saved_project = wrapped_project.save();
                match saved_project {
                    Ok(_) => {
                        return;
                    }
                    Err(err) => {
                        eprintln!("Failed to save the project: {err}");
                    }
                }
            }
            None => {
                println!("The project is None")
            }
        }
    }
    pub fn open_project(&mut self, cx: &mut Context<Self>) {
        let Some(path) = FileDialog::new()
            .set_title("Select CatDeformer Project")
            .add_filter("CatDeformer Project", &["catd"])
            .pick_file()
        else {
            return;
        };

        let path_str = path.to_string_lossy().into_owned();
        match Project::open(path_str) {
            Ok(project) => {
                self.project = Some(project);
                self.sync_cached_image();
                cx.notify();
            }
            Err(err) => {
                eprintln!("Failed to open project: {err}");
            }
        }
    }
    pub fn create_project(&mut self, cx: &mut Context<Self>) {
        let Some(path_to_adofai) = FileDialog::new()
            .set_title("Select ADOFAI Level")
            .add_filter("ADOFAI Level", &["adofai"])
            .pick_file()
        else {
            return;
        };

        let Some(path_to_image) = FileDialog::new()
            .set_title("Select PNG")
            .add_filter("Image PNG", &["png"])
            .pick_file()
        else {
            return;
        };

        let unwrapped_project = Project::new(
            String::from_str(path_to_adofai.to_str().unwrap_or_default()).unwrap_or_default(),
            String::from_str(path_to_image.to_str().unwrap_or_default()).unwrap_or_default(),
        );
        match unwrapped_project {
            Ok(project) => {
                self.project = Some(project);
                self.sync_cached_image();
                cx.notify();
            }
            Err(err) => {
                eprintln!("Failed to create project: {err}");
            }
        }
    }
    pub fn get_main_label_content(&self) -> String {
        match &self.project {
            Some(project) => {
                let project_path = Path::new(&project.path_to_project);
                let directory = project_path
                    .parent()
                    .filter(|p| !p.as_os_str().is_empty())
                    .map(Path::to_path_buf)
                    .unwrap_or_else(|| PathBuf::from("."));

                let path_to_adofai = directory.join(&project.adofai_level_file);
                let mut path_to_adofai_wrapped = path_to_adofai.into_string().unwrap_or_default();
                path_to_adofai_wrapped.push(' ');
                path_to_adofai_wrapped.push_str(&project.image_file.as_str());
                path_to_adofai_wrapped
            }
            None => String::from("not saved"),
        }
    }
}

impl Render for CatDeformer {
    fn render(
        &mut self,
        _window: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        let gap = px(main_theme::MARGIN_BETWEEN_PANELS);
        let radius = px(main_theme::PANEL_CORNER_RADIUS);
        let header_h = px(main_theme::PANEL_HEADER_HEIGHT);

        let bounds_for_click = Rc::clone(&self.image_bounds);

        let (img_w, img_h) = self
            .project
            .as_ref()
            .map(|p| (p.image.width as f32, p.image.height as f32))
            .unwrap_or((0.0, 0.0));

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
        };

        let preview_canvas = gpui::canvas(
            {
                let bounds_for_canvas = Rc::clone(&self.image_bounds);
                let cached = self.cached_image.clone();
                move |bounds, _window, _cx| {
                    let fitted = if bounds.size.width > px(0.0)
                        && bounds.size.height > px(0.0)
                        && img_w > 0.0
                        && img_h > 0.0
                    {
                        let box_w: f32 = bounds.size.width.into();
                        let box_h: f32 = bounds.size.height.into();
                        let origin_x: f32 = bounds.origin.x.into();
                        let origin_y: f32 = bounds.origin.y.into();

                        let scale = (box_w / img_w).min(box_h / img_h);
                        let fitted_w = img_w * scale;
                        let fitted_h = img_h * scale;
                        let pad_x = (box_w - fitted_w) * 0.5;
                        let pad_y = (box_h - fitted_h) * 0.5;

                        let rect = gpui::Bounds {
                            origin: gpui::point(px(origin_x + pad_x), px(origin_y + pad_y)),
                            size: gpui::size(px(fitted_w), px(fitted_h)),
                        };
                        bounds_for_canvas.set(Some(rect));
                        Some(rect)
                    } else {
                        None
                    };
                    (fitted, cached)
                }
            },
            |_bounds, (fitted, cached), window, _cx| match (fitted, cached) {
                (Some(rect), Some(image)) => {
                    let _ =
                        window.paint_image(rect, rect, gpui::Corners::default(), image, 0, false);
                    let _ = window.paint_quad(gpui::PaintQuad {
                        bounds: rect,
                        corner_radii: Corners::all(px(0.0)),
                        background: Background::from(rgba(0x00000000)),
                        border_widths: gpui::Edges::all(px(2.0)),
                        border_color: Hsla::white().opacity(0.05),
                        border_style: gpui::BorderStyle::Solid,
                    });
                }
                _ => {}
            },
        )
        .size_full();

        let preview_body = div()
            .relative()
            .flex()
            .flex_1()
            .size_full()
            .min_w_0()
            .min_h_0()
            .border_color(Hsla::white())
            .on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(move |this, args: &gpui::MouseDownEvent, _window, cx| {
                    let Some(rect) = bounds_for_click.get() else {
                        eprintln!("image bounds not captured yet");
                        return;
                    };

                    let click_x: f32 = args.position.x.into();
                    let click_y: f32 = args.position.y.into();

                    let x0: f32 = rect.origin.x.into();
                    let y0: f32 = rect.origin.y.into();
                    let w: f32 = rect.size.width.into();
                    let h: f32 = rect.size.height.into();

                    if click_x < x0 || click_y < y0 || click_x > x0 + w || click_y > y0 + h {
                        println!("out of bounds ({click_x}, {click_y})");
                        return;
                    }

                    let img_x = ((click_x - x0) / w) * img_w;
                    let img_y = ((click_y - y0) / h) * img_h;
                    println!("coords: {img_x} {img_y}");
                    this.add_pin_point(img_x, img_y);
                    match &this.project {
                        Some(project) => {
                            for pin in &project.mesh.pin_points {
                                println!("pin point: {}", pin.p)
                            }
                            println!();
                        }
                        None => {}
                    }
                    cx.notify();
                }),
            )
            .child(preview_canvas);

        div()
            .id("cat-deformer-root")
            .on_action(cx.listener(|this, _: &OpenProject, _window, cx| {
                this.open_project(cx);
            }))
            .on_action(cx.listener(|this, _: &CreateProject, _window, cx| {
                this.create_project(cx);
            }))
            .on_action(cx.listener(|this, _: &SaveProject, _window, cx| {
                this.save_project(cx);
            }))
            .flex()
            .flex_col()
            .bg(rgba(main_theme::WINDOW_BACKGROUND))
            .size_full()
            .p(gap)
            .gap(gap)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_start()
                    .w_full()
                    .h(px(30.0))
                    .child(
                        Button::new("file-button")
                            .text()
                            .text_color(Hsla::white())
                            .label("File")
                            .active(|this| {
                                this.text_color(Hsla::from(rgba(main_theme::TOP_MENU_TEXT_ACTIVE)))
                            })
                            .w_10()
                            .dropdown_menu(|menu, _window, _cx| {
                                menu.menu("Create Project", Box::new(CreateProject))
                                    .menu("Open Project", Box::new(OpenProject))
                                    .menu("Save Project", Box::new(SaveProject))
                            }),
                    )
                    .child(
                        Button::new("edit-button")
                            .text()
                            .text_color(Hsla::white())
                            .label("Edit")
                            .active(|this| {
                                this.text_color(Hsla::from(rgba(main_theme::TOP_MENU_TEXT_ACTIVE)))
                            })
                            .w_10()
                            .dropdown_menu(|menu, _window, _cx| {
                                menu.menu("Copy", Box::new(StubAction))
                                    .menu("Paste", Box::new(StubAction))
                            }),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_center()
                    .w_full()
                    .h(px(50.0))
                    .flex_shrink_0()
                    .bg(rgba(main_theme::PANEL_BACKGROUND))
                    .border_1()
                    .border_color(rgba(main_theme::PANEL_BORDER))
                    .shadow_md()
                    .child(
                        label::Label::new(self.get_main_label_content())
                            .text_color(rgba(main_theme::TEXT_PRIMARY)),
                    ),
            )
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
                                                        make_panel("Preview")
                                                            .child(preview_body)
                                                            .into_any_element(),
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
