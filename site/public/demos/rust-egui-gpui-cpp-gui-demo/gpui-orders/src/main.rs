use std::ops::Range;

use gpui::{
    App, Bounds, Context, SharedString, UniformListScrollHandle, Window, WindowBounds, WindowOptions,
    div, prelude::*, px, rgb, size, uniform_list,
};
use gpui_platform::application;

const ROWS: usize = 5000;
const BG: u32 = 0x18181b;
const PANEL: u32 = 0x1f1f23;
const BORDER: u32 = 0x3f3f46;
const TEXT: u32 = 0xe4e4e7;
const MUTED: u32 = 0xa1a1aa;
const ACCENT: u32 = 0x2563eb;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status { Pending, Done, Cancelled }

impl Status {
    fn label(self) -> &'static str {
        match self { Status::Pending => "Pending", Status::Done => "Done", Status::Cancelled => "Cancelled" }
    }
    fn color(self) -> gpui::Rgba {
        match self {
            Status::Pending => rgb(0xf59e0b),
            Status::Done => rgb(0x22c55e),
            Status::Cancelled => rgb(0xef4444),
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
    fn width(self) -> f32 {
        match self { SortCol::Id => 80.0, SortCol::Customer => 220.0, SortCol::Status => 110.0, SortCol::Amount => 120.0, SortCol::Date => 120.0 }
    }
}

struct Order {
    id: u32,
    customer: SharedString,
    status: Status,
    amount: f64,
    date: SharedString,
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
                customer: format!("{} {:03}", NAMES[i % NAMES.len()], 100 + (i * 37) % 900).into(),
                status,
                amount: (((i * 7919) % 100000) as f64 + 100.0) / 10.0,
                date: format!("2026-{:02}-{:02}", (i % 12) + 1, (i * 13) % 28 + 1).into(),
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
    scroll_handle: UniformListScrollHandle,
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
            scroll_handle: UniformListScrollHandle::new(),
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

fn stat_card(label: &str, value: String) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .w(px(170.0))
        .bg(rgb(PANEL))
        .border_1()
        .border_color(rgb(BORDER))
        .rounded_md()
        .px_3()
        .py_2()
        .child(div().text_xs().text_color(rgb(MUTED)).child(label.to_string()))
        .child(div().text_xl().font_weight(gpui::FontWeight::BOLD).child(value))
}

fn cell(text: impl Into<SharedString>, width: f32) -> impl IntoElement {
    div()
        .w(px(width))
        .px_1()
        .whitespace_nowrap()
        .truncate()
        .child(text.into())
}

fn detail_row(label: &str, value: impl Into<SharedString>) -> impl IntoElement {
    div()
        .flex()
        .flex_row()
        .justify_between()
        .gap_2()
        .child(div().text_color(rgb(MUTED)).child(label.to_string()))
        .child(div().child(value.into()))
}

impl Render for OrdersApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
        let selected = self.selected;
        let sort_col = self.sort_col;
        let sort_desc = self.sort_desc;
        let filter = self.filter;
        let selected_order = selected.and_then(|id| self.orders.iter().find(|o| o.id == id));

        div()
            .size_full()
            .bg(rgb(BG))
            .text_color(rgb(TEXT))
            .text_sm()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .px_4()
                    .pt(px(12.0))
                    .pb(px(8.0))
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_3()
                            .child(div().text_xl().font_weight(gpui::FontWeight::BOLD).child("Orders Dashboard"))
                            .child(div().text_color(rgb(MUTED)).child(format!("{total} rows · virtualized table")))
                            .child(div().flex_1())
                            .children([Filter::All, Filter::Pending, Filter::Done, Filter::Cancelled].map(|f| {
                                div()
                                    .id(f.label())
                                    .px_3()
                                    .py_1()
                                    .rounded_md()
                                    .cursor_pointer()
                                    .bg(if filter == f { rgb(ACCENT) } else { rgb(0x27272a) })
                                    .text_color(if filter == f { rgb(0xffffff) } else { rgb(0xd4d4d8) })
                                    .border_1()
                                    .border_color(rgb(BORDER))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.set_filter(f);
                                        cx.notify();
                                    }))
                                    .child(f.label())
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap_2()
                            .child(stat_card("Total orders", format!("{total}")))
                            .child(stat_card("Visible rows", format!("{visible}")))
                            .child(stat_card(
                                "Selected order",
                                selected.map(|id| format!("#{id}")).unwrap_or_else(|| "—".into()),
                            ))
                            .child(stat_card("Visible amount", format!("${visible_amount:.2}"))),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .min_h(px(0.0))
                    .gap_3()
                    .px_4()
                    .pb(px(8.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(0.0))
                            .bg(rgb(PANEL))
                            .border_1()
                            .border_color(rgb(BORDER))
                            .rounded_md()
                            .overflow_hidden()
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .w_full()
                                    .bg(rgb(0x27272a))
                                    .border_b_1()
                                    .border_color(rgb(BORDER))
                                    .py_2()
                                    .px_2()
                                    .text_xs()
                                    .text_color(rgb(MUTED))
                                    .children([SortCol::Id, SortCol::Customer, SortCol::Status, SortCol::Amount, SortCol::Date].map(|col| {
                                        let arrow = if sort_col == col {
                                            if sort_desc { " ▼" } else { " ▲" }
                                        } else {
                                            ""
                                        };
                                        div()
                                            .id(col.label())
                                            .flex_shrink_0()
                                            .w(px(col.width()))
                                            .px_1()
                                            .cursor_pointer()
                                            .when(sort_col == col, |d| d.text_color(rgb(0xffffff)))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.toggle_sort(col);
                                                cx.notify();
                                            }))
                                            .child(format!("{}{}", col.label(), arrow))
                                    })),
                            )
                            .child(
                                div()
                                    .relative()
                                    .flex_1()
                                    .min_h(px(0.0))
                                    .child(
                                        uniform_list(
                                            "orders",
                                            self.view.len(),
                                            cx.processor(|this, range: Range<usize>, _window, cx| {
                                                let mut items = Vec::with_capacity(range.len());
                                                for i in range {
                                                    let order = &this.orders[this.view[i]];
                                                    let id = order.id;
                                                    let selected = this.selected == Some(id);
                                                    let bg = if selected {
                                                        rgb(0x1d4ed8)
                                                    } else if i % 2 == 0 {
                                                        rgb(0x1f1f23)
                                                    } else {
                                                        rgb(0x18181b)
                                                    };
                                                    items.push(
                                                        div()
                                                            .id(i)
                                                            .flex()
                                                            .flex_row()
                                                            .items_center()
                                                            .w_full()
                                                            .h(px(28.0))
                                                            .px_2()
                                                            .bg(bg)
                                                            .cursor_pointer()
                                                            .border_b_1()
                                                            .border_color(rgb(0x27272a))
                                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                                this.selected = Some(id);
                                                                cx.notify();
                                                            }))
                                                            .child(cell(order.id.to_string(), 80.0))
                                                            .child(cell(order.customer.clone(), 220.0))
                                                            .child(div().w(px(110.0)).px_1().text_color(order.status.color()).child(order.status.label()))
                                                            .child(div().w(px(120.0)).px_1().text_right().child(format!("${:.2}", order.amount)))
                                                            .child(div().w(px(120.0)).px_1().child(order.date.clone())),
                                                    );
                                                }
                                                items
                                            }),
                                        )
                                        .size_full()
                                        .track_scroll(&self.scroll_handle),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .w(px(280.0))
                            .flex_none()
                            .bg(rgb(PANEL))
                            .border_1()
                            .border_color(rgb(BORDER))
                            .rounded_md()
                            .p_3()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(div().text_lg().font_weight(gpui::FontWeight::BOLD).child("Selected order"))
                            .when_some(selected_order, |d, o| {
                                d.child(div().text_xl().font_weight(gpui::FontWeight::BOLD).child(format!("#{}", o.id)))
                                    .child(detail_row("Customer", o.customer.clone()))
                                    .child(detail_row("Status", o.status.label()))
                                    .child(detail_row("Amount", format!("${:.2}", o.amount)))
                                    .child(detail_row("Date", o.date.clone()))
                                    .child(div().text_xs().text_color(rgb(MUTED)).child("Amount vs. $10,000"))
                                    .child(
                                        div()
                                            .w_full()
                                            .h(px(8.0))
                                            .bg(rgb(0x27272a))
                                            .rounded_md()
                                            .child(
                                                div()
                                                    .w(px(240.0 * (o.amount / 10000.0) as f32))
                                                    .h_full()
                                                    .bg(rgb(ACCENT))
                                                    .rounded_md(),
                                            ),
                                    )
                            })
                            .when(selected_order.is_none(), |d| {
                                d.child(div().text_color(rgb(MUTED)).child("Click a row to inspect."))
                            })
                            .child(div().h(px(1.0)).w_full().bg(rgb(BORDER)).mt(px(8.0)))
                            .child(div().text_lg().font_weight(gpui::FontWeight::BOLD).child("Status breakdown"))
                            .children(
                                [
                                    ("Pending", counts[0], Status::Pending.color()),
                                    ("Done", counts[1], Status::Done.color()),
                                    ("Cancelled", counts[2], Status::Cancelled.color()),
                                ]
                                .map(|(label, count, color)| {
                                    let frac = if visible > 0 { count as f32 / visible as f32 } else { 0.0 };
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .justify_between()
                                                .child(div().text_color(color).child(label))
                                                .child(div().text_color(rgb(MUTED)).child(count.to_string())),
                                        )
                                        .child(
                                            div()
                                                .w_full()
                                                .h(px(8.0))
                                                .bg(rgb(0x27272a))
                                                .rounded_md()
                                                .child(div().w(px(240.0 * frac)).h_full().bg(color).rounded_md()),
                                        )
                                }),
                            ),
                    ),
            )
            .child(
                div()
                    .px_4()
                    .py_2()
                    .border_t_1()
                    .border_color(rgb(BORDER))
                    .text_xs()
                    .text_color(rgb(MUTED))
                    .child(format!(
                        "Showing {visible} of {total} rows  ·  Sorted by {} {}  ·  {}",
                        sort_col.label(),
                        if sort_desc { "desc" } else { "asc" },
                        selected.map(|id| format!("Selected #{id}")).unwrap_or_else(|| "No selection".into()),
                    )),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1180.0), px(760.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| OrdersApp::new()),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
