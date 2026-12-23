#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use std::rc::Rc;

use slint::{ComponentHandle, Model, ModelRc, VecModel};

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let ui = MainWindow::new()?;
    let rows = Rc::new(VecModel::from(vec![Row {
        id: 1,
        name: "First".into(),
    }]));
    ui.global::<AppData>().set_rows(ModelRc::from(rows.clone()));
    ui.global::<Logic>().on_add(move || {
        let id = rows.row_count() as i32 + 1;
        rows.push(Row {
            id,
            name: format!("Row {id}").into(),
        });
    });
    ui.run()
}
