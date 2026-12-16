use eframe::egui::*;
use egui_phosphor::regular as icon;
use nkg_ui as kit;

#[path = "notes/chrome.rs"]
mod chrome;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let logo = image::load_from_memory(include_bytes!("../../public/nk.webp"))?.into_rgba8();
    let (width, height) = logo.dimensions();
    let brand = ColorImage::from_rgba_unmultiplied([width as usize, height as usize], &logo);
    let coast = image::load_from_memory(include_bytes!("coast.webp"))?.into_rgba8();
    let cover = ColorImage::from_rgba_unmultiplied(
        [coast.width() as usize, coast.height() as usize],
        &coast,
    );
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_app_id("studio.nkg.ui.notes")
            .with_decorations(false)
            .with_inner_size([990., 640.])
            .with_min_inner_size([590., 360.])
            .with_icon(IconData {
                width,
                height,
                rgba: logo.into_raw(),
            }),
        ..Default::default()
    };
    eframe::run_native(
        "NKG UI · Notes",
        options,
        Box::new(move |cc| {
            kit::configure(&cc.egui_ctx);
            #[cfg(feature = "frost")]
            kit::enable_frost(
                &cc.egui_ctx,
                cc.wgpu_render_state.as_ref().expect("wgpu renderer"),
            );
            use eframe::egui::epaint::text::{FontInsert, FontPriority, InsertFontFamily};
            cc.egui_ctx.add_font(FontInsert::new(
                "phosphor",
                egui_phosphor::Variant::Regular.font_data(),
                vec![InsertFontFamily {
                    family: FontFamily::Proportional,
                    priority: FontPriority::Lowest,
                }],
            ));
            cc.egui_ctx.style_mut(|s| {
                s.visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
                s.visuals.widgets.inactive.bg_stroke = Stroke::NONE;
                s.visuals.widgets.hovered.bg_stroke = Stroke::NONE;
            });
            Ok(Box::new(Notes {
                brand: cc
                    .egui_ctx
                    .load_texture("nk", brand, TextureOptions::LINEAR),
                query: String::new(),
                current: SAMPLES.len() - 1,
                size: 14.,
                collapsed: false,
                cover: cc
                    .egui_ctx
                    .load_texture("coast", cover, TextureOptions::LINEAR),
                notes: SAMPLES
                    .iter()
                    .rev()
                    .map(|&(title, body)| Note {
                        title: title.into(),
                        show_cover: true,
                        body: body.into(),
                    })
                    .collect(),
            }))
        }),
    )?;
    Ok(())
}

const SAMPLES: &[(&str, &str)] = &[
    (
        "海边采风计划",
        "周六早上 06:20 在东堤集合。先拍渔船靠岸，等雾散了再去灯塔。\n沿着防波堤往南走，过第二个弯就能看到整个港口。\n\n01　从码头拍远处的白色灯塔\n02　放低机位，等潮水漫过石阶\n03　拍下船舱窗玻璃里的天空倒影\n\n记得带防风罩，收一段浪声和缆绳碰撞的声音。",
    ),
    ("器材清单", "两块电池、备用存储卡、偏振镜、干布和防水袋。"),
    ("照片命名规则", "按日期和地点分目录，保留相机原始编号。"),
    ("封面草图", "灯塔靠右，左侧留给标题。试试竖版裁切。"),
    ("外景录音", "每次移动机位，先录半分钟环境声。"),
    ("灯塔色卡", "雾蓝、铅灰、旧白。取铁锈橙做点缀。"),
    ("冲印尺寸", "横版 30 × 20 cm，四边各留 1 cm 白边。"),
    (
        "采访提纲",
        "第一艘船几点出港？记忆里最大的一场雾是什么样的？",
    ),
    ("码头路线", "从公交站穿过老街，沿石阶下到码头。"),
    ("夜景测试", "分别在蓝调时刻和天黑后拍同一组构图。"),
    ("字幕校对", "确认船名和地名，核对片尾署名。"),
    ("素材备份", "导入后核对文件数量，另存一份到移动硬盘。"),
    ("展览动线", "先放港口全景，最后一面墙留给人物肖像。"),
    ("海报排版", "标题只占一行。时间、地点放在下方。"),
    ("试看片反馈", "开头多留两秒空镜，降低背景音乐音量。"),
    ("下次出发", "秋天再去一趟，从同一个位置拍退潮后的海滩。"),
];

