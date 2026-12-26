#include <QAbstractItemView>
#include <QAbstractTableModel>
#include <QApplication>
#include <QBrush>
#include <QColor>
#include <QFrame>
#include <QHBoxLayout>
#include <QHeaderView>
#include <QItemSelectionModel>
#include <QLabel>
#include <QMainWindow>
#include <QMetaType>
#include <QProgressBar>
#include <QPushButton>
#include <QSortFilterProxyModel>
#include <QTableView>
#include <QVBoxLayout>
#include <QVector>
#include <utility>

struct Order {
    int id;
    QString customer;
    int status; // 0 Pending, 1 Done, 2 Cancelled
    double amount;
    QString date;
};

static QString statusLabel(int status) {
    switch (status) {
        case 0: return "Pending";
        case 1: return "Done";
        default: return "Cancelled";
    }
}

static QColor statusColor(int status) {
    switch (status) {
        case 0: return QColor(0xf5, 0x9e, 0x0b);
        case 1: return QColor(0x22, 0xc5, 0x5e);
        default: return QColor(0xef, 0x44, 0x44);
    }
}

static QVector<Order> makeOrders() {
    static const char *names[] = {
        "Acme", "Globex", "Initech", "Umbrella", "Soylent", "Hooli", "Stark", "Wayne", "Wonka", "Cyberdyne",
        "Tyrell", "Massive", "Pied Piper", "Aperture", "Black Mesa", "Vault-Tec", "Gringotts", "Duff", "Oscorp", "Rekall",
    };
    QVector<Order> orders;
    orders.reserve(5000);
    for (int i = 0; i < 5000; ++i) {
        Order o;
        o.id = 1001 + i;
        o.customer = QString("%1 %2").arg(names[i % 20]).arg(100 + (i * 37) % 900, 3, 10, QChar('0'));
        int r = (i * 7 + 3) % 10;
        o.status = r <= 4 ? 0 : (r <= 8 ? 1 : 2);
        o.amount = (((i * 7919) % 100000) + 100) / 10.0;
        o.date = QString("2026-%1-%2")
                     .arg((i % 12) + 1, 2, 10, QChar('0'))
                     .arg((i * 13) % 28 + 1, 2, 10, QChar('0'));
        orders.append(o);
    }
    return orders;
}

class OrderModel : public QAbstractTableModel {
public:
    enum Column { Id = 0, Customer, Status, Amount, Date, ColumnCount };

    explicit OrderModel(QVector<Order> orders, QObject *parent = nullptr)
        : QAbstractTableModel(parent), m_orders(std::move(orders)) {}

    int rowCount(const QModelIndex &parent = QModelIndex()) const override {
        return parent.isValid() ? 0 : m_orders.size();
    }
    int columnCount(const QModelIndex &parent = QModelIndex()) const override {
        return parent.isValid() ? 0 : ColumnCount;
    }
    QVariant headerData(int section, Qt::Orientation orientation, int role) const override {
        if (orientation == Qt::Horizontal && role == Qt::DisplayRole) {
            switch (section) {
                case Id: return "ID";
                case Customer: return "Customer";
                case Status: return "Status";
                case Amount: return "Amount";
                case Date: return "Date";
            }
        }
        return QAbstractTableModel::headerData(section, orientation, role);
    }
    QVariant data(const QModelIndex &index, int role) const override {
        if (!index.isValid()) return {};
        const Order &o = m_orders[index.row()];
        if (role == Qt::DisplayRole) {
            switch (index.column()) {
                case Id: return o.id;
                case Customer: return o.customer;
                case Status: return statusLabel(o.status);
                case Amount: return QString("$%1").arg(o.amount, 0, 'f', 2);
                case Date: return o.date;
            }
        }
        if (role == Qt::TextAlignmentRole && index.column() == Amount) {
            return int(Qt::AlignRight | Qt::AlignVCenter);
        }
        if (role == Qt::ForegroundRole && index.column() == Status) {
            return QBrush(statusColor(o.status));
        }
        if (role == Qt::UserRole) {
            switch (index.column()) {
                case Id: return o.id;
                case Customer: return o.customer;
                case Status: return o.status;
                case Amount: return o.amount;
                case Date: return o.date;
            }
        }
        return {};
    }
    const Order &orderAt(int row) const { return m_orders[row]; }

private:
    QVector<Order> m_orders;
};

