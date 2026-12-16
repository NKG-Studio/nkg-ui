use eframe::egui::*;
use nkg_ui as kit;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let logo = image::load_from_memory(include_bytes!("../../public/nk.webp"))?.into_rgba8();
    let (width, height) = logo.dimensions();
    let brand = ColorImage::from_rgba_unmultiplied([width as usize, height as usize], &logo);
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_app_id("studio.nkg.ui.notes")
            .with_inner_size([900., 560.])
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
            Ok(Box::new(Notes {
                brand: cc
                    .egui_ctx
                    .load_texture("nk", brand, TextureOptions::LINEAR),
                query: String::new(),
                current: SAMPLES.len() - 1,
                size: 16.,
                notes: SAMPLES
                    .iter()
                    .rev()
                    .map(|&(title, body)| Note {
                        title: title.into(),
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
        "周六  06:20  /  东堤集合\n\n日出前先拍渔船靠岸，等雾散了再去灯塔。沿着防波堤往南走，过第二个弯能看到整个港口。\n\n镜头清单\n\n01    从码头拍远处的白色灯塔\n02    低机位，拍潮水漫过石阶\n03    船舱窗户里的天空倒影\n\n带上防风罩，收一段浪声和缆绳碰撞的声音。",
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
    title: String,
    body: String,
}
struct Notes {
    brand: TextureHandle,
    query: String,
    notes: Vec<Note>,
    current: usize,
    size: f32,
}

impl Notes {
    fn sidebar(&mut self, ui: &mut Ui, created: bool) {
        let search = ui.add(kit::search(&mut self.query, "搜索标题或正文"));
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
                let text =
                    RichText::new(title).color(if selected { kit::ACCENT } else { kit::INK });
                let row = Button::selectable(selected, text)
                    .truncate()
                    .min_size(vec2(ui.available_width() - kit::GAP, 32.));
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
        ui.horizontal(|ui| {
            ui.colored_label(
                kit::MUTED,
                format!("正文  {} 字", note.body.chars().count()),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(format!("{:.0} px", self.size));
                kit::slider(ui, &mut self.size, 12.0..=24.0);
                ui.colored_label(kit::MUTED, "字号");
            });
        });
        ui.separator();
        let title = ui.add(
            TextEdit::singleline(&mut note.title)
                .hint_text("未命名笔记")
                .font(FontId::proportional(23.))
                .frame(false)
                .desired_width(f32::INFINITY),
        );
        if created {
            title.request_focus();
        }
        kit::scroll("body").show(ui, |ui| {
            let size = ui.available_size() - vec2(kit::GAP, 0.);
            ui.add(
                TextEdit::multiline(&mut note.body)
                    .hint_text("写点什么…")
                    .font(FontId::proportional(self.size))
                    .min_size(size)
                    .desired_width(size.x)
                    .frame(false),
            );
        });
    }
}

impl eframe::App for Notes {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        CentralPanel::default()
            .frame(Frame::NONE.inner_margin(8).fill(kit::BG))
            .show(ctx, |ui| {
                kit::backdrop(ui);
                let mut created = false;
                TopBottomPanel::top("brand")
                    .exact_height(kit::TOP_BAR)
                    .show_separator_line(false)
                    .frame(kit::glass())
                    .show_inside(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.image((self.brand.id(), Vec2::splat(kit::CONTROL)));
                            ui.strong("NKG Studio");
                            ui.separator();
                            ui.label("笔记");
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.add(kit::primary("+  新建笔记")).clicked() {
                                    self.query.clear();
                                    self.current = self.notes.len();
                                    self.notes.push(Note {
                                        title: String::new(),
                                        body: String::new(),
                                    });
                                    created = true;
                                }
                                ui.colored_label(kit::MUTED, "仅本次会话");
                            });
                        });
                    });
                ui.add_space(kit::GAP);
                SidePanel::left("library")
                    .exact_width(kit::SIDEBAR)
                    .show_separator_line(false)
                    .resizable(false)
                    .frame(kit::glass())
                    .show_inside(ui, |ui| self.sidebar(ui, created));
                CentralPanel::default()
                    .frame(kit::glass().outer_margin(Margin {
                        left: 6,
                        ..Default::default()
                    }))
                    .show_inside(ui, |ui| {
                        ui.push_id(self.current, |ui| self.editor(ui, created));
                    });
            });
    }
}