struct Note {
    show_cover: bool,
    title: String,
    body: String,
}
struct Notes {
    collapsed: bool,
    cover: TextureHandle,
    brand: TextureHandle,
    query: String,
    notes: Vec<Note>,
    current: usize,
    size: f32,
}

impl Notes {
    fn sidebar(&mut self, ui: &mut Ui, created: bool) {
        let search = Frame::NONE
            .fill(Color32::from_black_alpha(60))
            .corner_radius(kit::RADIUS)
            .inner_margin(Margin::symmetric(7, 0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(icon::MAGNIFYING_GLASS)
                            .size(15.)
                            .color(kit::MUTED),
                    );
                    ui.add(
                        kit::search(&mut self.query, "搜索笔记")
                            .frame(false)
                            .margin(0),
                    )
                })
                .inner
            })
            .inner;
        ui.add_space(3.);
        ui.horizontal(|ui| {
            ui.label(RichText::new("全部笔记").size(12.).color(kit::MUTED));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(self.notes.len().to_string())
                        .size(12.)
                        .color(kit::MUTED),
                );
            });
        });
        let query = self.query.trim();
        let mut list = kit::scroll("notes");
        if created || search.changed() {
            list = list.vertical_scroll_offset(0.);
        }
        list.show(ui, |ui| {
            let mut found = false;
            ui.style_mut().spacing.item_spacing.y = 2.;
            for (i, note) in self.notes.iter().enumerate().rev() {
                if !query.is_empty() && !note.title.contains(query) && !note.body.contains(query) {
                    continue;
                }
                found = true;
                let selected = self.current == i;
                let title = if note.title.trim().is_empty() {
                    "未命名笔记"
                } else {
                    &note.title
                };
                let mut text = text::LayoutJob::default();
                let color = if selected { kit::ACCENT } else { kit::MUTED };
                text.append(
                    icon::FILE_TEXT,
                    0.,
                    TextFormat::simple(FontId::proportional(15.), color),
                );
                text.append(
                    title,
                    8.,
                    TextFormat::simple(
                        FontId::proportional(13.),
                        if selected { kit::ACCENT } else { kit::INK },
                    ),
                );
                let row = Button::selectable(selected, text)
                    .stroke(Stroke::NONE)
                    .truncate()
                    .min_size(vec2(ui.available_width() - kit::GAP, 29.));
                if ui.push_id(i, |ui| ui.add(row)).inner.clicked() {
                    self.current = i;
                }
            }
            if !found {
                ui.colored_label(kit::MUTED, "没有匹配的笔记");
            }
        });
    }

    fn editor(&mut self, ui: &mut Ui, created: bool) {
        let note = &mut self.notes[self.current];
        TopBottomPanel::bottom("status")
            .exact_height(36.)
            .show_separator_line(false)
            .frame(Frame::NONE.inner_margin(Margin::symmetric(14, 4)))
            .show_inside(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{} 字", note.body.chars().count()))
                            .size(12.)
                            .color(kit::MUTED),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("{:.0} px", self.size))
                                .size(12.)
                                .color(kit::MUTED),
                        );
                        ui.spacing_mut().slider_width = 76.;
                        kit::slider(ui, &mut self.size, 12.0..=24.0);
                        ui.label(RichText::new(icon::TEXT_AA).size(16.).color(kit::MUTED));
                    });
                })
            });
        let wide = ui.available_width() > 520.;
        let inset = if wide { 30 } else { 12 };
        kit::scroll("body").show(ui, |ui| {
            if note.show_cover {
                let width = ui.available_width();
                let height = (width * 0.225).min(200.);
                let uv_height = height / width * self.cover.aspect_ratio();
                let uv = Rect::from_center_size(pos2(0.5, 0.5), vec2(1., uv_height));
                ui.add(
                    Image::new((self.cover.id(), vec2(width, height)))
                        .uv(uv)
                        .corner_radius(kit::RADIUS),
                );
            }
            Frame::NONE
                .inner_margin(Margin::symmetric(inset, 12))
                .show(ui, |ui| {
                    let title = ui.add(
                        TextEdit::singleline(&mut note.title)
                            .hint_text("未命名笔记")
                            .font(FontId::proportional(24.))
                            .frame(false)
                            .desired_width(f32::INFINITY),
                    );
                    if created {
                        title.request_focus();
                    }
                    ui.add_space(3.);
                    let size = ui.available_size().max(vec2(0., 100.));
                    let mut layout = |ui: &Ui, buffer: &dyn TextBuffer, width: f32| {
                        let mut job = text::LayoutJob::default();
                        job.wrap.max_width = width;
                        let format = TextFormat {
                            font_id: FontId::proportional(self.size),
                            line_height: Some(self.size * 1.65),
                            color: Color32::from_rgb(205, 211, 224),
                            ..Default::default()
                        };
                        for mut line in buffer.as_str().split_inclusive('\n') {
                            if let Some((prefix, rest)) = line.split_once('　')
                                && prefix.len() == 2
                                && prefix.bytes().all(|b| b.is_ascii_digit())
                            {
                                job.append(
                                    &line[..line.len() - rest.len()],
                                    0.,
                                    TextFormat {
                                        color: kit::ACCENT,
                                        ..format.clone()
                                    },
                                );
                                line = rest;
                            }
                            job.append(line, 0., format.clone());
                        }
                        ui.fonts_mut(|f| f.layout_job(job))
                    };
                    ui.add(
                        TextEdit::multiline(&mut note.body)
                            .hint_text("写点什么…")
                            .font(FontId::proportional(self.size))
                            .layouter(&mut layout)
                            .min_size(size)
                            .desired_width(size.x)
                            .frame(false),
                    );
                });
        });
    }
}