class OrderFilterProxy : public QSortFilterProxyModel {
public:
    explicit OrderFilterProxy(QObject *parent = nullptr) : QSortFilterProxyModel(parent) {}

    void setStatusFilter(int status) {
        m_status = status;
        invalidateFilter();
    }

protected:
    bool filterAcceptsRow(int sourceRow, const QModelIndex &) const override {
        if (m_status < 0) return true;
        auto *model = static_cast<OrderModel *>(sourceModel());
        return model && model->orderAt(sourceRow).status == m_status;
    }
    bool lessThan(const QModelIndex &left, const QModelIndex &right) const override {
        const QVariant l = sourceModel()->data(left, Qt::UserRole);
        const QVariant r = sourceModel()->data(right, Qt::UserRole);
        if (l.typeId() == QMetaType::Double) return l.toDouble() < r.toDouble();
        if (l.typeId() == QMetaType::Int) return l.toInt() < r.toInt();
        return l.toString() < r.toString();
    }

private:
    int m_status = -1;
};

class Dashboard : public QMainWindow {
public:
    Dashboard() {
        setWindowTitle("Orders Dashboard");
        resize(1180, 760);

        auto *root = new QWidget;
        auto *layout = new QVBoxLayout(root);
        layout->setContentsMargins(16, 12, 16, 8);
        layout->setSpacing(10);

        auto *top = new QHBoxLayout;
        auto *title = new QLabel("Orders Dashboard");
        title->setStyleSheet("font-size: 22px; font-weight: 600;");
        auto *subtitle = new QLabel("5000 rows · virtualized table");
        subtitle->setStyleSheet("color: #9ca3af;");
        top->addWidget(title);
        top->addSpacing(12);
        top->addWidget(subtitle);
        top->addStretch();

        const char *labels[] = {"All", "Pending", "Done", "Cancelled"};
        for (int i = 0; i < 4; ++i) {
            auto *btn = new QPushButton(labels[i]);
            btn->setCheckable(true);
            btn->setAutoExclusive(true);
            btn->setChecked(i == 0);
            btn->setCursor(Qt::PointingHandCursor);
            btn->setStyleSheet(
                "QPushButton { padding: 5px 12px; border: 1px solid #3f3f46; border-radius: 6px;"
                " background: #27272a; color: #d4d4d8; }"
                "QPushButton:checked { background: #2563eb; border-color: #3b82f6; color: white; }");
            top->addWidget(btn);
            connect(btn, &QPushButton::clicked, this, [this, i] {
                m_proxy->setStatusFilter(i == 0 ? -1 : i - 1);
                if (m_proxy->rowCount() > 0) m_table->selectRow(0);
                updateStats();
                updateDetail();
            });
        }
        layout->addLayout(top);

        auto *stats = new QHBoxLayout;
        stats->setSpacing(10);
        m_totalCard = makeCard("Total orders", "5000");
        m_visibleCard = makeCard("Visible rows", "5000");
        m_selectedCard = makeCard("Selected order", "#1001");
        m_amountCard = makeCard("Visible amount", "$0.00");
        stats->addWidget(m_totalCard);
        stats->addWidget(m_visibleCard);
        stats->addWidget(m_selectedCard);
        stats->addWidget(m_amountCard);
        stats->addStretch();
        layout->addLayout(stats);

        auto *main = new QHBoxLayout;
        main->setSpacing(12);
        m_model = new OrderModel(makeOrders(), this);
        m_proxy = new OrderFilterProxy(this);
        m_proxy->setSourceModel(m_model);
        m_table = new QTableView;
        m_table->setModel(m_proxy);
        m_table->setSortingEnabled(true);
        m_table->sortByColumn(OrderModel::Amount, Qt::DescendingOrder);
        m_table->setSelectionBehavior(QAbstractItemView::SelectRows);
        m_table->setSelectionMode(QAbstractItemView::SingleSelection);
        m_table->setAlternatingRowColors(true);
        m_table->verticalHeader()->setVisible(false);
        m_table->verticalHeader()->setDefaultSectionSize(28);
        m_table->horizontalHeader()->setHighlightSections(false);
        m_table->horizontalHeader()->setStretchLastSection(true);
        m_table->setColumnWidth(OrderModel::Id, 80);
        m_table->setColumnWidth(OrderModel::Customer, 220);
        m_table->setColumnWidth(OrderModel::Status, 110);
        m_table->setColumnWidth(OrderModel::Amount, 120);
        m_table->setColumnWidth(OrderModel::Date, 120);
        m_table->setShowGrid(false);
        m_table->setStyleSheet(
            "QTableView { background: #18181b; alternate-background-color: #1f1f23; color: #e4e4e7;"
            " border: 1px solid #3f3f46; border-radius: 8px; selection-background-color: #1d4ed8;"
            " selection-color: white; }"
            "QHeaderView::section { background: #27272a; color: #a1a1aa; padding: 6px 8px;"
            " border: none; border-bottom: 1px solid #3f3f46; font-weight: 600; }");
        main->addWidget(m_table, 1);

        auto *detail = new QFrame;
        detail->setFixedWidth(280);
        detail->setObjectName("detailPanel");
        detail->setStyleSheet("QFrame#detailPanel { background: #1f1f23; border: 1px solid #3f3f46; border-radius: 8px; }");
        auto *dl = new QVBoxLayout(detail);
        dl->setContentsMargins(14, 12, 14, 12);
        dl->setSpacing(8);
        auto *dh = new QLabel("Selected order");
        dh->setStyleSheet("font-size: 16px; font-weight: 600;");
        dl->addWidget(dh);
        m_detailId = new QLabel("#1001");
        m_detailId->setStyleSheet("font-size: 20px; font-weight: 600;");
        dl->addWidget(m_detailId);
        m_detailCustomer = new QLabel;
        m_detailStatus = new QLabel;
        m_detailAmount = new QLabel;
        m_detailDate = new QLabel;
        dl->addWidget(m_detailCustomer);
        dl->addWidget(m_detailStatus);
        dl->addWidget(m_detailAmount);
        dl->addWidget(m_detailDate);
        dl->addSpacing(8);
        dl->addWidget(new QLabel("Amount vs. $10,000"));
        m_amountBar = new QProgressBar;
        m_amountBar->setRange(0, 100);
        m_amountBar->setTextVisible(true);
        m_amountBar->setStyleSheet("QProgressBar { background: #27272a; border: none; border-radius: 4px; text-align: center; color: #e4e4e7; } QProgressBar::chunk { background: #2563eb; border-radius: 4px; }");
        dl->addWidget(m_amountBar);
        dl->addSpacing(12);
        auto *breakdownTitle = new QLabel("Status breakdown");
        breakdownTitle->setStyleSheet("font-size: 16px; font-weight: 600;");
        dl->addWidget(breakdownTitle);
        const char *statusNames[] = {"Pending", "Done", "Cancelled"};
        for (int i = 0; i < 3; ++i) {
            auto *row = new QHBoxLayout;
            auto *name = new QLabel(statusNames[i]);
            name->setStyleSheet(QString("color: %1;").arg(statusColor(i).name()));
            m_breakdownCount[i] = new QLabel("0");
            m_breakdownCount[i]->setAlignment(Qt::AlignRight | Qt::AlignVCenter);
            row->addWidget(name);
            row->addStretch();
            row->addWidget(m_breakdownCount[i]);
            dl->addLayout(row);
            m_breakdownBar[i] = new QProgressBar;
            m_breakdownBar[i]->setRange(0, 100);
            m_breakdownBar[i]->setTextVisible(false);
            m_breakdownBar[i]->setFixedHeight(8);
            m_breakdownBar[i]->setStyleSheet(QString("QProgressBar { background: #27272a; border: none; border-radius: 4px; } QProgressBar::chunk { background: %1; border-radius: 4px; }").arg(statusColor(i).name()));
            dl->addWidget(m_breakdownBar[i]);
        }
        dl->addStretch();
        main->addWidget(detail);
        layout->addLayout(main, 1);

        m_status = new QLabel;
        m_status->setStyleSheet("color: #a1a1aa;");
        layout->addWidget(m_status);
        setCentralWidget(root);

        connect(m_table->selectionModel(), &QItemSelectionModel::selectionChanged, this, [this] { updateDetail(); });
        connect(m_proxy, &QAbstractItemModel::layoutChanged, this, [this] { updateStats(); });
        connect(m_proxy, &QAbstractItemModel::modelReset, this, [this] { updateStats(); });
        connect(m_table->horizontalHeader(), &QHeaderView::sortIndicatorChanged, this, [this](int, Qt::SortOrder) { updateStats(); });

        if (m_proxy->rowCount() > 0) m_table->selectRow(0);
        updateStats();
        updateDetail();
    }

private:
    QFrame *makeCard(const QString &label, const QString &value) {
        auto *card = new QFrame;
        card->setObjectName("card");
        card->setStyleSheet("QFrame#card { background: #1f1f23; border: 1px solid #3f3f46; border-radius: 8px; }");
        card->setMinimumWidth(170);
        auto *v = new QVBoxLayout(card);
        v->setContentsMargins(12, 8, 12, 8);
        v->setSpacing(2);
        auto *l = new QLabel(label);
        l->setStyleSheet("color: #9ca3af; font-size: 12px;");
        auto *val = new QLabel(value);
        val->setObjectName("value");
        val->setStyleSheet("color: #f4f4f5; font-size: 20px; font-weight: 600;");
        v->addWidget(l);
        v->addWidget(val);
        return card;
    }

