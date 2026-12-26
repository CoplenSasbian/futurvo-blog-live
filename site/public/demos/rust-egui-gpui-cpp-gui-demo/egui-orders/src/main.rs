use eframe::egui;
use egui_extras::{Column, TableBuilder};

const ROWS: usize = 5000;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status { Pending, Done, Cancelled }

impl Status {
    fn label(self) -> &'static str {
        match self { Status::Pending => "Pending", Status::Done => "Done", Status::Cancelled => "Cancelled" }
    }
    fn color(self) -> egui::Color32 {
        match self {
            Status::Pending => egui::Color32::from_rgb(0xf5, 0x9e, 0x0b),
            Status::Done => egui::Color32::from_rgb(0x22, 0xc5, 0x5e),
            Status::Cancelled => egui::Color32::from_rgb(0xef, 0x44, 0x44),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Filter { All, Pending, Done, Cancelled }

impl Filter {
    fn label(self) -> &'static str {
        match self { Filter::All => "All", Filter::Pending => "Pending", Filter::Done => "Done", Filter::Cancelled => "Cancelled" }
    }
    fn matches(self, status: Status) -> bool {
        match self { Filter::All => true, Filter::Pending => status == Status::Pending, Filter::Done => status == Status::Done, Filter::Cancelled => status == Status::Cancelled }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SortCol { Id, Customer, Status, Amount, Date }

impl SortCol {
    fn label(self) -> &'static str {
        match self { SortCol::Id => "ID", SortCol::Customer => "Customer", SortCol::Status => "Status", SortCol::Amount => "Amount", SortCol::Date => "Date" }
    }
}

struct Order {
    id: u32,
    customer: String,
    status: Status,
    amount: f64,
    date: String,
}

fn make_orders() -> Vec<Order> {
    const NAMES: [&'static str; 20] = [
        "Acme", "Globex", "Initech", "Umbrella", "Soylent", "Hooli", "Stark", "Wayne", "Wonka", "Cyberdyne",
        "Tyrell", "Massive", "Pied Piper", "Aperture", "Black Mesa", "Vault-Tec", "Gringotts", "Duff", "Oscorp", "Rekall",
    ];
    (0..ROWS)
        .map(|i| {
            let status = match (i * 7 + 3) % 10 {
                0..=4 => Status::Pending,
                5..=8 => Status::Done,
                _ => Status::Cancelled,
            };
            Order {
                id: 1001 + i as u32,
                customer: format!("{} {:03}", NAMES[i % NAMES.len()], 100 + (i * 37) % 900),
                status,
                amount: (((i * 7919) % 100000) as f64 + 100.0) / 10.0,
                date: format!("2026-{:02}-{:02}", (i % 12) + 1, (i * 13) % 28 + 1),
            }
        })
        .collect()
}

struct OrdersApp {
    orders: Vec<Order>,
    view: Vec<usize>,
    filter: Filter,
    sort_col: SortCol,
    sort_desc: bool,
    selected: Option<u32>,
}

impl OrdersApp {
    fn new() -> Self {
        let mut app = Self {
            orders: make_orders(),
            view: Vec::new(),
            filter: Filter::All,
            sort_col: SortCol::Amount,
            sort_desc: true,
            selected: None,
        };
        app.rebuild_view();
        app.selected = app.view.first().map(|&i| app.orders[i].id);
        app
    }

    fn rebuild_view(&mut self) {
        self.view = (0..self.orders.len())
            .filter(|&i| self.filter.matches(self.orders[i].status))
            .collect();
        let orders = &self.orders;
        let col = self.sort_col;
        let desc = self.sort_desc;
        self.view.sort_by(|&a, &b| {
            let oa = &orders[a];
            let ob = &orders[b];
            let ord = match col {
                SortCol::Id => oa.id.cmp(&ob.id),
                SortCol::Customer => oa.customer.cmp(&ob.customer),
                SortCol::Status => oa.status.label().cmp(ob.status.label()),
                SortCol::Amount => oa.amount.partial_cmp(&ob.amount).unwrap_or(std::cmp::Ordering::Equal),
                SortCol::Date => oa.date.cmp(&ob.date),
            };
            if desc { ord.reverse() } else { ord }
        });
    }

    fn toggle_sort(&mut self, col: SortCol) {
        if self.sort_col == col {
            self.sort_desc = !self.sort_desc;
        } else {
            self.sort_col = col;
            self.sort_desc = true;
        }
        self.rebuild_view();
    }

    fn set_filter(&mut self, filter: Filter) {
        self.filter = filter;
        self.rebuild_view();
    }
}

fn stat_card(ui: &mut egui::Ui, label: &str, value: &str) {
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_min_width(170.0);
        ui.vertical(|ui| {
            ui.label(egui::RichText::new(label).small().weak());
            ui.label(egui::RichText::new(value).heading());
        });
    });
}