impl eframe::App for Notes {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        CentralPanel::default()
            .frame(Frame::NONE.inner_margin(8).fill(kit::BG))
            .show(ctx, |ui| {
                kit::backdrop(ui);
                if self.notes[self.current].show_cover {
                    let rect = ui.max_rect();
                    let span = (rect.aspect_ratio() / self.cover.aspect_ratio()).min(1.);
                    let uv = Rect::from_center_size(pos2(0.5, 0.5), vec2(span, 1.));
                    ui.painter()
                        .image(self.cover.id(), rect, uv, Color32::from_white_alpha(124));
                }
                let mut created = false;
                TopBottomPanel::top("brand")
                    .exact_height(kit::TOP_BAR)
                    .show_separator_line(false)
                    .frame(kit::glass())
                    .show_inside(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.image((self.brand.id(), Vec2::splat(kit::CONTROL)));
                            ui.label(RichText::new("NKG Notes").strong().size(15.));
                            ui.separator();
                            if ui
                                .button(RichText::new(icon::SIDEBAR_SIMPLE).size(17.))
                                .on_hover_text("切换侧栏")
                                .clicked()
                            {
                                self.collapsed = !self.collapsed;
                            }
                            if ui.available_width() > 550. {
                                ui.label(RichText::new("海岸手记").color(kit::MUTED));
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                chrome::controls(ui);
                                ui.separator();
                                if ui
                                    .add(kit::primary(format!("{}  新建笔记", icon::PLUS)))
                                    .clicked()
                                {
                                    self.query.clear();
                                    self.current = self.notes.len();
                                    self.notes.push(Note {
                                        title: String::new(),
                                        body: String::new(),
                                        show_cover: false,
                                    });
                                    created = true;
                                }
                                let cover = &mut self.notes[self.current].show_cover;
                                if ui
                                    .selectable_label(
                                        *cover,
                                        RichText::new(icon::IMAGE_SQUARE).size(17.),
                                    )
                                    .on_hover_text("显示或隐藏封面")
                                    .clicked()
                                {
                                    *cover = !*cover;
                                }
                                if ui.available_width() > 160. {
                                    ui.label(
                                        RichText::new("仅本次会话").size(11.).color(kit::MUTED),
                                    );
                                }
                                chrome::drag_space(ui);
                            });
                        });
                    });
                ui.add_space(kit::GAP);
                if !self.collapsed {
                    SidePanel::left("library")
                        .exact_width(kit::SIDEBAR)
                        .show_separator_line(false)
                        .resizable(false)
                        .frame(kit::glass())
                        .show_inside(ui, |ui| self.sidebar(ui, created));
                }
                CentralPanel::default()
                    .frame(kit::glass().inner_margin(4).outer_margin(Margin {
                        left: if self.collapsed { 0 } else { 6 },
                        ..Default::default()
                    }))
                    .show_inside(ui, |ui| {
                        ui.push_id(self.current, |ui| self.editor(ui, created));
                    });
            });
        chrome::resize(ctx);
    }
}