    static void setCardValue(QFrame *card, const QString &value) {
        if (auto *label = card->findChild<QLabel *>("value")) label->setText(value);
    }

    const Order *selectedOrder() const {
        const auto rows = m_table->selectionModel()->selectedRows();
        if (rows.isEmpty()) return nullptr;
        return &m_model->orderAt(m_proxy->mapToSource(rows.first()).row());
    }

    void updateStats() {
        const int visible = m_proxy->rowCount();
        double sum = 0;
        int counts[3] = {0, 0, 0};
        for (int r = 0; r < visible; ++r) {
            const Order &o = m_model->orderAt(m_proxy->mapToSource(m_proxy->index(r, 0)).row());
            sum += o.amount;
            ++counts[o.status];
        }
        setCardValue(m_visibleCard, QString::number(visible));
        setCardValue(m_amountCard, QString("$%1").arg(sum, 0, 'f', 2));
        const Order *sel = selectedOrder();
        setCardValue(m_selectedCard, sel ? QString("#%1").arg(sel->id) : QString("—"));
        for (int i = 0; i < 3; ++i) {
            m_breakdownCount[i]->setText(QString::number(counts[i]));
            m_breakdownBar[i]->setValue(visible > 0 ? counts[i] * 100 / visible : 0);
        }
        const int col = m_table->horizontalHeader()->sortIndicatorSection();
        const Qt::SortOrder order = m_table->horizontalHeader()->sortIndicatorOrder();
        const QString sortName = m_model->headerData(col, Qt::Horizontal, Qt::DisplayRole).toString();
        m_status->setText(QString("Showing %1 of %2 rows  ·  Sorted by %3 %4  ·  %5")
                              .arg(visible)
                              .arg(m_model->rowCount())
                              .arg(sortName, order == Qt::AscendingOrder ? "asc" : "desc")
                              .arg(sel ? QString("Selected #%1").arg(sel->id) : QString("No selection")));
    }