impl eframe::App for OrdersApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let total = self.orders.len();
        let visible = self.view.len();
        let visible_amount: f64 = self.view.iter().map(|&i| self.orders[i].amount).sum();
        let mut counts = [0usize; 3];
        for &i in &self.view {
            match self.orders[i].status {
                Status::Pending => counts[0] += 1,
                Status::Done => counts[1] += 1,
                Status::Cancelled => counts[2] += 1,
            }
        }
        let sort_col = self.sort_col;
        let sort_desc = self.sort_desc;
        let selected = self.selected;

        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.heading("Orders Dashboard");
                ui.label(egui::RichText::new(format!("{total} rows · virtualized table")).weak());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    for f in [Filter::Cancelled, Filter::Done, Filter::Pending, Filter::All] {
                        if ui.selectable_label(self.filter == f, f.label()).clicked() {
                            self.set_filter(f);
                        }
                    }
                });
            });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                stat_card(ui, "Total orders", &format!("{total}"));
                stat_card(ui, "Visible rows", &format!("{visible}"));
                stat_card(ui, "Selected order", &selected.map(|id| format!("#{id}")).unwrap_or_else(|| "—".into()));
                stat_card(ui, "Visible amount", &format!("${visible_amount:.2}"));
            });
            ui.add_space(10.0);
        });

        egui::SidePanel::right("detail").resizable(false).default_width(280.0).show(ctx, |ui| {
            ui.add_space(10.0);
            ui.heading("Selected order");
            ui.separator();
            if let Some(o) = selected.and_then(|id| self.orders.iter().find(|o| o.id == id)) {
                ui.label(egui::RichText::new(format!("#{}", o.id)).heading());
                ui.add_space(6.0);
                egui::Grid::new("detail_grid").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
                    ui.label("Customer");
                    ui.label(&o.customer);
                    ui.end_row();
                    ui.label("Status");
                    ui.colored_label(o.status.color(), o.status.label());
                    ui.end_row();
                    ui.label("Amount");
                    ui.monospace(format!("${:.2}", o.amount));
                    ui.end_row();
                    ui.label("Date");
                    ui.label(&o.date);
                    ui.end_row();
                });
                ui.add_space(12.0);
                ui.label("Amount vs. $10,000");
                ui.add(egui::ProgressBar::new((o.amount / 10000.0) as f32).show_percentage());
            } else {
                ui.label("Click a row to inspect.");
            }
            ui.add_space(16.0);
            ui.separator();
            ui.heading("Status breakdown");
            ui.add_space(6.0);
            for (label, count, color) in [
                ("Pending", counts[0], Status::Pending.color()),
                ("Done", counts[1], Status::Done.color()),
                ("Cancelled", counts[2], Status::Cancelled.color()),
            ] {
                ui.horizontal(|ui| {
                    ui.colored_label(color, "●");
                    ui.label(label);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.monospace(count.to_string());
                    });
                });
                let frac = if visible > 0 { count as f32 / visible as f32 } else { 0.0 };
                ui.add(egui::ProgressBar::new(frac).desired_width(240.0).fill(color));
                ui.add_space(4.0);
            }
        });

        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(format!("Showing {visible} of {total} rows"));
                ui.separator();
                ui.label(format!("Sorted by {} {}", sort_col.label(), if sort_desc { "desc" } else { "asc" }));
                ui.separator();
                ui.label(selected.map(|id| format!("Selected #{id}")).unwrap_or_else(|| "No selection".into()));
            });
            ui.add_space(4.0);
        });

        let mut header_clicked: Option<SortCol> = None;
        let mut row_clicked: Option<u32> = None;
        let orders = &self.orders;
        let view = &self.view;
        egui::CentralPanel::default().show(ctx, |ui| {
            TableBuilder::new(ui)
                .striped(true)
                .sense(egui::Sense::click())
                .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                .column(Column::exact(80.0))
                .column(Column::remainder().at_least(180.0))
                .column(Column::exact(110.0))
                .column(Column::exact(120.0))
                .column(Column::exact(120.0))
                .header(30.0, |mut header| {
                    for col in [SortCol::Id, SortCol::Customer, SortCol::Status, SortCol::Amount, SortCol::Date] {
                        header.col(|ui| {
                            let arrow = if sort_col == col {
                                if sort_desc { " ▼" } else { " ▲" }
                            } else {
                                ""
                            };
                            if ui.selectable_label(sort_col == col, format!("{}{}", col.label(), arrow)).clicked() {
                                header_clicked = Some(col);
                            }
                        });
                    }
                })
                .body(|body| {
                    body.rows(28.0, view.len(), |mut row| {
                        let idx = row.index();
                        let order = &orders[view[idx]];
                        row.set_selected(selected == Some(order.id));
                        row.col(|ui| {
                            ui.label(order.id.to_string());
                        });
                        row.col(|ui| {
                            ui.label(&order.customer);
                        });
                        row.col(|ui| {
                            ui.colored_label(order.status.color(), order.status.label());
                        });
                        row.col(|ui| {
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.monospace(format!("${:.2}", order.amount));
                            });
                        });
                        row.col(|ui| {
                            ui.label(&order.date);
                        });
                        if row.response().clicked() {
                            row_clicked = Some(order.id);
                        }
                    });
                });
        });
        if let Some(col) = header_clicked {
            self.toggle_sort(col);
        }
        if let Some(id) = row_clicked {
            self.selected = Some(id);
        }
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1180.0, 760.0]),
        ..Default::default()
    };
    eframe::run_native("Orders Dashboard", options, Box::new(|_cc| Ok(Box::new(OrdersApp::new()))))
}
