use eframe::egui;
use rusqlite::{params, Connection, Result};
use eframe::egui::{Popup, PopupCloseBehavior,};

// testi
#[derive(Debug, Clone)]
struct Trade {
    id: i32,
    stock: String,
    quantity: i32,
    buy_price: f64,
    current_price: f64,
}
#[derive(Default)]
struct App {
    trades: Vec<Trade>,
    error: Option<String>,

    // input fields
    new_stock: String,
    new_qty: i32,
    new_buy: f64,
    new_current: f64,
}

impl App {
    fn init_db(conn: &Connection) -> Result<()> {
        conn.execute(
            "CREATE TABLE IF NOT EXISTS trades (
                id INTEGER PRIMARY KEY,
                stock TEXT NOT NULL,
                quantity INTEGER,
                buy_price REAL,
                current_price REAL
            )",
            [],
        )?;
        Ok(())
    }

    fn load_trades() -> Result<Vec<Trade>> {
        let conn = Connection::open("portfolio.db")?;
        Self::init_db(&conn)?;

        let mut stmt = conn.prepare(
            "SELECT id, stock, quantity, buy_price, current_price FROM trades",
        )?;

        let rows = stmt.query_map([], |row| {
            Ok(Trade {
                id: row.get(0)?,
                stock: row.get(1)?,
                quantity: row.get(2)?,
                buy_price: row.get(3)?,
                current_price: row.get(4)?,
            })
        })?;

        let mut trades = Vec::new();
        for t in rows {
            trades.push(t?);
        }

        Ok(trades)
    }

    fn insert_trade(&self) -> Result<()> {
        let conn = Connection::open("portfolio.db")?;
        conn.execute(
            "INSERT INTO trades (stock, quantity, buy_price, current_price)
             VALUES (?1, ?2, ?3, ?4)",
            params![
                self.new_stock,
                self.new_qty,
                self.new_buy,
                self.new_current
            ],
        )?;
        Ok(())
    }

    fn new() -> Self {
        match Self::load_trades() {
            Ok(trades) => Self {
                trades,
                error: None,
                new_stock: "".into(),
                new_qty: 0,
                new_buy: 0.0,
                new_current: 0.0,
            },
            Err(e) => Self {
                trades: vec![],
                error: Some(e.to_string()),
                new_stock: "".into(),
                new_qty: 0,
                new_buy: 0.0,
                new_current: 0.0,
            },
        }
    }

    fn reload(&mut self) {
        match Self::load_trades() {
            Ok(t) => {
                self.trades = t;
                self.error = None;
            }
            Err(e) => self.error = Some(e.to_string()),
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Osakesalkku");

            if let Some(err) = &self.error {
                ui.colored_label(egui::Color32::RED, err);
            }

            ui.separator();

            // Add trade form
            ui.label("Lisää kauppa:");
            ui.horizontal(|ui| {
                ui.label("Osake:");
                ui.text_edit_singleline(&mut self.new_stock);
                ui.label("Kpl:");
                ui.add(egui::DragValue::new(&mut self.new_qty));
                ui.label("Ostohinta:");
                ui.add(egui::DragValue::new(&mut self.new_buy));
                ui.label("Kurssi:");
                ui.add(egui::DragValue::new(&mut self.new_current));

                if ui.button("Lisää").clicked() {
                    if self.insert_trade().is_ok() {
                        self.reload();
                        self.new_stock.clear();
                    }
                }
            });

            ui.separator();

            // Table
            egui::Grid::new("portfolio_grid")
                .striped(true)
                .show(ui, |ui| {
                    ui.label("Osake");
                    ui.label("Kpl");
                    ui.label("Osto");
                    ui.label("Kurssi");
                    ui.label("P/L");
                    ui.end_row();

                    for t in &self.trades {
                        let pl =
                            (t.current_price - t.buy_price) * t.quantity as f64;

                        ui.label(&t.stock);
                        ui.label(t.quantity.to_string());
                        ui.label(format!("{:.2}", t.buy_price));
                        ui.label(format!("{:.2}", t.current_price));
                         

                        let color = if pl >= 0.0 {
                            egui::Color32::GREEN
                        } else {
                            egui::Color32::RED
                        };

                        ui.colored_label(color, format!("{:.2}", pl));
                        ui.button("Muuta");
                        ui.button("Poista");
                        ui.end_row();
                    }
                });

            if ui.button("Reload").clicked() {
                self.reload();
            }

            let response = ui.button("Open");

            Popup::menu(&response)
                .close_behavior(PopupCloseBehavior::IgnoreClicks)
                .show(|ui| {
                    ui.set_min_width(310.0);
                    ui.label("This popup will be open until you press the button again");
                    //ui.checkbox(&mut self.checkbox, "Checkbox");
                });
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Osakesalkku",
        options,
        
        Box::new(|_| Ok(Box::<App>::default()))
    )
}
// testi