    void updateDetail() {
        const Order *o = selectedOrder();
        if (!o) {
            m_detailId->setText("—");
            m_detailCustomer->clear();
            m_detailStatus->clear();
            m_detailAmount->clear();
            m_detailDate->clear();
            m_amountBar->setValue(0);
            updateStats();
            return;
        }
        m_detailId->setText(QString("#%1").arg(o->id));
        m_detailCustomer->setText("Customer: " + o->customer);
        m_detailStatus->setText("Status: " + statusLabel(o->status));
        m_detailStatus->setStyleSheet(QString("color: %1;").arg(statusColor(o->status).name()));
        m_detailAmount->setText(QString("Amount: $%1").arg(o->amount, 0, 'f', 2));
        m_detailDate->setText("Date: " + o->date);
        m_amountBar->setValue(int(o->amount / 10000.0 * 100));
        updateStats();
    }

    OrderModel *m_model = nullptr;
    OrderFilterProxy *m_proxy = nullptr;
    QTableView *m_table = nullptr;
    QFrame *m_totalCard = nullptr;
    QFrame *m_visibleCard = nullptr;
    QFrame *m_selectedCard = nullptr;
    QFrame *m_amountCard = nullptr;
    QLabel *m_detailId = nullptr;
    QLabel *m_detailCustomer = nullptr;
    QLabel *m_detailStatus = nullptr;
    QLabel *m_detailAmount = nullptr;
    QLabel *m_detailDate = nullptr;
    QProgressBar *m_amountBar = nullptr;
    QLabel *m_breakdownCount[3] = {};
    QProgressBar *m_breakdownBar[3] = {};
    QLabel *m_status = nullptr;
};

int main(int argc, char *argv[]) {
    QApplication app(argc, argv);
    Dashboard window;
    window.show();
    return app.exec();
}
